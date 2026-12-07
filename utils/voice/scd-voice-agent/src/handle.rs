use std::convert::Infallible;
use std::sync::{Arc, Mutex, PoisonError};

use sc_rpc::RpcError;
use sc_store::{Doc, Error as StoreError};
use scd_settings::DesktopSettingsHandle;
use tokio::task::AbortHandle;

use crate::chat::NotesArm;
use crate::held::Held;
use crate::history::{HISTORY_CAP, VoiceHistoryRow};
use crate::legacy::Reading;
use crate::notes::{Forgot, Kept, add_note, drop_note};
use crate::patch::{VoicePatch, apply};
use crate::types::{VoiceConfig, VoiceConfigView, VoiceHeadsetGesture};
use crate::wake::{VoiceWake, WakeMark, display_names, prune};

pub type Clock = Arc<dyn Fn() -> i64 + Send + Sync>;

type Stop = Box<dyn FnOnce() + Send>;
pub(crate) type Ticker = (AbortHandle, Arc<VoiceHandle>);

#[derive(Clone)]
pub struct VoiceHandle {
    pub(crate) config: Held<VoiceConfig, VoiceConfigView>,
    pub(crate) history: Held<Vec<VoiceHistoryRow>, Vec<VoiceHistoryRow>>,
    pub(crate) notes: Held<Vec<String>, Vec<String>>,
    pub(crate) wake: Held<Vec<WakeMark>, VoiceWake>,
    pub(crate) names: Arc<Mutex<Vec<String>>>,
    pub(crate) readings: Doc<Vec<Reading>>,
    pub(crate) desktop: DesktopSettingsHandle,
    pub(crate) clock: Clock,
    pub(crate) disarm: NotesArm,
    pub(crate) ticker: Arc<Mutex<Option<Ticker>>>,
    pub(crate) stopper: Arc<Mutex<Option<Stop>>>,
}

impl VoiceHandle {
    pub fn config(&self) -> VoiceConfig {
        self.config.get()
    }

    pub fn history(&self) -> Vec<VoiceHistoryRow> {
        self.history.get()
    }

    pub fn notes(&self) -> Vec<String> {
        self.notes.get()
    }

    pub fn wake_marks(&self) -> Vec<WakeMark> {
        self.wake.get()
    }

    pub fn readings(&self) -> Vec<Reading> {
        self.readings.get()
    }

    pub fn patch(&self, patch: VoicePatch) -> Result<VoiceConfigView, RpcError> {
        let desktop = self.desktop.get();
        self.config
            .change(|config| apply(config, patch, &desktop))?;
        let next = self.config.get();
        let next_names = display_names(next.language, &next.speak.voice);
        let changed = {
            let mut slot = self.names.lock().unwrap_or_else(PoisonError::into_inner);
            if *slot != next_names {
                *slot = next_names;
                true
            } else {
                false
            }
        };
        if changed {
            self.refresh_wake();
        }
        Ok(next.view())
    }

    pub fn add_row(&self, row: VoiceHistoryRow) {
        let _ = self.history.change(|rows| -> Result<(), Infallible> {
            rows.retain(|seen| seen.id != row.id);
            rows.insert(0, row);
            rows.truncate(HISTORY_CAP);
            Ok(())
        });
    }

    pub fn mark_undone(&self, id: &str) {
        let _ = self.history.change(|rows| -> Result<(), Infallible> {
            if let Some(row) = rows.iter_mut().find(|row| row.id == id) {
                row.undoable = false;
            }
            Ok(())
        });
    }

    pub fn learn_readings(&self, pairs: &[(String, String)]) {
        let known = self.readings.get();
        let next = crate::readings::learned(&known, pairs);
        if next != known {
            self.readings.set(next);
        }
    }

    pub fn clear_history(&self) {
        let _ = self.history.change(|rows| -> Result<(), Infallible> {
            rows.clear();
            Ok(())
        });
    }

    pub async fn clear_history_checked(&self) -> Result<(), RpcError> {
        let prev = self.history.get();
        let _ = self.history.change(|rows| -> Result<(), Infallible> {
            rows.clear();
            Ok(())
        });
        if let Err(err) = self.history.doc().flush().await {
            let _ = self.history.change(|rows| -> Result<(), Infallible> {
                *rows = prev;
                Ok(())
            });
            return Err(RpcError::internal(err.to_string()));
        }
        Ok(())
    }

    pub async fn flush_notes(&self) -> Result<(), RpcError> {
        self.notes
            .doc()
            .flush()
            .await
            .map_err(|err| RpcError::internal(err.to_string()))
    }

    pub fn forget_note(&self, index: usize) -> Result<(), RpcError> {
        self.notes.change(|notes| {
            if index >= notes.len() {
                return Err(RpcError::new(RpcError::BAD_ARGS, "no note at that index"));
            }
            notes.remove(index);
            Ok(())
        })
    }

    pub fn remember_note(&self, text: &str) -> Kept {
        let mut state = Kept::Empty;
        let _ = self.notes.change(|notes| -> Result<(), Infallible> {
            let (next, kept) = add_note(notes, text);
            state = kept;
            if kept == Kept::Ok {
                *notes = next;
            }
            Ok(())
        });
        state
    }

    pub fn forget_note_by_text(&self, text: &str) -> Forgot {
        let mut state = Forgot::NotFound;
        let _ = self.notes.change(|notes| -> Result<(), Infallible> {
            let (next, forgot) = drop_note(notes, text);
            state = forgot;
            if forgot == Forgot::Ok {
                *notes = next;
            }
            Ok(())
        });
        state
    }

    pub fn arm_notes(&self) {
        self.disarm.arm();
    }

    pub fn clear_notes(&self) {
        let _ = self.notes.change(|notes| -> Result<(), Infallible> {
            notes.clear();
            Ok(())
        });
        self.disarm.disarm();
    }

    pub(crate) fn set_stopper(&self, stop: Stop) {
        *self.stopper.lock().unwrap_or_else(PoisonError::into_inner) = Some(stop);
    }

    pub fn now(&self) -> i64 {
        (self.clock)()
    }

    pub(crate) fn bind_headset(&self, gesture: VoiceHeadsetGesture) {
        let _ = self.config.change(|config| -> Result<(), Infallible> {
            config.activation.headset = gesture;
            Ok(())
        });
    }

    pub fn mark_wake(&self, ok: bool) {
        self.mark_wake_at((self.clock)(), ok);
    }

    pub fn mark_wake_at(&self, at: i64, ok: bool) {
        let now = (self.clock)().max(at);
        let _ = self.wake.change(|marks| -> Result<(), Infallible> {
            marks.push(WakeMark { at, ok });
            prune(marks, now);
            Ok(())
        });
    }

    pub fn set_wake_names(&self, names: Vec<String>) {
        *self.names.lock().unwrap_or_else(PoisonError::into_inner) = names;
        self.refresh_wake();
    }

    pub fn refresh_wake(&self) {
        let now = (self.clock)();
        let _ = self.wake.change(|marks| -> Result<(), Infallible> {
            prune(marks, now);
            Ok(())
        });
    }

    pub async fn flush(&self) -> Result<(), StoreError> {
        self.config.doc().flush().await?;
        self.history.doc().flush().await?;
        self.notes.doc().flush().await?;
        self.wake.doc().flush().await?;
        self.readings.flush().await
    }

    pub fn shutdown(&self) {
        self.disarm.shutdown();
        let ticker = self
            .ticker
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        if let Some((task, _)) = ticker {
            task.abort();
        }
        let stopper = self
            .stopper
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        if let Some(stop) = stopper {
            stop();
        }
    }
}
