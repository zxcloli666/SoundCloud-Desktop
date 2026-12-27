#!/usr/bin/env bash
set -euo pipefail

export MSYS_NO_PATHCONV=1
export MSYS2_ARG_CONV_EXCL='*'
RUNNER_TEMP=${RUNNER_TEMP:-/tmp}
RUNNER_TEMP=${RUNNER_TEMP//\\//}

cd "$(git rev-parse --show-toplevel)"

LAYOUT=${LAYOUT:-workspace}
PROFILE=${PROFILE:-dev}
TARGET=${TARGET:-target}
TARGET_TRIPLE=${TARGET_TRIPLE:-}
LOCKS=${LOCKS:-${LOCK:-Cargo.lock}}
EMPTY_CFG_DIGEST="sha256:44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a"
OCI_MANIFEST_MT="application/vnd.oci.image.manifest.v1+json"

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

filter_manifest_for_deps() {
  awk '
    /^\[/ {
      sec = $0
      keep = (sec ~ /^\[(workspace\.)?dependencies(\..*)?\]$/ ||
              sec ~ /^\[(dev|build)-dependencies(\..*)?\]$/ ||
              sec ~ /^\[target\..*\.(dev-|build-)?dependencies(\..*)?\]$/ ||
              sec ~ /^\[features\]$/ ||
              sec ~ /^\[profile\..*\]$/ ||
              sec ~ /^\[patch\.crates-io\]$/)
      if (keep) print
      next
    }
    !keep { next }
    /^[[:space:]]*#/ || /^[[:space:]]*$/ { next }
    /path *= *"/ || /zxcloli666\/SoundCloud-/ {
      if (match($0, /^[A-Za-z0-9_-]+/)) {
        pkg = substr($0, RSTART, RLENGTH)
        feat = ""
        if (match($0, /features *= *\[[^]]*\]/)) feat = feat " " substr($0, RSTART, RLENGTH)
        if (match($0, /default-features *= *(true|false)/)) feat = feat " " substr($0, RSTART, RLENGTH)
        if (feat != "") print pkg ":" feat
      }
      next
    }
    { print }
  '
}

manifest_files() {
  if [ "$LAYOUT" = voice ]; then
    git ls-files -- 'utils/voice/Cargo.toml' 'utils/voice/*/Cargo.toml' | LC_ALL=C sort
  else
    git ls-files -- 'Cargo.toml' 'host/Cargo.toml' 'shell/*/Cargo.toml' 'installer/*/Cargo.toml' 'utils/scd-*/Cargo.toml' 'utils/pay-card/Cargo.toml' 'utils/voice/scd-voice-agent/Cargo.toml' 'utils/call/Cargo.toml' 'utils/decrypt-client/Cargo.toml' | LC_ALL=C sort
  fi
}

deps_stream() {
  printf 'v=3\nlayout=%s\ntoolchain=%s\nflags=%s\n' "$LAYOUT" "$TOOLCHAIN" "$FLAGS"
  git rev-parse "HEAD:.cargo/config.toml" 2>/dev/null || true
  local lk toml
  for lk in $LOCKS; do
    printf '=== %s ===\n' "$lk"
    if [ "$lk" = "Cargo.lock" ] && [ -f .ci/Cargo.lock.orig ]; then
      awk 'BEGIN{RS="";ORS="\n\n"} /^\[\[package\]\]/ && /\nsource = "registry\+/' .ci/Cargo.lock.orig
    else
      git show "HEAD:$lk" | awk 'BEGIN{RS="";ORS="\n\n"} /^\[\[package\]\]/ && /\nsource = "registry\+/'
    fi
  done
  while IFS= read -r toml; do
    [ -n "$toml" ] || continue
    printf '=== %s ===\n' "$toml"
    git show "HEAD:$toml" | filter_manifest_for_deps
  done < <(manifest_files)
  for toml in utils/call/Cargo.toml utils/call/*/Cargo.toml utils/decrypt-client/Cargo.toml; do
    [ -f "$toml" ] || continue
    printf '=== %s ===\n' "$toml"
    filter_manifest_for_deps < "$toml"
  done
  if [ -d .ci-deps/core/crates ]; then
    for toml in .ci-deps/core/crates/*/Cargo.toml; do
      [ -f "$toml" ] || continue
      printf '=== %s ===\n' "$toml"
      filter_manifest_for_deps < "$toml"
    done
  fi
}

