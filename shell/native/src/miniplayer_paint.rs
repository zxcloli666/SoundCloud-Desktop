use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use scd_host::Host;
use scd_miniplayer::{
    MINIPLAYER_MAX_ANIM_FPS, MiniPlayerBuildOptions, MiniPlayerController, MiniPlayerModel,
    build_miniplayer_scene, quantize_anim_elapsed, register_theme_assets, resolve_theme_palette,
};
use scd_native_ui::{FontLoader, ThemeMode, ThemeTokens, register_icons};
use scd_paint::{Renderer, Scene};
use scd_surface::SurfaceWindow;
use scd_themes::LoadedMiniPlayerTheme;
use tao::event_loop::EventLoopProxy;
use tokio::runtime::Handle;

use crate::UserEvent;
use crate::miniplayer_assets::MiniPlayerMedia;

pub(crate) struct MiniPlayerPaintState {
    renderer: Renderer,
    fonts: FontLoader,
    media: MiniPlayerMedia,
    tokens: ThemeTokens,
    active_theme: Option<LoadedMiniPlayerTheme>,
    theme_asset_keys: Vec<String>,
    anim_epoch: Instant,
    render_count: u64,
    dump_png: Option<PathBuf>,
}

impl Default for MiniPlayerPaintState {
    fn default() -> Self {
        let mut renderer = Renderer::new();
        register_icons(renderer.cache());
        Self {
            renderer,
            fonts: FontLoader::new(Some(Arc::new(scd_http::bundled_font_bytes))),
            media: MiniPlayerMedia::default(),
            tokens: ThemeTokens::default_dark(ThemeMode::Translucent),
            active_theme: None,
            theme_asset_keys: Vec::new(),
            anim_epoch: Instant::now(),
            render_count: 0,
            dump_png: std::env::var_os("SCD_DEV_DUMP_MINI_PNG").map(PathBuf::from),
        }
    }
}

impl MiniPlayerPaintState {
    pub(crate) fn render_count(&self) -> u64 {
        self.render_count
    }

    pub(crate) fn invalidate(&mut self) {
        self.renderer.invalidate();
    }

    pub(crate) fn active_theme(&self) -> Option<&LoadedMiniPlayerTheme> {
        self.active_theme.as_ref()
    }

    pub(crate) fn waveform_state(&self) -> (Option<String>, Vec<f32>) {
        self.media.waveform_state()
    }

    pub(crate) fn set_waveform(&mut self, urn: String, bars: Vec<f32>) -> bool {
        self.media.set_waveform(urn, bars)
    }

    pub(crate) fn abort_waveform(&mut self) {
        self.media.abort_waveform();
    }

    pub(crate) fn ensure_covers(&mut self, host: &Host, runtime: &Handle) {
        self.media.ensure_covers(host, runtime);
    }

    pub(crate) fn drain_covers(&mut self) -> bool {
        self.media.drain_covers(self.renderer.cache())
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

        let next = host.themes().active_mini_player();
        let same = match (&self.active_theme, &next) {
            (None, None) => true,
            (Some(a), Some(b)) => {
                a.theme_id == b.theme_id && a.hash == b.hash && a.revision == b.revision
            }
            _ => false,
        };
        if !same {
            for key in self.theme_asset_keys.drain(..) {
                self.renderer.cache().remove(&key);
            }
            if let Some(loaded) = &next {
                let prefix = format!("mp-theme:{}:", loaded.revision);
                self.theme_asset_keys =
                    register_theme_assets(self.renderer.cache(), loaded, &prefix);
            }
            self.active_theme = next;
            self.anim_epoch = Instant::now();
            self.renderer.invalidate();
        }
    }

    pub(crate) fn request_assets(
        &mut self,
        surface: &SurfaceWindow,
        proxy: &EventLoopProxy<UserEvent>,
        host: &Host,
        model: &MiniPlayerModel,
    ) {
        self.media
            .request_assets(self.renderer.cache(), surface, proxy, host, model);
    }

    pub(crate) fn paint(
        &mut self,
        surface: &mut SurfaceWindow,
        controller: &mut MiniPlayerController,
        model: &MiniPlayerModel,
        is_clock_tick: bool,
    ) -> Option<Scene> {
        let scale = surface.scale_factor();
        let cache = self.renderer.cache();
        let cover_key = model.track.as_ref().and_then(|tr| {
            self.media.peek_cover(
                cache,
                tr.cover_url.as_deref()?,
                (50.0 * scale).ceil().max(50.0) as u32,
            )
        });
        let upnext_key = model.up_next.as_ref().and_then(|up| {
            self.media.peek_cover(
                cache,
                up.cover_url.as_deref()?,
                (24.0 * scale).ceil().max(24.0) as u32,
            )
        });
        let prefix = self
            .active_theme
            .as_ref()
            .map(|t| format!("mp-theme:{}:", t.revision));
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
            theme: self.active_theme.as_ref(),
            asset_prefix: prefix.as_deref(),
        };
        let (scene, geom) = build_miniplayer_scene(model, &self.tokens, &opts);
        controller.sync_geometry(&geom);
        let elapsed = if model.animations_allowed() {
            quantize_anim_elapsed(self.anim_epoch.elapsed())
        } else {
            Duration::ZERO
        };
        let pal = resolve_theme_palette(
            &self.tokens,
            model,
            self.active_theme.as_ref().map(|t| &t.theme),
        );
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
            if cover_key.is_some()
                && let Some(dest) = self.dump_png.take()
                && let Ok(png) = self.renderer.encode_png()
            {
                let _ = std::fs::write(dest, png);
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
            scene.next_deadline(elapsed).map(|d| self.anim_epoch + d)
        } else {
            None
        };
        surface.set_frame_pacing(next_deadline, Some(MINIPLAYER_MAX_ANIM_FPS));
        Some(scene)
    }

    pub(crate) fn present_full(&self, surface: &mut SurfaceWindow) {
        if let Err(error) = surface.present_renderer(&self.renderer, None) {
            tracing::warn!(%error, "native mini-player expose present failed");
        }
    }
}
