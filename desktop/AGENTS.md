# Desktop (Tauri + React)

## Стек

### Frontend

- **Tauri v2** — нативная оболочка
- **React 19** + Vite — фронтенд
- **Tailwind CSS 4** — стили (`@tailwindcss/vite`)
- **Zustand** — стейт-менеджмент, персист через `lib/tauri-storage.ts` (НЕ localStorage)
- **TanStack Query** — серверный стейт, кеширование, инвалидация
- **@tanstack/react-virtual** — основа для `VirtualList` / `VirtualGrid`
- **React Router 7** — роутинг
- **Radix UI** — dialog, popover, slider
- **@dnd-kit** — drag-and-drop (очередь и т.п.)
- **i18next + react-i18next** — переводы
- **sonner** — тосты
- **react-markdown** — markdown в новостях/комментариях
- **qr-code-styling** — QR-логин
- **simple-icons / lucide-react** — иконки
- **Biome** — линтер + форматтер (НЕ ESLint/Prettier)
- **pnpm** — пакетный менеджер

### Rust (src-tauri)

- **tokio** — async рантайм, в `setup` запускается единый `Runtime` и держится живым отдельным `std::thread`
- **warp** — все HTTP-серверы (proxy / static / static_server / wallpapers)
- **wreq** 0.16 через `sc-fingerprint` (TLS и HTTP/2 отпечаток Chrome, socks, stream) — единственный HTTP-клиент
- **rodio** + **symphonia** (mp3, aac/m4a/mp4, ogg) — аудио-движок и декодеры
- **cpal** — устройства вывода
- **biquad** — параметрический EQ. В 0.5 `from_params` ставит частоту в 4 раза ниже, коэффициенты брать только через `audio::eq_curve::design`
- **signalsmith-stretch** — ручной питч (`audio/pitch.rs`), C++ через bindgen, как и `btls-sys`
- **rustfft** — анализатор спектра (FFT в выделенном потоке)
- **souvlaki** — системные media controls (MPRIS / SMTC / NowPlaying)
- **discord-rich-presence** — Discord RPC
- **chrono / tracing / serde / sha2 / base64 / hex** — служебные
- Внутренние крейты из `../utils/`: `pay-card`, `call-client`, `decrypt-client`; `sc-fingerprint` и `sc-diag` (контракт диагностики), как и ядро чата `sc-chat`, берутся из SoundCloud-Core по тегу `<крейт>-v<версия>`, правки ядра идут в Core с новым тегом

## Структура

