use std::time::Duration;

use scd_native_ui::{FocusGroup, FocusOutcome, FocusState, seek_ratio_from_x};
use scd_paint::{InteractionState, LayerId, Rect, Scene};
use scd_surface::{A11yAction, KeyCode, PointerButton, SurfaceInput, apply_input_to_scene};

use crate::menu::MenuQuality;
use crate::native_menu::actions::{MenuActivityKind, NativeMenuAction, NativeMenuModel};
use crate::native_menu::layout::MenuGeometry;

#[derive(Debug, Default)]
pub struct NativeMenuController {
    interaction: InteractionState,
    focus: FocusState,
    dragging_seek: bool,
    seek_rail: Option<Rect>,
    focus_groups: Vec<FocusGroup>,
}

impl NativeMenuController {
    pub fn interaction(&self) -> &InteractionState {
        &self.interaction
    }

    pub fn focused(&self) -> Option<&LayerId> {
        self.focus.focused()
    }

    pub fn focus_visible(&self) -> bool {
        self.focus.is_keyboard_visible()
    }

    pub fn reset_on_hide(&mut self) {
        self.interaction = InteractionState::default();
        self.focus.clear();
        self.dragging_seek = false;
    }

    pub fn sync_geometry(&mut self, geom: &MenuGeometry) {
        self.seek_rail = geom.seek_rail;
        self.focus_groups = geom.focus_groups.clone();
        self.focus.prune(&self.focus_groups);
    }

    pub fn handle_input(
        &mut self,
        scene: &Scene,
        model: &NativeMenuModel,
        input: &SurfaceInput,
    ) -> (bool, Option<NativeMenuAction>) {
        match input {
            SurfaceInput::PointerDown {
                x,
                button: PointerButton::Left,
                ..
            } => {
                let mut changed = self.focus.clear_visible_ring();
                let out = apply_input_to_scene(scene, Duration::ZERO, &mut self.interaction, input);
                changed |= out.state_changed;
                if self.interaction.pressed.as_ref().map(LayerId::as_str) == Some("np-seek-hit")
                    && let Some(action) = self.seek_at_x(model, *x)
                {
                    self.dragging_seek = true;
                    return (true, Some(action));
                }
                (changed, None)
            }
            SurfaceInput::PointerMove { x, .. } => {
                let out = apply_input_to_scene(scene, Duration::ZERO, &mut self.interaction, input);
                if self.dragging_seek
                    && let Some(action) = self.seek_at_x(model, *x)
                {
                    return (true, Some(action));
                }
                (out.state_changed, None)
            }
            SurfaceInput::PointerUp {
                button: PointerButton::Left,
                ..
            } => {
                let was_dragging = std::mem::take(&mut self.dragging_seek);
                let out = apply_input_to_scene(scene, Duration::ZERO, &mut self.interaction, input);
                if was_dragging {
                    return (out.state_changed, None);
                }
                let action = out
                    .clicked
                    .as_ref()
                    .and_then(|id| action_for_layer_id(id.as_str(), model));
                (out.state_changed, action)
            }
            SurfaceInput::PointerLeave => {
                self.dragging_seek = false;
                let out = apply_input_to_scene(scene, Duration::ZERO, &mut self.interaction, input);
                (out.state_changed, None)
            }
            SurfaceInput::Focused(false) => {
                self.reset_on_hide();
                (true, Some(NativeMenuAction::Hide))
            }
            SurfaceInput::KeyDown { key, modifiers, .. } => {
                self.handle_key(*key, modifiers.shift, model)
            }
            _ => (false, None),
        }
    }

    pub fn handle_a11y(
        &mut self,
        model: &NativeMenuModel,
        action: &A11yAction,
    ) -> (bool, Option<NativeMenuAction>) {
        match action {
            A11yAction::Click(id) => (false, action_for_layer_id(id.as_str(), model)),
            A11yAction::Focus(id) => {
                let changed = self.focus.set_focused(Some(id.clone()), true);
                (changed, None)
            }
        }
    }

    fn handle_key(
        &mut self,
        key: KeyCode,
        shift: bool,
        model: &NativeMenuModel,
    ) -> (bool, Option<NativeMenuAction>) {
        if key == KeyCode::Space && self.focus.focused().is_none() && model.now_playing.is_some() {
            return (false, Some(NativeMenuAction::TogglePlay));
        }
        if matches!(key, KeyCode::ArrowLeft | KeyCode::ArrowRight)
            && self.focus.focused().map(LayerId::as_str) == Some("np-seek-hit")
            && let Some(np) = &model.now_playing
            && np.duration_sec > 0.0
        {
            let delta = if key == KeyCode::ArrowRight {
                5.0
            } else {
                -5.0
            };
            let target = (np.position_sec + delta).clamp(0.0, np.duration_sec);
            return (false, Some(NativeMenuAction::Seek(target)));
        }
        match self.focus.handle_key(key, shift, &self.focus_groups) {
            FocusOutcome::None => (false, None),
            FocusOutcome::Moved(_) => (true, None),
            FocusOutcome::Activate(id) => (false, action_for_layer_id(id.as_str(), model)),
            FocusOutcome::Escape => (false, Some(NativeMenuAction::Hide)),
        }
    }

