#!/usr/bin/env bash
set -euo pipefail

export MSYS_NO_PATHCONV=1
export MSYS2_ARG_CONV_EXCL='*'
RUNNER_TEMP=${RUNNER_TEMP:-/tmp}
RUNNER_TEMP=${RUNNER_TEMP//\\//}

ROOT=$(git -c safe.directory='*' rev-parse --show-toplevel 2>/dev/null || (cd "$(dirname "$0")/.." && pwd))
cd "$ROOT"
git config --global --add safe.directory "$ROOT" 2>/dev/null || true

CACHE_VERSION=v1

hash256() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum | awk '{print $1}'
  else
    shasum -a 256 | awk '{print $1}'
  fi
}

secret_fp() {
  local name=$1 val=${!1:-}
  if [ -n "$val" ]; then
    printf '%s=%s\n' "$name" "$(printf '%s' "$val" | hash256 | cut -c1-16)"
  else
    printf '%s=empty\n' "$name"
  fi
}

tree_fp() {
  local p=$1 obj
  obj=$(git rev-parse -q --verify "HEAD:$p" 2>/dev/null || true)
  printf 'path:%s=%s\n' "$p" "${obj:-missing}"
}

internal_key() {
  if [ -d _internal/.git ]; then
    git -C _internal -c safe.directory='*' rev-parse HEAD:call HEAD:decrypt-client 2>/dev/null | hash256 | cut -c1-16
  else
    printf 'mock'
  fi
}

build_key() {
  local job=$1 ikey
  ikey=$(internal_key)
  {
    printf 'cache_version=%s\n' "$CACHE_VERSION"
    printf 'job=%s\n' "$job"
    printf 'version=%s\n' "${RELEASE_VERSION:-}"
    printf 'internal=%s\n' "$ikey"
    for p in Cargo.toml Cargo.lock rust-toolchain.toml .cargo assets host installer shell themes ui utils scripts/ci-toolchain.sh; do
      tree_fp "$p"
    done
    case "$job" in
      macos-*) tree_fp scripts/ci-macos-signing.sh ;;
      windows-*) tree_fp .github/scripts/crt-imports.py ;;
      flatpak)
        tree_fp .github/flatpak
        tree_fp .github/scripts/flatpak-repo.sh
        ;;
    esac
    printf 'HAS_INTERNAL_PAT=%s\n' "${HAS_INTERNAL_PAT:-}"
    printf 'HAS_UPDATER_KEY=%s\n' "${HAS_UPDATER_KEY:-}"
    printf 'HAS_MACOS_CERT=%s\n' "${HAS_MACOS_CERT:-}"
    printf 'HAS_MACOS_NOTARIZE=%s\n' "${HAS_MACOS_NOTARIZE:-}"
    printf 'SIGNPATH_POLICY=%s\n' "${SIGNPATH_POLICY:-}"
    printf 'HAS_FLATPAK_KEY=%s\n' "${HAS_FLATPAK_KEY:-}"
    printf 'FLATPAK_APP_ID=%s\n' "${FLATPAK_APP_ID:-}"
    printf 'FLATPAK_SITE_URL=%s\n' "${FLATPAK_SITE_URL:-}"
    secret_fp TAURI_UPDATER_PUBKEY
    secret_fp LASTFM_API_KEY
    secret_fp LASTFM_API_SECRET
    secret_fp BOOSTY_BUNDLE_KEYS
    secret_fp MOBILE_SYNC_BUNDLE_KEYS
    secret_fp SC_VPN_VERIFY_KEYS
    secret_fp TAURI_SIGNING_PRIVATE_KEY
    secret_fp MACOS_CERTIFICATE
    secret_fp FLATPAK_GPG_PRIVATE_KEY
  } | hash256 | cut -c1-16
}

repo_ref() {
  local owner
  owner=$(printf '%s' "${GITHUB_REPOSITORY_OWNER:-}" | tr '[:upper:]' '[:lower:]')
  printf 'ghcr.io/%s/cache/desktop-release' "$owner"
}

oras_auth() {
  if [ -n "${TOKEN:-}" ] && [ -n "${GITHUB_ACTOR:-}" ]; then
    printf '%s' "$TOKEN" | oras login ghcr.io --username "$GITHUB_ACTOR" --password-stdin >/dev/null 2>&1 || true
  fi
}

write_output() {
  if [ -n "${GITHUB_OUTPUT:-}" ]; then
    printf '%s=%s\n' "$1" "$2" >> "$GITHUB_OUTPUT"
  fi
}

