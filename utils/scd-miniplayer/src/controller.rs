use std::time::{Duration, Instant};

use scd_native_ui::{FocusGroup, FocusState};
use scd_paint::{InteractionState, LayerId, Point, Rect, Scene};
use scd_surface::{A11yAction, PointerButton, SurfaceInput, apply_input_to_scene};

use crate::controller_keys::{action_for_layer_id, handle_key_down, seek_at_x, volume_at_x};
use crate::model::{MiniPlayerAction, MiniPlayerMode, MiniPlayerModel};
use crate::scene::MiniPlayerGeometry;
use crate::slots::SlotId;

const DOUBLE_CLICK_MS: u64 = 350;
const SUPERLIKE_HOLD_MS: u64 = 450;

#[derive(Debug, Default)]
pub struct MiniPlayerController {
    interaction: InteractionState,
    focus: FocusState,
    dragging_seek: bool,
    dragging_volume: bool,
    volume_hovered: bool,
    show_remaining: bool,
    up_next_offset: usize,
    last_vol_click: Option<Instant>,
    like_down_at: Option<Instant>,
    seek_rect: Option<Rect>,
    volume_bay: Option<Rect>,
    volume_meter: Option<Rect>,
    up_next_rect: Option<Rect>,
    focus_groups: Vec<FocusGroup>,
}

impl MiniPlayerController {
    pub fn interaction(&self) -> &InteractionState {
        &self.interaction
    }

    pub fn focused(&self) -> Option<&LayerId> {
        self.focus.focused()
    }

    pub fn focus_visible(&self) -> bool {
        self.focus.is_keyboard_visible()
    }

    pub fn volume_hovered(&self) -> bool {
        self.volume_hovered
    }

    pub fn show_remaining(&self) -> bool {
        self.show_remaining
    }

    pub fn up_next_offset(&self) -> usize {
        self.up_next_offset
    }

    pub fn reset_up_next_offset(&mut self) {
        self.up_next_offset = 0;
    }

    pub fn reset_on_hide(&mut self) {
        self.interaction = InteractionState::default();
        self.focus.clear();
        self.dragging_seek = false;
        self.dragging_volume = false;
        self.volume_hovered = false;
        self.up_next_offset = 0;
        self.like_down_at = None;
    }

    pub fn sync_geometry(&mut self, geom: &MiniPlayerGeometry) {
        self.seek_rect = geom.seek_rect;
        self.volume_bay = geom.volume_bay;
        self.volume_meter = geom.volume_meter;
        self.up_next_rect = geom.up_next_rect;
        self.focus_groups = geom.focus_groups.clone();
        self.focus.prune(&self.focus_groups);
    }

    pub fn handle_input(
        &mut self,
        scene: &Scene,
        model: &MiniPlayerModel,
        input: &SurfaceInput,
    ) -> (bool, Option<MiniPlayerAction>) {
        if model.click_through && input.is_pointer() {
            return (false, None);
        }
        match *input {
            SurfaceInput::PointerDown {
                x,
                y,
                button: PointerButton::Left,
            } => self.on_left_down(scene, model, x, y, input),
            SurfaceInput::PointerMove { x, y } => self.on_pointer_move(scene, model, x, y, input),
            SurfaceInput::PointerUp {
                button: PointerButton::Left,
                ..
            } => self.on_left_up(scene, model, input),
            SurfaceInput::PointerLeave => {
                self.dragging_seek = false;
                self.dragging_volume = false;
                self.like_down_at = None;
                let mut changed = std::mem::take(&mut self.volume_hovered);
                let out = apply_input_to_scene(scene, Duration::ZERO, &mut self.interaction, input);
                changed |= out.state_changed;
                (changed, None)
            }
            SurfaceInput::Wheel {
                x,
                y,
                delta_x,
                delta_y,
            } => self.on_wheel(model, x, y, delta_x, delta_y),
            SurfaceInput::Focused(false) => {
                let mut changed = self.focus.clear_visible_ring();
                if self.interaction.pressed.take().is_some() {
                    changed = true;
                }
                self.dragging_seek = false;
                self.dragging_volume = false;
                self.like_down_at = None;
                (changed, None)
            }
            SurfaceInput::KeyDown { key, modifiers, .. } => {
                if model.mode != MiniPlayerMode::Normal {
                    return (false, None);
                }
                handle_key_down(&mut self.focus, &self.focus_groups, key, modifiers, model)
            }
            _ => (false, None),
        }
    }

    pub fn handle_a11y(
        &mut self,
        model: &MiniPlayerModel,
        action: &A11yAction,
    ) -> (bool, Option<MiniPlayerAction>) {
        if model.click_through {
            return (false, None);
        }
        match action {
            A11yAction::Click(id) => {
                if id.as_str() == SlotId::TimeTotal.as_str() {
                    self.show_remaining = !self.show_remaining;
                    return (true, None);
                }
                (false, action_for_layer_id(id.as_str(), model, false))
            }
            A11yAction::Focus(id) => (self.focus.set_focused(Some(id.clone()), true), None),
        }
    }

