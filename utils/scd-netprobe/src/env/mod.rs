#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;

use sc_netcheck::EnvInfo;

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