restore_cache() {
  local job=$1 ikey key repo tag pack stage hit=false has_repo=false
  ikey=$(internal_key)
  key=$(build_key "$job")
  write_output key "$key"
  write_output internal_key "$ikey"

  if ! command -v oras >/dev/null 2>&1; then
    echo "::warning::oras not found, skipping release cache restore"
    write_output hit false
    write_output repo false
    return 0
  fi

  repo=$(repo_ref)
  tag="${job}-${key}"
  pack="$RUNNER_TEMP/release-cache-pull"
  stage="$RUNNER_TEMP/release-cache-unpack"
  rm -rf "$pack" "$stage"
  mkdir -p "$pack" "$stage"

  oras_auth
  if ! oras pull "$repo:$tag" --output "$pack" >/dev/null 2>&1; then
    echo "release cache miss: $repo:$tag"
    rm -rf "$pack" "$stage"
    write_output hit false
    write_output repo false
    return 0
  fi

  if [ ! -f "$pack/release.tar" ] || ! (cd "$stage" && tar -xf - < "$pack/release.tar"); then
    echo "::warning::release cache $repo:$tag did not unpack, building fresh"
    rm -rf "$pack" "$stage"
    write_output hit false
    write_output repo false
    return 0
  fi

  if [ "$job" = flatpak ]; then
    if [ ! -f "$stage/soundcloud-desktop.flatpak" ] || [ ! -f "$stage/repo.flag" ]; then
      echo "::warning::flatpak release cache incomplete, building fresh"
      rm -rf "$pack" "$stage"
      write_output hit false
      write_output repo false
      return 0
    fi
    has_repo=$(cat "$stage/repo.flag")
    if [ "$has_repo" = true ] && [ ! -d "$stage/flatpak-site" ]; then
      echo "::warning::flatpak-site missing from cache, building fresh"
      rm -rf "$pack" "$stage"
      write_output hit false
      write_output repo false
      return 0
    fi
    cp "$stage/soundcloud-desktop.flatpak" ./soundcloud-desktop.flatpak
    rm -rf ./flatpak-site
    if [ "$has_repo" = true ]; then
      cp -r "$stage/flatpak-site" ./flatpak-site
    fi
    hit=true
  else
    if [ ! -d "$stage/bundle" ]; then
      echo "::warning::release bundle missing from cache, building fresh"
      rm -rf "$pack" "$stage"
      write_output hit false
      write_output repo false
      return 0
    fi
    if [ "$job" = linux-amd64 ]; then
      if [ ! -f "$stage/web-sourcemaps.tar.gz" ] || [ ! -f "$stage/scd-package" ]; then
        echo "::warning::linux-amd64 extras missing from cache, building fresh"
        rm -rf "$pack" "$stage"
        write_output hit false
        write_output repo false
        return 0
      fi
      cp "$stage/web-sourcemaps.tar.gz" ./web-sourcemaps.tar.gz
      mkdir -p target/release
      cp "$stage/scd-package" target/release/scd-package
      chmod +x target/release/scd-package
    fi
    rm -rf "$RUNNER_TEMP/bundle"
    mv "$stage/bundle" "$RUNNER_TEMP/bundle"
    hit=true
  fi

  rm -rf "$pack" "$stage"
  write_output hit "$hit"
  write_output repo "$has_repo"
  echo "release cache hit: $repo:$tag"
}

save_cache() {
  local job=$1 key=${2:-} repo tag stage pack bytes
  if ! command -v oras >/dev/null 2>&1; then
    echo "::warning::oras not found, skipping release cache save"
    return 0
  fi
  [ -n "$key" ] || key=$(build_key "$job")

  repo=$(repo_ref)
  tag="${job}-${key}"
  stage="$RUNNER_TEMP/release-cache-stage"
  pack="$RUNNER_TEMP/release-cache-push"
  rm -rf "$stage" "$pack"
  mkdir -p "$stage" "$pack"

  if [ "$job" = flatpak ]; then
    cp ./soundcloud-desktop.flatpak "$stage/soundcloud-desktop.flatpak"
    printf '%s' "${FLATPAK_REPO:-false}" > "$stage/repo.flag"
    if [ "${FLATPAK_REPO:-false}" = true ] && [ -d ./flatpak-site ]; then
      cp -r ./flatpak-site "$stage/flatpak-site"
    fi
  else
    cp -r "$RUNNER_TEMP/bundle" "$stage/bundle"
    if [ "$job" = linux-amd64 ]; then
      cp ./web-sourcemaps.tar.gz "$stage/web-sourcemaps.tar.gz"
      cp target/release/scd-package "$stage/scd-package"
    fi
  fi

  (cd "$stage" && tar -cf - . > "$pack/release.tar")
  bytes=$(wc -c < "$pack/release.tar" | tr -d ' ')
  echo "release.tar for $job is $((bytes / 1000000)) MB"

  oras_auth
  if ! (cd "$pack" && oras push "$repo:$tag" release.tar:application/x-tar \
    --annotation "org.opencontainers.image.source=${GITHUB_SERVER_URL:-https://github.com}/${GITHUB_REPOSITORY:-}"); then
    echo "::warning::failed to push release cache $repo:$tag"
  else
    echo "pushed release cache $repo:$tag"
  fi

  rm -rf "$stage" "$pack"
}

case ${1:-} in
  key)
    build_key "${2:?job name required}"
    ;;
  internal-key)
    internal_key
    ;;
  restore)
    restore_cache "${2:?job name required}"
    ;;
  save)
    save_cache "${2:?job name required}" "${3:-}"
    ;;
  *)
    echo "usage: ci-release-cache.sh key|internal-key|restore|save <job> [key]" >&2
    exit 2
    ;;
esac
