#[cfg(unix)]
mod appimage;
mod download;
mod harness;
mod install;
mod kind;
#[cfg(target_os = "macos")]
mod macos;
mod manifest;
mod manual;
mod server;
mod service;
mod signature;
