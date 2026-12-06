use std::collections::HashMap;

use crate::ui_settings::search_data::{CatalogEntry, EntryKind, catalog, text_in, texts_of};
use crate::ui_settings::search_index::FieldKind;
use crate::ui_settings::types::{SettingsSearchHit, SettingsSearchKind};

pub fn to_section(category: &str, code: &str) -> SettingsSearchHit {
    let key = catalog()
        .categories
        .iter()
        .find(|c| c.id == category)
        .map(|c| c.label_key.as_str())
        .unwrap_or("");
    let own = text_in(code, key);
    let title = if own.is_empty() {
        text_in("en", key)
    } else {
        own
    };
    SettingsSearchHit {
        id: format!("section:{category}"),
        kind: SettingsSearchKind::Section,
        category: category.to_owned(),
        title: title.clone(),
        path: Vec::new(),
        desc: String::new(),
        desc_matched: false,
        titles: vec![title],
        card_titles: Vec::new(),
        trigger: None,
        sound: None,
    }
}

fn ui_texts(code: &str, keys: &[String]) -> Vec<String> {
    let own = texts_of(code, keys);
    if !own.is_empty() {
        own
    } else {
        texts_of("en", keys)
    }
}

pub fn to_result(
    entry: &CatalogEntry,
    kind: FieldKind,
    hit_text: &str,
    by_id: &HashMap<String, usize>,
    code: &str,
) -> SettingsSearchHit {
    let cat = catalog();
    let titles = ui_texts(code, &entry.title);
    let card_titles = if entry.kind == EntryKind::Row {
        by_id
            .get(&entry.card)
            .map(|&idx| ui_texts(code, &cat.entries[idx].title))
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    let page = cat.categories.iter().find(|c| c.id == entry.category);
    let mut path = Vec::new();
    let place_keys: Vec<&str> = if let Some(place) = &entry.place {
        vec![place.as_str()]
    } else {
        let mut list = Vec::new();
        if let Some(p) = page.and_then(|c| c.parent_key.as_deref()) {
            list.push(p);
        }
        if let Some(l) = page.map(|c| c.label_key.as_str()) {
            list.push(l);
        }
        list
    };
    for key in place_keys {
        if let Some(first) = ui_texts(code, &[key.to_owned()]).into_iter().next()
            && !path.contains(&first)
        {
            path.push(first);
        }
    }
    if let Some(first_card) = card_titles.first()
        && !path.contains(first_card)
    {
        path.push(first_card.clone());
    }
    let desc_matched = matches!(kind, FieldKind::Desc | FieldKind::Option);
    let desc = if desc_matched {
        hit_text.to_owned()
    } else {
        ui_texts(code, &entry.desc)
            .into_iter()
            .next()
            .unwrap_or_default()
    };
    let out_kind = match entry.kind {
        EntryKind::Card => SettingsSearchKind::Card,
        EntryKind::Row => SettingsSearchKind::Row,
        EntryKind::Pointer => SettingsSearchKind::Pointer,
    };
    SettingsSearchHit {
        id: entry.id.clone(),
        kind: out_kind,
        category: entry.category.clone(),
        title: titles.first().cloned().unwrap_or_default(),
        path,
        desc,
        desc_matched,
        titles,
        card_titles,
        trigger: entry.trigger.clone(),
        sound: entry.sound,
    }
}
