use std::net::Ipv4Addr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use sc_i18n::Lang;
use sc_settings::{Language, SettingsHandle};
use scd_host::Host;
use scd_native_ui::dialog::modal_dialog_palette;
use scd_native_ui::{FontLoader, register_icons};
use scd_paint::{FontFamily, InteractionState, Renderer, Scene};
use scd_surface::{PointerButton, SurfaceInput, apply_input_to_scene};
use tao::event_loop::EventLoopProxy;
use tao::window::Window;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::runtime::Handle;
use tokio::task::AbortHandle;
use url::Url;

use crate::UserEvent;
use crate::config::parse_rgba;
use crate::load_error_scene::{
    BTN_CLOSE, BTN_OPEN_LOGS, BTN_RETRY, BTN_SAFE_RENDER, LoadDiagnosis, LoadErrorKind,
    LoadErrorView, build_load_error_scene,
};
use crate::snapshot::{OverlayInput, PlatformSnapshotLayer, SnapshotImage};

pub const LOAD_WATCHDOG_TIMEOUT: Duration = Duration::from_secs(12);
const LOOPBACK_PROBE_TIMEOUT: Duration = Duration::from_millis(1500);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadErrorAction {
    None,
    DragWindow,
    Retry,
    EnableSafeRenderAndRestart,
    OpenLogs,
    Close,
}

struct ActiveError {
    seq: u64,
    kind: LoadErrorKind,
    diagnosis: LoadDiagnosis,
}

pub struct LoadErrorController {
    active: Option<ActiveError>,
    watchdog: Option<AbortHandle>,
    seq: u64,
    page_loaded: bool,
    renderer: Option<Renderer>,
    fonts: Option<FontLoader>,
    interaction: InteractionState,
    scene: Option<Scene>,
    #[cfg_attr(not(windows), allow(dead_code))]
    last_cursor: (f32, f32),
    log_dir: PathBuf,
}

impl LoadErrorController {
    pub fn new(log_dir: PathBuf) -> Self {
        Self {
            active: None,
            watchdog: None,
            seq: 0,
            page_loaded: false,
            renderer: None,
            fonts: None,
            interaction: InteractionState::default(),
            scene: None,
            last_cursor: (0.0, 0.0),
            log_dir,
        }
    }

    #[cfg(windows)]
    pub fn last_cursor(&self) -> (f32, f32) {
        self.last_cursor
    }

    pub fn log_dir(&self) -> &PathBuf {
        &self.log_dir
    }

    pub fn is_active(&self) -> bool {
        self.active.is_some()
    }

    pub fn page_loaded(&self) -> bool {
        self.page_loaded
    }

    pub fn arm_watchdog(&mut self, proxy: &EventLoopProxy<UserEvent>, runtime: &Handle) -> u64 {
        self.disarm_watchdog();
        self.seq = self.seq.wrapping_add(1);
        self.page_loaded = false;
        let seq = self.seq;
        let proxy = proxy.clone();
        self.watchdog = Some(
            runtime
                .spawn(async move {
                    tokio::time::sleep(LOAD_WATCHDOG_TIMEOUT).await;
                    let _ = proxy.send_event(UserEvent::LoadWatchdog(seq));
                })
                .abort_handle(),
        );
        seq
    }

    pub fn disarm_watchdog(&mut self) {
        if let Some(handle) = self.watchdog.take() {
            handle.abort();
        }
        self.seq = self.seq.wrapping_add(1);
    }

    pub fn mark_page_loaded(&mut self) {
        self.page_loaded = true;
    }

    pub fn matches_watchdog(&self, seq: u64) -> bool {
        self.seq == seq && self.watchdog.is_some()
    }

    #[allow(clippy::too_many_arguments)]
    pub fn show(
        &mut self,
        window: &Window,
        snapshot: &mut PlatformSnapshotLayer,
        host: &Host,
        proxy: &EventLoopProxy<UserEvent>,
        runtime: &Handle,
        kind: LoadErrorKind,
        bg_hex: &str,
    ) {
        self.disarm_watchdog();
        self.seq = self.seq.wrapping_add(1);
        let seq = self.seq;
        let port = current_loopback_port(host);
        let diagnosis = LoadDiagnosis {
            dpi_tool: None,
            loopback_ok: None,
            proxy_env: has_proxy_env(),
            port,
        };
        self.interaction = InteractionState::default();
        self.active = Some(ActiveError {
            seq,
            kind,
            diagnosis,
        });
        self.render_and_present(window, snapshot, host, bg_hex);

        let diag_proxy = proxy.clone();
        runtime.spawn(async move {
            let report = diagnose_load_failure(port).await;
            let _ = diag_proxy.send_event(UserEvent::LoadDiagnosisReady(seq, report));
        });
    }

