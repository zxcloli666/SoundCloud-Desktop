use std::sync::Arc;
use std::time::Duration;

use scd_host::Host;
use scd_native_ui::{CoverLoader, CoverSource, FontLoader, ThemeMode, ThemeTokens, register_icons};
use scd_paint::{Renderer, Scene};
use scd_surface::SurfaceWindow;
use scd_tray::{
    MenuBuildOptions, NativeMenuController, NativeMenuModel, TRAY_MENU_INITIAL_HEIGHT,
    build_menu_scene, measure_menu_height, tray_menu_width,
};
use tao::event_loop::EventLoopProxy;
#[cfg(any(target_os = "macos", target_os = "windows"))]
use tokio::runtime::Handle;

use crate::UserEvent;
use crate::events::TrayMenuEvent;

pub(crate) const APP_ICON_KEY: &str = "tm:app-icon";
pub(crate) const THEME_LOGO_KEY: &str = "tm:theme-logo";

pub(crate) struct MenuPaintState {
    renderer: Renderer,
    fonts: FontLoader,
    covers: Option<CoverLoader>,
    tokens: ThemeTokens,
    last_height: f64,
    last_icon_key: Option<(u64, Option<String>)>,
    app_icon_is_svg: bool,
    render_count: u64,
}

impl Default for MenuPaintState {
    fn default() -> Self {
        let mut renderer = Renderer::new();
        register_icons(renderer.cache());
        Self {
            renderer,
            fonts: FontLoader::new(Some(Arc::new(scd_http::bundled_font_bytes))),
            covers: None,
            tokens: ThemeTokens::default_dark(ThemeMode::Translucent),
            last_height: TRAY_MENU_INITIAL_HEIGHT,
            last_icon_key: None,
            app_icon_is_svg: false,
            render_count: 0,
        }
    }
}

impl MenuPaintState {
    pub(crate) fn last_height(&self) -> f64 {
        self.last_height
    }

    pub(crate) fn render_count(&self) -> u64 {
        self.render_count
    }

    #[cfg(any(target_os = "macos", target_os = "windows"))]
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

    pub(crate) fn sync_theme_and_icons(
        &mut self,
        surface: &mut SurfaceWindow,
        host: &Host,
        model: &NativeMenuModel,
    ) {
        let theme_fonts = host.themes().active_theme_font_files();
        let custom_font = host.themes().custom_font_path();
        let family = self.fonts.sync_from_theme(
            self.renderer.fonts(),
            &model.font,
            &theme_fonts,
            custom_font.as_deref(),
        );
        self.tokens =
            ThemeTokens::from_look(&model.look, &model.font, family, ThemeMode::Translucent);
        surface.set_dark(self.tokens.is_dark);

        let icon_sig = (
            model.app_icon_version,
            model
                .app_icon_is_default
                .then(|| model.active_theme_id.clone())
                .flatten(),
        );
        if self.last_icon_key.as_ref() != Some(&icon_sig) {
            self.last_icon_key = Some(icon_sig);
            if model.app_icon_is_default
                && let Some(svg) = host.themes().active_theme_asset("logo.svg")
                && self
                    .renderer
                    .cache()
                    .insert_svg(THEME_LOGO_KEY, &svg)
                    .is_ok()
            {
                self.app_icon_is_svg = true;
            } else {
                let rgba = host.app_icon().icon_rgba(64);
                let _ = self.renderer.cache().insert_rgba(
                    APP_ICON_KEY,
                    rgba.width,
                    rgba.height,
                    rgba.rgba,
                );
                self.app_icon_is_svg = false;
            }
        }
    }

    pub(crate) fn request_cover(
        &mut self,
        surface: &SurfaceWindow,
        proxy: &EventLoopProxy<UserEvent>,
        model: &NativeMenuModel,
    ) {
        let Some(url) = model
            .now_playing
            .as_ref()
            .and_then(|n| n.cover_url.as_deref())
        else {
            return;
        };
        let px = (42.0 * surface.scale_factor()).ceil().max(42.0) as u32;
        let source = cover_source(url);
        let ready_proxy = proxy.clone();
        if let Some(covers) = self.covers.as_mut() {
            let _ = covers.ensure_cover(
                self.renderer.cache(),
                &source,
                (px, px),
                Arc::new(move || {
                    let _ = ready_proxy.send_event(UserEvent::TrayMenu(TrayMenuEvent::CoverReady));
                }),
            );
        }
    }

    pub(crate) fn paint(
        &mut self,
        surface: &mut SurfaceWindow,
        controller: &mut NativeMenuController,
        host: &Host,
        model: &NativeMenuModel,
        visible: bool,
        is_clock_tick: bool,
    ) -> Option<Scene> {
        let width = tray_menu_width();
        let height = f64::from(measure_menu_height(model));
        let scale = surface.scale_factor();
        if (height - self.last_height).abs() > 0.5 {
            self.last_height = height;
            surface.sync_external_geometry(width, height, scale);
            if visible {
                host.tray().set_menu_height(height);
            }
        } else {
            surface.sync_external_geometry(width, height, scale);
        }

        let cover_key = model.now_playing.as_ref().and_then(|np| {
            let url = np.cover_url.as_deref()?;
            let px = (42.0 * scale).ceil().max(42.0) as u32;
            let src = cover_source(url);
            self.covers.as_mut()?.ensure_cover(
                self.renderer.cache(),
                &src,
                (px, px),
                Arc::new(|| {}),
            )
        });

        let opts = MenuBuildOptions {
            width: width as f32,
            scale: scale as f32,
            shell_radius: if cfg!(target_os = "macos") { 16.0 } else { 8.0 },
            app_icon_key: Some(if self.app_icon_is_svg {
                THEME_LOGO_KEY
            } else {
                APP_ICON_KEY
            }),
            app_icon_is_svg: self.app_icon_is_svg,
            cover_key: cover_key.as_deref(),
            cover_is_svg: false,
            focused: controller.focused(),
            focus_visible: controller.focus_visible(),
            hover_mini_demo: false,
        };
        let (scene, geom) = build_menu_scene(model, &self.tokens, &opts);
        controller.sync_geometry(&geom);
        let pal = self.tokens.to_palette();
        let report =
            match self
                .renderer
                .render(&scene, &pal, Duration::ZERO, controller.interaction())
            {
                Ok(r) => r,
                Err(error) => {
                    tracing::warn!(%error, "native tray menu render failed");
                    return Some(scene);
                }
            };
        if report.changed {
            self.render_count = self.render_count.saturating_add(1);
            if let Err(error) = surface.present_renderer(&self.renderer, report.damage) {
                tracing::warn!(%error, "native tray menu present failed");
            }
            let a11y = scene.accessibility_list(Duration::ZERO, controller.interaction());
            surface.update_accessibility_with_focus(&a11y, controller.focused());
            if is_clock_tick {
                tracing::debug!(
                    renders = self.render_count,
                    damage = ?report.damage,
                    "native tray menu clock paint"
                );
            }
        }
        Some(scene)
    }
}

fn cover_source(url: &str) -> CoverSource {
    if url.starts_with("/m/local/") {
        CoverSource::LocalTrack(url.to_owned())
    } else {
        CoverSource::Remote(url.to_owned())
    }
}
