use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use tao::event::WindowEvent as TaoWindowEvent;
use tao::event_loop::EventLoopWindowTarget;
use tao::window::{Window, WindowId};
use tokio::sync::oneshot;
use wry::{WebContext, WebView};

use super::cookies::flush_pending_cookies;
use super::port::{TraceFn, WindowCommand, WindowError, WindowShared};
use super::stealth;
use super::tao_port::{create_tao_window, make_web_context};
use crate::guard::{self, FetchRequest, FetchResponse};
use crate::rules::{CloseRules, WindowEvent, WindowOpenOptions};

struct ActiveWindow {
    window: Window,
    webview: WebView,
    shared: Arc<Mutex<WindowShared>>,
    bridge_event: String,
}

pub struct WindowHost {
    web_context: WebContext,
    active: Option<ActiveWindow>,
    next_fetch_id: AtomicU64,
    trace: Option<TraceFn>,
}

impl WindowHost {
    pub fn new(data_dir: Option<PathBuf>) -> Self {
        Self {
            web_context: make_web_context(data_dir),
            active: None,
            next_fetch_id: AtomicU64::new(1),
            trace: None,
        }
    }

    pub fn with_trace(mut self, trace: TraceFn) -> Self {
        self.trace = Some(trace);
        self
    }

    pub fn owns(&self, id: WindowId) -> bool {
        self.active.as_ref().is_some_and(|a| a.window.id() == id)
    }

    pub fn close(&mut self) {
        self.close_internal("closed");
    }

    pub fn on_window_event(&mut self, id: WindowId, event: &TaoWindowEvent<'_>) -> bool {
        if !self.owns(id) {
            return false;
        }
        if matches!(event, TaoWindowEvent::CloseRequested) {
            self.close_internal("user_closed");
        }
        true
    }

