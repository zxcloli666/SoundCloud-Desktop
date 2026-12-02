# Новости

[English version](README.md)

Удаленные новости для SoundCloud Desktop. Смерженные записи приходят в запущенные приложения в течение часа без релиза.

## Добавить новость

1. Создайте папку `news/<id>/`:

   ```
   news/<id>/
     news.json       текст, таргетинг, кнопки
     media/          необязательная плоская папка с картинками
   ```

2. Проверьте запись (Node 22 или новее, ставить ничего не нужно):

   ```
   node news/tools/check.mjs <id>
   ```

3. Откройте PR в `main`. После мержа CI соберет `v1/index.json` в ветку `news-dist`. Приложения проверяют обновления каждые 45-60 минут.

## Типы и закрытие

| Тип | Где показывается | `alsoInChat` по умолчанию | Ключ закрытия |
|---|---|---|---|
| `chat` | Канал "Новости" в Чатах (только чтение) | - | `id` (прочитано) |
| `announce` | Крупный экран при запуске, один раз | `true` | `id` |
| `banner` | Полоса в шапке приложения | `false` | `(id, hash)` |

- Опечатки в `announce` и `chat` можно править свободно: повторно экран запуска не откроется.
- Текст `banner` меняйте только если его нужно показать снова: при новом `hash` баннер снова появится у тех, кто закрыл прошлую версию.

## Примеры

### chat

```json
{
  "$schema": "../news.schema.json",
  "id": "2026-12-05-wave-update",
  "kind": "chat",
  "publishedAt": "2026-12-05T12:00:00Z",
  "style": { "accent": "sky", "tone": "feature" },
  "text": {
    "ru": {
      "title": "Новые станции Волны",
      "summary": "Выбирайте станцию прямо на главной",
      "body": "## Что изменилось\n\n- Добавили **Новинки** и **Редкое**.\n- Работает в [последнем релизе](https://getsoundcloud.app)."
    },
    "en": {
      "title": "New Wave stations",
      "summary": "Pick a station directly from Home",
      "body": "## What changed\n\n- Added **Fresh Drops** and **Deep Cuts**."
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
      "label": { "ru": "Включить станцию", "en": "Start station" }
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
    "ru": {
      "title": "Темы от сообщества",
      "badge": "Новое",
      "body": "Ставьте темы в один клик в **Оформление -> Темы**."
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
      "label": { "ru": "Попробовать Bonbon" }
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
    "ru": {
      "title": "Возможны задержки стримов",
      "body": "Идут техработы до 12:00 UTC."
    }
  },
  "actions": [
    {
      "id": "status",
      "type": "link",
      "url": "https://discord.gg/xQcGBP8fGG",
      "label": { "ru": "Статус в Discord" }
    }
  ]
}
```

## Поля news.json

- `id`: 4-64 символа (`a-z`, `0-9`, `-`), нельзя `tools` и `schema`, совпадает с именем папки.
- `kind`: `chat`, `announce` или `banner`.
- `alsoInChat`: необязательно для `announce` (по умолчанию `true`) и `banner` (`false`), нельзя для `chat`.
- `publishedAt`: время UTC в формате `YYYY-MM-DDTHH:MM:SSZ`.
- `priority`: целое `0..100` (по умолчанию `0`). Чем выше, тем выше приоритет `banner` и порядок `announce`.
- `window`: `{ from?, until? }` в UTC (`from < until`). Для `banner` без `until` CI выдает предупреждение.
- `target`: `{ minApp?, maxApp?, star?, os?, strictLang? }`.
  - `minApp` / `maxApp`: версии `X.Y.Z` включительно (`minApp <= maxApp`).
  - `star`: `true` (только авторизованные со STAR), `false` (авторизованные без STAR), не задано (все, включая неавторизованных).
  - `os`: непустой список без дублей из `windows`, `macos`, `linux`, `android`, `ios`.
  - `strictLang`: по умолчанию `false` (фолбэк `язык -> en -> ru -> первый`); если `true`, показ только при точном совпадении языка в `text`.
- `style`: `{ accent?, tone?, dismissible? }`.
  - `accent`: `violet`, `amber`, `sky`, `emerald`, `rose`, `neutral` или `#rrggbb`.
  - `tone`: `info` (по умолчанию), `feature`, `promo`, `warning`, `outage`.
  - `dismissible`: по умолчанию `true`; `false` разрешено только для `banner`.
