#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;

use sc_netcheck::{EnvInfo, ServiceState};

#[cfg(target_os = "linux")]
use self::linux as os;
#[cfg(target_os = "macos")]
use self::macos as os;
#[cfg(target_os = "windows")]
use self::windows as os;

#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
mod os {
    pub async fn detect() -> sc_netcheck::EnvInfo {
        sc_netcheck::EnvInfo::default()
    }
}

pub async fn detect() -> EnvInfo {
    os::detect().await
}

#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub(crate) fn service_state_from_code(code: u32) -> Option<ServiceState> {
    match code {
        1 => Some(ServiceState::Stopped),
        2 => Some(ServiceState::StartPending),
        3 => Some(ServiceState::StopPending),
        4 => Some(ServiceState::Running),
        5 => Some(ServiceState::ContinuePending),
        6 => Some(ServiceState::PausePending),
        7 => Some(ServiceState::Paused),
        _ => None,
    }
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
async fn blocking<T: Default + Send + 'static>(job: impl FnOnce() -> T + Send + 'static) -> T {
    match tokio::task::spawn_blocking(job).await {
        Ok(found) => found,
        Err(error) => {
            tracing::warn!(%error, "environment scan failed");
            T::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use sc_netcheck::ServiceState;

    use super::service_state_from_code;

    #[test]
    fn maps_windows_service_status_codes() {
        assert_eq!(service_state_from_code(1), Some(ServiceState::Stopped));
        assert_eq!(service_state_from_code(2), Some(ServiceState::StartPending));
        assert_eq!(service_state_from_code(3), Some(ServiceState::StopPending));
        assert_eq!(service_state_from_code(4), Some(ServiceState::Running));
        assert_eq!(
            service_state_from_code(5),
            Some(ServiceState::ContinuePending)
        );
        assert_eq!(service_state_from_code(6), Some(ServiceState::PausePending));
        assert_eq!(service_state_from_code(7), Some(ServiceState::Paused));
        assert_eq!(service_state_from_code(0), None);
        assert_eq!(service_state_from_code(99), None);
    }
}
