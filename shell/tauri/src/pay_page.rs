use std::future::Future;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use async_trait::async_trait;
use sc_pay::{PayPageJudge, PayWindow, PayWindowEnd};
use tauri::webview::{NewWindowResponse, PageLoadEvent};
use tauri::{AppHandle, Url, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent};
use tokio::sync::oneshot;

const LABEL: &str = "pay-page";
const TITLE: &str = "SoundCloud Desktop";
const SIZE: (f64, f64) = (480.0, 760.0);
const MIN_SIZE: (f64, f64) = (360.0, 520.0);

trait Judge: Clone + Send + Sync + 'static {
    fn allows(&self, url: &str) -> bool;

    fn check(&self, url: String) -> impl Future<Output = bool> + Send;
}

impl Judge for PayPageJudge {
    fn allows(&self, url: &str) -> bool {
        PayPageJudge::allows(self, url)
    }

    fn check(&self, url: String) -> impl Future<Output = bool> + Send {
        PayPageJudge::check(self, url)
    }
}

#[derive(Clone)]
struct Visit<J> {
    judge: J,
    end: Arc<Mutex<Option<oneshot::Sender<PayWindowEnd>>>>,
}

impl<J: Judge> Visit<J> {
    fn new(judge: J) -> (Self, oneshot::Receiver<PayWindowEnd>) {
        let (end, ended) = oneshot::channel();
        let visit = Self {
            judge,
            end: Arc::new(Mutex::new(Some(end))),
        };
        (visit, ended)
    }

    fn navigates(&self, url: &Url) -> bool {
        let allowed = self.judge.allows(url.as_str());
        if !allowed {
            tracing::warn!(
                scheme = url.scheme(),
                host = url.host_str().unwrap_or_default(),
                "[PayPage] navigation blocked"
            );
        }
        allowed
    }

    async fn loaded(self, url: String) {
        if self.judge.check(url).await {
            self.end(PayWindowEnd::Done);
        }
    }

    fn end(&self, how: PayWindowEnd) {
        let end = self
            .end
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        if let Some(end) = end {
            let _ = end.send(how);
        }
    }
}

struct Shown(WebviewWindow);

impl Drop for Shown {
    fn drop(&mut self) {
        let _ = self.0.destroy();
    }
}

pub struct PayPage {
    app: AppHandle,
    shown: Mutex<Option<WebviewWindow>>,
    opened: AtomicU64,
}

impl PayPage {
    pub fn new(app: AppHandle) -> Self {
        Self {
            app,
            shown: Mutex::new(None),
            opened: AtomicU64::new(0),
        }
    }
}

#[async_trait]
impl PayWindow for PayPage {
    async fn open(&self, url: String, judge: PayPageJudge) -> PayWindowEnd {
        let Ok(page) = Url::parse(&url) else {
            return PayWindowEnd::Failed;
        };
        self.close();
        let label = format!("{LABEL}-{}", self.opened.fetch_add(1, Ordering::Relaxed));
        let (visit, ended) = Visit::new(judge);
        let gate = visit.clone();
        let loads = visit.clone();
        let built = WebviewWindowBuilder::new(&self.app, label, WebviewUrl::External(page))
            .title(TITLE)
            .inner_size(SIZE.0, SIZE.1)
            .min_inner_size(MIN_SIZE.0, MIN_SIZE.1)
            .center()
            .focused(true)
            .incognito(true)
            .on_navigation(move |url| gate.navigates(url))
            .on_new_window(|_, _| NewWindowResponse::Deny)
            .on_page_load(move |_, load| {
                if load.event() == PageLoadEvent::Started {
                    tauri::async_runtime::spawn(loads.clone().loaded(load.url().to_string()));
                }
            })
            .build();
        let window = match built {
            Ok(window) => Shown(window),
            Err(error) => {
                tracing::warn!(%error, "[PayPage] window failed");
                return PayWindowEnd::Failed;
            }
        };
        window.0.on_window_event(move |event| {
            if matches!(
                event,
                WindowEvent::CloseRequested { .. } | WindowEvent::Destroyed
            ) {
                visit.end(PayWindowEnd::Closed);
            }
        });
        *self.shown.lock().unwrap_or_else(PoisonError::into_inner) = Some(window.0.clone());
        ended.await.unwrap_or(PayWindowEnd::Closed)
    }

    fn close(&self) {
        let shown = self
            .shown
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        if let Some(window) = shown {
            let _ = window.destroy();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone)]
    struct Rules;

    impl Judge for Rules {
        fn allows(&self, url: &str) -> bool {
            url == "about:blank" || sc_pay::acceptable_page(url)
        }

        async fn check(&self, url: String) -> bool {
            url.ends_with("/done")
        }
    }

    fn url(raw: &str) -> Url {
        Url::parse(raw).unwrap()
    }

    #[test]
    fn every_navigation_asks_the_judge() {
        let (visit, _ended) = Visit::new(Rules);
        assert!(visit.navigates(&url("https://acs.payeko.ru/3ds")));
        assert!(visit.navigates(&url("about:blank")));
        for raw in [
            "http://acs.payeko.ru/",
            "https://127.0.0.1/",
            "http://127.0.0.1:4310/rpc/pay.open",
            "data:text/html,x",
            "file:///etc/passwd",
            "tauri://localhost/",
        ] {
            assert!(!visit.navigates(&url(raw)), "{raw}");
        }
    }

    #[tokio::test]
    async fn a_result_page_ends_the_visit_once() {
        let (visit, ended) = Visit::new(Rules);
        visit
            .clone()
            .loaded("https://acs.payeko.ru/3ds".into())
            .await;
        visit
            .clone()
            .loaded("https://pay.scnative.dev/done".into())
            .await;
        visit.end(PayWindowEnd::Closed);
        assert_eq!(ended.await.unwrap(), PayWindowEnd::Done);
    }

    #[tokio::test]
    async fn closing_before_a_result_ends_closed() {
        let (visit, ended) = Visit::new(Rules);
        visit
            .clone()
            .loaded("https://acs.payeko.ru/3ds".into())
            .await;
        visit.end(PayWindowEnd::Closed);
        visit
            .clone()
            .loaded("https://pay.scnative.dev/done".into())
            .await;
        assert_eq!(ended.await.unwrap(), PayWindowEnd::Closed);
    }
}
