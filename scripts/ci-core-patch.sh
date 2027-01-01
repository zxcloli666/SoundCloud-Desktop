#!/usr/bin/env bash
set -euo pipefail

export MSYS_NO_PATHCONV=1
export MSYS2_ARG_CONV_EXCL='*'

ROOT=$(git -c safe.directory='*' rev-parse --show-toplevel 2>/dev/null || (cd "$(dirname "$0")/.." && pwd))
cd "$ROOT"

CORE_URL="https://github.com/zxcloli666/SoundCloud-Core"
CORE_DIR=".ci-deps/core"
LOCK_FILE="${CORE_LOCK:-Cargo.lock}"
LOCKED="${LOCKED:-true}"
BEGIN_MARK="# BEGIN CI-CORE-PATCH"
END_MARK="# END CI-CORE-PATCH"

extract_core_sha() {
  awk -v url="$CORE_URL" '
    index($0, "source = \"git+" url) {
      if (match($0, /#[0-9a-f]{40}/)) {
        print substr($0, RSTART + 1, RLENGTH - 1)
        exit
      }
    }
  ' "$LOCK_FILE"
}

strip_patch_block() {
  local cfg=.cargo/config.toml
  [ -f "$cfg" ] || return 0
  awk -v b="$BEGIN_MARK" -v e="$END_MARK" '
    $0 == b { skip = 1; next }
    $0 == e { skip = 0; next }
    !skip { print }
  ' "$cfg" > "$cfg.tmp"
  mv "$cfg.tmp" "$cfg"
}

find_cargo_git_db() {
  local home="${CARGO_HOME:-$HOME/.cargo}" d
  home="${home//\\//}"
  for d in "$home"/git/db/soundcloud-core-* "$home"/git/db/SoundCloud-Core-*; do
    [ -d "$d" ] && { printf '%s' "$d"; return 0; }
  done
  return 1
}

normalize_core_manifests() {
  local toml
  for toml in "$CORE_DIR"/crates/*/Cargo.toml; do
    [ -f "$toml" ] || continue
    awk '
      /^\[/ { sec = $0 }
      sec == "[package]" && /^version *= *"/ {
        print "version = \"0.0.0\""
        next
      }
      /path *= *"/ {
        gsub(/version *= *"[^"]*" *, */, "")
        gsub(/, *version *= *"[^"]*"/, "")
      }
      { print }
    ' "$toml" > "$toml.tmp"
    mv "$toml.tmp" "$toml"
  done
}

rewrite_lock_for_core() {
  local src=$1 dst=$2
  awk -v url="$CORE_URL" '
    BEGIN { RS = ""; ORS = "\n\n" }
    index($0, "source = \"git+" url) {
      n = split($0, lines, "\n")
      out = ""
      for (i = 1; i <= n; i++) {
        if (lines[i] ~ /^source = "git\+/) continue
        if (lines[i] ~ /^version = "/) lines[i] = "version = \"0.0.0\""
        out = (out == "" ? lines[i] : out "\n" lines[i])
      }
      print out
      next
    }
    { print }
  ' "$src" > "$dst.tmp"
  mv "$dst.tmp" "$dst"
}

do_apply() {
  [ -f "$LOCK_FILE" ] || return 0
  mkdir -p .ci
  if [ ! -f .ci/Cargo.lock.orig ]; then
    cp "$LOCK_FILE" .ci/Cargo.lock.orig
  else
    cp .ci/Cargo.lock.orig "$LOCK_FILE"
  fi
  if [ -f .cargo/config.toml ] && [ ! -f .ci/cargo-config.orig ]; then
    cp .cargo/config.toml .ci/cargo-config.orig
  fi
  strip_patch_block

  local sha
  sha=$(extract_core_sha)
  if [ -z "$sha" ]; then
    echo "ci-core-patch: no SoundCloud-Core git dep in $LOCK_FILE, skipping"
    return 0
  fi

  if [ "${SKIP_FETCH:-false}" != "true" ]; then
    if [ "$LOCKED" = "true" ]; then
      cargo fetch --locked --manifest-path Cargo.toml
    else
      cargo fetch --manifest-path Cargo.toml
    fi
  fi

  mkdir -p .ci-deps
  local db=""
  db=$(find_cargo_git_db || true)
  # cargo fetch --locked may only store the pinned commit in the git db; offline
  # resolution of workspace branch dependencies still expects origin/main.
  if [ -n "$db" ] && [ -n "$sha" ]; then
    # Run git from inside the bare db so Windows Git Bash does not need to
    # translate an absolute path while MSYS_NO_PATHCONV is enabled.
    (cd "$db" && git update-ref refs/remotes/origin/main "$sha") 2>/dev/null || true
  fi
  if [ -d "$CORE_DIR/.git" ]; then
    if ! git -C "$CORE_DIR" cat-file -e "$sha^{commit}" 2>/dev/null; then
      if [ -n "$db" ]; then
        git -C "$CORE_DIR" fetch --quiet "$db" "$sha" 2>/dev/null || git -C "$CORE_DIR" fetch --quiet origin "$sha"
      else
        git -C "$CORE_DIR" fetch --quiet origin "$sha"
      fi
    fi
    git -C "$CORE_DIR" checkout --force --quiet "$sha"
    git -C "$CORE_DIR" clean -fdq
  else
    rm -rf "$CORE_DIR"
    if [ -n "$db" ] && git clone --quiet --no-checkout "$db" "$CORE_DIR" 2>/dev/null && git -C "$CORE_DIR" checkout --force --quiet "$sha" 2>/dev/null; then
      :
    else
      rm -rf "$CORE_DIR"
      git init -q "$CORE_DIR"
      git -C "$CORE_DIR" remote add origin "$CORE_URL.git"
      git -C "$CORE_DIR" fetch --quiet --depth=1 origin "$sha"
      git -C "$CORE_DIR" checkout --force --quiet FETCH_HEAD
    fi
  fi

  normalize_core_manifests

  mkdir -p .cargo
  {
    [ -f .cargo/config.toml ] && cat .cargo/config.toml
    printf '\n%s\n[patch."%s"]\n' "$BEGIN_MARK" "$CORE_URL"
    local toml dir name
    for toml in "$CORE_DIR"/crates/*/Cargo.toml; do
      [ -f "$toml" ] || continue
      dir=$(dirname "$toml")
      name=$(awk '/^\[/ { sec = $0 } sec == "[package]" && /^name *= *"/ { gsub(/^[^"]*"|".*$/, ""); print; exit }' "$toml")
      [ -n "$name" ] || continue
      printf '%s = { path = "%s" }\n' "$name" "$dir"
    done
    printf '%s\n' "$END_MARK"
  } > .cargo/config.toml.tmp
  mv .cargo/config.toml.tmp .cargo/config.toml

  rewrite_lock_for_core .ci/Cargo.lock.orig "$LOCK_FILE"
  printf '%s\n' "$sha" > .ci/core-sha
  echo "ci-core-patch: patched SoundCloud-Core @ ${sha:0:12} to $CORE_DIR"
}

do_restore() {
  if [ -f .ci/Cargo.lock.orig ]; then
    cp .ci/Cargo.lock.orig "$LOCK_FILE"
  fi
  if [ -f .ci/cargo-config.orig ]; then
    cp .ci/cargo-config.orig .cargo/config.toml
  else
    strip_patch_block
  fi
}

case ${1:-} in
  apply) do_apply ;;
  restore) do_restore ;;
  *)
    echo "usage: ci-core-patch.sh apply | restore" >&2
    exit 2
    ;;
esac
