use std::collections::{HashMap, HashSet};
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

use sc_settings::Language;
use serde::Deserialize;

use crate::capabilities::Capabilities;
use crate::ui_settings::search_hits::{to_result, to_section};
use crate::ui_settings::search_index::{FieldKind, SearchDoc, SearchField, SearchIndex};
use crate::ui_settings::types::{SettingsSearchView, SoundSection};

const LIMIT: usize = 20;
const SECTION_LIMIT: usize = 2;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct CatalogCategory {
    pub id: String,
    pub label_key: String,
    #[serde(default)]
    pub parent_key: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EntryKind {
    Card,
    Row,
    Pointer,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct CatalogEntry {
    pub id: String,
    pub kind: EntryKind,
    pub category: String,
    pub card: String,
    pub title: Vec<String>,
    pub desc: Vec<String>,
    pub keys: Vec<String>,
    #[serde(default)]
    pub place: Option<String>,
    #[serde(default)]
    pub trigger: Option<String>,
    #[serde(default)]
    pub sound: Option<SoundSection>,
}

#[derive(Debug, Deserialize)]
pub struct Catalog {
    pub categories: Vec<CatalogCategory>,
    pub entries: Vec<CatalogEntry>,
    pub texts: HashMap<String, HashMap<String, String>>,
}

pub type PhraseMap = HashMap<String, Vec<String>>;

macro_rules! load_json {
    ($path:literal) => {
        LazyLock::new(|| serde_json::from_str(include_str!($path)).expect($path))
    };
}

static CATALOG: LazyLock<Catalog> = load_json!("data/catalog.json");
static PHRASES_EN: LazyLock<PhraseMap> = load_json!("data/phrases_en.json");
static PHRASES_RU: LazyLock<PhraseMap> = load_json!("data/phrases_ru.json");
static PHRASES_TR: LazyLock<PhraseMap> = load_json!("data/phrases_tr.json");
static PHRASES_KO: LazyLock<PhraseMap> = load_json!("data/phrases_ko.json");
static PHRASES_PT: LazyLock<PhraseMap> = load_json!("data/phrases_pt.json");
static PHRASES_ES: LazyLock<PhraseMap> = load_json!("data/phrases_es.json");
static PHRASES_FR: LazyLock<PhraseMap> = load_json!("data/phrases_fr.json");
static PHRASES_UK: LazyLock<PhraseMap> = load_json!("data/phrases_uk.json");
static PHRASES_DE: LazyLock<PhraseMap> = load_json!("data/phrases_de.json");
static PHRASES_AR: LazyLock<PhraseMap> = load_json!("data/phrases_ar.json");
static PHRASES_ZH: LazyLock<PhraseMap> = load_json!("data/phrases_zh.json");

pub fn catalog() -> &'static Catalog {
    &CATALOG
}

pub fn lang_code(lang: Language) -> &'static str {
    match lang {
        Language::En => "en",
        Language::Ru => "ru",
        Language::Tr => "tr",
        Language::Ko => "ko",
        Language::Pt => "pt",
        Language::Es => "es",
        Language::Fr => "fr",
        Language::Uk => "uk",
        Language::De => "de",
        Language::Ar => "ar",
        Language::Zh => "zh",
    }
}

pub fn phrases_for(lang: Language) -> &'static PhraseMap {
    match lang {
        Language::En => &PHRASES_EN,
        Language::Ru => &PHRASES_RU,
        Language::Tr => &PHRASES_TR,
        Language::Ko => &PHRASES_KO,
        Language::Pt => &PHRASES_PT,
        Language::Es => &PHRASES_ES,
        Language::Fr => &PHRASES_FR,
        Language::Uk => &PHRASES_UK,
        Language::De => &PHRASES_DE,
        Language::Ar => &PHRASES_AR,
        Language::Zh => &PHRASES_ZH,
    }
}

pub fn text_in(code: &str, key: &str) -> String {
    CATALOG
        .texts
        .get(code)
        .and_then(|map| map.get(key))
        .cloned()
        .unwrap_or_default()
}

pub fn texts_of(code: &str, keys: &[String]) -> Vec<String> {
    keys.iter()
        .map(|k| text_in(code, k))
        .filter(|s| !s.is_empty())
        .collect()
}

