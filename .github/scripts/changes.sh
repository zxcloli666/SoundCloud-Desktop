#!/usr/bin/env bash
set -euo pipefail

zero=0000000000000000000000000000000000000000
all=false
frontend=false
rust=false
real=false
voice=false

if [ "$EVENT_NAME" = pull_request ]; then
  files=$(git diff --name-only HEAD^1 HEAD) || all=true
elif [ "$BEFORE" != "$zero" ] && git fetch --no-tags --depth=1 origin "$BEFORE" 2>/dev/null; then
  files=$(git diff --name-only "$BEFORE" HEAD) || all=true
else
  files=
  all=true
fi

callers=$(git grep -l -E 'call_client|decrypt_client' -- host/src utils/scd-call/src || true)

while IFS= read -r file; do
  case $file in
    .github/workflows/ci.yml | .github/scripts/changes.sh | .github/actions/target-cache/* | .github/actions/apt-packages/* | .config/nextest.toml | scripts/ci-mtime.sh | scripts/ci-prune.sh | scripts/ci-run-built-test.sh | scripts/ci-toolchain.sh | scripts/gen-rpc-types.sh | rust-toolchain.toml | .cargo/*)
      all=true ;;
    utils/voice/*)
      rust=true
      real=true
      voice=true ;;
    Cargo.toml | Cargo.lock | host/Cargo.toml | shell/*/Cargo.toml | installer/*/Cargo.toml | utils/*/Cargo.toml | utils/call/* | utils/decrypt-client/* | utils/scd-call/*)
      rust=true
      real=true ;;
    host/* | shell/* | installer/* | utils/* | themes/* | assets/* | .github/flatpak/*)
      rust=true
      if grep -qxF "$file" <<< "$callers"; then real=true; fi ;;
    ui/src/i18n/locales/voice/*)
      frontend=true
      rust=true ;;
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
