#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
mod macos_iosurface;
#[cfg(target_os = "macos")]
mod macos_keys;
#[cfg(target_os = "macos")]
mod macos_pacer;
#[cfg(target_os = "macos")]
pub(crate) mod macos_panel;
#[cfg(target_os = "macos")]
pub(crate) mod macos_pin;
#[cfg(target_os = "macos")]
pub(crate) mod macos_view;

#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "windows")]
mod windows_dcomp;
#[cfg(target_os = "windows")]
mod windows_dwm;
#[cfg(target_os = "windows")]
mod windows_layered;
#[cfg(target_os = "windows")]
mod windows_pacer;

#[cfg(target_os = "android")]
mod android;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub(crate) mod linux_wayland;
#[cfg(target_os = "linux")]
mod linux_wayland_helpers;
#[cfg(target_os = "linux")]
mod linux_wayland_present;
#[cfg(target_os = "linux")]
pub(crate) mod linux_wayland_shm;
#[cfg(target_os = "linux")]
mod linux_x11;
#[cfg(target_os = "linux")]
mod linux_x11_helpers;
#[cfg(target_os = "linux")]
mod linux_x11_shm;

#[cfg(target_os = "android")]
pub(crate) use android::PlatformSurface;
#[cfg(target_os = "linux")]
pub(crate) use linux::PlatformSurface;
#[cfg(target_os = "macos")]
pub(crate) use macos::PlatformSurface;
#[cfg(target_os = "windows")]
pub(crate) use windows::PlatformSurface;
#[cfg(target_os = "windows")]
pub(crate) use windows_dcomp::{DCompSeed, prepare_dcomp};