    pub fn handle<E: 'static>(&mut self, target: &EventLoopWindowTarget<E>, cmd: WindowCommand) {
        match cmd {
            WindowCommand::Open {
                opts,
                allowed_hosts,
                page_hosts,
                reply,
            } => {
                let res = self.open_internal(target, *opts, allowed_hosts, page_hosts);
                let _ = reply.send(res);
            }
            WindowCommand::Navigate {
                url,
                close_on,
                reply,
            } => {
                let res = self.navigate_internal(url, close_on.map(|rules| *rules));
                let _ = reply.send(res);
            }
            WindowCommand::WaitEvent { close_on, reply } => {
                self.wait_internal(close_on.map(|rules| *rules), reply);
            }
            WindowCommand::Fetch { req, reply } => {
                self.fetch_internal(req, reply);
            }
            WindowCommand::ManualDone { reply } => {
                if let Some(active) = &self.active
                    && let Ok(mut shared) = active.shared.lock()
                    && shared.close_on.manual_done
                {
                    let url = shared.current_url.clone();
                    shared.deliver_event(WindowEvent::new("manual_done", url));
                }
                let _ = reply.send(());
            }
            WindowCommand::Close { reply } => {
                self.close_internal("closed");
                let _ = reply.send(());
            }
        }
    }

    fn open_internal<E: 'static>(
        &mut self,
        target: &EventLoopWindowTarget<E>,
        opts: WindowOpenOptions,
        allowed_hosts: Vec<String>,
        page_hosts: Vec<String>,
    ) -> Result<(), WindowError> {
        if !guard::page_on(&opts.url, &page_hosts) {
            return Err(WindowError::Denied("page_host".to_owned()));
        }
        if let Some(active) = &self.active {
            flush_pending_cookies(&active.webview, &active.shared);
            if let Ok(mut shared) = active.shared.lock() {
                shared.allowed_hosts = allowed_hosts;
                shared.page_hosts = page_hosts;
                shared.close_on = opts.close_on;
                shared.current_url = Some(opts.url.clone());
                shared.last_load = None;
                shared.pending_event = None;
            }
            if let Some(title) = opts.title.as_deref() {
                active.window.set_title(title);
            }
            active.window.set_visible(opts.visible);
            if opts.visible {
                active.window.set_focus();
            }
            return active
                .webview
                .load_url(&opts.url)
                .map_err(|error| WindowError::Platform(error.to_string()));
        }

        let shared = Arc::new(Mutex::new(WindowShared::new(
            allowed_hosts,
            page_hosts,
            opts.close_on.clone(),
            opts.url.clone(),
            self.trace.clone(),
        )));
        let bridge_event = stealth::generate_event_name();
        let bridge_js = stealth::build_bridge_script(&bridge_event);
        let (window, webview) = create_tao_window(
            target,
            &mut self.web_context,
            &opts,
            &bridge_js,
            Arc::clone(&shared),
        )?;
        self.active = Some(ActiveWindow {
            window,
            webview,
            shared,
            bridge_event,
        });
        Ok(())
    }

    fn navigate_internal(
        &mut self,
        url: String,
        close_on: Option<CloseRules>,
    ) -> Result<(), WindowError> {
        if let Some(active) = &self.active {
            flush_pending_cookies(&active.webview, &active.shared);
        }
        let active = self.active.as_ref().ok_or(WindowError::NotOpen)?;
        let allowed = active
            .shared
            .lock()
            .map(|s| guard::page_on(&url, &s.page_hosts))
            .unwrap_or(false);
        if !allowed {
            return Err(WindowError::Denied("page_host".to_owned()));
        }
        if let Ok(mut shared) = active.shared.lock() {
            if let Some(rules) = close_on {
                shared.close_on = rules;
            }
            shared.current_url = Some(url.clone());
            shared.last_load = None;
            shared.pending_event = None;
        }
        active
            .webview
            .load_url(&url)
            .map_err(|error| WindowError::Platform(error.to_string()))
    }

    fn wait_internal(&mut self, close_on: Option<CloseRules>, reply: oneshot::Sender<WindowEvent>) {
        let Some(active) = &self.active else {
            let _ = reply.send(WindowEvent::new("user_closed", None));
            return;
        };
        if let Ok(mut shared) = active.shared.lock() {
            if let Some(rules) = close_on {
                shared.close_on = rules;
            }
            if let Some(event) = shared.pending_event.take() {
                let _ = reply.send(event);
                return;
            }
            if let Some((kind, url)) = shared.last_load.clone()
                && let Some(matched) = shared.close_on.check_load(kind, &url)
            {
                let _ = reply.send(matched);
                return;
            }
            if let Some(url) = shared.current_url.clone()
                && let Some(matched) = shared.close_on.check_navigation(&url)
            {
                let _ = reply.send(matched);
                return;
            }
            shared.waiter = Some(reply);
        }
    }

    fn fetch_internal(&mut self, req: FetchRequest, reply: oneshot::Sender<FetchResponse>) {
        if let Some(active) = &self.active {
            flush_pending_cookies(&active.webview, &active.shared);
        }
        let Some(active) = &self.active else {
            let _ = reply.send(FetchResponse {
                status: 0,
                headers: Vec::new(),
                body: String::new(),
                error: Some("window_not_open".to_owned()),
            });
            return;
        };
        let id = self.next_fetch_id.fetch_add(1, Ordering::Relaxed);
        let payload = match serde_json::to_string(&req) {
            Ok(json) => json,
            Err(error) => {
                let _ = reply.send(FetchResponse {
                    status: 0,
                    headers: Vec::new(),
                    body: String::new(),
                    error: Some(error.to_string()),
                });
                return;
            }
        };
        if let Ok(mut shared) = active.shared.lock() {
            shared.fetches.insert(id, reply);
        }
        let event_json =
            serde_json::to_string(&active.bridge_event).unwrap_or_else(|_| "\"\"".to_owned());
        let script = format!(
            "try{{const ev=new CustomEvent({event_json},{{cancelable:true,detail:{{id:{id},req:{payload}}}}});if(window.dispatchEvent(ev)){{if(window.ipc)window.ipc.postMessage(JSON.stringify({{kind:'fetch_result',id:{id},status:0,headers:[],body:'',error:'bridge_not_ready'}}));}}}}catch(e){{if(window.ipc)window.ipc.postMessage(JSON.stringify({{kind:'fetch_result',id:{id},status:0,headers:[],body:'',error:String(e)}}));}}"
        );
        if let Err(error) = active.webview.evaluate_script(&script)
            && let Ok(mut shared) = active.shared.lock()
            && let Some(tx) = shared.fetches.remove(&id)
        {
            let _ = tx.send(FetchResponse {
                status: 0,
                headers: Vec::new(),
                body: String::new(),
                error: Some(error.to_string()),
            });
        }
    }

    fn close_internal(&mut self, reason: &str) {
        if let Some(active) = self.active.take()
            && let Ok(mut shared) = active.shared.lock()
        {
            let url = shared.current_url.clone();
            shared.fail_all_fetches(reason);
            shared.deliver_event(WindowEvent::new(reason, url));
        }
    }
}
