#!/usr/bin/env bash
set -euo pipefail

export MSYS_NO_PATHCONV=1
export MSYS2_ARG_CONV_EXCL='*'
RUNNER_TEMP=${RUNNER_TEMP:-/tmp}
RUNNER_TEMP=${RUNNER_TEMP//\\//}

cd "$(git rev-parse --show-toplevel)"

LAYOUT=${LAYOUT:-workspace}
LOCKS=${LOCKS:-${LOCK:-Cargo.lock}}

hash12() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum | cut -c1-12
  else
    shasum -a 256 | cut -c1-12
  fi
}

hash6() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum | cut -c1-6
  else
    shasum -a 256 | cut -c1-6
  fi
}

layer_list() {
  if [ "$LAYOUT" = voice ]; then
    printf 'deps ws'
  else
    printf 'deps core libs app'
  fi
}

libs_paths() {
  local p
  while IFS= read -r p; do
    [ -n "$p" ] || continue
    case $p in
      utils/scd-*|utils/pay-card|utils/call|utils/decrypt-client) printf '%s\n' "$p" ;;
    esac
  done < <(git ls-tree --name-only HEAD utils/)
  for p in utils/voice/scd-voice-agent utils/voice/assets utils/voice/voice-models assets; do
    if git rev-parse --verify -q "HEAD:$p" >/dev/null 2>&1; then
      printf '%s\n' "$p"
    fi
  done
}

manifest_files() {
  if [ "$LAYOUT" = voice ]; then
    git ls-files -- 'utils/voice/Cargo.toml' 'utils/voice/*/Cargo.toml' | LC_ALL=C sort
  else
    git ls-files -- 'Cargo.toml' 'host/Cargo.toml' 'shell/*/Cargo.toml' 'installer/*/Cargo.toml' 'utils/scd-*/Cargo.toml' 'utils/pay-card/Cargo.toml' 'utils/voice/scd-voice-agent/Cargo.toml' 'utils/call/Cargo.toml' 'utils/decrypt-client/Cargo.toml' | LC_ALL=C sort
  fi
}

compute_keys() {
  TOOLCHAIN=$(git show HEAD:rust-toolchain.toml | sed -n 's/^channel *= *"\(.*\)"/\1/p' | tr -d '\r')
  FLAGS=$(printf '%s %s %s' "${CARGO_INCREMENTAL:-}" "${CARGO_PROFILE_DEV_DEBUG:-}" "${CARGO_PROFILE_TEST_DEBUG:-}" | hash6)

  KEY_DEPS=$({
    printf 'layout=%s\ntoolchain=%s\nflags=%s\n' "$LAYOUT" "$TOOLCHAIN" "$FLAGS"
    git rev-parse "HEAD:.cargo/config.toml" 2>/dev/null || true
    local lk toml
    for lk in $LOCKS; do
      printf '=== %s ===\n' "$lk"
      git show "HEAD:$lk" | awk 'BEGIN{RS="";ORS="\n\n"} /^\[\[package\]\]/ && /\nsource = / && !/zxcloli666\/SoundCloud-/'
    done
    while IFS= read -r toml; do
      [ -n "$toml" ] || continue
      printf '=== %s ===\n' "$toml"
      git show "HEAD:$toml" | awk '
        /^\[/ { sec = $0 }
        (sec == "[package]" || sec == "[workspace.package]") && /^version *= *"/ { next }
        /zxcloli666\/SoundCloud-/ { next }
        /path *= *"/ { next }
        { print }
      '
    done < <(manifest_files)
  } | hash12)

  if [ "$LAYOUT" = voice ]; then
    KEY_WS=$({
      printf 'deps=%s\n' "$KEY_DEPS"
      git ls-tree HEAD -- utils/voice
    } | hash12)
    return 0
  fi

  KEY_CORE=$({
    printf 'deps=%s\n' "$KEY_DEPS"
    local lk toml
    for lk in $LOCKS; do
      git show "HEAD:$lk" | awk 'BEGIN{RS="";ORS="\n\n"} /^\[\[package\]\]/ && /zxcloli666\/SoundCloud-/'
    done
    while IFS= read -r toml; do
      [ -n "$toml" ] || continue
      git show "HEAD:$toml" | awk '/zxcloli666\/SoundCloud-/ { print }'
    done < <(manifest_files)
  } | hash12)

  KEY_LIBS=$({
    printf 'core=%s\n' "$KEY_CORE"
    libs_paths | xargs git ls-tree HEAD --
  } | hash12)

  KEY_APP=$({
    printf 'libs=%s\n' "$KEY_LIBS"
    git ls-tree HEAD -- Cargo.toml host shell installer assets ui/src/assets
  } | hash12)
}

layer_key() {
  case $1 in
    deps) printf '%s' "$KEY_DEPS" ;;
    core) printf '%s' "$KEY_CORE" ;;
    libs) printf '%s' "$KEY_LIBS" ;;
    app) printf '%s' "$KEY_APP" ;;
    ws) printf '%s' "$KEY_WS" ;;
  esac
}

