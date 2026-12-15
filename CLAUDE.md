# Desktop - десктопные приложения (win/mac/linux)

Рабочее дерево приложения: `ui/`, `host/`, `shell/native/`, `installer/`, `utils/`, `assets/`, `themes/`.

```
Desktop/
  ui/            React 19 + Vite + TypeScript UI (HTTP + WebSocket к host/)
  host/          сборка sc-app + desktop-крейты + scd-http + scd-host-dev
  shell/native/  нативная оболочка tao + wry (бинарник soundcloud-desktop)
  installer/
    package/     scd-package (упаковка macOS .app/DMG, Linux deb/rpm/AppImage, Windows setup/MSI, minisign, latest.json)
    windows/     scd-installer-windows (soundcloud-setup, soundcloud-uninstall; payload из SCD_SETUP_PAYLOAD_DIR)
    linux/       AppStream metainfo (com.soundcloud.desktop.metainfo.xml) и PNG-скриншоты
  utils/         десктопные Rust-крейты scd-* и voice/
  assets/        общие иконки и ресурсы (assets/icons/)
  themes/        каталог тем и валидатор (через scd-themes-validate)
  docs/          документация
  scripts/       скрипты CI и разработки
```

## Видео к трекам

- На экране один `<video>` на всё приложение: плеер, Моменты и любые другие места переносят его, второй не создают.
- Видео подгоняется к аудио, никогда наоборот. Звук не ждёт, не тормозит и не перематывается из-за видео: мы музыкальное приложение в первую очередь.

## Фон и видимость

- Каждая новая `ui_*` проекция в `host/src/` должна идти через `ui_gate::run_projection(store, app.watch_drawing(), ...)` (или снимать подписку с `bus` при `!drawing` и один раз пересобирать слайсы на `false -> true`, без публикации равных значений).
- В `ui/` не использовать голые циклы `requestAnimationFrame` и `setInterval`: брать `useVisibleRaf` / `startVisibleRaf` и `useVisibleInterval` / `startVisibleInterval` из `core` (`core/visibility.ts`).
- Чисто рисовальные RPC (`waveform.bars`, `video.report` и аналогичные) запускать только при `usePageVisible()` / `isPageVisible()`.
- Не путать `window.state` (главное окно: фокус, прочтения, рефетч) с `App::drawing()` (есть ли хоть одна видимая поверхность: главное окно, мини-плеер, меню трея или оверлей).

## CSS

- Пиши только `backdrop-filter`, без пары `-webkit-backdrop-filter`: префикс добавляет сборка. Если пара стоит в исходнике, LightningCSS выкидывает стандартное свойство, и в Chromium (WebView2, Brave) пропадает размытие. `pnpm check` падает на такой паре.

## Mobile sync

- Клиентский синк заблокированных мобильных действий (начиная с `like_track`) реализован в `utils/scd-mobile-sync`, подключен в `host/src/mobile_sync.rs` и `shell/native/src/lib.rs`, UI в `ui/src/sync/MobileSyncBanner.tsx` и `ui/src/sync/SyncStatusRow.tsx`.
- В релизные сборки вшивается публичный ключ из GitHub secret `MOBILE_SYNC_BUNDLE_KEYS` (`kid:base64_pubkey,...`), в dev его можно переопределить через переменную окружения `MOBILE_SYNC_BUNDLE_KEYS`.
- Исходник Lua-скрипта, списки хостов и автоматическая подпись при сборке Docker-образа живут в `Backend/api/mobile-sync/` (детали в `utils/scd-mobile-sync/README.md` и `Backend/api/mobile-sync/README.md`).
- Домены, URL и имена cookies в Rust не хардкодятся, значения cookies в Lua и логи никогда не попадают.

