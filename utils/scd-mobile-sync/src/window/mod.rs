mod cookies;
mod host;
mod ipc;
mod port;
mod stealth;
mod tao_port;

pub use host::WindowHost;
pub use port::{NoopWebView, TraceFn, WebViewPort, WindowCommand, WindowError};
pub use tao_port::TaoWindowPort;

#[cfg(test)]
use std::sync::{Arc, Mutex};

#[cfg(test)]
use wry::PageLoadEvent;

#[cfg(test)]
use crate::rules::{CloseRules, LoadEventKind, WindowEvent};

#[cfg(test)]
use cookies::{cookie_domain_applies_to_host, parse_allowed_cookie};

#[cfg(test)]
use ipc::{handle_ipc, handle_navigation, handle_page_load};

#[cfg(test)]
use port::WindowShared;

#[cfg(test)]
#[path = "../window_tests.rs"]
mod tests;
