#!/usr/bin/env bash
set -euo pipefail

ROOT=$(git -c safe.directory='*' rev-parse --show-toplevel 2>/dev/null || (cd "$(dirname "$0")/.." && pwd))
cd "$ROOT"

LAYOUT=${LAYOUT:-workspace}
stamp=.ci/sha
old=200001010000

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

touch_paths() {
  if [ "$#" -eq 0 ]; then return 0; fi
  git ls-files -z -- "$@" | touch_existing now
}

diff_touch() {
  local sha=$1
  shift
  if [ "$#" -eq 0 ]; then return 0; fi
  if ! git cat-file -e "$sha^{commit}" 2>/dev/null && ! git fetch --no-tags --depth=1 origin "$sha" 2>/dev/null; then
    touch_paths "$@"
    echo "all"
    return 0
  fi
  local count
  count=$(git diff --name-only --diff-filter=d "$sha" HEAD -- "$@" | wc -l | tr -d ' ')
  if [ "$count" -gt 0 ]; then
    git diff --name-only --diff-filter=d -z "$sha" HEAD -- "$@" | touch_existing now
  fi
  echo "$count"
}

restore_layer() {
  local layer=$1
  shift
  local kind sha changed
  kind=$(cat ".ci/layers/$layer.kind" 2>/dev/null || true)
  if [ "$kind" = exact ]; then
    echo "layer $layer: exact key hit, 0 files touched"
    return 0
  fi
  sha=$(cat ".ci/layers/$layer.sha" 2>/dev/null || true)
  if [ -n "$sha" ]; then
    changed=$(diff_touch "$sha" "$@")
    echo "layer $layer: built at ${sha:0:12}, $changed files changed"
  else
    touch_paths "$@"
    echo "layer $layer: cold, touched all"
  fi
}

restore_layered() {
  git ls-files -z | touch_existing old

  if [ "$LAYOUT" = voice ]; then
    restore_layer ws utils/voice
    return 0
  fi

  local libs_list=() p
  while IFS= read -r p; do
    [ -n "$p" ] || continue
    case $p in
      utils/scd-*|utils/pay-card|utils/call|utils/decrypt-client) libs_list+=("$p") ;;
    esac
  done < <(git ls-tree --name-only HEAD utils/)
  if git rev-parse --verify -q HEAD:utils/voice/scd-voice-agent >/dev/null 2>&1; then
    libs_list+=(utils/voice/scd-voice-agent)
  fi
  for p in assets utils/voice/assets utils/voice/voice-models; do
    if git rev-parse --verify -q "HEAD:$p" >/dev/null 2>&1; then
      libs_list+=("$p")
    fi
  done

  restore_layer libs "${libs_list[@]}"
  restore_layer app host shell installer assets ui/src/assets
}

case ${1:-} in
  restore)
    if [ -f .ci/layers/active ]; then
      restore_layered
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
    if [ -n "${INTERNAL_KEY:-}" ] && [ "$INTERNAL_KEY" != mock ]; then
      prev_internal=$(cat .ci/internal-key 2>/dev/null || true)
      if [ "$prev_internal" = "$INTERNAL_KEY" ]; then
        find utils/call utils/decrypt-client -type f -exec touch -h -t "$old" {} +
        echo "internal crates unchanged ($INTERNAL_KEY), mtimes reset"
      else
        find utils/call utils/decrypt-client -type f -exec touch -h {} +
        echo "internal crates changed (${prev_internal:-none} -> $INTERNAL_KEY), touched all"
      fi
    fi
    ;;
  stamp)
    if [ "${2:-}" = success ]; then
      mkdir -p .ci
      git rev-parse HEAD > "$stamp"
      if [ -n "${INTERNAL_KEY:-}" ] && [ "$INTERNAL_KEY" != mock ]; then
        printf '%s\n' "$INTERNAL_KEY" > .ci/internal-key
      else
        rm -f .ci/internal-key
      fi
    else
      rm -f "$stamp" .ci/internal-key
    fi
    ;;
  *)
    echo "usage: ci-mtime.sh restore | stamp <build outcome>" >&2
    exit 2
    ;;
esac
