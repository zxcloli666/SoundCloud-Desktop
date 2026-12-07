pub mod a11y;
mod dirty;
mod input;
mod pacer;
mod platform;
mod surface;
mod types;

pub use input::{SceneInputOutcome, apply_input_to_scene};
pub use surface::SurfaceWindow;
pub use tao;
pub use types::{
    A11yAction, KeyCode, Modifiers, MonitorInfo, PointerButton, PresentMode, PresentStats,
    SurfaceCapabilities, SurfaceConfig, SurfaceError, SurfaceEvent, SurfaceInput, WindowMaterial,
    WindowMode,
};