    fn on_left_down(
        &mut self,
        scene: &Scene,
        model: &MiniPlayerModel,
        x: f32,
        y: f32,
        input: &SurfaceInput,
    ) -> (bool, Option<MiniPlayerAction>) {
        let mut changed = self.focus.clear_visible_ring();
        let out = apply_input_to_scene(scene, Duration::ZERO, &mut self.interaction, input);
        changed |= out.state_changed;
        let pressed = self.interaction.pressed.as_ref().map(LayerId::as_str);

        if pressed == Some(SlotId::Seek.as_str())
            && let Some(act) = self.seek_rect.and_then(|r| seek_at_x(r, model, x))
        {
            self.dragging_seek = true;
            return (true, Some(act));
        }

        if pressed == Some(SlotId::VolumeMeter.as_str()) {
            let now = Instant::now();
            if self.last_vol_click.is_some_and(|prev| {
                now.duration_since(prev) <= Duration::from_millis(DOUBLE_CLICK_MS)
            }) {
                self.last_vol_click = None;
                return (true, Some(MiniPlayerAction::ResetVolume));
            }
            self.last_vol_click = Some(now);
            if let Some(act) = self
                .volume_meter
                .map(|r| volume_at_x(r, x, false, model.max_volume()))
            {
                self.dragging_volume = true;
                return (true, Some(act));
            }
        }

        if pressed == Some(SlotId::Like.as_str()) {
            self.like_down_at = Some(Instant::now());
            return (changed, None);
        }

        if pressed.is_none() && !self.in_non_drag_control(x, y) {
            return (changed, Some(MiniPlayerAction::StartWindowDrag));
        }

        (changed, None)
    }

    fn on_pointer_move(
        &mut self,
        scene: &Scene,
        model: &MiniPlayerModel,
        x: f32,
        y: f32,
        input: &SurfaceInput,
    ) -> (bool, Option<MiniPlayerAction>) {
        let next_vol_hover = self
            .volume_bay
            .is_some_and(|r| r.contains(Point::new(x, y)));
        let mut changed = next_vol_hover != self.volume_hovered;
        self.volume_hovered = next_vol_hover;

        let out = apply_input_to_scene(scene, Duration::ZERO, &mut self.interaction, input);
        changed |= out.state_changed;

        if self.dragging_seek
            && let Some(act) = self.seek_rect.and_then(|r| seek_at_x(r, model, x))
        {
            return (true, Some(act));
        }
        if self.dragging_volume
            && let Some(act) = self
                .volume_meter
                .map(|r| volume_at_x(r, x, false, model.max_volume()))
        {
            return (true, Some(act));
        }
        (changed, None)
    }

    fn on_left_up(
        &mut self,
        scene: &Scene,
        model: &MiniPlayerModel,
        input: &SurfaceInput,
    ) -> (bool, Option<MiniPlayerAction>) {
        let was_seek = std::mem::take(&mut self.dragging_seek);
        let was_vol = std::mem::take(&mut self.dragging_volume);
        let held_superlike = self
            .like_down_at
            .take()
            .is_some_and(|t| t.elapsed() >= Duration::from_millis(SUPERLIKE_HOLD_MS));
        let out = apply_input_to_scene(scene, Duration::ZERO, &mut self.interaction, input);
        if was_seek || was_vol {
            return (out.state_changed, None);
        }
        let Some(clicked) = out.clicked.as_ref() else {
            return (out.state_changed, None);
        };
        if clicked.as_str() == SlotId::TimeTotal.as_str() {
            self.show_remaining = !self.show_remaining;
            return (true, None);
        }
        let action = action_for_layer_id(clicked.as_str(), model, held_superlike);
        (out.state_changed, action)
    }

    fn on_wheel(
        &mut self,
        model: &MiniPlayerModel,
        x: f32,
        y: f32,
        delta_x: f32,
        delta_y: f32,
    ) -> (bool, Option<MiniPlayerAction>) {
        let dir = if delta_y > 0.0 || delta_x > 0.0 {
            1i16
        } else if delta_y < 0.0 || delta_x < 0.0 {
            -1i16
        } else {
            return (false, None);
        };
        if self
            .up_next_rect
            .is_some_and(|r| r.contains(Point::new(x, y)))
            && model.up_next_count > 1
        {
            let max_off = model.up_next_count - 1;
            let next = if dir < 0 {
                (self.up_next_offset + 1).min(max_off)
            } else {
                self.up_next_offset.saturating_sub(1)
            };
            if next != self.up_next_offset {
                self.up_next_offset = next;
                return (true, None);
            }
            return (false, None);
        }
        if !self
            .volume_bay
            .is_some_and(|r| r.contains(Point::new(x, y)))
        {
            return (false, None);
        }
        let max_vol = i16::from(model.max_volume());
        let next = (i16::from(model.volume) + dir * 5).clamp(0, max_vol) as u8;
        (false, Some(MiniPlayerAction::SetVolume(next)))
    }

    fn in_non_drag_control(&self, x: f32, y: f32) -> bool {
        let pt = Point::new(x, y);
        self.seek_rect
            .is_some_and(|r| r.inflate(0.0, 4.0).contains(pt))
            || self.volume_bay.is_some_and(|r| r.contains(pt))
    }
}
