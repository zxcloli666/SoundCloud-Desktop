use std::time::Duration;

use scd_paint::{InteractionState, LayerId, Point, Scene};
use tao::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use tao::keyboard::{Key, KeyCode as TaoKey};

use crate::types::{KeyCode, Modifiers, PointerButton, SurfaceInput, WindowMode};

#[derive(Debug, Clone, Default)]
pub struct InputTracker {
    cursor: Point,
    modifiers: Modifiers,
}

impl InputTracker {
    pub fn translate(
        &mut self,
        event: &WindowEvent<'_>,
        scale_factor: f64,
        mode: WindowMode,
    ) -> Option<SurfaceInput> {
        let inv = if scale_factor > 0.0 {
            1.0 / scale_factor as f32
        } else {
            1.0
        };
        match event {
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor = Point::new(position.x as f32 * inv, position.y as f32 * inv);
                Some(SurfaceInput::PointerMove {
                    x: self.cursor.x,
                    y: self.cursor.y,
                })
            }
            WindowEvent::CursorLeft { .. } => Some(SurfaceInput::PointerLeave),
            WindowEvent::MouseInput { state, button, .. } => {
                let btn = map_button(*button);
                match state {
                    ElementState::Pressed => Some(SurfaceInput::PointerDown {
                        x: self.cursor.x,
                        y: self.cursor.y,
                        button: btn,
                    }),
                    ElementState::Released => Some(SurfaceInput::PointerUp {
                        x: self.cursor.x,
                        y: self.cursor.y,
                        button: btn,
                    }),
                    _ => None,
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let (dx, dy) = match *delta {
                    MouseScrollDelta::LineDelta(x, y) => (x * 24.0, y * 24.0),
                    MouseScrollDelta::PixelDelta(pos) => (pos.x as f32 * inv, pos.y as f32 * inv),
                    _ => (0.0, 0.0),
                };
                Some(SurfaceInput::Wheel {
                    x: self.cursor.x,
                    y: self.cursor.y,
                    delta_x: dx,
                    delta_y: dy,
                })
            }
            WindowEvent::ModifiersChanged(mods) => {
                self.modifiers = Modifiers {
                    shift: mods.shift_key(),
                    ctrl: mods.control_key(),
                    alt: mods.alt_key(),
                    meta: mods.super_key(),
                };
                None
            }
            WindowEvent::KeyboardInput { event: key_ev, .. } => {
                if mode != WindowMode::Normal {
                    return None;
                }
                let code = map_key(&key_ev.logical_key, key_ev.physical_key);
                match key_ev.state {
                    ElementState::Pressed => Some(SurfaceInput::KeyDown {
                        key: code,
                        text: key_ev.text.map(|s| s.to_string()),
                        modifiers: self.modifiers,
                    }),
                    ElementState::Released => Some(SurfaceInput::KeyUp {
                        key: code,
                        modifiers: self.modifiers,
                    }),
                    _ => None,
                }
            }
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                Some(SurfaceInput::ScaleChanged {
                    scale: *scale_factor,
                })
            }
            WindowEvent::Resized(size) => Some(SurfaceInput::Resized {
                width: size.width,
                height: size.height,
            }),
            WindowEvent::Focused(focused) => Some(SurfaceInput::Focused(*focused)),
            WindowEvent::CloseRequested => Some(SurfaceInput::CloseRequested),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SceneInputOutcome {
    pub clicked: Option<LayerId>,
    pub wheel_target: Option<(LayerId, f32, f32)>,
    pub state_changed: bool,
}

pub fn apply_input_to_scene(
    scene: &Scene,
    now: Duration,
    state: &mut InteractionState,
    input: &SurfaceInput,
) -> SceneInputOutcome {
    let mut outcome = SceneInputOutcome {
        clicked: None,
        wheel_target: None,
        state_changed: false,
    };
    match *input {
        SurfaceInput::PointerMove { x, y } => {
            let hit = scene.hit_test(Point::new(x, y), now, state);
            if state.hovered != hit {
                state.hovered = hit;
                outcome.state_changed = true;
            }
        }
        SurfaceInput::PointerLeave => {
            if state.hovered.is_some() || state.pressed.is_some() {
                state.hovered = None;
                state.pressed = None;
                outcome.state_changed = true;
            }
        }
        SurfaceInput::PointerDown {
            x,
            y,
            button: PointerButton::Left,
        } => {
            let hit = scene.hit_test(Point::new(x, y), now, state);
            if state.hovered != hit || state.pressed != hit {
                state.hovered = hit.clone();
                state.pressed = hit;
                outcome.state_changed = true;
            }
        }
        SurfaceInput::PointerUp {
            x,
            y,
            button: PointerButton::Left,
        } => {
            let hit = scene.hit_test(Point::new(x, y), now, state);
            let prev = state.pressed.take();
            if prev.is_some() {
                outcome.state_changed = true;
            }
            if prev.is_some() && prev == hit {
                outcome.clicked = hit.clone();
            }
            if state.hovered != hit {
                state.hovered = hit;
                outcome.state_changed = true;
            }
        }
        SurfaceInput::Wheel {
            x,
            y,
            delta_x,
            delta_y,
        } => {
            if let Some(id) = scene.hit_test(Point::new(x, y), now, state) {
                outcome.wheel_target = Some((id, delta_x, delta_y));
            }
        }
        _ => {}
    }
    outcome
}

fn map_button(button: MouseButton) -> PointerButton {
    match button {
        MouseButton::Left => PointerButton::Left,
        MouseButton::Right => PointerButton::Right,
        MouseButton::Middle => PointerButton::Middle,
        MouseButton::Other(n) => PointerButton::Other(n),
        _ => PointerButton::Other(0),
    }
}

fn map_key(logical: &Key<'_>, physical: TaoKey) -> KeyCode {
    match logical {
        Key::Character(s) if s.chars().count() == 1 => {
            KeyCode::Char(s.chars().next().unwrap().to_ascii_lowercase())
        }
        Key::Escape => KeyCode::Escape,
        Key::Enter => KeyCode::Enter,
        Key::Space => KeyCode::Space,
        Key::Tab => KeyCode::Tab,
        Key::Backspace => KeyCode::Backspace,
        Key::ArrowUp => KeyCode::ArrowUp,
        Key::ArrowDown => KeyCode::ArrowDown,
        Key::ArrowLeft => KeyCode::ArrowLeft,
        Key::ArrowRight => KeyCode::ArrowRight,
        _ => match physical {
            TaoKey::Escape => KeyCode::Escape,
            TaoKey::Enter => KeyCode::Enter,
            TaoKey::Space => KeyCode::Space,
            TaoKey::Tab => KeyCode::Tab,
            TaoKey::Backspace => KeyCode::Backspace,
            TaoKey::Digit1 => KeyCode::Char('1'),
            TaoKey::Digit2 => KeyCode::Char('2'),
            TaoKey::Digit3 => KeyCode::Char('3'),
            TaoKey::KeyA => KeyCode::Char('a'),
            TaoKey::KeyP => KeyCode::Char('p'),
            TaoKey::KeyQ => KeyCode::Char('q'),
            _ => KeyCode::Unknown,
        },
    }
}
