#!/usr/bin/env bash
set -euo pipefail

export MSYS_NO_PATHCONV=1
export MSYS2_ARG_CONV_EXCL='*'

ROOT=$(git -c safe.directory='*' rev-parse --show-toplevel 2>/dev/null || (cd "$(dirname "$0")/.." && pwd))
cd "$ROOT"

LAYOUT=${LAYOUT:-workspace}
PROFILE=${PROFILE:-dev}
stamp=.ci/sha
old=200001010000

hash12() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum | cut -c1-12
  else
    shasum -a 256 | cut -c1-12
  fi
}

pkg_name() {
  awk '
    /^\[/ { sec = $0 }
    sec == "[package]" && /^name *= *"/ {
      gsub(/^[^"]*"|".*$/, "")
      print
      exit
    }
  ' "$1"
}

ws_version() {
  awk '
    /^\[/ { sec = $0 }
    sec == "[workspace.package]" && /^version *= *"/ {
      gsub(/^[^"]*"|".*$/, "")
      print
      exit
    }
  ' Cargo.toml
}

touch_existing() {
  local mode=$1 f batch=()
  while IFS= read -r -d '' f; do
    if [ -e "$f" ] || [ -L "$f" ]; then
      batch+=("$f")
      if [ "${#batch[@]}" -ge 200 ]; then
        if [ "$mode" = old ]; then
          touch -h -t "$old" "${batch[@]}"
        else
          touch -h "${batch[@]}"
        fi
        batch=()
      fi
    fi
  done
  if [ "${#batch[@]}" -gt 0 ]; then
    if [ "$mode" = old ]; then
      touch -h -t "$old" "${batch[@]}"
    else
      touch -h "${batch[@]}"
    fi
  fi
}

touch_dir() {
  local mode=$1 dir=$2
  [ -d "$dir" ] || return 0
  find "$dir" \( -type f -o -type l \) -not -path '*/target/*' -not -path '*/.git/*' -print0 | touch_existing "$mode"
}

hash_disk_dir() {
  local dir=$1 keep_ver=$2
  [ -d "$dir" ] || { printf 'missing'; return 0; }
  local hash_cmd="sha256sum"
  command -v sha256sum >/dev/null 2>&1 || hash_cmd="shasum -a 256"
  {
    find "$dir" -type f -not -path '*/target/*' -not -path '*/.git/*' | LC_ALL=C sort | while IFS= read -r f; do
      if [ "$f" = "$dir/Cargo.toml" ] && [ "$keep_ver" != "true" ]; then
        printf 'TOML:%s\n' "$f"
        awk '/^\[/ { sec = $0 } sec == "[package]" && /^version *= *"/ { next } { print }' "$f" | $hash_cmd
      else
        $hash_cmd "$f"
      fi
    done
  } | hash12
}

hash_git_crate() {
  local dir=$1 keep_ver=$2 extra_dirs=$3
  {
    git ls-files -s -- "$dir" | awk -v skip="$dir/Cargo.toml" '$4 != skip { print $2, $4 }'
    if [ -f "$dir/Cargo.toml" ]; then
      if [ "$keep_ver" = "true" ]; then
        printf 'WS_VER=%s\n' "$(ws_version)"
        cat "$dir/Cargo.toml"
      else
        awk '/^\[/ { sec = $0 } sec == "[package]" && /^version *= *"/ { next } { print }' "$dir/Cargo.toml"
      fi
    fi
    local ed
    for ed in $extra_dirs; do
      if [ -d "$ed" ]; then
        if git ls-files --error-unmatch "$ed" >/dev/null 2>&1; then
          git ls-files -s -- "$ed" | awk '{ print $2, $4 }'
        else
          hash_disk_dir "$ed" true
        fi
      fi
    done
  } | hash12
}

compute_trees() {
  mkdir -p .ci
  local out=.ci/current-trees.tsv tmp=.ci/current-trees.tmp d name h
  : > "$tmp"

  if [ "$LAYOUT" = voice ]; then
    for d in utils/voice/*; do
      [ -f "$d/Cargo.toml" ] || continue
      name=$(pkg_name "$d/Cargo.toml")
      [ -n "$name" ] || continue
      h=$(hash_git_crate "$d" false "utils/voice/assets utils/voice/voice-models")
      printf 'ws\t%s\t%s\t%s\n' "$name" "$d" "$h" >> "$tmp"
    done
    LC_ALL=C sort -u "$tmp" > "$out"
    rm -f "$tmp"
    return 0
  fi

  if [ -d .ci-deps/core/crates ]; then
    for d in .ci-deps/core/crates/*; do
      [ -f "$d/Cargo.toml" ] || continue
      name=$(pkg_name "$d/Cargo.toml")
      [ -n "$name" ] || continue
      h=$(hash_disk_dir "$d" false)
      printf 'core\t%s\t%s\t%s\n' "$name" "$d" "$h" >> "$tmp"
    done
  fi

  for d in utils/scd-* utils/pay-card utils/voice/scd-voice-agent installer/package; do
    [ -f "$d/Cargo.toml" ] || continue
    name=$(pkg_name "$d/Cargo.toml")
    [ -n "$name" ] || continue
    local extra=""
    case "$name" in
      scd-http) [ "$PROFILE" = release ] && [ -d ui/dist ] && extra="ui/dist" ;;
      scd-voice-agent) extra="utils/voice/assets utils/voice/voice-models" ;;
      scd-app-icon|scd-tray|scd-badge|scd-themes) extra="assets" ;;
    esac
    h=$(hash_git_crate "$d" false "$extra")
    printf 'libs\t%s\t%s\t%s\n' "$name" "$d" "$h" >> "$tmp"
  done

  for d in utils/call utils/call/* utils/decrypt-client; do
    [ -f "$d/Cargo.toml" ] || continue
    name=$(pkg_name "$d/Cargo.toml")
    [ -n "$name" ] || continue
    h=$(hash_disk_dir "$d" false)
    printf 'libs\t%s\t%s\t%s\n' "$name" "$d" "$h" >> "$tmp"
  done

  for d in host shell/native installer/windows; do
    [ -f "$d/Cargo.toml" ] || continue
    name=$(pkg_name "$d/Cargo.toml")
    [ -n "$name" ] || continue
    local keep=false extra=""
    case "$d" in
      shell/native) keep=true; extra="assets ui/src/assets" ;;
      installer/windows) keep=true; extra="assets" ;;
    esac
    h=$(hash_git_crate "$d" "$keep" "$extra")
    printf 'app\t%s\t%s\t%s\n' "$name" "$d" "$h" >> "$tmp"
  done

  LC_ALL=C sort -u "$tmp" > "$out"
  rm -f "$tmp"
}

restore_layer_mtimes() {
  local layer=$1
  local cached=".ci/layers/$layer.crates.tsv"
  local cached_cnt=0 changed_cnt=0 changed_names=()

  if [ ! -s "$cached" ]; then
    local d
    while IFS=$'\t' read -r l _ d _; do
      [ "$l" = "$layer" ] || continue
      touch_dir now "$d"
      changed_cnt=$((changed_cnt + 1))
    done < .ci/current-trees.tsv
    echo "mtime $layer: cold ($changed_cnt crates touched)"
    return 0
  fi

  local l name dir cur prev
  while IFS=$'\t' read -r l name dir cur; do
    [ "$l" = "$layer" ] || continue
    prev=$(awk -F'\t' -v c="$name" '$1 == c { print $2; exit }' "$cached")
    if [ -n "$prev" ] && [ "$prev" = "$cur" ]; then
      cached_cnt=$((cached_cnt + 1))
    else
      changed_cnt=$((changed_cnt + 1))
      changed_names+=("$name")
      touch_dir now "$dir"
      if [ "$name" = "scd-http" ] && [ "$PROFILE" = release ] && [ -d ui/dist ]; then
        touch_dir now ui/dist
      fi
    fi
  done < .ci/current-trees.tsv

  if [ "$changed_cnt" -eq 0 ]; then
    echo "mtime $layer: $cached_cnt cached, 0 changed"
  else
    echo "mtime $layer: $cached_cnt cached, $changed_cnt changed (${changed_names[*]})"
  fi
}

restore_per_crate() {
  compute_trees
  git ls-files -z | touch_existing old
  [ -d .ci-deps/core ] && touch_dir old .ci-deps/core
  [ -d utils/call ] && touch_dir old utils/call
  [ -d utils/decrypt-client ] && touch_dir old utils/decrypt-client
  [ -d ui/dist ] && touch_dir old ui/dist

  if [ "$LAYOUT" = voice ]; then
    restore_layer_mtimes ws
    return 0
  fi

  restore_layer_mtimes core
  restore_layer_mtimes libs
  restore_layer_mtimes app
}

case ${1:-} in
  trees)
    compute_trees
    ;;
  restore)
    if [ -f .ci/layers/active ]; then
      restore_per_crate
      exit 0
    fi
    if [ ! -f "$stamp" ]; then
      echo "no stamp, every file stays new"
      exit 0
    fi
    sha=$(cat "$stamp")
    if ! git cat-file -e "$sha^{commit}" 2>/dev/null && ! git fetch --no-tags --depth=1 origin "$sha"; then
      echo "cannot fetch $sha, every file stays new"
      exit 0
    fi
    git ls-files -z | touch_existing old
    git diff --name-only --diff-filter=d -z "$sha" HEAD | touch_existing now
    echo "cache built at ${sha:0:12}, $(git diff --name-only "$sha" HEAD | wc -l | tr -d ' ') files changed since"
    ;;
  stamp)
    if [ "${2:-}" = success ]; then
      mkdir -p .ci
      git rev-parse HEAD > "$stamp"
    else
      rm -f "$stamp"
    fi
    ;;
  *)
    echo "usage: ci-mtime.sh trees | restore | stamp <build outcome>" >&2
    exit 2
    ;;
esac
