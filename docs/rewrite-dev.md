# Rewrite: running the bridge

- `cargo run -p scd-host --bin scd-host-dev` prints `http://127.0.0.1:<port>/#t=<token>` and serves until Ctrl-C. Open it in a browser. Window buttons answer with a `port` error there.
- `cargo run -p scd-shell-tauri` opens the same page in one Tauri window.
- Each `#t=<token>` URL is one-time and expires after 2 minutes; after login the session stays in an HttpOnly cookie.
- Both serve `ui/dist` (build it with `pnpm build` in `ui/`). With `SCD_DEV_UI=http://127.0.0.1:1420` they proxy everything except `/auth`, `/rpc`, `/ws` to the Vite dev server (`pnpm dev` in `ui/`), HMR socket included. The CSP then allows inline scripts for the React refresh preamble.
- `pnpm gen` in `ui/` rewrites `ui/src/core/gen/rpc.ts` from the Rust schema. CI fails when it is stale.
- Core comes from the `rewrite` branch of SoundCloud-Core. For local work on both, add an untracked `[patch."https://github.com/zxcloli666/SoundCloud-Core"]` section pointing at `../Core`.
