use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{App, Slice};
use sc_chat::Millis;
use sc_library::Library;
use sc_rooms::{RoomState, STATE_KEY};
use tokio::sync::Notify;

use crate::ui_chat::build::read_slice;
use crate::ui_chat::build_devices::now_ms;
use crate::ui_collection::helpers::set_if_changed;

use super::build::{build_header, build_shell, build_sleeve};
use super::build_cover::{build_cover, build_suggest};
use super::build_rules::{build_members, build_rules};
use super::state::RoomLocalState;
use super::types::{
    ChatRoomCoverView, ChatRoomHeaderView, ChatRoomMembersView, ChatRoomRulesView,
    ChatRoomShellView, ChatRoomSleeveView, ChatRoomSuggestView,
};

#[derive(Clone)]
pub struct ChatRoomUiController {
    pub(crate) local: Arc<Mutex<RoomLocalState>>,
    pub(crate) shell_slice: Slice<ChatRoomShellView>,
    pub(crate) header_slice: Slice<ChatRoomHeaderView>,
    pub(crate) sleeve_slice: Slice<ChatRoomSleeveView>,
    pub(crate) members_slice: Slice<ChatRoomMembersView>,
    pub(crate) rules_slice: Slice<ChatRoomRulesView>,
    pub(crate) cover_slice: Slice<ChatRoomCoverView>,
    pub(crate) suggest_slice: Slice<ChatRoomSuggestView>,
    pub(crate) clock_wake: Arc<Notify>,
}

pub(crate) struct ExpireFlags {
    pub shell: bool,
    pub header: bool,
    pub rules: bool,
    pub cover: bool,
    pub suggest: bool,
}

impl ChatRoomUiController {
    pub(crate) fn wake_clock(&self) {
        self.clock_wake.notify_one();
    }

    pub(crate) fn close_overlay_if_open(&self, app: &App) -> bool {
        let (closed_cover, closed_suggest, to_close) = {
            let mut local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
            if local.cover_open {
                local.cover_open = false;
                local.cover_error = None;
                let keys: Vec<_> = local.cover_keys.drain().collect();
                (true, false, keys)
            } else if local.suggest_open {
                local.suggest_open = false;
                local.suggest_query.clear();
                let keys: Vec<_> = local.suggest_list.take().into_iter().collect();
                (false, true, keys)
            } else {
                (false, false, Vec::new())
            }
        };
        let library = app.state::<Library>();
        for key in to_close {
            library.close(&key);
        }
        if app.drawing() {
            if closed_cover {
                self.sync_cover(app);
            }
            if closed_suggest {
                self.sync_suggest(app);
            }
        }
        closed_cover || closed_suggest
    }

    pub(crate) fn check_room_change(&self, app: &App) {
        let code = read_slice::<RoomState>(app.store(), STATE_KEY).and_then(|s| s.code);
        let to_close = {
            let mut local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
            if local.last_room_code == code {
                return;
            }
            local.last_room_code = code;
            let mut keys: Vec<_> = local.cover_keys.drain().collect();
            if let Some(sk) = local.suggest_list.take() {
                keys.push(sk);
            }
            local.pending_title = None;
            local.pending_chat = None;
            local.pending_links = None;
            local.pending_slow = None;
            local.pending_images = None;
            local.mute_started = None;
            local.cover_open = false;
            local.cover_error = None;
            local.suggest_open = false;
            local.suggest_query.clear();
            local.suggest_cache.clear();
            local.queuing_urns.clear();
            keys
        };
        let library = app.state::<Library>();
        for key in to_close {
            library.close(&key);
        }
    }

    pub(crate) fn clear_settled_pending(&self, app: &App) {
        let Some(state) = read_slice::<RoomState>(app.store(), STATE_KEY) else {
            return;
        };
        let mut local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(p) = &local.pending_title
            && state.title.as_deref().unwrap_or("") == p.value
        {
            local.pending_title = None;
        }
        if let Some(p) = &local.pending_chat
            && state.chat_enabled == p.value
        {
            local.pending_chat = None;
        }
        if let Some(p) = &local.pending_links
            && state.links == p.value
        {
            local.pending_links = None;
        }
        if let Some(p) = &local.pending_slow
            && state.slow_mode_s == p.value
        {
            local.pending_slow = None;
        }
        if let Some(p) = &local.pending_images
            && state.room_images == p.value
        {
            local.pending_images = None;
        }
    }

    pub(crate) fn expire_timers(&self, now: Millis) -> ExpireFlags {
        let mut local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
        let shell = local.mute_started.is_some();
        let mut header = false;
        let mut rules = false;
        let mut cover = false;
        let mut suggest = false;

        if local.pending_title.as_ref().is_some_and(|p| p.until <= now) {
            local.pending_title = None;
            header = true;
        }
        if local.pending_chat.as_ref().is_some_and(|p| p.until <= now) {
            local.pending_chat = None;
            rules = true;
        }
        if local.pending_links.as_ref().is_some_and(|p| p.until <= now) {
            local.pending_links = None;
            rules = true;
        }
        if local.pending_slow.as_ref().is_some_and(|p| p.until <= now) {
            local.pending_slow = None;
            rules = true;
        }
        if local
            .pending_images
            .as_ref()
            .is_some_and(|p| p.until <= now)
        {
            local.pending_images = None;
            rules = true;
        }
        if local.cover_wait_until.is_some() {
            if local.cover_wait_until.is_some_and(|u| u <= now) {
                local.cover_wait_until = None;
            }
            cover = true;
        }
        if local.suggest_wait_until.is_some() {
            if local.suggest_wait_until.is_some_and(|u| u <= now) {
                local.suggest_wait_until = None;
            }
            suggest = true;
        }

        ExpireFlags {
            shell,
            header,
            rules,
            cover,
            suggest,
        }
    }

    pub(crate) fn sync_shell(&self, app: &App) {
        let view = {
            let mut local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
            build_shell(app.store(), &mut local, now_ms())
        };
        set_if_changed(&self.shell_slice, view);
    }

    pub(crate) fn sync_header(&self, app: &App) {
        let view = {
            let local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
            build_header(app.store(), &local, now_ms())
        };
        set_if_changed(&self.header_slice, view);
    }

    pub(crate) fn sync_sleeve(&self, app: &App) {
        set_if_changed(&self.sleeve_slice, build_sleeve(app.store()));
    }

    pub(crate) fn sync_members(&self, app: &App) {
        set_if_changed(&self.members_slice, build_members(app.store()));
    }

    pub(crate) fn sync_rules(&self, app: &App) {
        let view = {
            let local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
            build_rules(app.store(), &local, now_ms())
        };
        set_if_changed(&self.rules_slice, view);
    }

    pub(crate) fn sync_cover(&self, app: &App) {
        let view = {
            let local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
            build_cover(app, &local, now_ms())
        };
        set_if_changed(&self.cover_slice, view);
    }

    pub(crate) fn sync_suggest(&self, app: &App) {
        let view = {
            let mut local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
            build_suggest(app.store(), &mut local, now_ms())
        };
        set_if_changed(&self.suggest_slice, view);
    }

    pub(crate) fn sync_all(&self, app: &App) {
        self.sync_shell(app);
        self.sync_header(app);
        self.sync_sleeve(app);
        self.sync_members(app);
        self.sync_rules(app);
        self.sync_cover(app);
        self.sync_suggest(app);
    }
}
