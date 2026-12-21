use std::collections::HashSet;

use crate::layouts::{
    LayoutEntry, LayoutScope, Zone, ZoneIds, default_hidden, default_zone, stays_last,
};

fn is_gated(scope: LayoutScope, id: &str, chat_shown: bool) -> bool {
    scope == LayoutScope::Sidebar && id == "chats" && !chat_shown
}

fn zone_rank(scope: LayoutScope, zone: Option<Zone>) -> usize {
    let zones = scope.zones();
    zone.and_then(|z| zones.iter().position(|&cand| cand == z))
        .unwrap_or(zones.len())
}

fn sort_surface(scope: LayoutScope, entries: &mut [LayoutEntry]) {
    if scope.is_surface() {
        entries.sort_by_key(|entry| zone_rank(scope, entry.zone));
    }
}

pub fn resolve_scope(
    scope: LayoutScope,
    saved: &[LayoutEntry],
    chat_shown: bool,
) -> Vec<LayoutEntry> {
    let ids = scope.ids();
    let known: HashSet<&str> = ids
        .iter()
        .copied()
        .filter(|id| !is_gated(scope, id, chat_shown))
        .collect();
    let mut seen = HashSet::new();
    let mut out = Vec::with_capacity(known.len());
    for entry in saved {
        if !known.contains(entry.id.as_str()) || !seen.insert(entry.id.clone()) {
            continue;
        }
        let locked = scope.is_locked(&entry.id);
        let zone = if scope.is_surface() {
            Some(
                entry
                    .zone
                    .filter(|&z| scope.allows(z))
                    .unwrap_or_else(|| default_zone(scope, &entry.id)),
            )
        } else {
            None
        };
        out.push(LayoutEntry {
            id: entry.id.clone(),
            hidden: !locked && entry.hidden,
            zone,
        });
    }
    for (index, &id) in ids.iter().enumerate() {
        if !known.contains(id) || seen.contains(id) {
            continue;
        }
        let mut at = 0;
        for prev in (0..index).rev() {
            if let Some(found) = out.iter().position(|e| e.id == ids[prev]) {
                at = found + 1;
                break;
            }
        }
        let locked = scope.is_locked(id);
        let zone = scope.is_surface().then(|| default_zone(scope, id));
        out.insert(
            at,
            LayoutEntry {
                id: id.to_owned(),
                hidden: !locked && default_hidden(scope, id),
                zone,
            },
        );
        seen.insert(id.to_owned());
    }
    out.sort_by_key(|entry| stays_last(&entry.id));
    sort_surface(scope, &mut out);
    out
}

pub fn is_default_scope(scope: LayoutScope, saved: &[LayoutEntry], chat_shown: bool) -> bool {
    resolve_scope(scope, saved, chat_shown) == resolve_scope(scope, &[], chat_shown)
}

pub fn move_entry(
    scope: LayoutScope,
    entries: &[LayoutEntry],
    from: &str,
    to: &str,
) -> Vec<LayoutEntry> {
    if from == to || scope.is_locked(from) || stays_last(from) || stays_last(to) {
        return entries.to_vec();
    }
    let Some(from_idx) = entries.iter().position(|e| e.id == from) else {
        return entries.to_vec();
    };
    let Some(to_idx) = entries.iter().position(|e| e.id == to) else {
        return entries.to_vec();
    };
    let mut next = entries.to_vec();
    let item = next.remove(from_idx);
    next.insert(to_idx, item);
    next.sort_by_key(|entry| stays_last(&entry.id));
    next
}

pub fn toggle_entry(scope: LayoutScope, entries: &[LayoutEntry], id: &str) -> Vec<LayoutEntry> {
    if scope.is_locked(id) {
        return entries.to_vec();
    }
    entries
        .iter()
        .map(|entry| {
            let mut copy = entry.clone();
            if copy.id == id {
                copy.hidden = !copy.hidden;
            }
            copy
        })
        .collect()
}

pub fn place_button(
    scope: LayoutScope,
    entries: &[LayoutEntry],
    id: &str,
    zone: Zone,
    before: Option<&str>,
) -> Vec<LayoutEntry> {
    if !scope.is_surface() || !scope.allows(zone) {
        return entries.to_vec();
    }
    let Some(item) = entries.iter().find(|e| e.id == id).cloned() else {
        return entries.to_vec();
    };
    let mut rest: Vec<LayoutEntry> = entries.iter().filter(|e| e.id != id).cloned().collect();
    let moved = LayoutEntry {
        zone: Some(zone),
        ..item
    };
    match before.and_then(|target| rest.iter().position(|e| e.id == target)) {
        Some(idx) => rest.insert(idx, moved),
        None => rest.push(moved),
    }
    sort_surface(scope, &mut rest);
    rest
}