fn texts_both(code: &str, key: &str) -> Vec<String> {
    let mut out = Vec::new();
    let own = text_in(code, key);
    if !own.is_empty() {
        out.push(own);
    }
    if code != "en" {
        let en = text_in("en", key);
        if !en.is_empty() && !out.contains(&en) {
            out.push(en);
        }
    }
    out
}

fn clean_fields(fields: Vec<SearchField>) -> Vec<SearchField> {
    let mut seen = HashSet::new();
    fields
        .into_iter()
        .filter_map(|f| {
            let text = f.text.split_whitespace().collect::<Vec<_>>().join(" ");
            (!text.is_empty() && seen.insert((f.kind, text.clone())))
                .then_some(SearchField { kind: f.kind, text })
        })
        .collect()
}

fn push_texts(fields: &mut Vec<SearchField>, kind: FieldKind, code: &str, keys: &[String]) {
    for k in keys {
        for text in texts_both(code, k) {
            fields.push(SearchField { kind, text });
        }
    }
}

struct BuiltSearch {
    index: SearchIndex,
    sections: SearchIndex,
    by_id: HashMap<String, usize>,
}

fn category_visible(id: &str, chat_shown: bool, caps: &Capabilities) -> bool {
    match id {
        "chats" => chat_shown && caps.chats,
        "voice" => caps.voice,
        _ => true,
    }
}

fn entry_visible(entry: &CatalogEntry, caps: &Capabilities) -> bool {
    let id = entry.id.as_str();
    match id {
        "settings.startup" | "settings.autostart" | "settings.autostartMinimized" => {
            return caps.autostart;
        }
        "settings.closeButton" => return caps.tray,
        "hotkeys.title" => return caps.hotkeys,
        "elsewhere.shortcuts" => return caps.hotkeys,
        "elsewhere.voice" => return caps.voice,
        "settings.backgroundImage"
        | "settings.bgDim"
        | "settings.bgOpacity"
        | "settings.bgBlur"
        | "settings.liveBackground"
        | "settings.deckCoverOpacity"
        | "settings.wpSlideshow"
        | "settings.wpSlideshowInterval"
        | "settings.wpSlideshowOrder" => return caps.wallpaper,
        "settings.appIcon" => return caps.app_icon,
        "settings.uiScale"
        | "settings.layoutTitle"
        | "sidebar.quickAccess"
        | "settings.layoutStations"
        | "settings.layoutPlacement"
        | "settings.layoutPinned"
        | "settings.softwareRendering"
        | "settings.storageLocation" => return caps.desktop_layout,
        "trayMenu.mini"
        | "settings.miniPlayerSolid"
        | "settings.miniPlayerMode"
        | "settings.miniPlayerGameLook"
        | "settings.miniPlayerGameAnimations" => return caps.miniplayer,
        "call.title" => return caps.call_proxy,
        "settings.discordRpc"
        | "settings.discordRpcMode"
        | "settings.discordRpcStatus"
        | "settings.discordRpcLyrics"
        | "settings.discordRpcHidePaused"
        | "settings.discordRpcButton" => return caps.discord,
        "settings.obs"
        | "settings.obsOverlay"
        | "settings.obsTheme"
        | "settings.obsProgress"
        | "settings.obsHidePaused"
        | "settings.obsLink"
        | "settings.obsApi"
        | "settings.obsPort"
        | "settings.obsText"
        | "settings.obsTemplate" => return caps.obs,
        "settings.updates" => return caps.updater,
        "sync.title" => return caps.mobile_sync,
        "settings.lyricsAutoSync" | "settings.lyricsLocalModel" => return caps.lyrics_align,
        _ => {}
    }
    if entry.category == "voice" {
        return caps.voice;
    }
    if entry.category == "chats" {
        return caps.chats;
    }
    true
}