fetch_meta() {
  local layer=$1 out=$2 exact latest tag manifest digest size
  exact="$NAME-$layer-$TOOLCHAIN-$FLAGS-$(layer_key "$layer")"
  latest="$NAME-$layer-$FLAGS-latest"
  for tag in "$exact" "$latest"; do
    manifest=$(oras manifest fetch "$REPO:$tag" 2>/dev/null) || continue
    digest=$(printf '%s' "$manifest" | jq -r '.layers[0].digest // empty' | tr -d '\r')
    size=$(printf '%s' "$manifest" | jq -r '.layers[0].size // 0' | tr -d '\r')
    if [ -n "$digest" ]; then
      printf '%s\t%s\t%s\t%s\n' "$tag" "$digest" "$size" "$([ "$tag" = "$exact" ] && echo exact || echo latest)" > "$out"
      return 0
    fi
  done
  return 1
}

stream_layer() {
  local digest=$1
  oras blob fetch "$REPO@$digest" --output - | zstd -dc | tar -xf - ||
    oras blob fetch "$REPO@$digest" --output - | zstd -dc | tar -xf -
}

download_layer() {
  local digest=$1 dest=$2
  oras blob fetch "$REPO@$digest" --output "$dest" ||
    oras blob fetch "$REPO@$digest" --output "$dest"
}

restore_legacy() {
  local primary_lock exact tag manifest digest size
  primary_lock=${LOCKS%% *}
  exact="$NAME-$TOOLCHAIN-$(git rev-parse "HEAD:$primary_lock" | cut -c1-12)"
  for tag in "$exact" "$NAME-latest"; do
    manifest=$(oras manifest fetch "$REPO:$tag" 2>/dev/null) || continue
    digest=$(printf '%s' "$manifest" | jq -r '.layers[0].digest // empty' | tr -d '\r')
    size=$(printf '%s' "$manifest" | jq -r '.layers[0].size // 0' | tr -d '\r')
    [ -n "$digest" ] || continue
    if stream_layer "$digest"; then
      echo "restored legacy $REPO:$tag ($((size / 1048576)) MB)"
      LAYOUT="$LAYOUT" bash scripts/ci-mtime.sh restore
      mkdir -p .ci && touch .ci/restored
      return 0
    fi
    rm -rf "$TARGET" .ci
    echo "::warning::$REPO:$tag did not unpack, building cold"
  done
  mkdir -p .ci && touch .ci/restored
  echo "no snapshot for $NAME in $REPO, building cold"
}

do_restore() {
  compute_keys
  local work=$RUNNER_TEMP/layer-restore
  rm -rf "$work" && mkdir -p "$work" .ci/layers

  local layers pids=() l found=false
  layers=$(layer_list)
  for l in $layers; do
    fetch_meta "$l" "$work/$l.meta" &
    pids+=($!)
  done
  for p in "${pids[@]}"; do wait "$p" || true; done

  for l in $layers; do
    [ -s "$work/$l.meta" ] && found=true
  done
  if [ "$found" != true ]; then
    rm -rf "$work"
    restore_legacy
    return 0
  fi

  local failed=0 deps_pid="" dl_pids=() dl_layers=() tag digest size kind
  if [ -s "$work/deps.meta" ]; then
    IFS=$'\t' read -r tag digest size kind < "$work/deps.meta"
    printf '%s' "$kind" > ".ci/layers/deps.kind"
    echo "restoring deps: $REPO:$tag ($((size / 1048576)) MB, $kind)"
    stream_layer "$digest" &
    deps_pid=$!
  fi

  for l in $layers; do
    [ "$l" = deps ] && continue
    [ -s "$work/$l.meta" ] || continue
    IFS=$'\t' read -r tag digest size kind < "$work/$l.meta"
    printf '%s' "$kind" > ".ci/layers/$l.kind"
    echo "restoring $l: $REPO:$tag ($((size / 1048576)) MB, $kind)"
    download_layer "$digest" "$work/$l.tar.zst" &
    dl_pids+=($!)
    dl_layers+=("$l")
  done

  if [ -n "$deps_pid" ]; then
    wait "$deps_pid" || failed=1
  fi
  if [ "${#dl_pids[@]}" -gt 0 ]; then
    for p in "${dl_pids[@]}"; do
      wait "$p" || failed=1
    done
  fi

  if [ "$failed" -eq 0 ] && [ "${#dl_layers[@]}" -gt 0 ]; then
    for l in "${dl_layers[@]}"; do
      zstd -dc "$work/$l.tar.zst" | tar -xf - || failed=1
      rm -f "$work/$l.tar.zst"
    done
  fi

  rm -rf "$work"
  if [ "$failed" -ne 0 ]; then
    rm -rf "$TARGET" .ci
    echo "::warning::layered restore failed for $NAME, building cold"
    mkdir -p .ci && touch .ci/restored
    return 0
  fi

  verify_restored_layers
  touch .ci/layers/active .ci/restored
  if [ -n "${GITHUB_OUTPUT:-}" ]; then
    if [ "$(cat .ci/layers/deps.kind 2>/dev/null || true)" = exact ]; then
      echo "deps_exact=true" >> "$GITHUB_OUTPUT"
    else
      echo "deps_exact=false" >> "$GITHUB_OUTPUT"
    fi
  fi
  LAYOUT="$LAYOUT" bash scripts/ci-mtime.sh restore
}

