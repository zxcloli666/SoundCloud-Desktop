use std::sync::{Arc, Mutex};
use std::time::Instant;

use accesskit::TreeUpdate;
use scd_paint::Rect;
use tao::window::Window;

use crate::a11y::A11yShared;
use crate::types::{
    A11yAction, SurfaceCapabilities, SurfaceConfig, SurfaceError, SurfaceEventSink, WindowMaterial,
    WindowMode,
};

pub(crate) struct PlatformSurface;

impl PlatformSurface {
    pub(crate) fn new(
        _window: &Window,
        _config: &SurfaceConfig,
        _sink: SurfaceEventSink,
        _shared_a11y: Arc<Mutex<A11yShared>>,
        _on_a11y: Arc<dyn Fn(A11yAction) + Send + Sync>,
    ) -> Result<Self, SurfaceError> {
        Ok(Self)
    }

    pub(crate) fn present(
        &mut self,
        _rgba_premul: &[u8],
        _width: u32,
        _height: u32,
        _scale: f64,
        _damage: Option<Rect>,
    ) -> Result<usize, SurfaceError> {
        Err(SurfaceError::Platform(
            "native presentation surfaces are unavailable on Android".into(),
        ))
    }

    pub(crate) fn set_frame_pacing(
        &mut self,
        _next_deadline: Option<Instant>,
        _max_fps: Option<f32>,
    ) {
    }

    pub(crate) fn update_accessibility(&mut self, _update: TreeUpdate) {}

    pub(crate) fn set_mode(&mut self, _mode: WindowMode) -> Result<(), SurfaceError> {
        Ok(())
    }

    pub(crate) fn set_always_on_top(&mut self, _enabled: bool) -> Result<(), SurfaceError> {
        Ok(())
    }

    pub(crate) fn reassert_topmost(&self) {}

    pub(crate) fn set_click_through(&mut self, _enabled: bool) -> Result<(), SurfaceError> {
        Ok(())
    }

    pub(crate) fn set_material(&mut self, _material: WindowMaterial) -> Result<(), SurfaceError> {
        Ok(())
    }

    pub(crate) fn set_skip_taskbar(&mut self, _skip: bool) {}

    pub(crate) fn set_visible(&mut self, _visible: bool) {}

    pub(crate) fn capabilities(&self) -> SurfaceCapabilities {
        SurfaceCapabilities {
            backend: "none",
            pacer: "none",
            on_top_no_focus: false,
            click_through: false,
            active_material: WindowMaterial::None,
            on_top_unavailable_reason: Some("native surfaces are unavailable on Android".into()),
        }
    }
}
