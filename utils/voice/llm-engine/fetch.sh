#!/bin/sh
set -eu

commit=467be7e230bcba3ba9464fd6b3e594b3c6ed1beb
src=$1

if [ ! -d "$src/.git" ]; then
    git init -q "$src"
    git -C "$src" config core.autocrlf false
    git -C "$src" remote add origin https://github.com/ggml-org/llama.cpp
fi
if [ "$(git -C "$src" rev-parse -q --verify HEAD || true)" != "$commit" ]; then
    git -C "$src" fetch -q --depth 1 origin "$commit"
    git -C "$src" checkout -q FETCH_HEAD
fi
