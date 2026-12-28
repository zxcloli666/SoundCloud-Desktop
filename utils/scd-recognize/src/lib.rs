#![cfg_attr(target_os = "android", allow(dead_code))]

mod cpal_worker;
#[cfg(any(target_os = "linux", test))]
mod linux;
#[cfg(target_os = "macos")]
mod macos_perm;
#[cfg(target_os = "macos")]
mod macos_tap;
#[cfg(target_os = "macos")]
mod macos_tap_ffi;
mod types;

pub use types::{
    AudioCapture, CHUNK_CHANNEL_CAP, CaptureCaps, CaptureError, CaptureSession, CaptureSource,
    PcmChunk,
};

#[derive(Debug, Default, Clone, Copy)]
pub struct DesktopAudioCapture;

impl DesktopAudioCapture {
    pub fn new() -> Self {
        Self
    }
}

impl AudioCapture for DesktopAudioCapture {
    fn capabilities(&self) -> CaptureCaps {
        #[cfg(target_os = "macos")]
        {
            CaptureCaps {
                mic: cpal_worker::has_default_mic(),
                system_audio: macos_perm::process_tap_supported(),
                system_audio_needs_permission: true,
            }
        }
        #[cfg(target_os = "windows")]
        {
            CaptureCaps {
                mic: cpal_worker::has_default_mic(),
                system_audio: cpal_worker::has_default_output(),
                system_audio_needs_permission: false,
            }
        }
        #[cfg(target_os = "linux")]
        {
            CaptureCaps {
                mic: linux::default_mic_source().is_some() || cpal_worker::has_default_mic(),
                system_audio: linux::default_monitor().is_some(),
                system_audio_needs_permission: false,
            }
        }
        #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
        {
            CaptureCaps::default()
        }
    }

    fn start(&self, source: CaptureSource) -> Result<CaptureSession, CaptureError> {
        match source {
            CaptureSource::Mic => start_mic(),
            CaptureSource::System => start_system(),
        }
    }
}

fn start_mic() -> Result<CaptureSession, CaptureError> {
    #[cfg(target_os = "macos")]
    {
        macos_perm::check_mic_permission()?;
        cpal_worker::start_mic()
    }
    #[cfg(target_os = "windows")]
    {
        cpal_worker::start_mic()
    }
    #[cfg(target_os = "linux")]
    {
        linux::start_mic()
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        Err(CaptureError::Unsupported(CaptureSource::Mic))
    }
}

fn start_system() -> Result<CaptureSession, CaptureError> {
    #[cfg(target_os = "macos")]
    {
        macos_tap::start_system_tap()
    }
    #[cfg(target_os = "windows")]
    {
        cpal_worker::start_wasapi_loopback()
    }
    #[cfg(target_os = "linux")]
    {
        linux::start_system()
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        Err(CaptureError::Unsupported(CaptureSource::System))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_capture_reports_capabilities() {
        let capture = DesktopAudioCapture::new();
        let caps = capture.capabilities();
        #[cfg(target_os = "macos")]
        assert!(caps.system_audio_needs_permission);
        #[cfg(not(target_os = "macos"))]
        assert!(!caps.system_audio_needs_permission);
    }

    #[test]
    fn error_messages_are_non_empty() {
        for err in [
            CaptureError::PermissionDenied(CaptureSource::Mic),
            CaptureError::PermissionDenied(CaptureSource::System),
            CaptureError::Unsupported(CaptureSource::System),
            CaptureError::NoDevice(CaptureSource::Mic),
            CaptureError::DeviceLost("gone".into()),
        ] {
            assert!(!err.to_string().is_empty());
        }
    }
}
