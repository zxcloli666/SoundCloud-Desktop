use crate::common;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use scd_paint::{
    Color, ColorRef, ColorResolver, ColorRole, InteractionState, Layer, LayerKind, Paint,
    PaintError, Palette, Rect, Scene, TextLayer,
};

struct PanickingResolver;

impl ColorResolver for PanickingResolver {
    fn resolve(&self, _role: &ColorRole) -> Color {
        panic!("intentional render panic");
    }
}

#[test]
fn panic_isolation_and_recovery() {
    let mut renderer = common::bundled_renderer();
    let counter = Arc::new(AtomicUsize::new(0));
    let worker_counter = Arc::clone(&counter);
    let handle = std::thread::spawn(move || {
        for _ in 0..20 {
            worker_counter.fetch_add(1, Ordering::Relaxed);
            std::thread::sleep(Duration::from_millis(2));
        }
    });

    let mut scene = Scene::new(160.0, 80.0, 2.0);
    scene.layers.push(Layer::new(
        "role-box",
        LayerKind::Rect {
            rect: Rect::new(8.0, 8.0, 144.0, 64.0),
            fill: Paint::solid(ColorRef::role(ColorRole::Accent)),
            border: None,
        },
    ));
    scene.layers.push(Layer::new(
        "label",
        LayerKind::Text(TextLayer::new(
            "Alive",
            Rect::new(16.0, 24.0, 120.0, 32.0),
            16.0,
            Color::WHITE,
        )),
    ));

    let err = renderer
        .render_with_resolver(
            &scene,
            &PanickingResolver,
            Duration::ZERO,
            &InteractionState::default(),
        )
        .unwrap_err();
    assert!(matches!(err, PaintError::RenderPanic(ref msg) if msg.contains("intentional")));

    handle.join().expect("sibling thread stayed alive");
    assert_eq!(counter.load(Ordering::Relaxed), 20);

    let ok = renderer
        .render(
            &scene,
            &Palette::default(),
            Duration::ZERO,
            &InteractionState::default(),
        )
        .unwrap();
    assert!(ok.changed);
    assert!(!renderer.encode_png().unwrap().is_empty());
}
