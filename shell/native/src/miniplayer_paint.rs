use std::sync::Arc;
use std::time::{Duration, Instant};

use scd_host::Host;
use scd_miniplayer::{
    MiniPlayerBuildOptions, MiniPlayerController, MiniPlayerModel, build_miniplayer_scene,
};
use scd_native_ui::{CoverLoader, CoverSource, FontLoader, ThemeMode, ThemeTokens, register_icons};
use scd_paint::{Renderer, Scene};
use scd_surface::SurfaceWindow;
use tao::event_loop::EventLoopProxy;
use tokio::runtime::Handle;
use tokio::task::AbortHandle;

use crate::UserEvent;
use crate::events::MiniPlayerEvent;

pub(crate) struct MiniPlayerPaintState {
    renderer: Renderer,
    fonts: FontLoader,
    covers: Option<CoverLoader>,
    tokens: ThemeTokens,
    anim_epoch: Instant,
    render_count: u64,
    waveform_urn: Option<String>,
    waveform_bars: Vec<f32>,
    waveform_task: Option<AbortHandle>,
}

impl Default for MiniPlayerPaintState {
    fn default() -> Self {
        let mut renderer = Renderer::new();
        register_icons(renderer.cache());
        Self {
            renderer,
            fonts: FontLoader::new(Some(Arc::new(scd_http::bundled_font_bytes))),
            covers: None,
            tokens: ThemeTokens::default_dark(ThemeMode::Translucent),
            anim_epoch: Instant::now(),
            render_count: 0,
            waveform_urn: None,
            waveform_bars: Vec::new(),
            waveform_task: None,
        }
    }
}

impl MiniPlayerPaintState {
    pub(crate) fn render_count(&self) -> u64 {
        self.render_count
    }

    pub(crate) fn waveform_state(&self) -> (Option<String>, Vec<f32>) {
        (self.waveform_urn.clone(), self.waveform_bars.clone())
    }

    pub(crate) fn set_waveform(&mut self, urn: String, bars: Vec<f32>) -> bool {
        if self.waveform_urn.as_deref() != Some(urn.as_str()) {
            return false;
        }
        self.waveform_bars = bars;
        true
    }

    pub(crate) fn abort_waveform(&mut self) {
        if let Some(task) = self.waveform_task.take() {
            task.abort();
        }
    }

    pub(crate) fn ensure_covers(&mut self, host: &Host, runtime: &Handle) {
        self.covers.get_or_insert_with(|| {
            CoverLoader::new(
                Some(host.net()),
                Some(host.native_menu_local_cover()),
                Some(runtime.clone()),
                16,
            )
        });
    }

    pub(crate) fn drain_covers(&mut self) -> bool {
        self.covers
            .as_mut()
            .is_some_and(|c| c.drain_ready(self.renderer.cache()))
    }

    pub(crate) fn sync_theme(
        &mut self,
        surface: &mut SurfaceWindow,
        host: &Host,
        model: &MiniPlayerModel,
    ) {
        let theme_fonts = host.themes().active_theme_font_files();
        let custom_font = host.themes().custom_font_path();
        let family = self.fonts.sync_from_theme(
            self.renderer.fonts(),
            &model.font,
            &theme_fonts,
            custom_font.as_deref(),
        );
        let theme_mode = if model.solid {
            ThemeMode::Opaque
        } else {
            ThemeMode::Translucent
        };
        self.tokens = ThemeTokens::from_look(&model.look, &model.font, family, theme_mode);
        surface.set_dark(self.tokens.is_dark);
    }

    pub(crate) fn request_assets(
        &mut self,
        surface: &SurfaceWindow,
        proxy: &EventLoopProxy<UserEvent>,
        host: &Host,
        model: &MiniPlayerModel,
    ) {
        let scale = surface.scale_factor();
        if let Some(track) = &model.track {
            if let Some(url) = track.cover_url.as_deref() {
                let px = (50.0 * scale).ceil().max(50.0) as u32;
                self.request_cover(url, px, proxy);
            }
            if self.waveform_urn.as_deref() != Some(track.urn.as_str()) {
                self.abort_waveform();
                self.waveform_urn = Some(track.urn.clone());
                self.waveform_bars.clear();
                let wurl = host
                    .app()
                    .store()
                    .get(&format!("track:{}", track.urn))
                    .and_then(|s| {
                        s.value
                            .get("waveform_url")
                            .and_then(serde_json::Value::as_str)
                            .map(str::to_owned)
                    })
                    .filter(|u| !u.trim().is_empty());
                if let Some(wurl) = wurl {
                    let urn = track.urn.clone();
                    let ready_proxy = proxy.clone();
                    self.waveform_task =
                        Some(
                            host.spawn_miniplayer_waveform(urn, wurl, move |done_urn, bars| {
                                let _ = ready_proxy.send_event(UserEvent::MiniPlayer(
                                    MiniPlayerEvent::WaveformReady {
                                        urn: done_urn,
                                        bars,
                                    },
                                ));
                            }),
                        );
                }
            }
        } else {
            self.abort_waveform();
            self.waveform_urn = None;
            self.waveform_bars.clear();
        }
        if let Some(up) = &model.up_next
            && let Some(url) = up.cover_url.as_deref()
        {
            let px = (24.0 * scale).ceil().max(24.0) as u32;
            self.request_cover(url, px, proxy);
        }
    }

