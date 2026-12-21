use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use sc_app::Slice;
use sc_chat::{ConvId, UserId};
use sc_chat_app::{ChatDock, legacy_dock};
use sc_store::{Doc, Error as StoreError, Store};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const LIST: &str = "list";
pub const ROOM: &str = "room";
pub const HOTKEY: &str = "Alt+KeyC";
pub const WIDTH_DEFAULT: u32 = 360;
pub const WIDTH_MIN: f64 = 320.0;
pub const WIDTH_MAX: f64 = 480.0;
pub const TABS_MAX: usize = 4;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", default)]
pub struct DockLayout {
    pub hotkey: String,
    pub dock_open: bool,
    pub dock_width: u32,
    pub tabs: Vec<ConvId>,
    pub active: String,
    pub owner: Option<UserId>,
}

impl Default for DockLayout {
    fn default() -> Self {
        Self {
            hotkey: HOTKEY.to_owned(),
            dock_open: false,
            dock_width: WIDTH_DEFAULT,
            tabs: Vec::new(),
            active: LIST.to_owned(),
            owner: None,
        }
    }
}

impl From<ChatDock> for DockLayout {
    fn from(old: ChatDock) -> Self {
        Self {
            hotkey: old.hotkey,
            dock_open: old.dock_open,
            dock_width: old.dock_width,
            tabs: old.tabs,
            active: old.active,
            owner: old.owner,
        }
    }
}

pub enum View {
    List,
    Room,
    Conv(ConvId),
}

impl View {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            LIST => Some(Self::List),
            ROOM => Some(Self::Room),
            _ => raw.parse().ok().map(Self::Conv),
        }
    }
}

impl DockLayout {
    pub fn set_hotkey(&mut self, hotkey: &str) {
        let hotkey = hotkey.trim();
        self.hotkey = if hotkey.is_empty() { HOTKEY } else { hotkey }.to_owned();
    }

    pub fn set_width(&mut self, width: f64) {
        if width.is_finite() {
            self.dock_width = width.clamp(WIDTH_MIN, WIDTH_MAX).round() as u32;
        }
    }

    pub fn show(&mut self, view: View) {
        self.dock_open = true;
        match view {
            View::List => self.active = LIST.to_owned(),
            View::Room => self.active = ROOM.to_owned(),
            View::Conv(conv) => {
                if !self.tabs.contains(&conv) {
                    self.tabs.insert(0, conv);
                    self.tabs.truncate(TABS_MAX);
                }
                self.active = conv.to_string();
            }
        }
    }

    pub fn close_tab(&mut self, conv: ConvId) {
        self.tabs.retain(|tab| *tab != conv);
        if self.active == conv.to_string() {
            self.active = LIST.to_owned();
        }
    }

    pub fn set_tabs(&mut self, tabs: Vec<ConvId>) {
        let mut kept = Vec::new();
        for tab in tabs {
            if !kept.contains(&tab) && kept.len() < TABS_MAX {
                kept.push(tab);
            }
        }
        self.tabs = kept;
        let open = self.tabs.iter().any(|tab| self.active == tab.to_string());
        if !open && self.active != LIST && self.active != ROOM {
            self.active = LIST.to_owned();
        }
    }

    pub fn claim(&mut self, owner: &str) {
        if self.owner.as_deref() == Some(owner) {
            return;
        }
        self.owner = Some(owner.to_owned());
        self.tabs.clear();
        self.active = LIST.to_owned();
    }
}

pub(crate) fn open(
    store: &Store,
    data_dir: &Path,
    name: &str,
) -> Result<Doc<DockLayout>, StoreError> {
    let existed = store.root().join(format!("{name}.json")).exists();
    let doc = store.doc::<DockLayout>(name)?;
    if !existed {
        doc.set(
            legacy_dock(data_dir)
                .map(DockLayout::from)
                .unwrap_or_default(),
        );
    }
    Ok(doc)
}

#[derive(Clone)]
pub struct DockHandle {
    doc: Doc<DockLayout>,
    slice: Slice<DockLayout>,
    write: Arc<Mutex<()>>,
}

impl DockHandle {
    pub(crate) fn new(doc: Doc<DockLayout>, slice: Slice<DockLayout>) -> Self {
        Self {
            doc,
            slice,
            write: Arc::new(Mutex::new(())),
        }
    }

    pub fn get(&self) -> DockLayout {
        self.doc.get()
    }

    pub fn update(&self, change: impl FnOnce(&mut DockLayout)) -> DockLayout {
        let _one_writer = self.write.lock().unwrap_or_else(PoisonError::into_inner);
        let before = self.doc.get();
        let mut next = before.clone();
        change(&mut next);
        if next != before {
            self.doc.set(next.clone());
            self.slice.set(next.clone());
        }
        next
    }

    pub async fn flush(&self) -> Result<(), StoreError> {
        self.doc.flush().await
    }
}
