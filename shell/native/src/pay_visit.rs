use std::future::Future;
use std::sync::{Arc, Mutex, PoisonError};

use sc_pay::{PayPageJudge, PayWindowEnd};
use tokio::sync::oneshot;
use url::Url;

pub(crate) trait Judge: Clone + Send + Sync + 'static {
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
pub(crate) struct Visit<J = PayPageJudge> {
    judge: J,
    end: Arc<Mutex<Option<oneshot::Sender<PayWindowEnd>>>>,
}

impl<J: Judge> Visit<J> {
    pub(crate) fn new(judge: J) -> (Self, oneshot::Receiver<PayWindowEnd>) {
        let (end, ended) = oneshot::channel();
        let visit = Self {
            judge,
            end: Arc::new(Mutex::new(Some(end))),
        };
        (visit, ended)
    }

    pub(crate) fn navigates(&self, url: &Url) -> bool {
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

    pub(crate) async fn loaded(self, url: String) {
        if self.judge.check(url).await {
            self.end(PayWindowEnd::Done);
        }
    }

    pub(crate) fn end(&self, how: PayWindowEnd) {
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

pub(crate) struct OpenPayRequest {
    pub id: u64,
    pub url: Url,
    pub visit: Visit,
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
