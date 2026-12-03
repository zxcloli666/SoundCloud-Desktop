use sc_app::App;
use sc_library::{
    Library, LinkFailure, LinkOutcome, SearchState, SoundCloudLink, find_soundcloud_link,
    link_route,
};
use tokio::task::AbortHandle;

use super::controller::SearchController;
use super::types::{SearchLinkStatus, SearchLinkView};

#[derive(Default)]
pub(crate) struct LinkTask {
    pub(crate) key: Option<String>,
    pub(crate) view: Option<SearchLinkView>,
    pub(crate) task: Option<AbortHandle>,
}

impl LinkTask {
    pub(crate) fn clear(&mut self) {
        if let Some(task) = self.task.take() {
            task.abort();
        }
        self.key = None;
        self.view = None;
    }

    pub(crate) fn sync(&mut self, controller: &SearchController, app: &App, search: &SearchState) {
        let settled = search.typed.settled.trim();
        let typed = search.typed.text.trim();
        let link = (settled == typed)
            .then(|| find_soundcloud_link(settled))
            .flatten();
        let Some(link) = link else {
            self.clear();
            return;
        };
        let key = match &link {
            SoundCloudLink::Urn { urn } => format!("urn:{urn}"),
            SoundCloudLink::Url { url } => format!("url:{url}"),
        };
        if self.key.as_deref() == Some(key.as_str()) {
            return;
        }
        if let Some(task) = self.task.take() {
            task.abort();
        }
        self.key = Some(key.clone());
        match link {
            SoundCloudLink::Urn { urn } => {
                self.view = Some(match link_route(&urn) {
                    Some(route) => SearchLinkView {
                        display: urn,
                        status: SearchLinkStatus::Resolved,
                        route: Some(route),
                        failure: None,
                    },
                    None => SearchLinkView {
                        display: urn,
                        status: SearchLinkStatus::Failed,
                        route: None,
                        failure: Some(LinkFailure::Unsupported),
                    },
                });
            }
            SoundCloudLink::Url { url } => {
                self.view = Some(SearchLinkView {
                    display: url.clone(),
                    status: SearchLinkStatus::Resolving,
                    route: None,
                    failure: None,
                });
                let controller = controller.clone();
                let app_clone = app.clone();
                let task = app.runtime().spawn(async move {
                    let outcome = app_clone.state::<Library>().resolve_link(&url).await;
                    controller.finish_link(&app_clone, &key, &url, outcome);
                });
                self.task = Some(task.abort_handle());
            }
        }
    }

    pub(crate) fn finish(&mut self, key: &str, url: &str, outcome: LinkOutcome) -> bool {
        if self.key.as_deref() != Some(key) {
            return false;
        }
        self.task = None;
        self.view = Some(match outcome {
            LinkOutcome::Resolved { route, .. } => SearchLinkView {
                display: url.to_owned(),
                status: SearchLinkStatus::Resolved,
                route: Some(route),
                failure: None,
            },
            LinkOutcome::Failed { failure } => SearchLinkView {
                display: url.to_owned(),
                status: SearchLinkStatus::Failed,
                route: None,
                failure: Some(failure),
            },
        });
        true
    }
}
