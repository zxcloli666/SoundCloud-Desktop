# Profile written by SoundCloud Desktop 9.1.0

Release asset: `soundcloud-desktop_9.1.0_amd64.deb` of release 9.1.0.
Runner: GitHub `ubuntu-24.04` x64, Xvfb, a fresh `HOME`, the app driven through `tauri-driver` and WebKitWebDriver with real clicks and typing. A tray watcher on the session bus made the tray available.

Path: Login screen, "Continue without signing in", then Settings, the sidebar and the title bar search. The window was closed with its close button (close action set to quit). Every value below was read back from the files the app wrote.

Files are the ones the app wrote, unedited. Webview data, logs, images, caches and the instance lock are dropped.

Values set (default in brackets where it matters):

- `sc-app-status.json`: offlineBypass true
- `sc-search-history.json`: "daft punk", then "lofi beats"
- `autostart.json`: startMinimized false (Launch at login switched on first)
- `render_mode.json`: softwareRendering true
- `sc-settings.json`, General: startupPage search, closeAction quit, showErrorToasts false, blockedKeywords nightcore and slowed, globalHotkeysEnabled true, language ru
- `sc-settings.json`, Appearance: scheme white, themePreset forest (accentColor #22c55e, bgPrimary #050e08), interfaceFont manrope, coverTint and coverAccent true, miniPlayerSolid true, perfMode light, appIcon mono, uiScale 120, sidebarCollapsed true
- `sc-settings.json`, Audio: normalizeVolume false (default true), skipSilence true, crossfadeSec 7, crossfadeCurve linear, autoplay false, skipStuckAfterSec 30, searchPlayback similar, hoverPreviewDuringPlayback true, lyricsHighlight line, lyricsVisualizer true
- `sc-settings.json`, Advanced: audioCacheLimitMB -1, customCssEnabled false, customCss typed in the editor, discordRpcEnabled false
- `sc-settings.json`, About: sendErrorReports false

Search preferences were not set: the offline shell has no search page.