has_hash_on_disk() {
  local h=$1 p
  for p in "$TARGET"/*/.fingerprint/*-"$h" "$TARGET"/*/*/.fingerprint/*-"$h" "$TARGET"/*/deps/*-"$h"* "$TARGET"/*/*/deps/*-"$h"* "$TARGET"/*/build/*-"$h" "$TARGET"/*/*/build/*-"$h"; do
    [ -e "$p" ] && return 0
  done
  return 1
}

verify_restored_layers() {
  local l sample h ok
  for l in $(layer_list); do
    [ -s ".ci/layers/$l.hashes" ] || continue
    sample=$({ head -n 3 ".ci/layers/$l.hashes"; tail -n 3 ".ci/layers/$l.hashes"; } | tr -d '\r' | LC_ALL=C sort -u)
    ok=true
    for h in $sample; do
      if ! has_hash_on_disk "$h"; then
        ok=false
        break
      fi
    done
    if [ "$ok" != true ]; then
      echo "::warning::layer $l restored without artifacts, invalidating"
      rm -f ".ci/layers/$l.hashes" ".ci/layers/$l.sha" ".ci/layers/$l.kind"
    fi
  done
}

collect_layer_files() {
  local layer=$1 hashes=$2 out=$3 top_layer=$4
  : > "$out"

  if [ "$layer" = deps ]; then
    local extra
    for extra in "$TARGET/sherpa-onnx-prebuilt" "$TARGET/.rustc_info.json" "$TARGET/CACHEDIR.TAG"; do
      [ -e "$extra" ] && printf '%s\n' "$extra" >> "$out"
    done
  fi

  if [ "$layer" = libs ] && [ -f .ci/internal-sha ]; then
    printf '.ci/internal-sha\n' >> "$out"
  fi

  local profile dir
  for profile in "$TARGET"/*/.fingerprint "$TARGET"/*/*/.fingerprint; do
    [ -d "$profile" ] || continue
    profile=${profile%/.fingerprint}
    for dir in .fingerprint build deps; do
      [ -d "$profile/$dir" ] || continue
      find "$profile/$dir" -mindepth 1 -maxdepth 1
    done | HF="$hashes" awk '
      BEGIN { hf = ENVIRON["HF"]; while ((getline h < hf) > 0) { sub(/\r$/, "", h); want[h] = 1 } close(hf) }
      {
        sub(/\r$/, "")
        n = $0
        sub(/^.*\//, "", n)
        while (match(n, /-[0-9a-f]+(\.|$)/)) {
          h = substr(n, RSTART + 1, RLENGTH - 1)
          sub(/\.$/, "", h)
          if (length(h) == 16 && (h in want)) { print $0; break }
          n = substr(n, RSTART + RLENGTH)
        }
      }
    ' >> "$out"

    if [ "$layer" = "$top_layer" ]; then
      find "$profile" -mindepth 1 -maxdepth 1 -type f ! -name '.cargo-lock' ! -name '*.pdb' >> "$out"
    fi
  done
}

do_save() {
  if [ ! -f .ci/sha ]; then
    echo "build failed, nothing saved"
    return 0
  fi
  if [ ! -s "$RUNNER_TEMP/build.json" ]; then
    echo "no build messages, nothing saved"
    return 0
  fi

  compute_keys
  find "$TARGET" -type f ! -path '*/build/*' \( -name '*.pdb' -o \( -size +20M \( -name '*.exe' -o \( -perm -u+x ! -name '*.*' \) \) \) \) -delete

  local pack=$RUNNER_TEMP/target-cache
  rm -rf "$pack" && mkdir -p "$pack/meta" .ci/layers

  jq -Rr --arg layout "$LAYOUT" '
    fromjson? | select(type == "object")
    | select(.reason == "compiler-artifact" or .reason == "build-script-executed")
    | (.package_id | gsub("\\\\"; "/")) as $pid
    | (
        if $layout == "voice" then
          if ($pid | startswith("path+")) then "ws" else "deps" end
        else
          if ($pid | startswith("path+")) then
            if ($pid | test("(/|^)utils/")) then "libs" else "app" end
          elif ($pid | test("zxcloli666/SoundCloud-")) then
            "core"
          else
            "deps"
          end
        end
      ) as $layer
    | (if .reason == "compiler-artifact" then (.filenames[]? // empty) else (.out_dir // empty) end)
    | (try capture("-(?<h>[0-9a-f]{16})(?:\\.|/|\\\\|$)") catch empty).h as $h
    | "\($layer)\t\($h)"
  ' "$RUNNER_TEMP/build.json" | tr -d '\r' | LC_ALL=C sort -u > "$pack/hash_layer.tsv"

  local head_sha layers top_layer l exact latest up_to_date
  head_sha=$(git rev-parse HEAD | tr -d '\r')
  layers=$(layer_list)
  top_layer=$([ "$LAYOUT" = voice ] && echo ws || echo app)

  for l in $layers; do
    awk -F'\t' -v l="$l" '$1 == l { print $2 }' "$pack/hash_layer.tsv" | LC_ALL=C sort -u > "$pack/meta/$l.hashes"
    exact="$NAME-$l-$TOOLCHAIN-$FLAGS-$(layer_key "$l")"
    latest="$NAME-$l-$FLAGS-latest"

    if [ ! -s "$pack/meta/$l.hashes" ] && [ "$l" != deps ]; then
      echo "layer $l empty, skipped"
      continue
    fi

    up_to_date=false
    if oras manifest fetch "$REPO:$exact" >/dev/null 2>&1; then
      if [ -f ".ci/layers/$l.hashes" ] && [ -z "$(LC_ALL=C comm -23 "$pack/meta/$l.hashes" ".ci/layers/$l.hashes")" ]; then
        up_to_date=true
      fi
    fi

    if [ "$up_to_date" = true ]; then
      echo "layer $l ($exact) up to date, skipped"
      continue
    fi

    collect_layer_files "$l" "$pack/meta/$l.hashes" "$pack/$l.files" "$top_layer"
    if [ -s "$pack/meta/$l.hashes" ] && ! grep -qE '/(\.fingerprint|deps|build)/' "$pack/$l.files"; then
      echo "::error::layer $l matched 0 target artifacts" >&2
      exit 1
    fi
    if [ ! -s "$pack/$l.files" ]; then
      echo "layer $l has no target files, skipped"
      continue
    fi

    cp "$pack/meta/$l.hashes" ".ci/layers/$l.hashes"
    printf '%s' "$head_sha" > ".ci/layers/$l.sha"
    printf '.ci/layers/%s.hashes\n.ci/layers/%s.sha\n' "$l" "$l" >> "$pack/$l.files"

    tar -cf - -T "$pack/$l.files" | zstd -q -T0 -1 -o "$pack/$l.tar.zst"
    echo "layer $l ($exact): $(du -sh "$pack/$l.tar.zst" | cut -f1)"
    (
      cd "$pack"
      oras push "$REPO:$exact,$latest" "$l.tar.zst:application/zstd" \
        --annotation "org.opencontainers.image.source=$GITHUB_SERVER_URL/$GITHUB_REPOSITORY" > /dev/null
    )
    rm -f "$pack/$l.tar.zst"
  done

  rm -rf "$pack"
}

case ${1:-} in
  keys)
    compute_keys
    if [ "$LAYOUT" = voice ]; then
      printf 'layout=voice toolchain=%s flags=%s deps=%s ws=%s\n' "$TOOLCHAIN" "$FLAGS" "$KEY_DEPS" "$KEY_WS"
    else
      printf 'layout=workspace toolchain=%s flags=%s deps=%s core=%s libs=%s app=%s\n' "$TOOLCHAIN" "$FLAGS" "$KEY_DEPS" "$KEY_CORE" "$KEY_LIBS" "$KEY_APP"
    fi
    ;;
  restore) do_restore ;;
  save) do_save ;;
  *)
    echo "usage: ci-layers.sh keys | restore | save" >&2
    exit 2
    ;;
esac