```
desktop/
  src/
    App.tsx, main.tsx
    components/
      layout/        AppShell, Sidebar, Titlebar, NowPlayingBar, StarSubscription
      ui/            VirtualList, VirtualGrid, GlassButton, GlassCard, GlassHeroPanel,
                     HorizontalScroll, Skeleton, Avatar, CopyLinkButton
      music/         TrackCard, PlaylistCard, LikeButton, LyricsPanel,
                     QueuePanel, FloatingComments, AddToPlaylistDialog,
                     TrackRating, TrackTitleArtist, UploadKindDot,
                     YMImportDialog, YMImportFloatingStatus,
                     cluster/   (рекомендательные «соседи»: ClusterHeader/Row, NeighborCard…)
                     soundwave/ (бесконечная лента «волны»: home-block, similar-block,
                                 waveform, vibe-search-bar, strip, lock-overlay/…)
      album/         AlbumHero, AlbumCast, AlbumTrackList, AlbumTrackRow,
                     AlbumPlayButton, AlbumCoverArtifact, useAlbumData
      artist/        ArtistHero, Artist*Tab (About/Tracks/Albums/Covers/Related),
                     socials, useArtistData, wave/ArtistSoundWave
      user/          IdentityHub, AuraPicker, StarField, StatOrb,
                     TabDock, UserTabs, UserChips, UserSearchBox, ThemedTrackRow,
                     AvatarArtifact, FollowBtn, useUserAura
      discover/      DiscoverHero, DiscoverSpotlight, AlbumsCatalog,
                     ArtistsCatalog, *GridCard, FilterRow, InfiniteSentinel,
                     useDebouncedValue, CatalogEmpty
      moments/       лента «Моменты»: MomentCard, MomentsStage, жесты, use-moments-feed
                     (играет через preview-канал, не через плеер; lib/moments/channel)
      auth/          QrCode, QrLinkSheet, useQrLink
      settings/      CallProxySection
      NewsToast.tsx, SessionRecoveryModal.tsx, ThemeProvider.tsx, UpdateChecker.tsx
    pages/           Home, Moments, Library, Search, Discover, Login, Settings, OfflinePage,
                     TrackPage, UserPage, PlaylistPage, AlbumPage, ArtistPage
    stores/          player, auth, auth-recovery, settings, app-status,
                     lyrics, news, searchHistory, searchPrefs, ym-import
    lib/             api / api-client / streaming — HTTP к нашему бэку
                     audio — оркестратор плеера + слушатель `audio:*` событий
                     asset-url, scproxy — проксирование изображений
                     cache, premium-cache, offline-index, host-health — клиентские кеши
                     equalizer, lyrics, waveform, soundwave, discover, dislikes,
                     likes, recsFeedback, subscription, track-display, queue-autopilot,
                     useTrackPlay — фичевая логика
                     auth-recovery, auth-status, use-oauth-flow, qr-link — авторизация
                     events, hooks, useAutoHide — общие утилиты
                     diagnostics — `trackedInvoke`, watchdog event-loop, slow-call логи
                     tauri-storage — `StateStorage` для zustand persist на ФС
                     call, discord, net/dpi (советы по zapret для проверки сети), tray, window, platform,
                     update-check, semver
                     query-client, formatters, icons, constants
    i18n/locales/    en.json, ru.json
  src-tauri/
    src/
      lib.rs, main.rs    — bootstrap, регистрация команд, `scproxy://` scheme
      app/               diagnostics (app_log_dir/desktop.log + FD-monitor на Linux), tray
      audio/             engine, decode (symphonia + cached normalization gain),
                         eq (biquad + преамп, без clamp: запас во float до master/limiter, единственного лимитера выше 0 dBFS), eq_curve (АЧХ полос, автопреамп, подгонка
                         чужих кривых под 10 полос), eq_preset (импорт/экспорт APO, Peace,
                         GraphicEQ), pitch (signalsmith-stretch), analyser (rustfft, отдельный поток),
                         device (cpal + follow-default-output),
                         preview (второй плеер: hover-превью и Моменты, старт с отметки,
                         кроссфейд, `audio:preview-tick`/`audio:preview-ended`),
                         media_controls (souvlaki), tick (emit `audio:tick`/`audio:ended`),
                         timing (lyrics / floating-comments timelines), state, types, commands
      network/           proxy (`scproxy://` handler, cache по SHA256(url)),
                         proxy_server (warp: `/p/...`, `/img/...`),
                         static_server (warp: `/wallpapers/...`),
                         server (общий cors + регистрация портов),
                         image_cache (постоянный кеш картинок в app_data_dir/images),
                         fetch (`net_fetch`: wreq + h2-пинги), edge (relay → pro, прямой только у images),
                         pro (relay-pro: ответ кусками под обрыв по объёму, тело больше 8 КБ уходит
                         staged: POST /stage, PUT /stage/{id}?at=N, POST /open с body_stage), audio_route,
                         relay_speed (скорость релеев по скачке треков, медленный уходит назад на 10 мин),
                         system_proxy (системный прокси на каждом клиенте),
                         netcheck + health (проверка сети, поиск zapret/WinDivert, вердикт),
                         call (call-client agent, флаг enabled в `call_enabled.json`)
      pay_card/          раннер подписанного Lua от pay: окно страницы банка и команды `card_*`; логика в `../utils/pay-card`
      track_cache/       commands, state, direct_download, sc_anon/{mod,hls}
      discord/           mod + commands
      import/            ym (Yandex Music likes → SoundCloud)
      shared/            constants (whitelisted домены и пр.)
    capabilities/        Tauri permissions (default.json)