pub fn zone_ids(scope: LayoutScope, entries: &[LayoutEntry], with_hidden: bool) -> ZoneIds {
    let mut ids = ZoneIds::default();
    for entry in entries {
        if !with_hidden && entry.hidden {
            continue;
        }
        let zone = entry
            .zone
            .filter(|&z| scope.allows(z))
            .unwrap_or_else(|| default_zone(scope, &entry.id));
        match zone {
            Zone::Title => ids.title.push(entry.id.clone()),
            Zone::Left => ids.left.push(entry.id.clone()),
            Zone::Before => ids.before.push(entry.id.clone()),
            Zone::After => ids.after.push(entry.id.clone()),
            Zone::Right => ids.right.push(entry.id.clone()),
        }
    }
    ids
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deck_and_player_default_zones_match_spec() {
        let player = resolve_scope(LayoutScope::Player, &[], true);
        let pzones = zone_ids(LayoutScope::Player, &player, false);
        assert!(pzones.title.is_empty());
        assert_eq!(pzones.left, vec!["like", "dislike", "more"]);
        assert_eq!(pzones.before, vec!["shuffle"]);
        assert_eq!(pzones.after, vec!["repeat"]);
        assert_eq!(
            pzones.right,
            vec!["together", "mic", "sound", "lyrics", "queue", "volume"]
        );

        let deck = resolve_scope(LayoutScope::Deck, &[], true);
        let dzones = zone_ids(LayoutScope::Deck, &deck, false);
        assert_eq!(dzones.title, vec!["more", "queue"]);
        assert_eq!(dzones.left, vec!["like", "dislike", "sound"]);
        assert_eq!(dzones.before, vec!["shuffle"]);
        assert_eq!(dzones.after, vec!["repeat"]);
        assert_eq!(dzones.right, vec!["together", "mic", "lyrics", "volume"]);
    }

    #[test]
    fn station_wave_stays_locked_and_rest_stays_last() {
        let stations = resolve_scope(
            LayoutScope::Stations,
            &[LayoutEntry {
                id: "wave".to_owned(),
                hidden: true,
                zone: None,
            }],
            true,
        );
        assert!(!stations[0].hidden);
        let toggled = toggle_entry(LayoutScope::Stations, &stations, "wave");
        assert!(!toggled[0].hidden);

        let quick = resolve_scope(LayoutScope::Quick, &[], true);
        assert_eq!(quick.last().unwrap().id, "rest");
        let moved = move_entry(LayoutScope::Quick, &quick, "history", "rest");
        assert_eq!(moved.last().unwrap().id, "rest");
    }

    #[test]
    fn place_button_moves_across_zones_and_detects_non_default() {
        let deck = resolve_scope(LayoutScope::Deck, &[], true);
        assert!(is_default_scope(LayoutScope::Deck, &deck, true));
        let next = place_button(
            LayoutScope::Deck,
            &deck,
            "lyrics",
            Zone::Title,
            Some("queue"),
        );
        let zones = zone_ids(LayoutScope::Deck, &next, false);
        assert_eq!(zones.title, vec!["more", "lyrics", "queue"]);
        assert!(!is_default_scope(LayoutScope::Deck, &next, true));
    }

    #[test]
    fn sidebar_gates_chats_when_chat_hidden() {
        let shown = resolve_scope(LayoutScope::Sidebar, &[], true);
        assert!(shown.iter().any(|e| e.id == "chats" && !e.hidden));
        let hidden = resolve_scope(LayoutScope::Sidebar, &[], false);
        assert!(!hidden.iter().any(|e| e.id == "chats"));
        assert!(is_default_scope(LayoutScope::Sidebar, &hidden, false));
    }

    #[test]
    fn sidebar_style_item_visible_by_default_and_hideable() {
        let sidebar = resolve_scope(LayoutScope::Sidebar, &[], true);
        assert!(sidebar.iter().any(|e| e.id == "style" && !e.hidden));
        let toggled = toggle_entry(LayoutScope::Sidebar, &sidebar, "style");
        assert!(toggled.iter().any(|e| e.id == "style" && e.hidden));
        assert!(!is_default_scope(LayoutScope::Sidebar, &toggled, true));
    }
}