    fn seek_at_x(&self, model: &NativeMenuModel, x: f32) -> Option<NativeMenuAction> {
        let rail = self.seek_rail?;
        let np = model.now_playing.as_ref()?;
        if np.duration_sec <= 0.0 {
            return None;
        }
        let ratio = seek_ratio_from_x(rail, x);
        Some(NativeMenuAction::Seek(f64::from(ratio) * np.duration_sec))
    }
}

fn action_for_layer_id(id: &str, model: &NativeMenuModel) -> Option<NativeMenuAction> {
    match id {
        "hdr-brand" | "np-sign-in" => Some(NativeMenuAction::OpenApp),
        "hdr-action" => {
            if !model.logged_in {
                Some(NativeMenuAction::OpenApp)
            } else if let Some(upd) = &model.update {
                if upd.ready && upd.self_update {
                    Some(NativeMenuAction::InstallUpdate)
                } else {
                    Some(NativeMenuAction::OpenRoute("settings".to_owned()))
                }
            } else {
                Some(NativeMenuAction::OpenApp)
            }
        }
        "np-my-wave" => Some(NativeMenuAction::PlayMyWave),
        "np-like" => model
            .now_playing
            .as_ref()
            .map(|np| NativeMenuAction::ToggleLike {
                urn: np.urn.clone(),
                on: !np.liked,
            }),
        "np-prev" => Some(NativeMenuAction::Prev),
        "np-toggle" => Some(NativeMenuAction::TogglePlay),
        "np-next" => Some(NativeMenuAction::Next),
        "act-room" => Some(NativeMenuAction::OpenRoute("rooms".to_owned())),
        "act-room-leave" => Some(NativeMenuAction::LeaveRoom),
        "act-sleep-cancel" => Some(NativeMenuAction::CancelSleep),
        "star-open" => Some(NativeMenuAction::OpenStar),
        "q-auto" => Some(NativeMenuAction::SetQuality(MenuQuality::Auto)),
        "q-sq" => Some(NativeMenuAction::SetQuality(MenuQuality::Sq)),
        "q-hq" => Some(NativeMenuAction::SetQuality(MenuQuality::Hq)),
        "q-uq" if model.uq_allowed => Some(NativeMenuAction::SetQuality(MenuQuality::Uq)),
        "act-mini" if !model.disable_mini_player => Some(NativeMenuAction::ToggleMiniPlayer),
        "act-settings" => Some(NativeMenuAction::OpenRoute("settings".to_owned())),
        "act-quit" => Some(NativeMenuAction::Quit),
        other => activity_action(other, model),
    }
}

fn activity_action(id: &str, model: &NativeMenuModel) -> Option<NativeMenuAction> {
    if let Some(idx_s) = id.strip_prefix("act-cancel-") {
        let idx: usize = idx_s.parse().ok()?;
        let item = model.activities.get(idx)?;
        return match item.kind {
            MenuActivityKind::Bulk => Some(NativeMenuAction::CancelBulk),
            MenuActivityKind::Import => Some(NativeMenuAction::CancelImport),
            MenuActivityKind::Export => Some(NativeMenuAction::CancelExport),
            MenuActivityKind::Upload => item.id.clone().map(NativeMenuAction::CancelUpload),
            _ => None,
        };
    }
    if let Some(idx_s) = id.strip_prefix("act-retry-") {
        let idx: usize = idx_s.parse().ok()?;
        let item = model.activities.get(idx)?;
        return match item.kind {
            MenuActivityKind::Sync => Some(NativeMenuAction::RetrySync),
            MenuActivityKind::Upload => item.id.clone().map(NativeMenuAction::RetryUpload),
            _ => None,
        };
    }
    if let Some(idx_s) = id.strip_prefix("act-") {
        let idx: usize = idx_s.parse().ok()?;
        let item = model.activities.get(idx)?;
        return match item.kind {
            MenuActivityKind::Bulk => Some(NativeMenuAction::OpenRoute("offline".to_owned())),
            MenuActivityKind::Import => Some(NativeMenuAction::OpenImportDialog),
            _ => None,
        };
    }
    None
}
