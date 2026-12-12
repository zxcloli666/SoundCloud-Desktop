use std::sync::Arc;

use scd_paint::LayerId;
use tao::window::Window;
use thiserror::Error;

pub type SurfaceEventSink = Arc<dyn Fn(SurfaceEvent) -> bool + Send + Sync>;

#[derive(Debug, Error)]
pub enum SurfaceError {
    #[error("window creation failed: {0}")]
    WindowCreate(String),
    #[error("present failed: {0}")]
    Present(String),
    #[error("mode {mode:?} unsupported: {reason}")]
    UnsupportedMode { mode: WindowMode, reason: String },
    #[error("platform error: {0}")]
    Platform(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WindowMode {
    #[default]
    Normal,
    OverlayNoFocus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WindowMaterial {
    #[default]
    None,
    Acrylic,
    Mica,
    Vibrancy,
    KdeBlur,
    Auto,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PresentMode {
    #[default]
    Auto,
    Compatibility,
}

#[derive(Debug, Clone)]
pub struct SurfaceConfig {
    pub title: String,
    pub width: f64,
    pub height: f64,
    pub position: Option<(f64, f64)>,
    pub mode: WindowMode,
    pub material: WindowMaterial,
    pub present_mode: PresentMode,
    pub click_through: bool,
    pub always_on_top: bool,
    pub skip_taskbar: bool,
    pub resizable: bool,
    pub visible: bool,
    pub dark: bool,
    pub corner_radius: f64,
}

impl Default for SurfaceConfig {
    fn default() -> Self {
        Self {
            title: "SoundCloud".to_string(),
            width: 360.0,
            height: 120.0,
            position: None,
            mode: WindowMode::Normal,
            material: WindowMaterial::None,
            present_mode: PresentMode::Auto,
            click_through: false,
            always_on_top: false,
            skip_taskbar: false,
            resizable: false,
            visible: true,
            dark: true,
            corner_radius: 16.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SurfaceCapabilities {
    pub backend: &'static str,
    pub pacer: &'static str,
    pub on_top_no_focus: bool,
    pub click_through: bool,
    pub active_material: WindowMaterial,
    pub on_top_unavailable_reason: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PresentStats {
    pub last_bytes: usize,
    pub total_bytes: u64,
    pub frames: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MonitorInfo {
    pub name: Option<String>,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub scale_factor: f64,
    pub is_primary: bool,
}

impl MonitorInfo {
    pub(crate) fn from_window(window: &Window) -> Vec<Self> {
        let primary = window.primary_monitor().map(|m| m.position());
        window
            .available_monitors()
            .map(|m| {
                let pos = m.position();
                let sz = m.size();
                Self {
                    name: m.name(),
                    x: pos.x,
                    y: pos.y,
                    width: sz.width,
                    height: sz.height,
                    scale_factor: m.scale_factor(),
                    is_primary: primary == Some(pos),
                }
            })
            .collect()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointerButton {
    Left,
    Right,
    Middle,
    Other(u16),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Modifiers {
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub meta: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyCode {
    Char(char),
    Escape,
    Enter,
    Space,
    Tab,
    Backspace,
    ArrowUp,
    ArrowDown,
    ArrowLeft,
    ArrowRight,
    Unknown,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SurfaceInput {
    PointerMove {
        x: f32,
        y: f32,
    },
    PointerDown {
        x: f32,
        y: f32,
        button: PointerButton,
    },
    PointerUp {
        x: f32,
        y: f32,
        button: PointerButton,
    },
    PointerLeave,
    Wheel {
        x: f32,
        y: f32,
        delta_x: f32,
        delta_y: f32,
    },
    KeyDown {
        key: KeyCode,
        text: Option<String>,
        modifiers: Modifiers,
    },
    KeyUp {
        key: KeyCode,
        modifiers: Modifiers,
    },
    ScaleChanged {
        scale: f64,
    },
    Resized {
        width: u32,
        height: u32,
    },
    Focused(bool),
    CloseRequested,
}

impl SurfaceInput {
    pub fn is_pointer(&self) -> bool {
        matches!(
            self,
            Self::PointerMove { .. }
                | Self::PointerDown { .. }
                | Self::PointerUp { .. }
                | Self::PointerLeave
                | Self::Wheel { .. }
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum A11yAction {
    Click(LayerId),
    Focus(LayerId),
}

#[derive(Debug, Clone, PartialEq)]
pub enum SurfaceEvent {
    Input(SurfaceInput),
    A11y(A11yAction),
    FrameTick,
}
