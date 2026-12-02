# News

[Русская версия](README.ru.md)

Remote news for SoundCloud Desktop. Merged items reach running apps within an hour without an app release.

## Add a news item

1. Create `news/<id>/`:

   ```
   news/<id>/
     news.json       content, targeting, actions
     media/          optional flat folder with raster images
   ```

2. Check it (Node 22 or newer, nothing to install):

   ```
   node news/tools/check.mjs <id>
   ```

3. Open a PR to `main`. After merge, CI publishes `v1/index.json` to the orphan `news-dist` branch. Running apps refresh every 45-60 minutes.

## Kinds and dismiss behavior

| Kind | Where it shows | `alsoInChat` default | Dismiss key |
|---|---|---|---|
| `chat` | Read-only News channel in Chats | - | `id` (read state) |
| `announce` | Launch screen, shown once | `true` | `id` |
| `banner` | Strip in the app header | `false` | `(id, hash)` |

- Fix a typo in an `announce` or `chat` freely: users who already saw it will not see it again.
- Change a `banner` text only when people should see it again: a new `hash` resurfaces the banner for users who dismissed the old text.

## Examples

### chat

```json
{
  "$schema": "../news.schema.json",
  "id": "2026-12-05-wave-update",
  "kind": "chat",
  "publishedAt": "2026-12-05T12:00:00Z",
  "style": { "accent": "sky", "tone": "feature" },
  "text": {
    "en": {
      "title": "New Wave stations",
      "summary": "Pick a station directly from Home",
      "body": "## What changed\n\n- Added **Fresh Drops** and **Deep Cuts**.\n- Works in [the latest release](https://getsoundcloud.app)."
    },
    "ru": {
      "title": "Новые станции Волны",
      "summary": "Выбирайте станцию прямо на главной",
      "body": "## Что изменилось\n\n- Добавили **Новинки** и **Редкое**."
    }
  },
  "media": [{ "path": "media/wave.webp", "role": "cover" }],
  "actions": [
    {
      "id": "play-wave",
      "type": "play",
      "media": "station",
      "station": { "cluster": "freshDrops" },
      "style": "primary",
      "label": { "en": "Start station", "ru": "Включить станцию" }
    }
  ]
}
```

### announce

```json
{
  "$schema": "../news.schema.json",
  "id": "2026-12-10-themes-launch",
  "kind": "announce",
  "alsoInChat": true,
  "publishedAt": "2026-12-10T10:00:00Z",
  "priority": 50,
  "style": { "accent": "violet", "tone": "feature" },
  "text": {
    "en": {
      "title": "Community themes",
      "badge": "New",
      "body": "Install themes in one click from **Appearance -> Themes**."
    }
  },
  "media": [{ "path": "media/hero.webp", "role": "hero" }],
  "actions": [
    {
      "id": "try-bonbon",
      "type": "route",
      "target": "theme",
      "themeId": "bonbon",
      "mode": "try",
      "style": "primary",
      "label": { "en": "Try Bonbon" }
    }
  ]
}
```

### banner

```json
{
  "$schema": "../news.schema.json",
  "id": "2026-12-12-api-maintenance",
  "kind": "banner",
  "publishedAt": "2026-12-12T08:00:00Z",
  "priority": 90,
  "window": { "from": "2026-12-12T08:00:00Z", "until": "2026-12-12T12:00:00Z" },
  "style": { "accent": "amber", "tone": "outage", "dismissible": false },
  "text": {
    "en": {
      "title": "Streams may be slow",
      "body": "Maintenance in progress until 12:00 UTC."
    }
  },
  "actions": [
    {
      "id": "status",
      "type": "link",
      "url": "https://discord.gg/xQcGBP8fGG",
      "label": { "en": "Status in Discord" }
    }
  ]
}
```

## Schema fields

- `id`: 4-64 chars (`a-z`, `0-9`, `-`), not `tools` or `schema`, must match folder name.
- `kind`: `chat`, `announce`, or `banner`.
- `alsoInChat`: optional boolean on `announce` (default `true`) and `banner` (default `false`); disallowed on `chat`.
- `publishedAt`: UTC RFC 3339 (`YYYY-MM-DDTHH:MM:SSZ`).
- `priority`: optional integer `0..100` (default `0`). Higher wins for `banner` and `announce` order.
- `window`: optional `{ from?, until? }` in UTC (`from < until`). CI warns if a `banner` has no `until`.
- `target`: optional `{ minApp?, maxApp?, star?, os?, strictLang? }`.
  - `minApp` / `maxApp`: `X.Y.Z` inclusive (`minApp <= maxApp`).
  - `star`: `true` (signed-in STAR only), `false` (signed-in non-STAR only), omitted (everyone including signed-out).
  - `os`: non-empty unique subset of `windows`, `macos`, `linux`, `android`, `ios`.
  - `strictLang`: default `false` (falls back `lang -> en -> ru -> first`); when `true`, shown only if the user's language exists in `text`.