```

### Локальные директории (создаются в `setup`)

- `app_cache_dir/audio/` — кеш треков
- `app_cache_dir/audio_liked/` — отдельная квота под лайки
- `app_cache_dir/assets/` — кеш ответов прокси (картинки/шрифты/css/js)
- `app_cache_dir/wallpapers/` — скачанные обои
- `app_data_dir/images/` — постоянный кеш картинок (чистится только вручную)
- `app_data_dir/*.json` — zustand-сторы через `tauri-storage.ts` (каждый файл по имени в fs-скоупах)
- `app_data_dir/call_enabled.json` — флаг call-режима
- `app_data_dir/chat/` — данные чатов (chat.db, загрузки, очередь удалений); на Windows `app_local_data_dir/chat/`, чтобы не роумились, старая папка из `%APPDATA%` переносится при старте (`chat/relocate.rs`). Ключи чатов на Windows в Credential Manager с `CRED_PERSIST_LOCAL_MACHINE` (`chat/keychain/wincred.rs`), на macOS и Linux через keyring. Debug-сборка без chat-lab берёт папку `chat-dev/` и сервис ключей `<identifier>.chat.dev`, чтобы не трогать ключи и данные установленного приложения (`chat/mod.rs` DIR, `chat/state.rs` KEYCHAIN_SUFFIX)
- `app_log_dir/desktop.log` — лог из `diagnostics_log` и нативной части (`diagnostics::log/warn/error`, panic hook); ротация в `desktop.old.log` при старте, если больше 5 МБ
- Профиль вебвью (WebView2 `EBWebView`, папки WebKit/WebKitGTK) стирается при каждом запуске до создания окна, если не запущена другая копия (`app/webview_data.rs`, лок `instance.lock`). Список имён там же: свои файлы так не называть, на Linux вебвью пишет прямо в `app_data_dir`

## i18n (ОБЯЗАТЕЛЬНО)

- **ВСЕ пользовательские строки** — через `t('key')` из `react-i18next`. НИКОГДА не хардкодить английский/русский текст
  в JSX.
- Переводы в `src/i18n/locales/{en,ru}.json`. При добавлении/изменении строк — обновлять ОБА файла.
- Плюрализация для русского: `_one`, `_few`, `_many` (а не `_one`/`_other` как в английском).

## Правила для React

- **Не раздувать файлы.** Большие/мультиответственные файлы — разбивать на модули, компоненты, хуки и утилиты. Правило
  относится и к Rust-коду.
- **Не дублировать код.** Повторяющаяся логика/маппинг/форматирование/UI-паттерн — в shared-хуки, utils, helpers, shared
  components или Rust-модули.
- **Переиспользуемо, а не одноразово.** Сразу проектировать функции/компоненты под повторное использование.
- **Фронт должен быть тонким.** Рендер, композиция, оркестрация, лёгкий state binding — всё остальное по возможности в
  Rust.
- **Не тащить тяжёлую логику в React.** Парсинг, scheduling, агрегации, тяжёлые вычисления, потоковая обработка,
  файловая работа, сетевой orchestration — выносить из фронта.
- **Большие наборы данных — только через virtualization.** Использовать shared `VirtualList` / `VirtualGrid` (на
  `@tanstack/react-virtual`) с разумным overscan.
- **Не рендерить невидимое.** Никаких «оно работает, пусть висит» — на экране только видимые элементы плюс overscan.
- **React.memo** — на компоненты, склонные к лишним ре-рендерам.
- **Изолированные подписки.** Zustand-селекторы: `usePlayerStore((s) => s.isPlaying)`, а не `usePlayerStore()`.
- **60fps анимации через DOM refs**, НЕ через React state. Пример: `ProgressSlider` обновляет `ref.style.left` внутри
  `subscribe()` listener'а — React не ре-рендерится.
- **useSyncExternalStore** — для аудио-стейта (`currentTime`, `duration`). Snapshot должен возвращать стабильное
  значение (например, `Math.floor()` для секунд), иначе 60 ре-рендеров/сек.
- **TanStack Query**: `staleTime`, `setQueriesData` для optimistic updates, `invalidateQueries` с задержкой если бэк
  eventual-consistent.
- **useCallback/useMemo** — только где реально нужно (тяжёлые вычисления, пропсы в memo-компоненты). Не на каждую функцию.
- **Data storage.** НЕ используй `localStorage` — на проде при каждом запуске меняется порт. Для zustand-persist
  использовать `tauri-storage.ts` (см. `stores/auth.ts`, `stores/player.ts`).
- **Desktop adaptive layout обязателен.** Хотя это desktop-app, интерфейсы должны работать на разных размерах и
  пропорциях: узкие окна, вертикальные мониторы, 16:9, 21:9, split-view. Не проектировать только под один «широкий
  горизонтальный» макет.
- **Все инвоки — через `trackedInvoke`** из `lib/diagnostics.ts` (импорт как `invoke`). Голый `invoke` из
  `@tauri-apps/api/core` использовать только внутри самой `diagnostics.ts`.

## Правила для Tauri (Rust)

- **Тяжёлое выносить в Rust.** Если логика дешевле/надёжнее в Rust — приоритет у Rust.
- **Rust-модули тоже держать маленькими.** Не строить god-files; делить по ответственности, чтобы изменения были
  локальными.
- **Не грузить фронт лишним.** Не прокидывать в JS лишние данные/события, если можно отдать уже подготовленный
  компактный результат.
- **Warp** — единственный HTTP-сервер. НЕ переключаться на actix/axum: warp уже async на tokio.
- **wreq** — единственный HTTP-клиент. НЕ писать свой и не тащить reqwest. Клиент собирать через `sc_fingerprint`
  и прогонять билдер через `network::system_proxy::follow(...)`; для долгих соединений добавлять пинги
  `network::fetch::pinging(...)`. Обхода DPI в клиенте нет, есть только диагностика в `network/netcheck`.
- **tokio** — рантайм. НЕ использовать `std::thread` для I/O. Блокирующие операции — `tokio::spawn_blocking`.
  Долгоживущие фоновые потоки (audio output, audio-tick, FFT) — это допустимый случай для именованных
  `std::thread::Builder`.
- **Не плодить рантаймы.** Единый `Runtime` создаётся в `setup` и шарится через `rt.handle()`; новый Runtime в фичах не
  создавать.
- **Аудио-движок (Rust).** Состояние — `AudioState`, выделенный поток `audio-output` рулит `cpal`-устройством и
  обрабатывает `AudioThreadCmd` (переключение/восстановление device). Поток `audio-tick` шлёт `audio:tick` (позиция, ~10
  Гц), `audio:ended`, `audio:device-reconnected`, плюс лирика и floating-comments через `timing::process_*`. Frontend
  ТОЛЬКО зовёт `audio_*` команды и слушает `audio:*` / `media:*` события.
- **`get_pos()` у player'а** — единственный источник истины для позиции. Не вычислять позицию из времени старта.
- **Кеширование в прокси.** Cacheable GET-ответы (image/*, font/*, text/css, javascript без `no-store`/`no-cache`)
  пишутся в `{cache_dir}/assets/`. Ключ — `SHA256(url)`. Запись на диск — `tokio::spawn`, не блокировать ответ.
  Картинки, идущие через `/img/...`, кешируются отдельно в `{data_dir}/images/` и НЕ чистятся автоматически.
- **Track cache.** Источников два: `sc_anon` (HLS через анонимный SC API) и `direct_download` (наше SCD-хранилище).
  Раздаётся через статический сервер из `{cache_dir}/audio[_liked]/` с поддержкой Range. Файлы — через `tokio::fs`, не
  `std::fs`.
- **Custom URI scheme `scproxy://`** регистрируется в `lib.rs` как асинхронный, отвечает через `proxy::handle_uri`. На
  non-macOS используется sharded `http://scproxy-N.localhost:PORT/p/...` (N=0..19) — обходит per-host лимит соединений
  WebView и параллелит загрузки.
- **`#[cfg(not(dev))]`** — для localhost plugin / navigate. В dev — Vite devUrl.
- **CSP** (`tauri.conf.json` → `app.security.csp`): только точные хосты, без `https:` и `*`. Новый внешний хост картинок
  в CSP не добавлять: `<img>` (и `src`, и `setAttribute('src')`) уходит в локальный прокси через `lib/scproxy.ts`,
  `art()` и `proxiedAssetUrl` тоже. Запросы в сеть только через `net_fetch`, `connect-src` пускает лишь IPC и loopback.
- **Навигация** (`app/navigation.rs`): окно остаётся на origin приложения, кадр OBS `/overlay` и `about:blank`,
  остальное открывается в браузере после подтверждения.
- **fs-скоупы** (`capabilities/default.json`): вебвью видит только свои файлы. Файл нового стора вписать по имени в
  `fs:scope` здесь и в `dev/remote.json`, иначе он молча не сохранится; `tests/fs-scope.test.ts` это ловит. Файлы Rust (`auth_session.json`, `scrobble_accounts.json` и т.п.) и `chat/**` закрыты.
  `remote`-доступ для dev-сервера в `dev/remote.json`, подключается только в dev.
- **Не буферизовать** большие ответы целиком, если не нужно кешировать — стримить через `Body::wrap_stream`.
- **Ошибки** — возвращать HTTP-статусы (502, 400, 404), НЕ паниковать. `.unwrap()` допустим только для заведомо валидных
  builder-операций, `.expect("...")` — только в `setup` для критической инициализации.
- **Диагностика.** Тяжёлые/подозрительные операции логировать через `app::diagnostics::log_native` (пишет в
  `app_log_dir/desktop.log`). Фронту аналог — `trackedInvoke` + watchdog event-loop в `lib/diagnostics.ts`.
- **Проверка**: `cargo check` после каждого изменения в Rust.

## Оплата STAR (pay api 2)

Клиент не знает провайдеров: в коде и i18n нет их имён, маршрут выбирает pay. Подписи и значки способов (`sbp`, `card_ru`, `card_intl`, `crypto`, `crypto_tg`, `stars`) лежат в клиенте по id способа (`components/subscription/methods.ts`); новый вид способа требует релиза.

- `lib/pay-client.ts` шлёт на каждый запрос `x-app-version` (версия приложения) и `x-pay-caps` (`runner=2; flows=open,qr,card_form,confirm`, без ключей раннера `runner=0; flows=open,qr`). Ответ api 2 без `"api": 2` это ошибка `PayShapeError`, а не старый формат.
- `GET /api/plans` → `methods`: переключатель автопродления доступен только для планов из `renew_plans`. Без автопродления на способе с привязкой pay списывает один раз (`recurring: false`), сначала привязка, если её нет. `gift`/`shared` из способа решают, можно ли подарок и общий тариф.
- Заказ (`/api/checkout`, `/api/orders/{id}`) ведёт `action`: `qr`, `open`, `wait` (списание по привязке), `confirm` (3DS списания: страница открывается в окне раннера по подписанному bundle, `lib/charge-confirm.ts`). Итог решает опрос заказа; `reason` даёт понятный текст (`starpass.order.reason.*`).
- Привязки: `GET /api/binds` (`state`, `can_link`, `flow`, `trial`), старт, `step`, `token`, `cancel`, `remove` под `/api/binds/*` (`lib/binds.ts`, `lib/card-link/`, `lib/sbp-link.ts`). Строки «Привязать …» в Manage берутся из `can_link`. Отмена в форме карты есть и после отправки: pay сам удалит привязку отменённой сессии.
- `GET /api/me/subscription`: `sources[].category`, `renewal` с `method`, `relink`, `needs_confirm`, `trial`. `needs_confirm` показывается на странице STAR и в lock-overlay с кнопкой подтверждения (новая оплата продления). Отмена автопродления и пробного: `POST /api/subscription/cancel {method}`.

Раннер (`utils/pay-card`, без tauri; `src-tauri/src/pay_card/`): контракт Lua 2 из `Internal/pay/README.md`. Проверяет подпись Ed25519 (`scd-pay-bundle-v2`), `contract`, серийник выше 10^10 и не ниже сохранённого для entry (`boosty_bundle_serial.txt` для `bind`, `boosty_bundle_serial_token.txt` для `token`, остальные `pay_bundle_serial_<entry>.txt`). `params` передаются в Lua как есть, плюс `env` (`language`, `tz_offset`). В Lua есть `jwe_encrypt(jwk, text)` (ECDH-ES на P-256, A256GCM, compact JWE как у виджета эквайера): так `bind.lua` шифрует поля карты для `/cds/v2`. Из Lua читается только нормализованный итог (`invalid`, `failed`, `page`, `token`, `succeeded`, `pending`); окно страницы открывается только на `page_hosts`. На каждой странице, которую окно открыло (top-level, после ответа сервера), Lua получает `action=navigate` и `url`: `{state="page"}` оставляет окно, итог (`succeeded`, `pending`, `failed`) закрывает его и идёт дальше как результат страницы. Где закрывать, решает Lua (`lua/result.lua` в pay), не клиент. Окно закрывается и когда опрос bind step или заказа видит итог (`lib/card-link/follow.ts` прерывает страницу, `Confirm` закрывает её при смене вида). URL страниц не логировать.

- Публичные ключи `kid:base64,...` берутся при сборке из секрета `BOOSTY_BUNDLE_KEYS`. Без них раннера нет, caps без `card_form`/`confirm`.
- Lua работает только у клиента, который платит, никогда на релеях. HTTP напрямую, без редиректов, только на `allowed_hosts`.
- Карту не логировать, не хранить, не слать в наш бэкенд, телеметрию и отчёты. В `Card` нет `Debug`/`Clone`, поля чистятся при `Drop`; Lua `log` ничего не пишет.
- Окно страницы (`pay-page`) без IPC, приватный профиль; `app/navigation.rs` и `lib.rs` его не перехватывают.
- Тесты: `cargo test` в `utils/pay-card/` (шаг CI "Pay card"), в том числе на настоящих bundle из `Internal/pay/lua`, подписанных тестовым ключом (`tests/fixtures/*.json`).

## Акцентный цвет и CSS-переменные

Акцентный цвет задаётся в настройках (`stores/settings.ts` → `accentColor`). `ThemeProvider` обновляет CSS-переменные на
`:root`:

- `--color-accent` — основной цвет (`#hex`)
- `--color-accent-hover` — чуть светлее (+26 на каждый канал)
- `--color-accent-glow` — акцент с альфой 0.2 (0.12 в белой схеме), считается в `scheme.css` из `--accent-rgb`
- `--color-accent-selection` — `rgba(r,g,b, 0.3)` для `::selection`

**Всегда** использовать эти переменные. НЕ хардкодить `#ff5500` или `rgba(255,85,0,...)`. Нужна другая прозрачность —
добавить новую переменную в `ThemeProvider` и `:root` в `index.css`.

## Цветовая схема

Две схемы: `dark` и `white` (`html[data-scheme]`, настройка `scheme` в `stores/settings.ts`: dark / white / system;
тема каталога со `"scheme"` в theme.json включает свою). Токены — каналы `r g b` в `src/scheme.css`: `--ink` (текст и
линии), `--paper` (фон окна), `--surface` / `--surface-hi` (меню, поповеры, плотные панели), `--shade` + `--shade-alpha`
(тени и колодцы), `--ink-lift` (поднимает бледный текст в белой).

- Текст: `text-ink`, `text-ink-40` (не `text-ink/40`). Тинты и линии: `bg-ink/[0.06]`, `border-ink/10`, `ring-ink/20`.
  Панели: `bg-surface`, `bg-paper`. Колодцы и скримы в UI: `bg-shade-30`. Текст на акценте: `text-accent-contrast`.
  Статусы: `text-ok`, `text-bad`, `bg-ok/10` (не хекс вроде `#3ddc84`, он не читается на белом).
- Инлайн: `rgb(var(--ink) / 0.06)`, `rgb(var(--surface) / 0.9)`, тени
  `rgb(var(--shade) / calc(0.5 * var(--shade-alpha)))`.
- Поверх обложек, видео, фото — `data-scheme="dark"` на сам бейдж/оверлей (не на всю карточку): внутри всё как в
  тёмной. Обёртки ради атрибута не нужны, классы цвета на том же элементе работают.
- **Не писать** `text-white/NN`, `bg-white/[...]`, `border-white/...`, `rgba(255, 255, 255, a)` вне теней: CI
  (`node scripts/check-scheme.mjs`) падает. Белый и чёрный без альфы — только там, где цвет буквальный (на обложке,
  на акценте).
- Canvas: `useScheme()` из `lib/scheme.ts`, каналы читать из `getComputedStyle(document.documentElement)`.
- Темы стилизуют через `data-ui` (список в `docs/CUSTOM_CSS.md`). Новый заметный блок — свой `data-ui`, документировать.
- Тёмная схема должна оставаться пиксель в пиксель: проверять обе схемы.

## Режимы производительности (perf modes)

Дизайн намеренно тяжёлый (backdrop-filter, частицы, aurora-орбы, per-char караоке). Чтобы он масштабировался под слабое
железо, есть единый рубильник `perfMode: 'light' | 'medium' | 'beauty'` (`stores/settings.ts`, дефолт **beauty**, экран
в Настройки → Производительность). **`beauty` обязан быть байт-в-байт как без режимов** — это продакшен-дизайн, его не
трогаем.

**Как устроено:**

- `ThemeProvider` пишет `html[data-perf]`; `lib/perf.ts` отдаёт хук `usePerfMode()` → профиль (стабильный объект на
  режим):
  - `blur(px)` — масштабирует радиус блюра. beauty→px, medium→~½, light→**0**.
  - `particles(n)` — масштабирует число декоративных элементов. beauty→n, medium→~45%, light→**0**.
  - `idleAnim` — крутить ли idle-анимации (дрейфы, твинклы, спины). light→`false`. Бегущая строка длинного названия (`ui/Marquee`) идёт во всех режимах: это чтение, а не декор; в light без маски по краям.
  - `atmosphere` — монтировать ли атмосферу страницы (орбы, звёздные поля, ambient-слои). light→`false`.
  - `glow` — per-element `drop-shadow`/`box-shadow` свечения на частицах. medium/light→`false`.
  - `bloom` — монтировать ли тяжёлые фоновые блумы (`AmbientGlow`, per-card гало). light→`false`.
- Вне React: `getPerfProfile(useSettingsStore.getState().perfMode)`.
- **Глобальный visibility-gate**: один слушатель в `lib/perf.ts` (`setupVisibilityGate`) ставит `html[data-app-hidden]`,
  а `index.css` паузит ВСЕ анимации при свёрнутом окне (WebView не throttle'ит). `lib/audio.ts notify()` тоже
  early-return при hidden. **Не изобретать поштучную visibility-паузу в компонентах** — она уже глобальная.

**Гибрид — где что гейтить:**

- **CSS-классовые эффекты** (`.glass`/`.glass-featured`/`.npb-glass`, кейфреймы в `index.css`) — гейтятся в `index.css`
  через `[data-perf="…"]`: радиусы на `var(--glass-blur | --glass-blur-strong | --glass-blur-soft)`, light = solid-tint
  своп. Добавляешь новый glass-класс — вешай радиус на `var(--glass-blur)` и добавь его в light-блок.
- **Инлайновые эффекты** (`style={{ backdropFilter, filter, animation }}`, число частиц, целые декоративные
  поддеревья) — гейтятся в компоненте через `usePerfMode()`. Инлайн-стиль CSS-классом не перебить, только JS.

**Паттерны** (правило: выражай эффект ЧЕРЕЗ API — тогда в beauty `blur()`/`particles()` вернут оригинал, булевы =
`true`,
и beauty сходится к исходнику сам; НИКОГДА не хардкодить уменьшенную константу):

```tsx
const perf = usePerfMode();
const b = perf.blur(40);
// blur → 0 в light: дропни backdrop-filter и подставь solid-tint (тёмный фрост сохраняется плоским)
style = {
{
  backdropFilter: b ? `blur(${b}px) saturate(160%)` : undefined,
          WebkitBackdropFilter
:
  b ? `blur(${b}px) saturate(160%)` : undefined,
          background
:
  b ? '<оригинальный bg>' : 'rgba(20,20,24,0.85)',
}
}
// частицы:        SEEDS.slice(0, perf.particles(SEEDS.length))   // 0 → не рендерить
// атмосфера/блум: {perf.atmosphere && <Atmosphere/>}  /  {perf.bloom && <Glow/>}
// idle-анимация:  animation: perf.idleAnim ? 'drift 8s infinite' : undefined   // hover-анимации НЕ трогать
// glow:           boxShadow: perf.glow ? '0 0 6px var(--color-accent-glow)' : undefined
```

- **`scale` на blur запрещён** (пересчёт гаусса каждый кадр). Если дизайн требует
  «дыхание» орба в beauty — ДВА кейфрейма: `orb-drift` (со `scale`) для beauty, `orb-drift-lite` (только `translate3d`)
  для medium; компонент выбирает по `perf.mode === 'beauty'`. Образец — `search/Atmosphere`.

## Как верстать экран

1. **Дизайн — через skill.** Любой новый экран / редизайн / нетривиальный компонент верстать с подключённым skill
   **`frontend-design`** — он даёт отличительный, не «AI-generic» вид. Без него выходит шаблонно. (Концепт-метафора
   важнее раскладки — не рескин.)
2. **Атмосферный фон** — `fixed inset-0` + `contain:strict` + `translateZ(0)`, контент `relative z-10` +
   `isolation:isolate` (см. `search/Atmosphere`). Монтаж гейтить на `perf.atmosphere`.
3. Каждый инлайновый `backdrop-filter`/`filter:blur` — через `perf.blur()` + solid-tint своп на 0.
4. Любое декоративное поле частиц/звёзд — счётчик через `perf.particles()`, свечения под `perf.glow`, анимации под
   `perf.idleAnim`.
5. Большие наборы — только `VirtualList`/`VirtualGrid`; горизонтальные ленты — кап/виртуализация, не «пусть висит».
6. Проверить во ВСЕХ трёх режимах: beauty = как задумано, light = плоско/быстро но узнаваемо, medium = посередине.
7. **Выделение текста.** Весь UI по умолчанию `user-select:none` (`body` в `index.css`) — это нативный десктоп-фил,
   нельзя выделить случайный div. Копируемый ТЕКСТ-КОНТЕНТ (описания, био, тела комментов, markdown/новости) опт-инить
   классом `selectable` (наследуется детям); инпуты/`[contenteditable]` уже selectable глобально. Хром — заголовки,
   имена, числа, длительности, бейджи, лейблы, лирику (click-to-seek) — НЕ опт-инить.

## Производительность CSS (КРИТИЧНО)

Это десктоп на WebView (WebKitGTK / WebView2), не браузер. WebView НЕ throttle'ит таймеры/rAF при сворачивании. Каждый
лишний repaint стоит дорого.

### Blur и backdrop-filter
- **`filter: blur()` и `backdrop-filter: blur()`** — самые дорогие CSS-свойства. Blur пересчитывается при КАЖДОМ repaint в той же compositing layer.
- **НИКОГДА** не класть динамический контент (слайдеры, анимации, скролл) в один compositing layer с blur-элементом. Blur-фон и контент ОБЯЗАНЫ быть в разных слоях.
- Blur-элемент: `contain: strict` + `transform: translateZ(0)` — выносит в отдельный GPU layer.
- Контент поверх blur: `isolation: isolate` — создаёт новый stacking context, repaints не каскадируют к blur.
- Пример правильной структуры:
  ```tsx
  <div className="relative">
    {/* GPU-isolated blur background */}
    <div className="absolute inset-0 blur-3xl" style={{ contain: 'strict', transform: 'translateZ(0)' }} />
    {/* Content — repaints here don't recalculate blur */}
    <div className="relative" style={{ isolation: 'isolate' }}>
      <DynamicContent />
    </div>
  </div>
  ```

### Атмосферный слой страницы (свечение / орбы)

Иммерсивные страницы (Search, UserPage, ArtistPage, Discover, AlbumPage) накладывают фон-свечение — дрейфующие орбы (
`mix-blend-screen`, `blur 120–160px`). Контент скроллится внутри `<main>` (`overflow-y-auto`, глобальный `pb-[136px]`
под парящий NowPlayingBar), а плеер парит ПОВЕРХ контента.

- **Атмосферный слой позиционируй `fixed inset-0`, НЕ `absolute inset-0`.** `absolute` привязывает свечение к боксу
  контента: на длинной странице орбы уезжают со скроллом, а низ вьюпорта (за парящим плеером) и боковые края остаются
  тёмными. `fixed` крепит слой к вьюпорту — свечение всегда на весь экран, включая низ и бока.
- Обязательно: `pointer-events-none` + `contain: strict` + `transform: translateZ(0)` (свой GPU-слой). Контент над ним —
  `relative z-10` + `isolation: isolate` (порядок стекинга среди positioned-сиблингов = DOM-order, так что `fixed`-фон
  остаётся позади).
- Распредели орбы так, чтобы хотя бы один светил **снизу** (`-bottom-[…]`), иначе нижняя кромка пустая даже при `fixed`.
- **Вспоминать когда:** делаешь/правишь страницу с фоновой атмосферой и «снизу/по бокам нет свечения» или оно «уезжает
  при скролле». Образец — `components/search/Atmosphere.tsx`, он уже `fixed`.

### Transitions и анимации

- **НИКОГДА** не анимировать `font-size`, `width`, `height`, `padding`, `margin` — это layout properties, вызывают
  reflow всего поддерева.
- Для визуального увеличения текста — `transform: scale()`, не `font-size`. Scale — composite-only, GPU.
- Безопасные для анимации: `transform`, `opacity`, `color`, `background-color`.
- `will-change: transform` — на элементах с частыми style changes (слайдеры, progress bars). Не злоупотреблять: каждый
  `will-change` — отдельный GPU layer и память.

### DOM-обновления

- **querySelectorAll** — дорого. Один раз на mount, кеш в `useRef`. Не в циклах/таймерах.
- **scrollTo({ behavior: 'smooth' })** — запускает CSS-анимацию скролла. Не чаще раза в 200ms.

## Производительность JS

### Таймеры и циклы обновления

- **requestAnimationFrame** — 60 вызовов/сек. Использовать только когда нужна синхронизация с vsync (drag, жесты). Для
  progress bars достаточно `setInterval(100)` (~10fps).
- **Частота обновления = скорости изменения данных.** Прогресс-бар: 10–30fps. Синхронизированная лирика: 5fps.
  MediaSession sync: раз в 5 сек.
- **Visibility API** — при `document.visibilityState === 'hidden'` полностью останавливать UI-обновления (
  setInterval/rAF). Оставлять только фоновые задачи (MediaSession sync). WebView НЕ замедляет таймеры автоматически.

### Аудио engine (lib/audio.ts)

- Сам декод и воспроизведение живут в Rust (`audio/engine.rs`). Frontend держит ровно две переменные — `cachedTime` /
  `cachedDuration` — и обновляет их по событию `audio:tick` от Rust.
- `subscribe()` + `notify()` — паттерн для `useSyncExternalStore`. `notify()` вызывается из listener'а `audio:tick`, НЕ
  в rAF.
- Listeners читают кеш, НЕ зовут лишних `invoke('audio_get_position')`. `invoke` на каждый кадр — гарантированный тормоз
  через JS↔Rust bridge.
- При `visibilitychange: hidden` тяжёлые UI-подписки тушатся; MediaSession и Discord Presence продолжают идти от событий
  Rust.
- Команды от media-keys / системных контролов приходят как `media:play|pause|toggle|next|prev|seek|seek-relative`. Не
  дублировать обработку в JS.

### Общие правила

- **Не подписываться на audio subscribe из компонентов без необходимости.** Если данные обновляются редко (лирика,
  waveform), завести свой `setInterval` с подходящей частотой.
- **Partial DOM updates.** Из 100 элементов изменился один — обновлять только его.
- **Кешировать DOM-ссылки.** `querySelectorAll` → `useRef<HTMLElement[]>`, обновлять при mount/unmount.
- **Сначала думать о цене решения.** Перед добавлением логики оценивать цену по re-render, layout, paint, GC, bridge
  JS↔Rust, I/O и памяти. Если можно убрать архитектурно — убирать, а не маскировать `memo`.

## Поиск по настройкам

Индекс собирается сам: `scripts/settings-index.mjs` идёт от `components/settings/registry.tsx` по импортам и берёт
каждый `<Card>`, `<Row>` и любой элемент с `data-ui="settings-row"`. Vite отдаёт его как `virtual:settings-index`.
Движок — `lib/settings-search/`, UI — `components/settings/search/`.

**Новая настройка:**

1. Сверстать через `<Row title={t('ключ')} desc={t('ключ')}>` внутри `<Card>`. Свой блок вместо `Row` — повесить
   `data-ui="settings-row"` на его корень; заголовком станет первый текст внутри.
2. Дописать фразы «как это назвал бы человек» в `src/i18n/search/{ru,en}.json` под id настройки (id = ключ заголовка),
   минимум 5 на язык: синонимы, симптомы, сленг, английский термин. Заголовок и описание не повторять.
   `tr`, `ko`, `pt` — желательно.
3. `node scripts/settings-index.mjs` — показать, что попало в индекс и нет ли строк в `problems`.
4. `node --experimental-strip-types --test tests/settings-search.test.ts` — покрытие фразами и замер на
   `tests/settings-search/{queries,holdout}.json` (топ-3 не ниже 95%). Запросы под результат не править.

- Заголовок только из `t('…')` с литеральным ключом, иначе настройка попадёт в `problems`.
- Карточка-состояние (ошибка, «недоступно»), которую искать не нужно, — в `HIDDEN` в `scripts/settings-index.mjs`.
- Удалил или переименовал ключ заголовка — убрать старый id из всех пяти файлов фраз, тест ловит лишние.
- Переход ищет цель по тексту заголовка в DOM: не оборачивать заголовок строки в лишний текст.
- Функции вне настроек (эквалайзер, эффекты, скорость, окно шорткатов) — указатели в `lib/settings-search/pointers.ts`; ищутся наравне с настройками, открывают саму функцию.
- Новый указатель: запись в `pointers.ts` (`sound` = раздел окна звука, `trigger` = `data-ui` кнопки в плеере, без них — открытие в `components/settings/search/pointers.tsx`), иконка там же, фразы в пяти `src/i18n/search/*.json`. Кнопки нет на экране (узкое окно) — указатель в выдаче не показывается.

## Проверки

- `node scripts/settings-index.mjs` и `tests/settings-search.test.ts` — после правок в настройках
- `npx tsc --noEmit` — типы React/TS
- `cargo check` (в `src-tauri/`) — компиляция Rust
- `pnpm check` (или `npx biome check`) — линтинг + форматирование (Biome в режиме `--write`)