#!/bin/sh
set -eu

here=$(cd "$(dirname "$0")" && pwd)
src=${LLAMA_SRC:-$here/build/llama.cpp}
build=${LLAMA_BUILD:-$here/build/cmake}
out=$1
shift

"$here/fetch.sh" "$src"

cmake -S "$src" -B "$build" \
    -DCMAKE_BUILD_TYPE=Release \
    -DGGML_NATIVE=OFF \
    -DCMAKE_BUILD_RPATH_USE_ORIGIN=ON \
    -DLLAMA_BUILD_SERVER=ON \
    -DLLAMA_BUILD_TESTS=OFF \
    -DLLAMA_BUILD_EXAMPLES=OFF \
    -DLLAMA_BUILD_COMMON=ON \
    -DLLAMA_OPENSSL=OFF \
    "$@"
cmake --build "$build" --config Release --target llama-server --parallel "$(getconf _NPROCESSORS_ONLN)"

bin=$build/bin
if [ -f "$build/bin/Release/llama-server.exe" ]; then
    bin=$build/bin/Release
elif [ -f "$build/Release/llama-server.exe" ]; then
    bin=$build/Release
elif [ ! -f "$bin/llama-server" ] && [ -f "$build/llama-server" ]; then
    bin=$build
fi
mkdir -p "$out"
for file in "$bin"/llama-server "$bin"/llama-server.exe "$bin"/*.dll; do
    if [ -f "$file" ]; then
        cp -L "$file" "$out/"
    fi
done
for file in "$bin"/lib*.so; do
    if [ -L "$file" ]; then
        target=$(readlink "$file")
        case "$target" in
            /*) src_lib=$target ;;
            *) src_lib=$bin/$target ;;
        esac
        if [ -f "$src_lib" ]; then
            cp -L "$src_lib" "$out/$(basename "$target")"
        fi
    elif [ -f "$file" ]; then
        cp "$file" "$out/"
    fi
done
ls -l "$out"