- `style`: optional `{ accent?, tone?, dismissible? }`.
  - `accent`: `violet`, `amber`, `sky`, `emerald`, `rose`, `neutral`, or `#rrggbb`.
  - `tone`: `info` (default), `feature`, `promo`, `warning`, `outage`.
  - `dismissible`: default `true`; `false` is allowed only on `banner`.
- `text`: 1-7 keys from `en`, `ru`, `tr`, `ko`, `pt`, `es`, `fr`.
  - `title` (required, 1-80, single-line), `summary` (1-160, single-line), `badge` (1-24, single-line).
  - `body`: required on `chat` and `announce` (1-4000), optional on `banner` (1-200).
  - Markdown subset: paragraphs, `##` / `###` headings, `- ` lists, `> ` quotes, `---`, `**bold**`, `*italic*`, `` `code` ``, `[label](https://...)`. No raw HTML, markdown images, non-web link schemes, tables, or control/BiDi characters.

## Actions

Max 1 action on `banner`, max 3 on `chat` and `announce`. Each action needs unique `id` (1-32, `a-z0-9-`), `label` (1-7 languages, 1-32 chars), optional `style` (`primary`, `secondary`, `ghost`), and one payload:

- `link`: `{ "type": "link", "url": "https://..." }` (`http`/`https` only; the app always asks before opening).
- `route`:
  - `page`: `home`, `moments`, `search`, `library`, `offline`, `discover`, `recap`, `chats`, `settings`, or parameterized with `param`: `librarySection` (`likes|playlists|albums|followings|history|releases`), `track` / `playlist` / `user` (SoundCloud URN), `artist` / `album` (ID).
  - `setting`: `category` (`general`, `appearance`, `audio`, `voice`, `chats`, `account`, `advanced`, `network`, `integrations`, `storage`, `video`, `css`, `about`) and optional `focus`.
  - `theme`: `themeId` and optional `mode` (`view`, `try`, `install`).
  - `star`: optional `intent` (`buy`, `extend`, `trial`, `gift`, `invite`, `confirm`), `plan`, `offerId`.
  - `chat`: `chat` set to `"public"`, `"news"`, or `{ "id": "<uuid>" }`.
  - `room`: one of `code`, `hostId`, or `openList: true`.
- `play`:
  - `track`: `{ "media": "track", "urn": "soundcloud:tracks:..." }`
  - `playlist`: `{ "media": "playlist", "urn": "soundcloud:playlists:...", "shuffle": false }`
  - `album`: `{ "media": "album", "albumId": "...", "shuffle": false }`
  - `station`: `{ "media": "station", "station": "home" | { "cluster": "..." } | { "similarUrn": "..." } | { "artistId": "..." } }`

## Media limits

- Raster only: `webp`, `png`, `jpg`, `jpeg`, `avif`, `gif`. No SVG, no video.
- Flat `media/` folder, file names `a-z0-9_-` (up to 48 chars + extension).
- Limits: 1 MiB per file (warns over 512 KiB), 3 MiB total per item, max 4096 px per side (warns over 1920 px).
- Count: none on `banner`, max 1 on `announce`, max 4 on `chat`.
- Every file in `media/` must be listed in `media[]` with `path`, `role` (`hero`, `cover`, `inline`), and optional `alt`. Magic bytes must match the extension.

## Revoke or delete

To pull an item from running apps immediately, add an entry to `news/revoked.json`:

```json
[
  { "id": "2026-12-12-api-maintenance", "hash": "*", "reason": "ended early" }
]
```

Use a 64-hex `hash` from `v1/index.json` to revoke one version, or `"*"` to revoke every version of that `id`. Revoked items are dropped from `items` while `revoked` stays in `v1/index.json` so clients purge cached copies.

Clients fetch media from `<rev>/news/<id>/media/<file>` on raw GitHub, so `build.mjs` does not copy media. A revoked or deleted item's media stays in git history.

## What CI checks

On every PR touching `news/**` or `.github/workflows/news.yml`:

```
node --test 'news/tools/*.test.mjs'
node news/tools/check.mjs --previous origin/news-dist
```

CI validates schema, targeting ranges, actions, markdown subset, magic bytes and image sizes, unused media, `revoked.json`, and the 1 MiB index cap.