- `text`: 1-7 языков из `en`, `ru`, `tr`, `ko`, `pt`, `es`, `fr`.
  - `title` (обязательно, 1-80, в одну строку), `summary` (1-160, в одну строку), `badge` (1-24, в одну строку).
  - `body`: обязательно для `chat` и `announce` (1-4000), необязательно для `banner` (1-200).
  - Подмножество Markdown: абзацы, заголовки `##` / `###`, списки `- `, цитаты `> `, `---`, `**жирный**`, `*курсив*`, `` `код` ``, `[текст](https://...)`. Запрещены сырой HTML, картинки в Markdown, не-веб схемы ссылок, таблицы, управляющие и BiDi-символы.

## Кнопки (actions)

Максимум 1 кнопка у `banner`, максимум 3 у `chat` и `announce`. У каждой кнопки уникальный `id` (1-32, `a-z0-9-`), `label` (1-7 языков, 1-32 символа), необязательный `style` (`primary`, `secondary`, `ghost`) и действие:

- `link`: `{ "type": "link", "url": "https://..." }` (только `http`/`https`; приложение всегда спрашивает перед открытием).
- `route`:
  - `page`: `home`, `moments`, `search`, `library`, `offline`, `discover`, `recap`, `chats`, `settings`, либо с полем `param`: `librarySection` (`likes|playlists|albums|followings|history|releases`), `track` / `playlist` / `user` (SoundCloud URN), `artist` / `album` (ID).
  - `setting`: `category` (`general`, `appearance`, `audio`, `voice`, `chats`, `account`, `advanced`, `network`, `integrations`, `storage`, `video`, `css`, `about`) и необязательный `focus`.
  - `theme`: `themeId` и необязательный `mode` (`view`, `try`, `install`).
  - `star`: необязательные `intent` (`buy`, `extend`, `trial`, `gift`, `invite`, `confirm`), `plan`, `offerId`.
  - `chat`: `chat` равен `"public"`, `"news"` или `{ "id": "<uuid>" }`.
  - `room`: ровно одно из `code`, `hostId` или `openList: true`.
- `play`:
  - `track`: `{ "media": "track", "urn": "soundcloud:tracks:..." }`
  - `playlist`: `{ "media": "playlist", "urn": "soundcloud:playlists:...", "shuffle": false }`
  - `album`: `{ "media": "album", "albumId": "...", "shuffle": false }`
  - `station`: `{ "media": "station", "station": "home" | { "cluster": "..." } | { "similarUrn": "..." } | { "artistId": "..." } }`

## Картинки (media)

- Только растр: `webp`, `png`, `jpg`, `jpeg`, `avif`, `gif`. Без SVG и видео.
- Плоская папка `media/`, имена файлов `a-z0-9_-` (до 48 символов + расширение).
- Лимиты: 1 МБ на файл (предупреждение от 512 КБ), 3 МБ суммарно на запись, до 4096 px по стороне (предупреждение от 1920 px).
- Количество: 0 для `banner`, до 1 для `announce`, до 4 для `chat`.
- Каждый файл в `media/` должен быть указан в `media[]` с `path`, `role` (`hero`, `cover`, `inline`) и необязательным `alt`. Сигнатура файла должна совпадать с расширением.

## Отозвать или удалить

Чтобы срочно убрать запись из приложений, добавьте ее в `news/revoked.json`:

```json
[
  { "id": "2026-12-12-api-maintenance", "hash": "*", "reason": "ended early" }
]
```

Укажите 64-значный `hash` из `v1/index.json` для конкретной версии или `"*"` для всех версий этого `id`. Отозванные записи убираются из `items`, а список `revoked` остается в `v1/index.json`, чтобы клиенты сразу очистили кэш.

Клиент скачивает картинки по пути `<rev>/news/<id>/media/<file>` с raw GitHub, поэтому `build.mjs` не копирует медиа. Картинки отозванной или удаленной записи остаются в истории git.

## Что проверяет CI

На каждый PR, меняющий `news/**` или `.github/workflows/news.yml`:

```
node --test 'news/tools/*.test.mjs'
node news/tools/check.mjs --previous origin/news-dist
```

CI проверяет схему, окна и версии, кнопки, Markdown, сигнатуры и размеры картинок, неиспользуемые файлы, `revoked.json` и лимит индекса в 1 МБ.
