#!/usr/bin/env bash
set -euo pipefail

zero=0000000000000000000000000000000000000000
all=false
frontend=false
rust=false
real=false
voice=false
base=""

if [ "$EVENT_NAME" = pull_request ]; then
  base="HEAD^1"
  files=$(git diff --name-only HEAD^1 HEAD) || all=true
elif [ "$BEFORE" != "$zero" ] && git fetch --no-tags --depth=1 origin "$BEFORE" 2>/dev/null; then
  base="$BEFORE"
  files=$(git diff --name-only "$BEFORE" HEAD) || all=true
else
  files=
  all=true
fi

is_version_only_toml() {
  [ -n "$base" ] || return 1
  local non_ver
  non_ver=$(git diff -U0 "$base" HEAD -- "$1" | awk '
    /^(\+\+\+|---|@@|diff |index )/ { next }
    /^[+-][[:space:]]*version[[:space:]]*=[[:space:]]*"[^"]*"[[:space:]]*$/ { next }
    /^[+-]/ { found = 1 }
    END { print found + 0 }
  ')
  [ "$non_ver" -eq 0 ]
}

is_version_only_lock() {
  [ -n "$base" ] || return 1
  local non_ver
  non_ver=$(git diff -U0 "$base" HEAD -- "$1" | awk '
    /^(\+\+\+|---|@@|diff |index )/ { next }
    /^[+-]version = "[^"]*"$/ { next }
    /^[+-]/ { found = 1 }
    END { print found + 0 }
  ')
  [ "$non_ver" -eq 0 ]
}

callers=$(git grep -l -E 'call_client|decrypt_client' -- host/src utils/scd-call/src || true)

while IFS= read -r file; do
  [ -n "$file" ] || continue
  case $file in
    .github/workflows/ci.yml | .github/scripts/changes.sh | .github/actions/target-cache/* | .github/actions/apt-packages/* | .config/nextest.toml | scripts/ci-*.sh | scripts/gen-rpc-types.sh | rust-toolchain.toml | .cargo/*)
      all=true ;;
    utils/voice/Cargo.toml | utils/voice/*/Cargo.toml)
      if is_version_only_toml "$file"; then continue; fi
      rust=true; real=true; voice=true ;;
    utils/voice/Cargo.lock)
      if is_version_only_lock "$file"; then continue; fi
      rust=true; real=true; voice=true ;;
    utils/voice/*)
      rust=true
      real=true
      voice=true ;;
    Cargo.toml | host/Cargo.toml | shell/*/Cargo.toml | installer/*/Cargo.toml | utils/*/Cargo.toml)
      if is_version_only_toml "$file"; then
        echo "skip version-only change: $file"
        continue
      fi
      rust=true
      real=true ;;
    Cargo.lock | utils/pay-card/Cargo.lock)
      if is_version_only_lock "$file"; then
        echo "skip version-only change: $file"
        continue
      fi
      rust=true
      real=true ;;
    utils/call/* | utils/decrypt-client/* | utils/scd-call/*)
      rust=true
      real=true ;;
    host/* | shell/* | installer/* | utils/* | themes/* | assets/* | .github/flatpak/*)
      rust=true
      if grep -qxF "$file" <<< "$callers"; then real=true; fi ;;
    ui/src/i18n/locales/voice/*)
      frontend=true
      rust=true ;;
    ui/package.json)
      if [ -n "$base" ] && [ "$(git diff -U0 "$base" HEAD -- "$file" | awk '/^(\+\+\+|---|@@|diff |index )/ { next } /^[+-][[:space:]]*"version":[[:space:]]*"[^"]*",?[[:space:]]*$/ { next } /^[+-]/ { f=1 } END { print f+0 }')" -eq 0 ]; then
        continue
      fi
      frontend=true ;;
    ui/*)
      frontend=true ;;
  esac
done <<< "$files"

if [ "$all" = true ]; then
  frontend=true
  rust=true
  real=true
  voice=true
fi

{
  echo "frontend=$frontend"
  echo "rust=$rust"
  echo "real=$real"
  echo "voice=$voice"
} | tee -a "${GITHUB_OUTPUT:-/dev/null}"
