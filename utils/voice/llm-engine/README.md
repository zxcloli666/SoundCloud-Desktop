# llm-engine

Builds `llama-server` from `ggml-org/llama.cpp` for local LLM inference.

## Platforms

- `macos-aarch64`: Metal, static binary
- `macos-x86_64`: CPU, static binary
- `linux-x86_64`: Vulkan + CPU dynamic backends
- `linux-aarch64`: CPU (ARMv8.2 dotprod + fp16), static binary
- `windows-x86_64`: Vulkan + CPU dynamic backends + MSVC CRT

## Usage

```sh
./build.sh ./out [cmake-flags...]
```
