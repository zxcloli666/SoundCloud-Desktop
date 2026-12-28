#![cfg_attr(target_os = "android", allow(dead_code))]

pub mod a11y;
mod dirty;
mod input;
mod pacer;
mod platform;
mod surface;
mod surface_ops;
mod types;
mod window;

pub use input::{SceneInputOutcome, apply_input_to_scene};
pub use surface::SurfaceWindow;
pub use tao;
pub use types::{
    A11yAction, KeyCode, Modifiers, MonitorInfo, PointerButton, PresentMode, PresentStats,
    SurfaceCapabilities, SurfaceConfig, SurfaceError, SurfaceEvent, SurfaceEventSink, SurfaceInput,
    WindowMaterial, WindowMode,
};
