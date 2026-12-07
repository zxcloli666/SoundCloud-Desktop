use std::time::Duration;

use scd_paint::{
    AccessibilityInfo, AccessibilityRole, Color, InteractionState, Layer, LayerId, LayerKind,
    Paint, Rect, Scene,
};
use scd_surface::a11y::layer_node_id;
use scd_surface::{PointerButton, SurfaceInput, apply_input_to_scene};

#[test]
fn input_routing_hover_press_click_and_leave() {
    let mut scene = Scene::new(200.0, 100.0, 2.0);
    scene.layers.push(
        Layer::new(
            "ok-btn",
            LayerKind::Rect {
                rect: Rect::new(20.0, 20.0, 80.0, 40.0),
                fill: Paint::solid(Color::WHITE),
                border: None,
            },
        )
        .with_interactive(AccessibilityInfo::new(AccessibilityRole::Button, "OK")),
    );

    let mut state = InteractionState::default();
    let m1 = apply_input_to_scene(
        &scene,
        Duration::ZERO,
        &mut state,
        &SurfaceInput::PointerMove { x: 40.0, y: 35.0 },
    );
    assert!(m1.state_changed);
    assert_eq!(state.hovered, Some(LayerId::from("ok-btn")));

    let d1 = apply_input_to_scene(
        &scene,
        Duration::ZERO,
        &mut state,
        &SurfaceInput::PointerDown {
            x: 40.0,
            y: 35.0,
            button: PointerButton::Left,
        },
    );
    assert!(d1.state_changed);
    assert_eq!(state.pressed, Some(LayerId::from("ok-btn")));

    let u1 = apply_input_to_scene(
        &scene,
        Duration::ZERO,
        &mut state,
        &SurfaceInput::PointerUp {
            x: 45.0,
            y: 38.0,
            button: PointerButton::Left,
        },
    );
    assert_eq!(u1.clicked, Some(LayerId::from("ok-btn")));
    assert_eq!(state.pressed, None);

    let w1 = apply_input_to_scene(
        &scene,
        Duration::ZERO,
        &mut state,
        &SurfaceInput::Wheel {
            x: 40.0,
            y: 35.0,
            delta_x: 0.0,
            delta_y: -12.0,
        },
    );
    assert_eq!(w1.wheel_target, Some((LayerId::from("ok-btn"), 0.0, -12.0)));

    let l1 = apply_input_to_scene(
        &scene,
        Duration::ZERO,
        &mut state,
        &SurfaceInput::PointerLeave,
    );
    assert!(l1.state_changed);
    assert_eq!(state.hovered, None);
}

#[test]
fn accessibility_node_ids_are_stable_and_nonzero() {
    let a = layer_node_id(&LayerId::from("play-btn"));
    let b = layer_node_id(&LayerId::from("play-btn"));
    let c = layer_node_id(&LayerId::from("next-btn"));
    assert_eq!(a, b);
    assert_ne!(a, c);
    assert_ne!(a.0, 0);
}
