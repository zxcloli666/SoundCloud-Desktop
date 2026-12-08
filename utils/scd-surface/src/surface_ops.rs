use crate::surface::SurfaceWindow;
use crate::types::MonitorInfo;

impl SurfaceWindow {
    pub fn monitors(&self) -> Vec<MonitorInfo> {
        let found = MonitorInfo::from_window(&self.window);
        #[cfg(target_os = "macos")]
        if found.is_empty()
            && let Some(mtm) = objc2_foundation::MainThreadMarker::new()
        {
            return crate::platform::macos_panel::fallback_monitors(mtm);
        }
        found
    }

    pub fn outer_position(&self) -> Option<(f64, f64)> {
        #[cfg(target_os = "macos")]
        {
            Some(self.platform.outer_position())
        }
        #[cfg(not(target_os = "macos"))]
        {
            self.window.outer_position().ok().map(|p| {
                let logical = p.to_logical::<f64>(self.scale_factor.max(1.0));
                (logical.x, logical.y)
            })
        }
    }

    pub fn cursor_position(&self) -> Option<(f64, f64)> {
        #[cfg(target_os = "macos")]
        {
            Some(self.platform.cursor_position())
        }
        #[cfg(target_os = "windows")]
        {
            use windows::Win32::Foundation::POINT;
            use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;
            let mut pt = POINT::default();
            let ok = unsafe { GetCursorPos(&mut pt).is_ok() };
            if ok {
                let scale = self.scale_factor.max(1.0);
                Some((f64::from(pt.x) / scale, f64::from(pt.y) / scale))
            } else {
                None
            }
        }
        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        {
            None
        }
    }

    pub fn set_corner_radius(&mut self, radius: f64) {
        #[cfg(target_os = "macos")]
        self.platform.set_corner_radius(radius);
        #[cfg(not(target_os = "macos"))]
        let _ = radius;
    }
}
