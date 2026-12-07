use std::path::Path;
use std::sync::Arc;

use scd_host::Host;
use scd_opener::{NavigationPolicy, OpenerHandle};
use tao::dpi::PhysicalSize;
use tao::event_loop::EventLoopProxy;
use tao::window::Window;
use wry::http::HeaderMap;
use wry::http::header::{HeaderName, HeaderValue};
use wry::{DragDropEvent, NewWindowResponse, PageLoadEvent, WebContext, WebView, WebViewBuilder};

#[cfg(target_os = "linux")]
use tao::platform::unix::WindowExtUnix;
#[cfg(target_os = "linux")]
use wry::WebViewBuilderExtUnix;

#[cfg(windows)]
use tao::dpi::PhysicalPosition;
#[cfg(windows)]
use wry::Rect;

use crate::UserEvent;
use crate::config::parse_rgba;

pub fn web_context_for_dirs(cache_dir: &Path, local_data_dir: &Path) -> WebContext {
    #[cfg(windows)]
    {
        let _ = local_data_dir;
        WebContext::new(Some(cache_dir.to_path_buf()))
    }
    #[cfg(target_os = "linux")]
    {
        let _ = cache_dir;
        WebContext::new(Some(local_data_dir.to_path_buf()))
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        let _ = (cache_dir, local_data_dir);
        WebContext::new(None)
    }
}

const FIRST_PAINT_MSG: &str = "first-paint";

pub fn main_init_script(bg_hex: &str) -> String {
    let quoted = serde_json::to_string(bg_hex).unwrap_or_else(|_| "\"#08080a\"".to_owned());
    format!(
        concat!(
            "(function(){{",
            "var bg={quoted};",
            "if(document.documentElement)document.documentElement.style.background=bg;",
            "var sent=false;",
            "function check(){{",
            "if(sent||!document.querySelector('[data-ui=\"page\"]'))return;",
            "sent=true;obs.disconnect();",
            "requestAnimationFrame(function(){{requestAnimationFrame(function(){{",
            "if(window.ipc)window.ipc.postMessage('{FIRST_PAINT_MSG}');",
            "}});}});}}",
            "var obs=new MutationObserver(check);",
            "if(document.documentElement)obs.observe(document.documentElement,{{childList:true,subtree:true}});",
            "document.addEventListener('DOMContentLoaded',function(){{",
            "document.documentElement.style.background=bg;",
            "if(!sent){{obs.observe(document.documentElement,{{childList:true,subtree:true}});check();}}",
            "}},{{once:true}});",
            "}})();"
        ),
        quoted = quoted,
        FIRST_PAINT_MSG = FIRST_PAINT_MSG,
    )
}

pub fn build_main_webview(
    window: &Window,
    web_context: &mut WebContext,
    url: &str,
    auth_token: &str,
    bg_hex: &str,
    host: &Arc<Host>,
    proxy: &EventLoopProxy<UserEvent>,
) -> wry::Result<WebView> {
    let nav_opener = host.opener();
    let nav_policy = host.navigation_policy();
    let popup_opener = nav_opener.clone();
    let popup_policy = nav_policy.clone();
    let drop_host = Arc::clone(host);
    let load_proxy = proxy.clone();
    let paint_proxy = proxy.clone();
    let rgba = parse_rgba(bg_hex);
    let mut headers = HeaderMap::new();
    if let (Ok(name), Ok(value)) = (
        HeaderName::from_bytes(host.auth_header_name().as_bytes()),
        HeaderValue::from_str(auth_token),
    ) {
        headers.insert(name, value);
    }

    let builder = WebViewBuilder::new_with_web_context(web_context)
        .with_url_and_headers(url, headers)
        .with_background_color(rgba)
        .with_visible(true)
        .with_focused(true)
        .with_autoplay(true)
        .with_clipboard(true)
        .with_hotkeys_zoom(false)
        .with_devtools(cfg!(debug_assertions))
        .with_initialization_script(main_init_script(bg_hex))
        .with_ipc_handler(move |request| {
            if request.body() == FIRST_PAINT_MSG {
                let _ = paint_proxy.send_event(UserEvent::MainFirstPaint);
            }
        })
        .with_navigation_handler(move |target| nav_opener.handle_navigation(&nav_policy, &target))
        .with_new_window_req_handler(move |target, _| {
            popup_opener.handle_new_window(&popup_policy, &target);
            NewWindowResponse::Deny
        })
        .with_drag_drop_handler(move |event| {
            forward_drag_drop(&drop_host, event);
            true
        })
        .with_on_page_load_handler(move |event, _| {
            if matches!(event, PageLoadEvent::Finished) {
                let _ = load_proxy.send_event(UserEvent::MainPageLoaded);
            }
        });

    attach_main(builder, window)
}

pub fn build_flyout_webview(
    window: &Window,
    web_context: &mut WebContext,
    url: &str,
    opener: OpenerHandle,
    policy: NavigationPolicy,
) -> wry::Result<WebView> {
    let popup_opener = opener.clone();
    let popup_policy = policy.clone();
    let builder = WebViewBuilder::new_with_web_context(web_context)
        .with_url(url)
        .with_transparent(true)
        .with_visible(false)
        .with_focused(false)
        .with_autoplay(true)
        .with_clipboard(true)
        .with_hotkeys_zoom(false)
        .with_devtools(cfg!(debug_assertions))
        .with_navigation_handler(move |target| opener.handle_navigation(&policy, &target))
        .with_new_window_req_handler(move |target, _| {
            popup_opener.handle_new_window(&popup_policy, &target);
            NewWindowResponse::Deny
        });

    attach_standard(builder, window)
}

pub fn resize_main_webview(webview: &WebView, size: PhysicalSize<u32>) {
    #[cfg(windows)]
    {
        let _ = webview.set_bounds(Rect {
            position: PhysicalPosition::new(0, 0).into(),
            size: size.into(),
        });
    }
    #[cfg(not(windows))]
    let _ = (webview, size);
}

fn attach_main(builder: WebViewBuilder<'_>, window: &Window) -> wry::Result<WebView> {
    #[cfg(target_os = "linux")]
    {
        let vbox = window
            .default_vbox()
            .ok_or(wry::Error::UnsupportedWindowHandle)?;
        builder.build_gtk(vbox)
    }
    #[cfg(windows)]
    {
        let size = window.inner_size();
        builder
            .with_bounds(Rect {
                position: PhysicalPosition::new(0, 0).into(),
                size: size.into(),
            })
            .build_as_child(window)
    }
    #[cfg(not(any(target_os = "linux", windows)))]
    {
        builder.build(window)
    }
}

pub fn forward_drag_drop(host: &Host, event: DragDropEvent) {
    match event {
        DragDropEvent::Enter { paths, .. } => host.drag_enter(&paths),
        DragDropEvent::Leave => host.drag_leave(),
        DragDropEvent::Drop { paths, .. } => host.drop_paths(paths),
        _ => {}
    }
}

pub fn attach_standard(builder: WebViewBuilder<'_>, window: &Window) -> wry::Result<WebView> {
    #[cfg(target_os = "linux")]
    {
        let vbox = window
            .default_vbox()
            .ok_or(wry::Error::UnsupportedWindowHandle)?;
        builder.build_gtk(vbox)
    }
    #[cfg(not(target_os = "linux"))]
    {
        builder.build(window)
    }
}

#[cfg(test)]
#[path = "webview_tests.rs"]
mod tests;
