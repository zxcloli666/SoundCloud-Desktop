#!/usr/bin/env bash
set -euo pipefail

ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
CORE_URL="https://github.com/zxcloli666/SoundCloud-Core"
COMMIT_FILE="$ROOT/vendor/upstream.commit"
MANIFEST="$ROOT/vendor/local-files.txt"
CRATES=(sc-audio sc-auth)

usage() {
  echo "usage: $0 [--check] [upstream-commit]" >&2
  echo "  --check             verify vendored files against vendor/upstream.commit" >&2
  echo "  upstream-commit     sync to this SoundCloud-Core commit (default: pinned commit)" >&2
}

MODE=sync
TARGET=""
if [[ $# -gt 0 ]]; then
  case "$1" in
    --check)
      MODE=check
      shift
      ;;
    -h | --help)
      usage
      exit 0
      ;;
  esac
fi
if [[ $# -gt 0 ]]; then
  if [[ "$MODE" = check ]]; then
    usage
    exit 2
  fi
  TARGET=$1
  shift
fi
if [[ $# -gt 0 ]]; then
  usage
  exit 2
fi

PINNED=$(tr -d '[:space:]' < "$COMMIT_FILE")
if [[ -z "$TARGET" ]]; then
  TARGET=$PINNED
fi
if [[ ! "$TARGET" =~ ^[0-9a-f]{40}$ ]]; then
  echo "vendor-sync: upstream commit must be a full 40-character SHA: $TARGET" >&2
  exit 2
fi
if [[ ! -f "$MANIFEST" ]]; then
  echo "vendor-sync: missing $MANIFEST" >&2
  exit 1
fi

TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT

find_core_source() {
  if [[ -n "${SCD_CORE_DIR:-}" && -d "$SCD_CORE_DIR/crates" ]]; then
    printf '%s' "$SCD_CORE_DIR"
    return 0
  fi
  local home="${CARGO_HOME:-$HOME/.cargo}" dir
  shopt -s nullglob
  local checkouts=("$home"/git/checkouts/soundcloud-core-*/* "$home"/git/checkouts/SoundCloud-Core-*/*)
  for dir in "${checkouts[@]}"; do
    [[ -d "$dir/crates/sc-audio" ]] || continue
    if [[ $(git -C "$dir" rev-parse HEAD 2>/dev/null || true) == "$TARGET" ]]; then
      printf '%s' "$dir"
      return 0
    fi
  done
  return 1
}

lock_commit() {
  awk -v url="$CORE_URL" '
    index($0, "source = \"git+" url) {
      if (match($0, /#[0-9a-f]{40}/)) {
        print substr($0, RSTART + 1, RLENGTH - 1)
        exit
      }
    }
  ' "$ROOT/Cargo.lock"
}

LOCK_SHA=$(lock_commit || true)
if [[ "$MODE" = check && -n "$LOCK_SHA" && "$LOCK_SHA" != "$TARGET" ]]; then
  echo "vendor-sync: Cargo.lock pins SoundCloud-Core @ $LOCK_SHA, but vendor/upstream.commit is $TARGET" >&2
  exit 1
fi
if [[ "$MODE" = sync && -n "$LOCK_SHA" && "$LOCK_SHA" != "$TARGET" ]]; then
  echo "vendor-sync: warning: Cargo.lock still pins SoundCloud-Core @ $LOCK_SHA; update Cargo.lock after syncing $TARGET" >&2
fi

CORE_SRC=$(find_core_source || true)
if [[ -z "$CORE_SRC" ]]; then
  echo "vendor-sync: fetching SoundCloud-Core @ $TARGET via cargo..." >&2
  cargo fetch --locked --manifest-path "$ROOT/Cargo.toml" >/dev/null 2>&1 || true
  CORE_SRC=$(find_core_source || true)
fi
if [[ -z "$CORE_SRC" ]]; then
  echo "vendor-sync: cloning SoundCloud-Core @ $TARGET..." >&2
  CLONE="$TMP/core"
  git clone --quiet --no-checkout "$CORE_URL.git" "$CLONE"
  git -C "$CLONE" fetch --quiet --depth=1 origin "$TARGET"
  git -C "$CLONE" checkout --quiet FETCH_HEAD
  CORE_SRC="$CLONE"
fi
if [[ ! -d "$CORE_SRC/crates/sc-audio" || ! -d "$CORE_SRC/crates/sc-auth" ]]; then
  echo "vendor-sync: upstream source at $CORE_SRC has no sc-audio/sc-auth crates" >&2
  exit 1
fi

prepare_stage() {
  local crate=$1 dest="$TMP/stage/$crate"
  rm -rf "$dest"
  mkdir -p "$dest"
  cp -a "$CORE_SRC/crates/$crate/." "$dest/"
  # Desktop vendors only sc-auth's runtime sources and unit tests; upstream
  # integration tests depend on Core's own workspace test helpers.
  if [[ "$crate" = sc-auth ]]; then
    rm -rf "$dest/tests"
  fi
  while read -r c p; do
    [[ "$c" = "$crate" ]] || continue
    if [[ ! -f "$ROOT/vendor/$crate/$p" ]]; then
      echo "vendor-sync: local file listed in manifest is missing: vendor/$crate/$p" >&2
      exit 1
    fi
    mkdir -p "$dest/$(dirname "$p")"
    cp -a "$ROOT/vendor/$crate/$p" "$dest/$p"
  done < <(awk '!/^[[:space:]]*#/ && NF >= 2 { print $1, $2 }' "$MANIFEST")
}

FAILED=0
for crate in "${CRATES[@]}"; do
  prepare_stage "$crate"
  stage="$TMP/stage/$crate"
  vendor="$ROOT/vendor/$crate"
  if [[ "$MODE" = check ]]; then
    if ! diff -ru "$stage" "$vendor" > "$TMP/$crate.diff"; then
      cat "$TMP/$crate.diff"
      FAILED=1
    else
      echo "vendor-sync: $crate matches pinned upstream + local files"
    fi
  else
    if diff -qr "$stage" "$vendor" >/dev/null 2>&1; then
      echo "vendor-sync: $crate already up to date"
    else
      rm -rf "$vendor"
      mkdir -p "$vendor"
      cp -a "$stage/." "$vendor/"
      echo "vendor-sync: updated $crate to $TARGET"
    fi
  fi
done

if [[ "$MODE" = check ]]; then
  if [[ "$FAILED" -ne 0 ]]; then
    echo "vendor-sync: vendored files differ from upstream + local-files.txt" >&2
    exit 1
  fi
  exit 0
fi

if [[ "$PINNED" != "$TARGET" ]]; then
  printf '%s\n' "$TARGET" > "$COMMIT_FILE"
  echo "vendor-sync: pinned upstream commit is now $TARGET"
fi
