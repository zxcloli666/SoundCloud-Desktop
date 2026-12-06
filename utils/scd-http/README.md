# scd-http

Local loopback HTTP/1.1 and WebSocket server (`127.0.0.1:0`) bridging the desktop UI to `sc_app::App`: swaps a one-time `#t=<token>` for an `HttpOnly; SameSite=Strict` session cookie (`/auth`), enforces Host/Origin anti-DNS-rebinding and CSP guards, serves scoped JSON and raw-bytes RPC (`/rpc/{method}`), scoped WebSocket push and multiplexed binary streams (`/ws`), sandboxed module media routes (`/m/{*rest}`), and embedded `ui/dist` or a proxied Vite dev server. Does not register `sc-app` slices/RPCs/events or listen on non-loopback addresses.

## Wire it

- Needs: `sc-app`, `sc-rpc`.
- Ports: none (consumes `sc_app::App`).
- Module order: start `scd_http::Server::start(app.clone(), ui).await` after `builder.build()` and all post-build `bind(&app)` calls; open `server.issue_url()` in the shell window. Dropping `Server` aborts the server task.

```rust
let server = scd_http::Server::start(app.clone(), scd_http::Ui::Embedded).await?;
let url = server.issue_url();
```

## Owns

- HTTP endpoints:
  - `POST /auth`: single-use 32-byte hex token (120 s TTL) -> `204` + `Set-Cookie: scd_session_<port>=...; HttpOnly; SameSite=Strict; Path=/`.
  - `POST /rpc/{method}`: JSON (2 MiB cap) or `application/octet-stream` (`app.bytes_limit`); maps `RpcError` (`unknown_method` 404, `bad_args` 400, `internal` 500, other 422, forbidden 403, wrong content-type 415, oversized 413).
  - `GET /ws`: `sc_rpc::ClientMsg` (`subscribe`/`unsubscribe`) plus `WsControl` (`listen`/`unlisten`/`visibility`) answered by `StreamsMsg` (`streams` map of 1-byte ids `1..=255`, then binary frames prefixed with that id); both are exported to `ui/src/core/gen/rpc.ts`. Hidden clients pause their `Feed` and drop stream listeners until visible again.
  - `GET /m/{*rest}`: forwards to `app.serve(prefix, request)` without `Cookie`, adding `X-Content-Type-Options: nosniff` and sandbox CSP.
  - Fallback UI: `Ui::Embedded` (`ui/dist`, SPA fallback to `index.html`) or `Ui::dev(url)` (HTTP + Upgrade/HMR proxy).
- Host/Origin guard rejecting anything outside `127.0.0.1:<port>` or `localhost:<port>` with `403`.
- No `sc-app` slices, families, RPC methods, events, streams, or `sc-store` docs.

## Runs on its own

- Axum server task (aborted on `Server::drop`).
- Per-stream forwarder tasks spawned on `app.runtime()` while a WebSocket client listens; aborted on `unlisten` or disconnect.
- Ephemeral tasks for oversized-body draining (up to 256 MiB) and dev-proxy Upgrade tunnels; login tokens expire lazily after 120 s.

## Platforms

Desktop only (Windows, macOS, Linux); pure Rust with no OS `cfg` branches. Does not target Android or iOS (mobile talks to `sc_app::App` directly in-process).

## Test

```sh
cargo test -p scd-http
```
