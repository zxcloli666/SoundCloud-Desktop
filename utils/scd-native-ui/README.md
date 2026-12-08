# scd-native-ui

Small reusable widget kit on top of `scd-paint`, shared across native desktop surfaces (tray menu, mini-player, dialogs).

## Modules
- `theme` — `ThemeTokens` derived from `scd-themes` `LookSlice` and `FontSlice` (dark and light schemes, custom accents, live theme switches, default look).
- `fonts` — `FontLoader` loading `.ttf`, `.otf`, `.woff`, and `.woff2` (decoded via `wuff`) from active theme assets, custom user fonts, and bundled UI fonts.
- `images` — `CoverLoader` fetching remote artwork through `sc-net`'s existing `ImageCache` (no new cache dir) or local paths, downscaling with Lanczos3 to the exact drawn pixel size, and evicting stale entries from `scd-paint::ImageCache`.
- `i18n` — `sc-i18n` label lookup and locale-aware duration, countdown, and short date formatting across all 7 locales.
- `icons` — crisp 24x24 Lucide SVG icons registered once into `scd-paint::ImageCache`.
- `focus` — keyboard focus navigation (`ArrowUp`/`Down`/`Left`/`Right`, `Tab`/`Shift+Tab`, `Enter`/`Space`, `Escape`) and visible focus rings.
- `widgets` — rows, chip rows, icon buttons, pill buttons, round play buttons, small action buttons, badges, progress bars, metric rows, seek bars with physical-pixel quantization, segmented controls, and separators with AccessKit roles and names.
- `dialog` — shared dialog palette, window backdrop/rim/chrome, tone buttons, checkbox rows, inline checkboxes, text helpers, and styled progress bars used by `scd-installer-windows` and `scd-first-run`.
