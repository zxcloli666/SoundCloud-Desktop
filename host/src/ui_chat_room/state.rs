use std::collections::{HashMap, HashSet};

use sc_chat::{Millis, RoomImages};
use sc_library::{Library, ListKey};
use sc_model::Track;

use super::types::RoomCoverSaving;

#[derive(Debug, Clone)]
pub(crate) struct PendingValue<T> {
    pub value: T,
    pub until: Millis,
}

#[derive(Default)]
pub(crate) struct RoomLocalState {
    pub pending_title: Option<PendingValue<String>>,
    pub public_busy: bool,
    pub pending_chat: Option<PendingValue<bool>>,
    pub pending_links: Option<PendingValue<bool>>,
    pub pending_slow: Option<PendingValue<u32>>,
    pub pending_images: Option<PendingValue<RoomImages>>,
    pub images_busy: bool,
    pub mute_started: Option<(Millis, Millis)>,
    pub cover_open: bool,
    pub cover_epoch: u64,
    pub cover_keys: HashSet<ListKey>,
    pub cover_saving: Option<RoomCoverSaving>,
    pub cover_error: Option<String>,
    pub cover_error_attempt: u32,
    pub cover_wait_until: Option<Millis>,
    pub suggest_open: bool,
    pub suggest_query: String,
    pub suggest_list: Option<ListKey>,
    pub suggest_cache: HashMap<String, Track>,
    pub suggest_wait_until: Option<Millis>,
    pub queuing_urns: HashSet<String>,
    pub last_room_code: Option<String>,
}

impl RoomLocalState {
    pub fn close_cover(&mut self, library: &Library) {
        self.cover_open = false;
        self.cover_epoch = self.cover_epoch.wrapping_add(1);
        self.cover_saving = None;
        self.cover_error = None;
        for key in self.cover_keys.drain() {
            library.close(&key);
        }
    }
}