    pub(crate) fn paint(
        &mut self,
        surface: &mut SurfaceWindow,
        controller: &mut MiniPlayerController,
        model: &MiniPlayerModel,
        is_clock_tick: bool,
    ) -> Option<Scene> {
        let scale = surface.scale_factor();
        let cover_key = model.track.as_ref().and_then(|tr| {
            let url = tr.cover_url.as_deref()?;
            let px = (50.0 * scale).ceil().max(50.0) as u32;
            self.peek_cover(url, px)
        });
        let upnext_key = model.up_next.as_ref().and_then(|up| {
            let url = up.cover_url.as_deref()?;
            let px = (24.0 * scale).ceil().max(24.0) as u32;
            self.peek_cover(url, px)
        });

        let opts = MiniPlayerBuildOptions {
            scale: scale as f32,
            cover_key: cover_key.as_deref(),
            cover_is_svg: false,
            upnext_cover_key: upnext_key.as_deref(),
            upnext_cover_is_svg: false,
            focused: controller.focused(),
            focus_visible: controller.focus_visible(),
            volume_hovered: controller.volume_hovered(),
            is_macos: cfg!(target_os = "macos"),
            layout_override: None,
        };
        let (scene, geom) = build_miniplayer_scene(model, &self.tokens, &opts);
        controller.sync_geometry(&geom);

        let elapsed = if model.animations_allowed() {
            self.anim_epoch.elapsed()
        } else {
            Duration::ZERO
        };
        let pal = self.tokens.to_palette();
        let report = match self
            .renderer
            .render(&scene, &pal, elapsed, controller.interaction())
        {
            Ok(r) => r,
            Err(error) => {
                tracing::warn!(%error, "native mini-player render failed");
                return Some(scene);
            }
        };
        if report.changed {
            self.render_count = self.render_count.saturating_add(1);
            if let Err(error) = surface.present_renderer(&self.renderer, report.damage) {
                tracing::warn!(%error, "native mini-player present failed");
            }
            let a11y = scene.accessibility_list(elapsed, controller.interaction());
            surface.update_accessibility_with_focus(&a11y, controller.focused());
            tracing::debug!(
                renders = self.render_count,
                clock = is_clock_tick,
                canvas_w = scene.size.width,
                canvas_h = scene.size.height,
                damage = ?report.damage,
                "native mini-player paint"
            );
        }
        let next_deadline = if model.animations_allowed() {
            scene.next_deadline(elapsed).map(|d| Instant::now() + d)
        } else {
            None
        };
        surface.set_frame_pacing(next_deadline, Some(30.0));
        Some(scene)
    }

    pub(crate) fn present_full(&self, surface: &mut SurfaceWindow) {
        if let Err(error) = surface.present_renderer(&self.renderer, None) {
            tracing::warn!(%error, "native mini-player expose present failed");
        } else if let Some((w, h)) = self.renderer.dimensions() {
            tracing::debug!(
                renders = self.render_count,
                width = w,
                height = h,
                "native mini-player expose present"
            );
        }
    }

    fn request_cover(&mut self, url: &str, px: u32, proxy: &EventLoopProxy<UserEvent>) {
        let src = cover_source(url);
        let ready_proxy = proxy.clone();
        if let Some(covers) = self.covers.as_mut() {
            let _ = covers.ensure_cover(
                self.renderer.cache(),
                &src,
                (px, px),
                Arc::new(move || {
                    let _ =
                        ready_proxy.send_event(UserEvent::MiniPlayer(MiniPlayerEvent::CoverReady));
                }),
            );
        }
    }

    fn peek_cover(&mut self, url: &str, px: u32) -> Option<String> {
        let src = cover_source(url);
        self.covers
            .as_mut()?
            .ensure_cover(self.renderer.cache(), &src, (px, px), Arc::new(|| {}))
    }
}

fn cover_source(url: &str) -> CoverSource {
    if url.starts_with("/m/local/") {
        CoverSource::LocalTrack(url.to_owned())
    } else {
        CoverSource::Remote(url.to_owned())
    }
}
