use std::collections::BTreeSet;
use std::sync::PoisonError;

use sc_app::App;
use sc_chat::Millis;
use sc_chat_app::{ChatStorage, STORAGE_KEY};
use uuid::Uuid;

use crate::ui_chat::build::read_slice;

use super::ChatMediaUiController;
use super::build_overlays::{viewer_items_from_gallery, viewer_items_from_thread};
use super::state::MediaLocalState;

impl ChatMediaUiController {
    pub(crate) fn close_overlay_if_open(&self, app: &App) -> bool {
        let mut sync_overlays = false;
        let mut sync_uploads = false;
        let mut sync_summary = false;
        let mut cleared_picks = BTreeSet::new();
        let closed = {
            let mut local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some(viewer) = local.viewer.as_mut() {
                if viewer.zoomed {
                    viewer.zoomed = false;
                } else {
                    local.viewer = None;
                }
                sync_overlays = true;
                true
            } else if local.delete_all.as_ref().is_some_and(|d| !d.busy) {
                local.delete_all = None;
                sync_overlays = true;
                true
            } else if local.delete_confirm.as_ref().is_some_and(|d| !d.busy) {
                local.delete_confirm = None;
                sync_overlays = true;
                true
            } else if local.gate_note.is_some() {
                local.gate_note = None;
                sync_overlays = true;
                true
            } else if local.tray_open {
                local.tray_open = false;
                sync_uploads = true;
                true
            } else if !local.picked.is_empty() {
                local.anchor = None;
                cleared_picks = std::mem::take(&mut local.picked);
                sync_summary = true;
                true
            } else {
                false
            }
        };
        if !cleared_picks.is_empty() {
            self.clear_pick_keys(&cleared_picks);
        }
        if closed && app.drawing() {
            if sync_overlays {
                self.sync_overlays(app);
            }
            if sync_uploads {
                self.sync_uploads(app);
            }
            if sync_summary {
                self.sync_storage_summary(app);
            }
        }
        closed
    }

    pub(crate) fn apply_pick_diff(&self, added: &[Uuid], removed: &[Uuid]) {
        for id in added {
            self.pick_family.set(&id.to_string(), true);
        }
        for id in removed {
            self.pick_family.remove(&id.to_string());
        }
    }

    pub(crate) fn clear_pick_keys(&self, ids: &BTreeSet<Uuid>) {
        for id in ids {
            self.pick_family.remove(&id.to_string());
        }
    }

    pub(crate) fn prune_picks(&self, app: &App) {
        let valid: BTreeSet<Uuid> = read_slice::<ChatStorage>(app.store(), STORAGE_KEY)
            .map(|s| s.items.into_iter().map(|i| i.id).collect())
            .unwrap_or_default();
        let removed: Vec<Uuid> = {
            let mut local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
            let mut drop_ids = Vec::new();
            local.picked.retain(|id| {
                let keep = valid.contains(id);
                if !keep {
                    drop_ids.push(*id);
                }
                keep
            });
            if local.anchor.is_some_and(|a| !valid.contains(&a)) {
                local.anchor = None;
            }
            drop_ids
        };
        self.apply_pick_diff(&[], &removed);
    }

    pub(crate) fn expire_timers(&self, app: &App, now: Millis) -> (bool, bool, bool) {
        let mut need_uploads = false;
        let mut need_overlays = false;
        let mut need_summary = read_slice::<ChatStorage>(app.store(), STORAGE_KEY)
            .is_some_and(|s| s.undo_until.is_some());
        let mut local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
        if local.usage_cooldown_until.is_some_and(|u| u <= now) {
            local.usage_cooldown_until = None;
            need_summary = true;
        } else if local.usage_cooldown_until.is_some() {
            need_summary = true;
        }
        if local.items_cooldown_until.is_some_and(|u| u <= now) {
            local.items_cooldown_until = None;
            need_summary = true;
        } else if local.items_cooldown_until.is_some() {
            need_summary = true;
        }
        if let Some(d) = local.delete_confirm.as_mut()
            && d.cooldown_until.is_some()
        {
            if d.cooldown_until.is_some_and(|u| u <= now) {
                d.cooldown_until = None;
            }
            need_overlays = true;
        }
        if let Some(d) = local.delete_all.as_mut()
            && d.cooldown_until.is_some()
        {
            if d.cooldown_until.is_some_and(|u| u <= now) {
                d.cooldown_until = None;
            }
            need_overlays = true;
        }
        let before = local.avatar_applying.len();
        local.avatar_applying.retain(|_, a| a.until_ms > now);
        if local.avatar_applying.len() != before {
            need_uploads = true;
        }
        (need_uploads, need_overlays, need_summary)
    }

    pub(crate) fn refresh_viewer_if_open(&self, app: &App) {
        let updated = {
            let mut local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
            let Some(v) = local.viewer.as_mut() else {
                return;
            };
            if !v.can_jump {
                return;
            }
            let current_id = v.items.get(v.index).map(|i| i.media_id.clone());
            let (next_items, more) = if v.from_gallery {
                viewer_items_from_gallery(app.store(), v.conv_id)
            } else {
                viewer_items_from_thread(app.store(), v.conv_id)
            };
            if next_items.is_empty() {
                return;
            }
            let next_index = current_id
                .as_deref()
                .and_then(|id| next_items.iter().position(|it| it.media_id == id))
                .unwrap_or_else(|| v.index.min(next_items.len() - 1));
            let changed = v.items != next_items || v.index != next_index || v.more != more;
            v.items = next_items;
            v.index = next_index;
            v.more = more;
            changed
        };
        if updated && app.drawing() {
            self.sync_overlays(app);
        }
    }

    pub(crate) fn reset_on_account_switch(&self, app: &App) {
        let cleared = {
            let mut local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some(mut undo) = local.album_undo.take()
                && let Some(h) = undo.timer.take()
            {
                h.abort();
            }
            let account = local.last_account.clone();
            let picks = std::mem::take(&mut local.picked);
            *local = MediaLocalState {
                last_account: account,
                ..MediaLocalState::default()
            };
            picks
        };
        self.clear_pick_keys(&cleared);
        if app.drawing() {
            self.sync_all(app);
        }
    }
}