    pub fn apply_diagnosis(
        &mut self,
        window: &Window,
        snapshot: &mut PlatformSnapshotLayer,
        host: &Host,
        bg_hex: &str,
        seq: u64,
        diagnosis: LoadDiagnosis,
    ) {
        let Some(active) = &mut self.active else {
            return;
        };
        if active.seq != seq {
            return;
        }
        active.diagnosis = diagnosis;
        self.render_and_present(window, snapshot, host, bg_hex);
    }

    pub fn on_resized(
        &mut self,
        window: &Window,
        snapshot: &mut PlatformSnapshotLayer,
        host: &Host,
        bg_hex: &str,
    ) {
        if self.active.is_some() {
            self.render_and_present(window, snapshot, host, bg_hex);
        }
    }

    pub fn dismiss(&mut self, window: &Window, snapshot: &mut PlatformSnapshotLayer) {
        self.disarm_watchdog();
        self.active = None;
        self.scene = None;
        self.interaction = InteractionState::default();
        snapshot.clear_and_hide(window);
    }

    pub fn handle_input(
        &mut self,
        window: &Window,
        snapshot: &mut PlatformSnapshotLayer,
        host: &Host,
        bg_hex: &str,
        input: OverlayInput,
    ) -> LoadErrorAction {
        if self.active.is_none() {
            return LoadErrorAction::None;
        }
        match input {
            OverlayInput::RetryKey => return LoadErrorAction::Retry,
            OverlayInput::CloseKey => return LoadErrorAction::Close,
            _ => {}
        }
        let Some(scene) = self.scene.as_ref() else {
            return LoadErrorAction::None;
        };
        let surface_input = match input {
            OverlayInput::Move(x, y) => {
                self.last_cursor = (x, y);
                SurfaceInput::PointerMove { x, y }
            }
            OverlayInput::Down(x, y) => {
                self.last_cursor = (x, y);
                SurfaceInput::PointerDown {
                    x,
                    y,
                    button: PointerButton::Left,
                }
            }
            OverlayInput::Up(x, y) => {
                self.last_cursor = (x, y);
                SurfaceInput::PointerUp {
                    x,
                    y,
                    button: PointerButton::Left,
                }
            }
            OverlayInput::Leave => SurfaceInput::PointerLeave,
            OverlayInput::RetryKey | OverlayInput::CloseKey => return LoadErrorAction::None,
        };
        let out =
            apply_input_to_scene(scene, Duration::ZERO, &mut self.interaction, &surface_input);
        let action =
            if matches!(input, OverlayInput::Down(_, _)) && self.interaction.pressed.is_none() {
                LoadErrorAction::DragWindow
            } else if let Some(clicked) = out.clicked {
                match clicked.as_str() {
                    BTN_RETRY => LoadErrorAction::Retry,
                    BTN_SAFE_RENDER => LoadErrorAction::EnableSafeRenderAndRestart,
                    BTN_OPEN_LOGS => LoadErrorAction::OpenLogs,
                    BTN_CLOSE => LoadErrorAction::Close,
                    _ => LoadErrorAction::None,
                }
            } else {
                LoadErrorAction::None
            };
        if out.state_changed && matches!(action, LoadErrorAction::None) {
            self.render_and_present(window, snapshot, host, bg_hex);
        }
        action
    }

    fn render_and_present(
        &mut self,
        window: &Window,
        snapshot: &mut PlatformSnapshotLayer,
        host: &Host,
        bg_hex: &str,
    ) {
        let Some(active) = &self.active else {
            return;
        };
        let size = window.inner_size();
        let scale = window.scale_factor().max(1.0);
        let logical_w = ((size.width as f64) / scale).max(360.0) as f32;
        let logical_h = ((size.height as f64) / scale).max(320.0) as f32;
        let bg = parse_rgba(bg_hex);

        let renderer = self.renderer.get_or_insert_with(|| {
            let mut r = Renderer::new();
            register_icons(r.cache());
            r
        });
        let fonts = self
            .fonts
            .get_or_insert_with(|| FontLoader::new(Some(Arc::new(scd_http::bundled_font_bytes))));
        let font = sync_font(fonts, renderer, host);

        let mode = host.boot().render_mode();
        let can_safe_render =
            scd_boot::render_mode::SUPPORTED && !mode.software_rendering && !mode.safe_render;
        let view = LoadErrorView {
            lang: current_lang(host),
            kind: active.kind.clone(),
            diagnosis: active.diagnosis.clone(),
            bg,
            can_safe_render,
            font,
        };
        let scene = build_load_error_scene(&view, logical_w, logical_h, scale as f32);
        let palette = modal_dialog_palette();
        if let Err(error) = renderer.render(&scene, &palette, Duration::ZERO, &self.interaction) {
            tracing::warn!(%error, "[MainWindow] failed to render native load error scene");
            return;
        }
        if let (Some((pw, ph)), Some(rgba)) = (renderer.dimensions(), renderer.premul_rgba())
            && let Some(image) = SnapshotImage::from_premul_rgba(rgba, pw, ph, scale)
        {
            snapshot.show_interactive_image(window, image, bg);
        }
        self.scene = Some(scene);
    }
}

