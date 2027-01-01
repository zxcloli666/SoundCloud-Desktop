# sc-auth

Account session lifecycle over `sc-api`: persists the session token and `premium` flag in `sc-store`, keeps `Api::set_session` in sync, loads the `/me` `UserProfile`, polls `/me/subscription` with cooldown, runs silent token refresh (`/auth/soundcloud/refresh`) on 401/429 bursts, and drives relogin modal state. Does not execute OAuth, QR, or phone login flows (`sc-link` owns those and calls `Auth::set_session` and `set_oauth_active`).

## Wire it

- Needs: `sc-api`, `sc-app`, `sc-model`, `sc-rpc`, `sc-store`.
- Ports: none.
- Module order: register right after `sc-api` and `sc-store`, before `sc-news`, `sc-cache`, `sc-player`, `sc-sound`, `sc-library`, `sc-lyrics`, `sc-diag-app`, `sc-import`, `sc-pay`, `sc-chat-app`, `sc-link`, and `sc-rooms`.

```rust
let auth = sc_auth::register(&mut builder, &store, &api)?;
let mut changes = auth.subscribe();
```

## Owns

- Slice: `auth.session` (`AuthSession`, `SLICE_KEY`).
- RPC methods: `auth.status`, `auth.set_session`, `auth.logout`, `auth.refresh_premium`, `auth.renew`, `auth.dismiss`, `auth.ask_relogin`, `auth.set_oauth_active`.
- Broadcast events (`Auth::subscribe()`): `AuthChange::{SignedIn, SignedOut, Premium, Recovered}`; watch channel via `Auth::token()`.
- Store doc: `auth` (v1).
- Legacy imports: one-time import from `<data_dir>/auth_session.json`, falling back to `<data_dir>/sc-auth.json` (Zustand `sessionId`).
- No families, `sc-app` events, streams, or routes.

## Runs on its own

- `listen`: watches `api.subscribe()` for `SessionRejected`, `RateLimited`, `SessionWorks`, and `PremiumSuspect`.
- `poll_premium`: polls `/me/subscription` every 30 s while validated (30 s cooldown, 8 s boot timeout).
- On boot/sign-in: fetches `/me` (5xx retries at 5 s, 15 s, 60 s) and boot premium check; on auth gap runs silent renew with linear backoff (2 s step up to 30 s, 5 s recovered cooldown); on `logout()` sends fire-and-forget `POST /auth/logout` (10 s timeout).

## Platforms

Builds on Windows, macOS, Linux, Android, and iOS with no platform-specific code or mobile ports.

## Test

```sh
cargo test -p sc-auth
```
