use std::ffi::CStr;

use objc2::msg_send;
use objc2::runtime::AnyClass;
use objc2_foundation::NSString;

use crate::types::{CaptureError, CaptureSource};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MicPermission {
    Granted,
    Denied,
    Undetermined,
    Unknown,
}

pub fn mic_permission() -> MicPermission {
    #[link(name = "AVFoundation", kind = "framework")]
    unsafe extern "C" {}

    let Some(class) = AnyClass::get(c"AVCaptureDevice") else {
        return MicPermission::Unknown;
    };
    let media = NSString::from_str("soun");
    let raw: isize = unsafe { msg_send![class, authorizationStatusForMediaType: &*media] };
    match raw {
        0 => MicPermission::Undetermined,
        1 | 2 => MicPermission::Denied,
        3 => MicPermission::Granted,
        _ => MicPermission::Unknown,
    }
}

pub fn check_mic_permission() -> Result<(), CaptureError> {
    if mic_permission() == MicPermission::Denied {
        return Err(CaptureError::PermissionDenied(CaptureSource::Mic));
    }
    Ok(())
}

pub fn process_tap_supported() -> bool {
    #[link(name = "CoreAudio", kind = "framework")]
    unsafe extern "C" {}

    let sym = unsafe { lookup_symbol(c"AudioHardwareCreateProcessTap") };
    !sym.is_null() && AnyClass::get(c"CATapDescription").is_some()
}

pub(crate) unsafe fn lookup_symbol(name: &CStr) -> *mut libc::c_void {
    unsafe { libc::dlsym(libc::RTLD_DEFAULT, name.as_ptr()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mic_permission_returns_valid_status() {
        let status = mic_permission();
        assert!(matches!(
            status,
            MicPermission::Granted
                | MicPermission::Denied
                | MicPermission::Undetermined
                | MicPermission::Unknown
        ));
    }

    #[test]
    fn process_tap_probe_does_not_panic() {
        let _ = process_tap_supported();
    }
}