compute_keys() {
  TOOLCHAIN=$(git show HEAD:rust-toolchain.toml | sed -n 's/^channel *= *"\(.*\)"/\1/p' | tr -d '\r')
  FLAGS=$(printf '%s %s %s %s %s %s' "$PROFILE" "$TARGET_TRIPLE" "${CARGO_INCREMENTAL:-}" "${CARGO_PROFILE_DEV_DEBUG:-}" "${CARGO_PROFILE_TEST_DEBUG:-}" "${RUSTFLAGS:-}" | hash6)

  KEY_DEPS=$(deps_stream | hash12)

  LAYOUT="$LAYOUT" PROFILE="$PROFILE" bash scripts/ci-mtime.sh trees

  if [ "$LAYOUT" = voice ]; then
    KEY_WS=$({
      printf 'v=3\ndeps=%s\n' "$KEY_DEPS"
      awk -F'\t' '$1 == "ws"' .ci/current-trees.tsv
    } | hash12)
    return 0
  fi

  KEY_CORE=$({
    printf 'v=3\ndeps=%s\n' "$KEY_DEPS"
    awk -F'\t' '$1 == "core"' .ci/current-trees.tsv
  } | hash12)

  KEY_LIBS=$({
    printf 'v=3\ncore=%s\n' "$KEY_CORE"
    awk -F'\t' '$1 == "libs"' .ci/current-trees.tsv
  } | hash12)

  KEY_APP=$({
    printf 'v=3\nlibs=%s\n' "$KEY_LIBS"
    awk -F'\t' '$1 == "app"' .ci/current-trees.tsv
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

fetch_manifest() {
  local layer=$1 out=$2 exact latest tag manifest
  exact="$NAME-$layer-$TOOLCHAIN-$FLAGS-$(layer_key "$layer")"
  latest="$NAME-$layer-$FLAGS-latest"
  for tag in "$exact" "$latest"; do
    manifest=$(oras manifest fetch "$REPO:$tag" 2>/dev/null) || continue
    if [ -n "$(printf '%s' "$manifest" | jq -r '.layers[0].digest // empty' | tr -d '\r')" ]; then
      printf '%s' "$manifest" > "$out.manifest.json"
      printf '%s\t%s\n' "$tag" "$([ "$tag" = "$exact" ] && echo exact || echo latest)" > "$out.meta"
      return 0
    fi
  done
  return 1
}

restore_layer_compatible() {
  local work=$1 layer=$2 deps_tag=$3 layer_deps
  [ -s "$work/$layer.manifest.json" ] || return 1
  layer_deps=$(jq -r '.annotations["sc.deps"] // ""' "$work/$layer.manifest.json" | tr -d '\r')
  if [ -n "$layer_deps" ] && [ -n "$deps_tag" ] && [ "$layer_deps" != "$deps_tag" ]; then
    echo "skipping $layer: built for deps $layer_deps, restored deps $deps_tag"
    rm -f "$work/$layer.meta" "$work/$layer.manifest.json"
    return 1
  fi
  return 0
}

stream_blob() {
  local digest=$1
  oras blob fetch "$REPO@$digest" --output - | zstd -dc | tar -xf - ||
    oras blob fetch "$REPO@$digest" --output - | zstd -dc | tar -xf -
}

do_restore() {
  compute_keys
  local work=$RUNNER_TEMP/layer-restore
  rm -rf "$work" && mkdir -p "$work" .ci/layers

  local layers pids=() l found=false
  layers=$(layer_list)
  for l in $layers; do
    fetch_manifest "$l" "$work/$l" &
    pids+=($!)
  done
  for p in ${pids[@]+"${pids[@]}"}; do wait "$p" || true; done

  for l in $layers; do
    [ -s "$work/$l.meta" ] && found=true
  done
  if [ "$found" != true ]; then
    rm -rf "$work"
    mkdir -p .ci && touch .ci/restored
    echo "no snapshot for $NAME in $REPO, building cold"
    return 0
  fi

  local failed=0 deps_pid="" deps_tag="" deps_key_restored=""
  if [ -s "$work/deps.meta" ]; then
    local tag kind digest size
    IFS=$'\t' read -r tag kind < "$work/deps.meta"
    deps_tag="$tag"
    deps_key_restored=$(jq -r '.annotations["sc.deps"] // ""' "$work/deps.manifest.json" | tr -d '\r')
    digest=$(jq -r '.layers[0].digest' "$work/deps.manifest.json" | tr -d '\r')
    size=$(jq -r '.layers[0].size // 0' "$work/deps.manifest.json" | tr -d '\r')
    cp "$work/deps.manifest.json" .ci/layers/deps.manifest.json
    printf '%s' "$kind" > .ci/layers/deps.kind
    echo "restoring deps: $REPO:$tag ($((size / 1048576)) MB, $kind)"
    stream_blob "$digest" &
    deps_pid=$!
  fi

  local dl_pids=()
  for l in $layers; do
    [ "$l" = deps ] && continue
    [ -s "$work/$l.meta" ] || continue
    local tag kind count total_bytes d
    IFS=$'\t' read -r tag kind < "$work/$l.meta"
    if [ "$kind" = latest ] && [ -n "$deps_tag" ] && [ "${deps_tag%-latest}" = "$deps_tag" ] && [ -z "$deps_key_restored" ]; then
      echo "skipping $l ($tag): latest crate layer may not match historical deps $deps_tag"
      continue
    fi
    restore_layer_compatible "$work" "$l" "$deps_key_restored" || continue
    cp "$work/$l.manifest.json" ".ci/layers/$l.manifest.json"
    printf '%s' "$kind" > ".ci/layers/$l.kind"
    count=$(jq -r '.layers | length' "$work/$l.manifest.json" | tr -d '\r')
    total_bytes=$(jq -r '[.layers[].size // 0] | add // 0' "$work/$l.manifest.json" | tr -d '\r')
    echo "restoring $l: $REPO:$tag ($count blobs, $((total_bytes / 1048576)) MB, $kind)"

    jq -r '.layers[] | select(.annotations["sc.crate"] != null) | [
      .annotations["sc.crate"],
      (.annotations["sc.tree"] // ""),
      (.annotations["sc.hashes"] // ""),
      .digest,
      (.size // 0 | tostring)
    ] | @tsv' "$work/$l.manifest.json" | tr -d '\r' > ".ci/layers/$l.crates.tsv"

    while IFS= read -r d; do
      [ -n "$d" ] || continue
      stream_blob "$d" &
      dl_pids+=($!)
      if [ "${#dl_pids[@]}" -ge 6 ]; then
        wait "${dl_pids[0]}" || failed=1
        dl_pids=("${dl_pids[@]:1}")
      fi
    done < <(jq -r '.layers[].digest' "$work/$l.manifest.json" | tr -d '\r')
  done

  for p in ${dl_pids[@]+"${dl_pids[@]}"}; do
    wait "$p" || failed=1
  done
  if [ -n "$deps_pid" ]; then
    wait "$deps_pid" || failed=1
  fi

  rm -rf "$work"
  if [ "$failed" -ne 0 ]; then
    rm -rf "$TARGET" .ci/layers
    echo "::warning::layered restore failed for $NAME, building cold"
    mkdir -p .ci && touch .ci/restored
    return 0
  fi

  touch .ci/layers/active .ci/restored
  if [ -n "${GITHUB_OUTPUT:-}" ]; then
    if [ "$(cat .ci/layers/deps.kind 2>/dev/null || true)" = exact ]; then
      echo "deps_exact=true" >> "$GITHUB_OUTPUT"
    else
      echo "deps_exact=false" >> "$GITHUB_OUTPUT"
    fi
  fi
  LAYOUT="$LAYOUT" PROFILE="$PROFILE" bash scripts/ci-mtime.sh restore
}

index_target_files() {
  local out=$1 profile dir
  : > "$out"
  for profile in "$TARGET"/*/.fingerprint "$TARGET"/*/*/.fingerprint; do
    [ -d "$profile" ] || continue
    profile=${profile%/.fingerprint}
    for dir in .fingerprint build deps; do
      [ -d "$profile/$dir" ] || continue
      find "$profile/$dir" -mindepth 1 -maxdepth 1
    done
  done | awk '
    {
      sub(/\r$/, "")
      p = $0
      n = p
      sub(/^.*\//, "", n)
      while (match(n, /-[0-9a-f]+(\.|$)/)) {
        h = substr(n, RSTART + 1, RLENGTH - 1)
        sub(/\.$/, "", h)
        if (length(h) == 16) { print h "\t" p; break }
        n = substr(n, RSTART + RLENGTH)
      }
    }
  ' > "$out"
}

files_for_hashes() {
  local hashes_csv=$1 index=$2 out=$3
  HCSV="$hashes_csv" awk -F'\t' '
    BEGIN {
      n = split(ENVIRON["HCSV"], a, ",")
      for (i = 1; i <= n; i++) if (a[i] != "") want[a[i]] = 1
    }
    ($1 in want) { print $2 }
  ' "$index" > "$out"
}

hashes_covered() {
  local need_csv=$1 have_csv=$2
  [ -n "$have_csv" ] || return 1
  local h
  for h in $(printf '%s' "$need_csv" | tr ',' ' '); do
    case ",$have_csv," in
      *",$h,"*) ;;
      *) return 1 ;;
    esac
  done
  return 0
}

parse_build_json() {
  local out=$1
  jq -Rr --arg layout "$LAYOUT" --arg tgt "$TARGET" '
    fromjson? | select(type == "object")
    | select(.reason == "compiler-artifact" or .reason == "build-script-executed")
    | (.package_id | gsub("\\\\"; "/")) as $pid
    | (
        if $layout == "voice" then
          if ($pid | startswith("path+")) then "ws" else "deps" end
        else
          if ($pid | test("/\\.ci-deps/core/")) or ($pid | test("zxcloli666/SoundCloud-Core")) then
            "core"
          elif ($pid | startswith("path+")) then
            if ($pid | test("(/|^)(utils/|installer/package(#|@|$))")) then "libs" else "app" end
          elif ($pid | test("zxcloli666/SoundCloud-")) then
            "libs"
          else
            "deps"
          end
        end
      ) as $layer
    | (
        ([$pid | capture("#(?<c>[^@]+)@")] | first // {}).c
        // ([$pid | capture("/(?<c>[^/#@]+)(?:#|@|$)")] | first // {}).c
        // "unknown"
      ) as $crate
    | (if .reason == "compiler-artifact" then (if .fresh == true then "1" else "0" end) else "1" end) as $fresh
    | (if .reason == "compiler-artifact" then (.filenames[]? // empty) else (.out_dir // empty) end) as $raw_file
    | ($raw_file | gsub("\\\\"; "/")) as $file
    | ([$file | capture("-(?<h>[0-9a-f]{16})(?:\\.|/|$)")] | first // {}).h as $h
    | if $h != null then
        "\($layer)\t\($crate)\t\($fresh)\t\($h)\t"
      elif ($layer != "deps" and ($file | test("\\.pdb$") | not)) then
        ([$file | capture("/(?<rel>" + $tgt + "/.+)$")] | first // {}).rel as $rel
        | select($rel != null)
        | "\($layer)\t\($crate)\t\($fresh)\t\t\($rel)"
      else
        empty
      end
  ' "$RUNNER_TEMP/build.json" | tr -d '\r' | awk -F'\t' '
    {
      k = $1 "\t" $2
      if (!(k in fresh)) fresh[k] = 1
      if ($3 == "0") fresh[k] = 0
      if ($4 != "") {
        hk = k "\t" $4
        if (!(hk in seen_h)) {
          seen_h[hk] = 1
          hashes[k] = (hashes[k] == "" ? $4 : hashes[k] "," $4)
        }
      }
      if ($5 != "") {
        ek = k "\t" $5
        if (!(ek in seen_e)) {
          seen_e[ek] = 1
          extras[k] = (extras[k] == "" ? $5 : extras[k] "|" $5)
        }
      }
    }
    END {
      for (k in fresh) print k "\t" fresh[k] "\t" hashes[k] "\t" extras[k]
    }
  ' | LC_ALL=C sort > "$out"
}

print_summary() {
  local tsv=$1
  echo "=== Cargo layer summary ==="
  awk -F'\t' -v list="$(layer_list)" '
    {
      l = $1; c = $2; f = $3
      if (f == 1) fc[l]++
      else { rc[l]++; rn[l] = (rn[l] == "" ? c : rn[l] ", " c) }
    }
    END {
      n = split(list, order, " ")
      for (i = 1; i <= n; i++) {
        l = order[i]
        if ((fc[l] + rc[l]) == 0) continue
        if (rc[l] > 0 && l != "deps")
          printf "  %-6s %d fresh, %d rebuilt (%s)\n", l ":", fc[l]+0, rc[l]+0, rn[l]
        else
          printf "  %-6s %d fresh, %d rebuilt\n", l ":", fc[l]+0, rc[l]+0
      }
    }
  ' "$tsv"
}

push_crate_blob() {
  local layer=$1 crate=$2 tree=$3 hashes_csv=$4 files_list=$5 out_desc=$6
  local tar_file="$pack/blobs/$layer-$crate.tar.zst"
  tar -cf - -T "$files_list" | zstd -q -T0 -1 -o "$tar_file"
  local raw
  raw=$(oras blob push --media-type application/zstd --descriptor "$REPO" "$tar_file")
  rm -f "$tar_file"
  printf '%s' "$raw" | jq -c \
    --arg title "$crate.tar.zst" \
    --arg crate "$crate" \
    --arg tree "$tree" \
    --arg hashes "$hashes_csv" \
    '. + {annotations: {"org.opencontainers.image.title": $title, "sc.crate": $crate, "sc.tree": $tree, "sc.hashes": $hashes}}' \
    > "$out_desc"
}

save_deps() {
  local pack=$1 index=$2 build_tsv=$3
  local deps_hashes exact latest
  deps_hashes=$(awk -F'\t' '$1 == "deps" { print $4 }' "$build_tsv" | tr ',' '\n' | grep -v '^$' | LC_ALL=C sort -u | paste -sd, -)
  exact="$NAME-deps-$TOOLCHAIN-$FLAGS-$KEY_DEPS"
  latest="$NAME-deps-$FLAGS-latest"

  if [ -z "$deps_hashes" ]; then
    echo "layer deps empty, skipped"
    return 0
  fi

  if oras manifest fetch "$REPO:$exact" >/dev/null 2>&1; then
    local prev_hashes=""
    [ -f .ci/layers/deps.hashes ] && prev_hashes=$(tr '\n' ',' < .ci/layers/deps.hashes)
    if hashes_covered "$deps_hashes" "$prev_hashes"; then
      echo "layer deps ($exact) up to date, skipped"
      return 0
    fi
  fi

  files_for_hashes "$deps_hashes" "$index" "$pack/deps.files"
  local extra
  for extra in "$TARGET/sherpa-onnx-prebuilt" "$TARGET/.rustc_info.json" "$TARGET/CACHEDIR.TAG"; do
    [ -e "$extra" ] && printf '%s\n' "$extra" >> "$pack/deps.files"
  done
  if ! grep -qE '/(\.fingerprint|deps|build)/' "$pack/deps.files"; then
    echo "::error::layer deps matched 0 target artifacts" >&2
    exit 1
  fi

  printf '%s' "$deps_hashes" | tr ',' '\n' > .ci/layers/deps.hashes
  printf '.ci/layers/deps.hashes\n' >> "$pack/deps.files"
  tar -cf - -T "$pack/deps.files" | zstd -q -T0 -1 -o "$pack/deps.tar.zst"
  echo "layer deps ($exact): $(du -sh "$pack/deps.tar.zst" | cut -f1)"
  (
    cd "$pack"
    oras push "$REPO:$exact,$latest" deps.tar.zst:application/zstd \
      --annotation "org.opencontainers.image.source=$GITHUB_SERVER_URL/$GITHUB_REPOSITORY" \
      --annotation "sc.deps=$KEY_DEPS" > /dev/null
  )
  rm -f "$pack/deps.tar.zst"
}

save_crate_layer() {
  local layer=$1 pack=$2 index=$3 build_tsv=$4
  local exact latest
  exact="$NAME-$layer-$TOOLCHAIN-$FLAGS-$(layer_key "$layer")"
  latest="$NAME-$layer-$FLAGS-latest"

  local ddir="$pack/descs-$layer"
  mkdir -p "$pack/blobs" "$ddir"
  local prev_manifest=".ci/layers/$layer.manifest.json"
  local rebuilt_cnt=0 reused_cnt=0 pids=()

  local crate fresh hashes_csv extras_pipe tree prev_desc prev_tree prev_hashes ef
  while IFS=$'\t' read -r _ crate fresh hashes_csv extras_pipe; do
    [ -n "$crate" ] || continue
    tree=$(awk -F'\t' -v l="$layer" -v c="$crate" '$1 == l && $2 == c { print $4; exit }' .ci/current-trees.tsv)
    prev_desc=""
    if [ -s "$prev_manifest" ] && [ "$fresh" = "1" ]; then
      prev_desc=$(jq -c --arg c "$crate" '.layers[] | select(.annotations["sc.crate"] == $c)' "$prev_manifest" | head -n 1 || true)
    fi
    if [ -n "$prev_desc" ]; then
      prev_tree=$(printf '%s' "$prev_desc" | jq -r '.annotations["sc.tree"] // ""')
      prev_hashes=$(printf '%s' "$prev_desc" | jq -r '.annotations["sc.hashes"] // ""')
      if [ "$prev_tree" = "$tree" ] && hashes_covered "$hashes_csv" "$prev_hashes"; then
        printf '%s\n' "$prev_desc" > "$ddir/$crate.json"
        reused_cnt=$((reused_cnt + 1))
        continue
      fi
    fi

    files_for_hashes "$hashes_csv" "$index" "$pack/blobs/$layer-$crate.files"
    if [ -n "$extras_pipe" ]; then
      printf '%s\n' "$extras_pipe" | tr '|' '\n' | while IFS= read -r ef; do
        [ -e "$ef" ] && printf '%s\n' "$ef"
      done >> "$pack/blobs/$layer-$crate.files"
    fi
    [ -s "$pack/blobs/$layer-$crate.files" ] || continue
    rebuilt_cnt=$((rebuilt_cnt + 1))
    push_crate_blob "$layer" "$crate" "$tree" "$hashes_csv" "$pack/blobs/$layer-$crate.files" "$ddir/$crate.json" &
    pids+=($!)
    if [ "${#pids[@]}" -ge 4 ]; then
      wait "${pids[0]}"
      pids=("${pids[@]:1}")
    fi
  done < <(awk -F'\t' -v l="$layer" '$1 == l' "$build_tsv")

  for p in ${pids[@]+"${pids[@]}"}; do wait "$p"; done

  if [ "$rebuilt_cnt" -eq 0 ] && oras manifest fetch "$REPO:$exact" >/dev/null 2>&1; then
    echo "layer $layer ($exact): $reused_cnt fresh, 0 rebuilt, up to date"
    return 0
  fi

  if [ -s "$prev_manifest" ]; then
    local prev_c
    while IFS= read -r prev_c; do
      [ -n "$prev_c" ] || continue
      if [ ! -f "$ddir/$prev_c.json" ]; then
        jq -c --arg c "$prev_c" '.layers[] | select(.annotations["sc.crate"] == $c)' "$prev_manifest" | head -n 1 > "$ddir/$prev_c.json"
      fi
    done < <(jq -r '.layers[] | .annotations["sc.crate"] // empty' "$prev_manifest" | tr -d '\r')
  fi

  local layers_json
  layers_json=$(find "$ddir" -maxdepth 1 -name '*.json' -exec cat {} + | jq -s 'sort_by(.annotations["sc.crate"])')
  [ -n "$layers_json" ] && [ "$layers_json" != "[]" ] || { echo "layer $layer empty, skipped"; return 0; }

  jq -n \
    --arg mt "$OCI_MANIFEST_MT" \
    --arg cfg_digest "$EMPTY_CFG_DIGEST" \
    --arg src "$GITHUB_SERVER_URL/$GITHUB_REPOSITORY" \
    --arg deps "$KEY_DEPS" \
    --argjson layers "$layers_json" \
    '{
      schemaVersion: 2,
      mediaType: $mt,
      config: {mediaType: "application/vnd.oci.empty.v1+json", digest: $cfg_digest, size: 2},
      layers: $layers,
      annotations: {"org.opencontainers.image.source": $src, "sc.deps": $deps}
    }' > "$pack/$layer.manifest.json"

  if ! oras manifest push --media-type "$OCI_MANIFEST_MT" "$REPO:$exact,$latest" "$pack/$layer.manifest.json" >/dev/null 2>&1; then
    echo "::warning::layer $layer manifest push needed full re-upload, pushing all built crates"
    rm -f "$ddir"/*.json
    pids=()
    while IFS=$'\t' read -r _ crate fresh hashes_csv extras_pipe; do
      [ -n "$crate" ] || continue
      tree=$(awk -F'\t' -v l="$layer" -v c="$crate" '$1 == l && $2 == c { print $4; exit }' .ci/current-trees.tsv)
      files_for_hashes "$hashes_csv" "$index" "$pack/blobs/$layer-$crate.files"
      if [ -n "$extras_pipe" ]; then
        printf '%s\n' "$extras_pipe" | tr '|' '\n' | while IFS= read -r ef; do
          [ -e "$ef" ] && printf '%s\n' "$ef"
        done >> "$pack/blobs/$layer-$crate.files"
      fi
      [ -s "$pack/blobs/$layer-$crate.files" ] || continue
      push_crate_blob "$layer" "$crate" "$tree" "$hashes_csv" "$pack/blobs/$layer-$crate.files" "$ddir/$crate.json" &
      pids+=($!)
      if [ "${#pids[@]}" -ge 4 ]; then
        wait "${pids[0]}"
        pids=("${pids[@]:1}")
      fi
    done < <(awk -F'\t' -v l="$layer" '$1 == l' "$build_tsv")
    for p in ${pids[@]+"${pids[@]}"}; do wait "$p"; done
    layers_json=$(find "$ddir" -maxdepth 1 -name '*.json' -exec cat {} + | jq -s 'sort_by(.annotations["sc.crate"])')
    jq -n \
      --arg mt "$OCI_MANIFEST_MT" \
      --arg cfg_digest "$EMPTY_CFG_DIGEST" \
      --arg src "$GITHUB_SERVER_URL/$GITHUB_REPOSITORY" \
      --arg deps "$KEY_DEPS" \
      --argjson layers "$layers_json" \
      '{
        schemaVersion: 2,
        mediaType: $mt,
        config: {mediaType: "application/vnd.oci.empty.v1+json", digest: $cfg_digest, size: 2},
        layers: $layers,
        annotations: {"org.opencontainers.image.source": $src, "sc.deps": $deps}
      }' > "$pack/$layer.manifest.json"
    oras manifest push --media-type "$OCI_MANIFEST_MT" "$REPO:$exact,$latest" "$pack/$layer.manifest.json" >/dev/null
  fi

  local total_bytes
  total_bytes=$(jq -r '[.layers[].size // 0] | add // 0' "$pack/$layer.manifest.json" | tr -d '\r')
  echo "layer $layer ($exact): $reused_cnt reused, $rebuilt_cnt uploaded (manifest $((total_bytes / 1048576)) MB)"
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
  find "$TARGET" -type f ! -path '*/build/*' -name '*.pdb' -delete

  local pack=$RUNNER_TEMP/target-cache
  rm -rf "$pack" && mkdir -p "$pack" .ci/layers

  parse_build_json "$pack/build_crates.tsv"
  print_summary "$pack/build_crates.tsv"
  index_target_files "$pack/target_index.tsv"

  save_deps "$pack" "$pack/target_index.tsv" "$pack/build_crates.tsv"

  printf '{}' > "$pack/empty.json"
  oras blob push --media-type application/vnd.oci.empty.v1+json "$REPO" "$pack/empty.json" >/dev/null

  local l
  for l in $(layer_list); do
    [ "$l" = deps ] && continue
    save_crate_layer "$l" "$pack" "$pack/target_index.tsv" "$pack/build_crates.tsv"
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
