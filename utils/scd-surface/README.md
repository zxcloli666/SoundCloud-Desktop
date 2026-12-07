# scd-surface

OS window and per-pixel alpha pixmap presentation layer for `scd-paint` running on a `tao` event loop. Handles transparent shaped windows, native backdrop materials, normal and non-activating always-on-top modes, runtime click-through, DPI and multi-monitor metadata, pointer/key routing into `scd-paint::Scene`, and screen reader trees via AccessKit.

## Wire it

- Needs: `scd-paint`, `tao`, `accesskit` (plus platform adapters `accesskit_macos`, `accesskit_windows`, `accesskit_unix`).
- Create a `tao::event_loop::EventLoopBuilder::<SurfaceEvent>::with_user_event().build()`, build a `SurfaceWindow::new(&event_loop, proxy, config)`, translate `WindowEvent`s via `translate_window_event`, apply to a scene with `apply_input_to_scene`, and present frames with `present_renderer(&renderer, report.damage)`.

```rust
let mut surface = SurfaceWindow::new(&event_loop, proxy, SurfaceConfig::default())?;
let report = renderer.render(&scene, &palette, now, &state)?;
if report.changed {
    surface.present_renderer(&renderer, report.damage)?;
    surface.update_accessibility(&scene.accessibility_list(now, &state));
}
```

## Platforms

- macOS: `CALayer` premultiplied RGBA `CGImage` presentation, `NSVisualEffectView` vibrancy behind the drawing layer, `NSPanel` (`NonactivatingPanel`, `NSFloatingWindowLevel`, `CanJoinAllSpaces | FullScreenAuxiliary`) for on-top no-focus, `setIgnoresMouseEvents` for click-through, `accesskit_macos::SubclassingAdapter`.
- Windows: DirectComposition (`IDCompositionDevice` + `CreateSwapChainForComposition` with `DXGI_ALPHA_MODE_PREMULTIPLIED`) with `UpdateLayeredWindow` fallback, Win11 `DWMWA_SYSTEMBACKDROP_TYPE` acrylic/mica, `WS_EX_NOACTIVATE | WS_EX_TOPMOST | WS_EX_TOOLWINDOW` + `WM_MOUSEACTIVATE` -> `MA_NOACTIVATE` for on-top no-focus, `WS_EX_TRANSPARENT` + `WM_NCHITTEST` -> `HTTRANSPARENT` for click-through, `accesskit_windows::SubclassingAdapter`.
- Linux: X11 32-bit ARGB `PutImage` + `_NET_WM_STATE_ABOVE` + `WM_HINTS` input=0 + `XShape` input click-through + `_KDE_NET_WM_BLUR_BEHIND_REGION`; Wayland `wl_shm` `Argb8888` + `zwlr_layer_shell_v1` overlay (`KeyboardInteractivity::None`) on KDE/wlroots + `org_kde_kwin_blur_manager` + empty `wl_region` input click-through; GNOME Wayland reports `on_top_no_focus = false` and returns `SurfaceError::UnsupportedMode` instead of faking it; `accesskit_unix::Adapter`.

## Test

```sh
cargo test -p scd-surface
cargo run --release -p scd-surface --example demo
```