impl BuiltSearch {
    fn new(lang: Language, chat_shown: bool, caps: &Capabilities) -> Self {
        let code = lang_code(lang);
        let phrase_files: Vec<&PhraseMap> = if lang == Language::En {
            vec![&PHRASES_EN]
        } else {
            vec![&PHRASES_EN, phrases_for(lang)]
        };
        let visible_cats: Vec<&CatalogCategory> = CATALOG
            .categories
            .iter()
            .filter(|c| category_visible(&c.id, chat_shown, caps))
            .collect();
        let shown: HashSet<&str> = visible_cats.iter().map(|c| c.id.as_str()).collect();
        let mut by_id = HashMap::new();
        let mut entries = Vec::new();
        for (idx, entry) in CATALOG.entries.iter().enumerate() {
            if (entry.kind == EntryKind::Pointer || shown.contains(entry.category.as_str()))
                && entry_visible(entry, caps)
            {
                by_id.insert(entry.id.clone(), idx);
                entries.push(entry);
            }
        }
        let section_docs = visible_cats
            .iter()
            .map(|c| SearchDoc {
                id: c.id.clone(),
                fields: texts_both(code, &c.label_key)
                    .into_iter()
                    .map(|text| SearchField {
                        kind: FieldKind::Title,
                        text,
                    })
                    .collect(),
            })
            .collect();
        let docs = entries
            .iter()
            .map(|e| build_doc(e, &by_id, code, &phrase_files))
            .collect();
        Self {
            index: SearchIndex::build(docs),
            sections: SearchIndex::build(section_docs),
            by_id,
        }
    }
}

fn build_doc(
    entry: &CatalogEntry,
    by_id: &HashMap<String, usize>,
    code: &str,
    phrase_files: &[&PhraseMap],
) -> SearchDoc {
    let mut fields = Vec::new();
    push_texts(&mut fields, FieldKind::Title, code, &entry.title);
    for file in phrase_files {
        for text in file.get(&entry.id).into_iter().flatten() {
            fields.push(SearchField {
                kind: FieldKind::Phrase,
                text: text.clone(),
            });
        }
    }
    push_texts(&mut fields, FieldKind::Option, code, &entry.keys);
    push_texts(&mut fields, FieldKind::Desc, code, &entry.desc);
    if entry.kind == EntryKind::Row
        && let Some(&idx) = by_id.get(&entry.card)
    {
        push_texts(
            &mut fields,
            FieldKind::Context,
            code,
            &CATALOG.entries[idx].title,
        );
    }
    if let Some(cat) = CATALOG.categories.iter().find(|c| c.id == entry.category) {
        push_texts(
            &mut fields,
            FieldKind::Context,
            code,
            std::slice::from_ref(&cat.label_key),
        );
    }
    SearchDoc {
        id: entry.id.clone(),
        fields: clean_fields(fields),
    }
}

#[derive(Default)]
pub struct SearchEngine {
    cache: Mutex<HashMap<(Language, bool, Capabilities), Arc<BuiltSearch>>>,
}

impl SearchEngine {
    pub fn query(
        &self,
        lang: Language,
        chat_shown: bool,
        voice_visible: bool,
        query: &str,
        caps: &Capabilities,
    ) -> SettingsSearchView {
        if query.trim().is_empty() {
            return SettingsSearchView {
                query: query.to_owned(),
                results: Vec::new(),
                settings_count: 0,
            };
        }
        let built = {
            let mut guard = self.cache.lock().unwrap_or_else(PoisonError::into_inner);
            guard
                .entry((lang, chat_shown, *caps))
                .or_insert_with(|| Arc::new(BuiltSearch::new(lang, chat_shown, caps)))
                .clone()
        };
        let code = lang_code(lang);
        let mut results: Vec<_> = built
            .sections
            .search(query, SECTION_LIMIT)
            .into_iter()
            .map(|h| to_section(&h.id, code))
            .collect();
        let mut settings_count = 0_u32;
        for hit in built.index.search(query, LIMIT) {
            let Some(&idx) = built.by_id.get(&hit.id) else {
                continue;
            };
            let entry = &CATALOG.entries[idx];
            if entry.trigger.as_deref() == Some("voice-mic") && !voice_visible {
                continue;
            }
            results.push(to_result(entry, hit.kind, &hit.text, &built.by_id, code));
            settings_count += 1;
        }
        SettingsSearchView {
            query: query.to_owned(),
            results,
            settings_count,
        }
    }
}
