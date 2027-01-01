use std::sync::Arc;

use sc_api::ApiEvent;
use tokio::sync::broadcast::error::RecvError;

use crate::auth::Auth;

impl Auth {
    pub(crate) fn listen(&self) {
        let mut events = self.0.api.subscribe();
        let weak = Arc::downgrade(&self.0);
        self.0.runtime.spawn(async move {
            loop {
                let event = match events.recv().await {
                    Ok(event) => event,
                    Err(RecvError::Lagged(_)) => continue,
                    Err(RecvError::Closed) => return,
                };
                let Some(inner) = weak.upgrade() else {
                    return;
                };
                let auth = Auth(inner);
                match event {
                    ApiEvent::SessionRejected | ApiEvent::RateLimited => auth.note_gap(),
                    ApiEvent::SessionWorks => auth.note_works(),
                    ApiEvent::PremiumSuspect => auth.suspect_premium(),
                    ApiEvent::MainBack | ApiEvent::Refused(_) | ApiEvent::RequestFailed { .. } => {}
                }
            }
        });
    }
}
