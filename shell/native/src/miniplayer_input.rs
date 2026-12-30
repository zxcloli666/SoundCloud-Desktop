use scd_host::Host;
use scd_miniplayer::{
    MiniPlayerAction, MiniPlayerModel, RuntimeOverrides, now_epoch_ms, resolve_window_metrics,
};
use scd_surface::{SurfaceEvent, SurfaceInput};
use tao::event_loop::EventLoopProxy;

use crate::UserEvent;
use crate::miniplayer::MiniPlayerState;
use crate::miniplayer_drag::{begin_drag, place_window, step_overlay_drag, sync_surface_props};

impl MiniPlayerState {
    pub(crate) fn handle_surface_event(
        &mut self,
        proxy: &EventLoopProxy<UserEvent>,
        host: &Host,
        event: SurfaceEvent,
    ) {
        if !self.visible {
            return;
        }
        if let SurfaceEvent::FrameTick = event {
            if let Some(surface) = self.surface.as_mut()
                && !surface.poll_frame_tick()
            {
                return;
            }
            self.paint_current(false);
            return;
        }
        if let SurfaceEvent::Input(SurfaceInput::Resized { .. }) = event {
            self.handle_redraw();
            return;
        }
        if let SurfaceEvent::Input(SurfaceInput::ScaleChanged { .. }) = event {
            if let Some(surface) = self.surface.as_mut() {
                place_window(
                    surface,
                    &mut self.positions,
                    self.track.mode,
                    self.track.metrics,
                    &self.last_anchor,
                );
            }
            self.sync_and_paint(proxy, host);
            return;
        }
        if matches!(event, SurfaceEvent::Input(SurfaceInput::Focused(false))) {
            self.overlay_drag = None;
        }
        if let Some(surface) = self.surface.as_mut()
            && step_overlay_drag(
                &mut self.overlay_drag,
                surface,
                &event,
                &mut self.positions,
                self.track.mode,
            )
        {
            return;
        }
        let prev_up_next_offset = self.controller.up_next_offset();
        let (changed, action) = match (&self.scene, &self.model, &event) {
            (Some(scene), Some(model), SurfaceEvent::Input(inp)) => {
                self.controller.handle_input(scene, model, inp)
            }
            (_, Some(model), SurfaceEvent::A11y(act)) => self.controller.handle_a11y(model, act),
            _ => (false, None),
        };
        if self.controller.up_next_offset() != prev_up_next_offset {
            self.sync_and_paint(proxy, host);
        } else if changed {
            self.paint_current(false);
        }
        if let Some(act) = action {
            match act {
                MiniPlayerAction::StartWindowDrag => {
                    if let Some(surface) = self.surface.as_ref() {
                        self.overlay_drag = begin_drag(surface, &event);
                    }
                }
                MiniPlayerAction::Seek(pos) => {
                    if let Some(model) = self.model.as_mut()
                        && let Some(track) = model.track.as_mut()
                    {
                        track.position_sec = pos;
                        self.paint_current(true);
                    }
                    host.execute_miniplayer_action(MiniPlayerAction::Seek(pos));
                }
                MiniPlayerAction::PlayUpNext { .. } => {
                    self.controller.reset_up_next_offset();
                    host.execute_miniplayer_action(act);
                }
                other => host.execute_miniplayer_action(other),
            }
        }
    }

    pub(crate) fn sync_and_paint(&mut self, proxy: &EventLoopProxy<UserEvent>, host: &Host) {
        let status = host.miniplayer().status();
        let (wf_urn, wf_bars) = self.paint.waveform_state();
        let rt = RuntimeOverrides {
            click_through: status.click_through,
            on_top_available: status.on_top_available,
            on_top_unavailable_reason: status.on_top_unavailable_reason,
            show_remaining: self.controller.show_remaining(),
            up_next_offset: self.controller.up_next_offset(),
            waveform_urn: wf_urn,
            waveform_bars: wf_bars,
        };
        let model = MiniPlayerModel::from_store(host.app().store(), now_epoch_ms(), &rt);
        if model.mode != self.track.mode || model.click_through != self.track.click_through {
            self.overlay_drag = None;
        }
        if let Some(surface) = self.surface.as_mut() {
            self.paint.sync_theme(surface, host, &model);
            let metrics =
                resolve_window_metrics(&model, self.paint.active_theme().map(|t| &t.theme));
            let material_changed = sync_surface_props(
                surface,
                &mut self.positions,
                &self.last_anchor,
                &mut self.track,
                model.mode,
                model.game_look,
                metrics,
                model.solid,
                model.effective_alpha(),
                model.click_through,
                false,
            );
            if material_changed {
                self.paint.invalidate();
            }
            self.paint.request_assets(surface, proxy, host, &model);
            self.scene = self
                .paint
                .paint(surface, &mut self.controller, &model, false);
        }
        self.model = Some(model);
    }

    pub(crate) fn paint_current(&mut self, is_clock_tick: bool) {
        let (Some(model), Some(surface)) = (&self.model, &mut self.surface) else {
            return;
        };
        self.scene = self
            .paint
            .paint(surface, &mut self.controller, model, is_clock_tick);
    }

    pub(crate) fn handle_redraw(&mut self) {
        if !self.visible {
            return;
        }
        if let Some(surface) = self.surface.as_mut() {
            surface.on_redraw_requested();
            self.paint.present_full(surface);
        }
    }
}
