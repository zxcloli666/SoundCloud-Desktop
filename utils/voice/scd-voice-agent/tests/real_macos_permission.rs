#![cfg(target_os = "macos")]

use voice_audio::error::ErrorCode;
use voice_audio::permission::{Permission, check, status};

#[test]
#[ignore = "real OS session, CI step Real OS session"]
fn macos_mic_permission_queries_avcapturedevice_and_matches_check() {
    let current = status();
    assert_ne!(
        current,
        Permission::Unknown,
        "AVCaptureDevice authorizationStatusForMediaType must return a known status"
    );
    match current {
        Permission::Denied => {
            let err = check().expect_err("denied permission must fail check");
            assert_eq!(err.code, ErrorCode::MicDenied);
        }
        Permission::Granted | Permission::Undetermined => {
            check().expect("granted or undetermined permission must pass check");
        }
        Permission::Unknown => unreachable!(),
    }
}