fn sync_font(fonts: &mut FontLoader, renderer: &mut Renderer, host: &Host) -> FontFamily {
    let font_slice = host.themes().font();
    let theme_fonts = host.themes().active_theme_font_files();
    let custom_font = host.themes().custom_font_path();
    fonts.sync_from_theme(
        renderer.fonts(),
        &font_slice,
        &theme_fonts,
        custom_font.as_deref(),
    )
}

fn current_lang(host: &Host) -> Lang {
    let lang = host.app().state::<SettingsHandle>().read(|s| s.language);
    match lang {
        Language::En => Lang::En,
        Language::Ru => Lang::Ru,
        Language::Tr => Lang::Tr,
        Language::Ko => Lang::Ko,
        Language::Pt => Lang::Pt,
        Language::Es => Lang::Es,
        Language::Fr => Lang::Fr,
        Language::Uk => Lang::Uk,
        Language::De => Lang::De,
        Language::Ar => Lang::Ar,
        Language::Zh => Lang::Zh,
    }
}

fn current_loopback_port(host: &Host) -> u16 {
    Url::parse(&host.issue_main_url())
        .ok()
        .and_then(|u| u.port())
        .unwrap_or(0)
}

fn has_proxy_env() -> bool {
    [
        "HTTP_PROXY",
        "http_proxy",
        "HTTPS_PROXY",
        "https_proxy",
        "ALL_PROXY",
        "all_proxy",
    ]
    .iter()
    .any(|key| std::env::var(key).is_ok_and(|val| !val.trim().is_empty()))
}

async fn diagnose_load_failure(port: u16) -> LoadDiagnosis {
    let dpi_tool = detect_dpi_tool();
    let loopback_ok = if port > 0 {
        Some(probe_loopback_http(port).await)
    } else {
        None
    };
    LoadDiagnosis {
        dpi_tool,
        loopback_ok,
        proxy_env: has_proxy_env(),
        port,
    }
}

async fn probe_loopback_http(port: u16) -> bool {
    let probe = async {
        let mut stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).await.ok()?;
        let req = format!("HEAD / HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n");
        stream.write_all(req.as_bytes()).await.ok()?;
        let mut buf = [0u8; 32];
        let n = stream.read(&mut buf).await.ok()?;
        Some(n >= 12 && buf[..n].starts_with(b"HTTP/1."))
    };
    tokio::time::timeout(LOOPBACK_PROBE_TIMEOUT, probe)
        .await
        .ok()
        .flatten()
        .unwrap_or(false)
}

#[cfg(target_os = "linux")]
fn detect_dpi_tool() -> Option<String> {
    let entries = std::fs::read_dir("/proc").ok()?;
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(pid) = name.to_str() else {
            continue;
        };
        if !pid.bytes().all(|b| b.is_ascii_digit()) {
            continue;
        }
        let comm = std::fs::read_to_string(entry.path().join("comm")).unwrap_or_default();
        if let Some(found) = match_dpi_process_name(comm.trim()) {
            return Some(found.to_owned());
        }
    }
    None
}

#[cfg(not(target_os = "linux"))]
fn detect_dpi_tool() -> Option<String> {
    None
}

#[cfg_attr(not(any(target_os = "linux", test)), allow(dead_code))]
fn match_dpi_process_name(comm: &str) -> Option<&'static str> {
    let lower = comm.to_ascii_lowercase();
    if lower == "nfqws" || lower == "nfqws2" || lower.starts_with("zapret") {
        Some("zapret (nfqws)")
    } else if lower == "tpws" {
        Some("zapret (tpws)")
    } else if lower == "ciadpi" || lower == "byedpi" {
        Some("ByeDPI")
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::match_dpi_process_name;

    #[test]
    fn recognizes_linux_dpi_bypass_daemons() {
        assert_eq!(match_dpi_process_name("nfqws"), Some("zapret (nfqws)"));
        assert_eq!(match_dpi_process_name("nfqws2"), Some("zapret (nfqws)"));
        assert_eq!(
            match_dpi_process_name("zapret-rust"),
            Some("zapret (nfqws)")
        );
        assert_eq!(match_dpi_process_name("tpws"), Some("zapret (tpws)"));
        assert_eq!(match_dpi_process_name("ciadpi"), Some("ByeDPI"));
        assert_eq!(match_dpi_process_name("soundcloud-desk"), None);
    }
}
