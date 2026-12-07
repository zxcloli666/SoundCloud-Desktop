# scd-paint

CPU 2D scene renderer for the native mini-player, tray menu, dialogs, installers, and theme preview PNG exports. Has no windowing or OS calls and builds and tests identically on macOS, Linux, and Windows.

## Wire it

- Needs: no workspace crates (`tiny-skia`, `resvg`/`usvg`, `cosmic-text` with `swash` and `fontdb`, `image`, `lru`).
- Entry point: `Renderer::new()` (system fonts) or `Renderer::without_system_fonts()` (deterministic bundled fonts). Call `render(&scene, &palette, now, &interaction)` to produce a premultiplied RGBA8 pixmap and `RenderReport { changed, damage, next_deadline, width, height }`, or `render_to_png(...)` for PNG bytes.
- Panics inside rendering are caught at the render boundary (`catch_unwind`) and returned as `PaintError::RenderPanic`, keeping the host process and audio threads alive (`[profile.release] panic = "unwind"`).

```rust
let mut renderer = scd_paint::Renderer::new();
let report = renderer.render(&scene, &palette, now, &interaction)?;
if report.changed {
    let png = renderer.encode_png()?;
}
```

## Owns

- Scene tree with stable `LayerId`: `Rect`, `RoundedRect` (per-corner radii), `Ellipse`, `Path`, `Text`, `Image`, `Svg`, `Group`.
- Paints and effects: hex (`#rgb`, `#rrggbb`, `#rrggbbaa`) and caller-resolved `ColorRole`, linear/radial gradients, image fills, solid/dashed borders, drop shadows, glows, Gaussian backdrop blur and layer blur, opacity, 2D transforms, rect/rounded-rect/path clips.
- Text shaping and fallback via `cosmic-text` + `swash` (Latin, Cyrillic, CJK, color emoji), custom font loading, weights, letter spacing, single-line and multi-line ellipsis.
- Caller-keyed `ImageCache` with PNG/JPEG/WebP decode, Lanczos3 downscaling, and `resvg`/`usvg` SVG rasterization with optional tinting.
- Keyframe animations with cubic-bezier easing, `Scene::next_deadline` scheduling (`None` when idle), dirty/damage tracking (0 renders when unchanged), hit testing with hover/pressed overrides, and `AccessibilityNode` extraction.

## Platforms

Platform-neutral Rust library (macOS, Windows, Linux).

## Test

```sh
cargo test -p scd-paint
```
