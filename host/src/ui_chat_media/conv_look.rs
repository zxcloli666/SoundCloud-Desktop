use std::collections::BTreeSet;
use std::sync::PoisonError;

use sc_app::{App, Store};
use sc_chat::{
    ChatResult, ConvId, ConversationKind, ConversationSummary, STAR_CHAT_TITLE, is_star_chat,
};
use sc_chat_app::{CONV_FAMILY, Chat, ChatConv, ChatStorage, STORAGE_KEY};

use crate::ui_chat::build::read_slice;

use super::ChatMediaUiController;
use super::state::MediaLocalState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ConvLook {
    pub(crate) kind: ConversationKind,
    pub(crate) title: Option<String>,
    pub(crate) avatar: Option<String>,
}

pub(crate) fn look_of(store: &Store, local: &MediaLocalState, id: ConvId) -> Option<ConvLook> {
    match read_slice::<ChatConv>(store, &format!("{CONV_FAMILY}{id}")) {
        Some(conv) => Some(ConvLook {
            kind: conv.kind,
            title: conv.title,
            avatar: conv.avatar,
        }),
        None => local.conv_looks.get(&id).cloned().flatten(),
    }
}

fn look_from(summary: &ConversationSummary) -> ConvLook {
    if is_star_chat(summary.id) {
        return ConvLook {
            kind: summary.kind,
            title: Some(STAR_CHAT_TITLE.to_owned()),
            avatar: None,
        };
    }
    let titled = summary
        .title
        .as_deref()
        .map(str::trim)
        .filter(|title| !title.is_empty())
        .map(str::to_owned);
    let peer = summary.peer.as_ref();
    let (title, avatar) = match summary.kind {
        ConversationKind::Saved | ConversationKind::Public => (None, None),
        ConversationKind::Direct => (
            peer.map(|p| p.name.trim().to_owned())
                .filter(|name| !name.is_empty())
                .or(titled),
            peer.and_then(|p| p.avatar_url.clone())
                .or_else(|| summary.avatar_url.clone()),
        ),
        _ => (titled, summary.avatar_url.clone()),
    };
    ConvLook {
        kind: summary.kind,
        title,
        avatar,
    }
}

impl ChatMediaUiController {
    pub(crate) fn ask_looks(&self, app: &App) {
        let Some(storage) = read_slice::<ChatStorage>(app.store(), STORAGE_KEY) else {
            return;
        };
        let wanted: BTreeSet<ConvId> = storage
            .conversations
            .iter()
            .map(|row| row.id)
            .chain(storage.conv)
            .filter(|id| {
                read_slice::<ChatConv>(app.store(), &format!("{CONV_FAMILY}{id}")).is_none()
            })
            .collect();
        let missing: Vec<ConvId> = {
            let mut local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
            let missing: Vec<ConvId> = wanted
                .into_iter()
                .filter(|id| !local.conv_looks.contains_key(id))
                .collect();
            for id in &missing {
                local.conv_looks.insert(*id, None);
            }
            missing
        };
        if missing.is_empty() {
            return;
        }
        let (ctrl, app) = (self.clone(), app.clone());
        let chat = app.state::<Chat>().clone();
        app.runtime().clone().spawn(async move {
            let ids = missing.clone();
            let found = chat
                .runtime()
                .blocking(move |core| {
                    ids.into_iter()
                        .map(|id| Ok((id, core.store.conversation(id)?)))
                        .collect::<ChatResult<Vec<_>>>()
                })
                .await;
            let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
            let Ok(found) = found else {
                for id in &missing {
                    local.conv_looks.remove(id);
                }
                return;
            };
            let named = found.iter().any(|(_, summary)| summary.is_some());
            for (id, summary) in found {
                local.conv_looks.insert(id, summary.as_ref().map(look_from));
            }
            drop(local);
            if named && app.drawing() {
                ctrl.sync_storage_summary(&app);
            }
        });
    }
}
