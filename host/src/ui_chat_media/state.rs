use std::collections::{BTreeMap, BTreeSet};

use sc_chat::{ChatError, ConvId, Millis, MineOrder};
use tokio::task::AbortHandle;
use uuid::Uuid;

use super::conv_look::ConvLook;
use super::types::{ChatGateNoteView, ChatStorageErrorCode, ChatStorageThumbView, ChatViewerItem};

#[derive(Debug, Clone)]
pub(crate) struct ViewerLocal {
    pub(crate) conv_id: ConvId,
    pub(crate) items: Vec<ChatViewerItem>,
    pub(crate) index: usize,
    pub(crate) more: bool,
    pub(crate) loading_older: bool,
    pub(crate) zoomed: bool,
    pub(crate) can_jump: bool,
    pub(crate) from_gallery: bool,
}

#[derive(Debug)]
pub(crate) struct AlbumUndoLocal {
    pub(crate) conv_id: ConvId,
    pub(crate) album_id: Uuid,
    pub(crate) until_ms: Millis,
    pub(crate) turn: u64,
    pub(crate) timer: Option<AbortHandle>,
}

#[derive(Debug, Clone)]
pub(crate) struct AvatarApplyingLocal {
    pub(crate) prev_avatar: Option<String>,
    pub(crate) until_ms: Millis,
}

#[derive(Debug, Clone)]
pub(crate) struct DeleteConfirmLocal {
    pub(crate) ids: Vec<Uuid>,
    pub(crate) thumbs: Vec<ChatStorageThumbView>,
    pub(crate) bytes: u64,
    pub(crate) chat_reach: u32,
    pub(crate) chat_reach_plus: bool,
    pub(crate) busy: bool,
    pub(crate) error: Option<ChatStorageErrorCode>,
    pub(crate) cooldown_until: Option<Millis>,
}

#[derive(Debug, Clone)]
pub(crate) struct DeleteAllLocal {
    pub(crate) files: u32,
    pub(crate) bytes: u64,
    pub(crate) restore_window_s: u32,
    pub(crate) busy: bool,
    pub(crate) error: Option<ChatStorageErrorCode>,
    pub(crate) cooldown_until: Option<Millis>,
}

#[derive(Debug, Default)]
pub(crate) struct MediaLocalState {
    pub(crate) tray_open: bool,
    pub(crate) viewer: Option<ViewerLocal>,
    pub(crate) gate_note: Option<ChatGateNoteView>,
    pub(crate) album_undo: Option<AlbumUndoLocal>,
    pub(crate) avatar_applying: BTreeMap<String, AvatarApplyingLocal>,
    pub(crate) last_avatar_upload: BTreeMap<String, (Uuid, bool, Option<ChatError>)>,
    pub(crate) storage_mounted: bool,
    pub(crate) usage_expanded: bool,
    pub(crate) storage_order: MineOrder,
    pub(crate) storage_origin: Option<ConvId>,
    pub(crate) picked: BTreeSet<Uuid>,
    pub(crate) anchor: Option<Uuid>,
    pub(crate) delete_confirm: Option<DeleteConfirmLocal>,
    pub(crate) delete_all: Option<DeleteAllLocal>,
    pub(crate) usage_cooldown_until: Option<Millis>,
    pub(crate) items_cooldown_until: Option<Millis>,
    pub(crate) undo_key: u64,
    pub(crate) last_undo_until: Option<Millis>,
    pub(crate) album_undo_turn: u64,
    pub(crate) last_account: Option<String>,
    pub(crate) conv_looks: BTreeMap<ConvId, Option<ConvLook>>,
}
