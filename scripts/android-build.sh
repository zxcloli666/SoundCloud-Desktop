#!/usr/bin/env bash
set -euo pipefail

ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
export ANDROID_HOME=${ANDROID_HOME:-"$HOME/Android/Sdk"}
export ANDROID_SDK_ROOT=${ANDROID_SDK_ROOT:-"$ANDROID_HOME"}
export ANDROID_NDK_HOME=${ANDROID_NDK_HOME:-"$ANDROID_HOME/ndk/27.2.12479018"}
export ANDROID_NDK_ROOT=${ANDROID_NDK_ROOT:-"$ANDROID_NDK_HOME"}
export PATH="$HOME/.cargo/bin:$PATH"

case "${1:-all}" in
  all) ABIS="arm64-v8a x86_64" ;;
  arm64-v8a | x86_64) ABIS=$1 ;;
  *)
    echo "usage: [SCD_ANDROID_PROFILE=dev] $0 [arm64-v8a|x86_64|all]" >&2
    exit 2
    ;;
esac

case "${SCD_ANDROID_PROFILE:-release}" in
  release) PROFILE_ARGS=(--release) ;;
  dev)
    # Skips the full-graph thin LTO link; use it while iterating on UI/assets.
    PROFILE_ARGS=(--profile android-dev)
    ;;
  *)
    echo "SCD_ANDROID_PROFILE must be release or dev" >&2
    exit 2
    ;;
esac

API=26
TOOLCHAIN=$(find "$ANDROID_NDK_HOME/toolchains/llvm/prebuilt" -mindepth 1 -maxdepth 1 -type d | head -1)
if [[ -z "$TOOLCHAIN" ]]; then
  echo "Android NDK LLVM toolchain not found under $ANDROID_NDK_HOME" >&2
  exit 1
fi

triple_for() {
  case "$1" in
    arm64-v8a) echo aarch64-linux-android ;;
    x86_64) echo x86_64-linux-android ;;
  esac
}

build_opus() {
  local abi=$1 triple
  triple=$(triple_for "$abi")
  local dest="$ROOT/target/android-opus/$abi"
  if [[ -f "$dest/lib/libopus.a" ]]; then
    return
  fi
  local cargo_home=${CARGO_HOME:-"$HOME/.cargo"}
  local src
  find_opus_src() {
    [[ -d "$cargo_home/registry/src" ]] || return 0
    find "$cargo_home/registry/src" -mindepth 1 -maxdepth 2 -type d -name 'audiopus_sys-*' | head -1
  }
  src=$(find_opus_src)
  if [[ -z "$src" || ! -d "$src/opus" ]]; then
    cargo fetch --locked >/dev/null
    src=$(find_opus_src)
  fi
  if [[ -z "$src" || ! -d "$src/opus" ]]; then
    echo "audiopus_sys sources not found after cargo fetch" >&2
    exit 1
  fi
  local work
  work=$(mktemp -d)
  cp -R "$src/opus" "$work/opus"
  pushd "$work/opus" >/dev/null
  ./autogen.sh >/dev/null
  CC="$TOOLCHAIN/bin/${triple}${API}-clang" \
    AR="$TOOLCHAIN/bin/llvm-ar" \
    RANLIB="$TOOLCHAIN/bin/llvm-ranlib" \
    NM="$TOOLCHAIN/bin/llvm-nm" \
    STRIP="$TOOLCHAIN/bin/llvm-strip" \
    ./configure \
      --host="$triple" \
      --disable-shared \
      --enable-static \
      --disable-doc \
      --disable-extra-programs \
      --with-pic \
      --prefix="$dest" >/dev/null
  local jobs=${JOBS:-${CARGO_BUILD_JOBS:-$(getconf _NPROCESSORS_ONLN 2>/dev/null || echo 4)}}
  make -j"$jobs" >/dev/null
  make install >/dev/null
  popd >/dev/null
  rm -rf "$work"
  printf 'built static libopus for %s in %s\n' "$abi" "$dest/lib/libopus.a"
}

for abi in $ABIS; do
  build_opus "$abi"
done

if [[ ! -f "$ROOT/ui/dist/index.html" ]]; then
  echo "ui/dist is missing; run pnpm build in ui/ first" >&2
  exit 1
fi

for abi in $ABIS; do
  LIBOPUS_STATIC=1 \
    LIBOPUS_NO_PKG=1 \
    LIBOPUS_LIB_DIR="$ROOT/target/android-opus/$abi/lib" \
    cargo ndk -P "$API" -t "$abi" -o "$ROOT/android/app/src/main/jniLibs" \
    build "${PROFILE_ARGS[@]}" -p scd-shell-android --features full-host
  if [[ "${SCD_ANDROID_PROFILE:-release}" == "release" ]]; then
    "$TOOLCHAIN/bin/llvm-strip" --strip-unneeded \
      "$ROOT/android/app/src/main/jniLibs/$abi/libscd_shell_android.so"
  fi
done
