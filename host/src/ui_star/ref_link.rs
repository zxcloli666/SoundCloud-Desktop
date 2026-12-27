use std::sync::{Arc, Mutex, PoisonError};

use sc_app::App;
use sc_auth::Auth;
use sc_link::{LinkIntent, OPEN_EVENT as LINK_OPEN_EVENT};
use sc_pay::Pay;
use tokio::sync::broadcast::error::RecvError;
use tokio::task::AbortHandle;

use crate::ui_voice::VoiceUiController;

type PendingRefLink = (String, Option<String>);

#[derive(Clone, Default)]
pub(crate) struct ColdRefLink(Arc<Mutex<Option<PendingRefLink>>>);

impl ColdRefLink {
    pub(crate) fn store(&self, slug: String, choice: Option<String>) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some((slug, choice));
    }

    pub(crate) fn take(&self) -> Option<PendingRefLink> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).take()
    }
}

pub(crate) fn bind(app: &App) -> AbortHandle {
    if let Some((slug, choice)) = app.state::<ColdRefLink>().take() {
        handle_ref_intent(app, slug, choice);
    }
    let app = app.clone();
    let rt = app.runtime().clone();
    let mut events = app.store().bus().subscribe_events();
    rt.spawn(async move {
        loop {
            match events.recv().await {
                Ok(event) if &*event.name == LINK_OPEN_EVENT => {
                    if let Ok(LinkIntent::Ref { slug, choice }) =
                        serde_json::from_value::<LinkIntent>((*event.payload).clone())
                    {
                        handle_ref_intent(&app, slug, choice);
                    }
                }
                Ok(_) | Err(RecvError::Lagged(_)) => {}
                Err(RecvError::Closed) => return,
            }
        }
    })
    .abort_handle()
}

fn handle_ref_intent(app: &App, slug: String, choice: Option<String>) {
    app.state::<Pay>().handle_ref_link(slug, choice);
    if app.state::<Auth>().logged_in() {
        app.state::<VoiceUiController>()
            .navigate_from_host(app, "/star".to_owned(), None);
    }
}
