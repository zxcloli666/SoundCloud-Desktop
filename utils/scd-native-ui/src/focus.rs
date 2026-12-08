use scd_paint::{Border, CornerRadii, Layer, LayerId, LayerKind, Paint, Rect, Scene};
use scd_surface::KeyCode;

use crate::theme::ThemeTokens;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FocusGroup {
    Single(LayerId),
    Row(Vec<LayerId>),
}

impl FocusGroup {
    pub fn items(&self) -> &[LayerId] {
        match self {
            Self::Single(id) => std::slice::from_ref(id),
            Self::Row(items) => items.as_slice(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FocusOutcome {
    None,
    Moved(LayerId),
    Activate(LayerId),
    Escape,
}

#[derive(Debug, Clone, Default)]
pub struct FocusState {
    focused: Option<LayerId>,
    keyboard_visible: bool,
}

impl FocusState {
    pub fn focused(&self) -> Option<&LayerId> {
        self.focused.as_ref()
    }

    pub fn is_keyboard_visible(&self) -> bool {
        self.keyboard_visible
    }

    pub fn set_focused(&mut self, id: Option<LayerId>, keyboard_visible: bool) -> bool {
        let changed = self.focused != id || self.keyboard_visible != keyboard_visible;
        self.focused = id;
        self.keyboard_visible = keyboard_visible;
        changed
    }

    pub fn clear(&mut self) -> bool {
        self.set_focused(None, false)
    }

    pub fn clear_visible_ring(&mut self) -> bool {
        if self.keyboard_visible {
            self.keyboard_visible = false;
            true
        } else {
            false
        }
    }

    pub fn prune(&mut self, groups: &[FocusGroup]) {
        let Some(ref cur) = self.focused else {
            return;
        };
        let exists = groups.iter().any(|g| g.items().contains(cur));
        if !exists {
            self.focused = None;
            self.keyboard_visible = false;
        }
    }

    pub fn handle_key(&mut self, key: KeyCode, shift: bool, groups: &[FocusGroup]) -> FocusOutcome {
        if key == KeyCode::Escape {
            return FocusOutcome::Escape;
        }
        let non_empty: Vec<&[LayerId]> = groups
            .iter()
            .map(FocusGroup::items)
            .filter(|items| !items.is_empty())
            .collect();
        if non_empty.is_empty() {
            return FocusOutcome::None;
        }

        match key {
            KeyCode::Enter | KeyCode::Space => {
                if let Some(id) = self.focused.clone() {
                    return FocusOutcome::Activate(id);
                }
                FocusOutcome::None
            }
            KeyCode::Tab => {
                let flat: Vec<&LayerId> = non_empty.iter().flat_map(|g| g.iter()).collect();
                let next = match self
                    .focused
                    .as_ref()
                    .and_then(|c| flat.iter().position(|x| *x == c))
                {
                    Some(idx) if shift => {
                        if idx == 0 {
                            flat.len() - 1
                        } else {
                            idx - 1
                        }
                    }
                    Some(idx) => (idx + 1) % flat.len(),
                    None if shift => flat.len() - 1,
                    None => 0,
                };
                let target = flat[next].clone();
                self.set_focused(Some(target.clone()), true);
                FocusOutcome::Moved(target)
            }
            KeyCode::ArrowDown | KeyCode::ArrowUp => {
                let down = key == KeyCode::ArrowDown;
                let cur_pos = self.focused.as_ref().and_then(|c| find_pos(&non_empty, c));
                let next_group = match cur_pos {
                    Some((gi, _)) if down => (gi + 1) % non_empty.len(),
                    Some((gi, _)) => {
                        if gi == 0 {
                            non_empty.len() - 1
                        } else {
                            gi - 1
                        }
                    }
                    None if down => 0,
                    None => non_empty.len() - 1,
                };
                let target = non_empty[next_group][0].clone();
                self.set_focused(Some(target.clone()), true);
                FocusOutcome::Moved(target)
            }
            KeyCode::ArrowLeft | KeyCode::ArrowRight => {
                let right = key == KeyCode::ArrowRight;
                let Some((gi, ii)) = self.focused.as_ref().and_then(|c| find_pos(&non_empty, c))
                else {
                    let target = non_empty[0][0].clone();
                    self.set_focused(Some(target.clone()), true);
                    return FocusOutcome::Moved(target);
                };
                let group = non_empty[gi];
                if group.len() <= 1 {
                    return FocusOutcome::None;
                }
                let next_ii = if right {
                    (ii + 1) % group.len()
                } else if ii == 0 {
                    group.len() - 1
                } else {
                    ii - 1
                };
                let target = group[next_ii].clone();
                self.set_focused(Some(target.clone()), true);
                FocusOutcome::Moved(target)
            }
            _ => FocusOutcome::None,
        }
    }
}

fn find_pos(groups: &[&[LayerId]], target: &LayerId) -> Option<(usize, usize)> {
    for (gi, group) in groups.iter().enumerate() {
        if let Some(ii) = group.iter().position(|id| id == target) {
            return Some((gi, ii));
        }
    }
    None
}

pub fn push_focus_ring(
    scene: &mut Scene,
    id: impl Into<String>,
    rect: Rect,
    radius: f32,
    tokens: &ThemeTokens,
) {
    push_focus_ring_color(
        scene,
        format!("{}-focus-ring", id.into()),
        rect,
        radius,
        1.0,
        tokens.focus_ring,
    );
}

pub fn push_focus_ring_color(
    scene: &mut Scene,
    layer_id: impl Into<LayerId>,
    rect: Rect,
    radius: f32,
    pad: f32,
    color: scd_paint::Color,
) {
    let ring = Rect::new(
        rect.x - pad,
        rect.y - pad,
        rect.width + pad * 2.0,
        rect.height + pad * 2.0,
    );
    scene.layers.push(Layer::new(
        layer_id,
        LayerKind::RoundedRect {
            rect: ring,
            radii: CornerRadii::uniform(radius + pad),
            fill: Paint::None,
            border: Some(Border::solid(2.0, color)),
        },
    ));
}
