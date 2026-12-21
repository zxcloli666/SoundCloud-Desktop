use std::collections::HashMap;

use sc_app::Store;
use sc_library::{CatalogTag, ClusterId, GENRES, ListKey, genre_color, genre_energy};
use serde_json::Value;

use super::atlas_layout::{MIN_ORB_PX, place_nodes};
use super::build::cluster_id_matches;
use super::build_catalog::TAGS_LIMIT;
use super::types::{DiscoverAtlasNode, DiscoverAtlasView, DiscoverEnergyBand};
use crate::ui_library::layout::read_list;

const MAX_ATLAS_NODES: usize = 10;
const MAX_TASTE_NODES: usize = 10;

#[derive(Clone)]
struct RawNode {
    key: String,
    label: String,
    query: String,
    color: String,
    energy: f64,
    in_taste: bool,
    share: f64,
    tag_count: u64,
}

pub(crate) fn build_atlas(
    store: &Store,
    surprising: bool,
    selected_genre: Option<&str>,
    box_size: (f32, f32),
) -> DiscoverAtlasView {
    let logged_in = store
        .get(sc_auth::SLICE_KEY)
        .and_then(|s| s.value.get("logged_in").and_then(Value::as_bool))
        .unwrap_or(true);
    let sum_key = ListKey::DiscoverSummary;
    let sum_present = store.get(&sum_key.family_key()).is_some();
    let sum_list = read_list(store, &sum_key);
    let summary = sum_list.page.as_ref().and_then(|p| p.get("summary"));
    let artists_count = summary
        .and_then(|s| s.get("artists_count"))
        .and_then(Value::as_u64);
    let albums_count = summary
        .and_then(|s| s.get("albums_count"))
        .and_then(Value::as_u64);
    let fresh_count = summary
        .and_then(|s| s.get("fresh_count"))
        .and_then(Value::as_u64);

    let feed_list = read_list(store, &ListKey::DiscoverFeed);
    let taste = read_taste_genres(feed_list.page.as_ref());
    let tags = read_tag_counts(store);
    let (nodes, compact) =
        layout_nodes_in_box(&taste, &tags, box_size.0, box_size.1, MAX_ATLAS_NODES);
    let can_play_wave = wave_has_playable(store);

    let active_node = selected_genre
        .and_then(|wanted| nodes.iter().find(|n| n.key == wanted))
        .or_else(|| {
            nodes.iter().max_by(|a, b| {
                a.in_taste
                    .cmp(&b.in_taste)
                    .then_with(|| a.share_pct.unwrap_or(0).cmp(&b.share_pct.unwrap_or(0)))
                    .then_with(|| b.key.cmp(&a.key))
            })
        });

    let (active_genre, active_color, active_x, active_y) = match active_node {
        Some(n) => (Some(n.key.clone()), n.color.clone(), n.x, n.y),
        None => (None, "#5eead4".into(), 50.0, 40.0),
    };

    DiscoverAtlasView {
        artists_count,
        albums_count,
        fresh_count,
        summary_loading: (sum_list.loading || !sum_present)
            && artists_count.is_none()
            && sum_list.error.is_none(),
        surprising,
        logged_in,
        can_play_wave,
        loading: feed_list.loading && nodes.is_empty(),
        error: feed_list.error.is_some() && nodes.is_empty(),
        active_genre,
        active_color,
        active_x,
        active_y,
        compact,
        nodes,
    }
}

pub(crate) fn canonical_key(raw: &str) -> String {
    let lower = raw.trim().to_lowercase();
    match lower.as_str() {
        "lo-fi" | "lo fi" => "lofi".into(),
        "r&b" | "r & b" => "rnb".into(),
        "drum & bass" | "drum and bass" | "drum'n'bass" => "dnb".into(),
        _ => lower,
    }
}

pub(crate) fn layout_nodes_in_box(
    taste: &[(String, f64, String)],
    tags: &HashMap<String, u64>,
    box_w: f32,
    box_h: f32,
    max_nodes: usize,
) -> (Vec<DiscoverAtlasNode>, bool) {
    let mut raw: Vec<RawNode> = Vec::with_capacity(max_nodes);
    let taste_cap = if max_nodes <= MAX_ATLAS_NODES {
        6
    } else {
        MAX_TASTE_NODES
    };
    for (genre, share, color) in taste.iter().take(taste_cap) {
        let key = canonical_key(genre);
        if raw.iter().any(|n| n.key == key) {
            continue;
        }
        let chip = GENRES.iter().find(|c| c.key == key);
        let label = chip.map_or_else(|| title_case(genre), |c| c.label.to_owned());
        let resolved_color = if color.is_empty() {
            genre_color(&key).unwrap_or_else(|| "#5eead4".into())
        } else {
            color.clone()
        };
        raw.push(RawNode {
            query: genre.clone(),
            energy: genre_energy(genre),
            color: resolved_color,
            in_taste: true,
            share: *share,
            tag_count: tags.get(&key).copied().unwrap_or(0),
            key,
            label,
        });
    }

    let mut catalog: Vec<RawNode> = GENRES
        .iter()
        .filter(|chip| !raw.iter().any(|n| n.key == chip.key))
        .map(|chip| RawNode {
            key: chip.key.to_owned(),
            label: chip.label.to_owned(),
            query: chip.label.to_lowercase(),
            color: chip.color.to_owned(),
            energy: genre_energy(chip.key),
            in_taste: false,
            share: 0.0,
            tag_count: tags.get(chip.key).copied().unwrap_or(0),
        })
        .collect();
    for (tag_key, &count) in tags {
        if raw.iter().any(|n| n.key == *tag_key) || catalog.iter().any(|n| n.key == *tag_key) {
            continue;
        }
        catalog.push(RawNode {
            label: title_case(tag_key),
            query: tag_key.clone(),
            color: genre_color(tag_key).unwrap_or_else(|| "#94a3b8".into()),
            energy: genre_energy(tag_key),
            in_taste: false,
            share: 0.0,
            tag_count: count,
            key: tag_key.clone(),
        });
    }
    catalog.sort_by(|a, b| {
        b.tag_count
            .cmp(&a.tag_count)
            .then_with(|| a.key.cmp(&b.key))
    });
    for item in catalog {
        if raw.len() >= max_nodes {
            break;
        }
        raw.push(item);
    }

    let mut out: Vec<DiscoverAtlasNode> = raw
        .iter()
        .map(|node| {
            let share_pct = node
                .in_taste
                .then(|| (node.share * 100.0).round().max(1.0) as u32);
            DiscoverAtlasNode {
                key: node.key.clone(),
                label: node.label.clone(),
                query: node.query.clone(),
                color: node.color.clone(),
                energy: node.energy,
                energy_band: energy_band(node.energy),
                in_taste: node.in_taste,
                share_pct,
                x: 50.0,
                y: 50.0,
                size_px: MIN_ORB_PX,
            }
        })
        .collect();

    let compact = place_nodes(&mut out, box_w, box_h);
    out.sort_by(|a, b| a.x.total_cmp(&b.x).then_with(|| a.y.total_cmp(&b.y)));
    (out, compact)
}

fn read_taste_genres(page: Option<&Value>) -> Vec<(String, f64, String)> {
    page.and_then(|p| p.get("genres"))
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|g| {
                    let name = g.get("genre").and_then(Value::as_str)?.trim().to_owned();
                    if name.is_empty() {
                        return None;
                    }
                    let share = g.get("share").and_then(Value::as_f64).unwrap_or(0.0);
                    let color = g
                        .get("color")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_owned();
                    Some((name, share, color))
                })
                .collect()
        })
        .unwrap_or_default()
}

fn read_tag_counts(store: &Store) -> HashMap<String, u64> {
    let list = read_list(store, &ListKey::DiscoverTags { limit: TAGS_LIMIT });
    let mut out = HashMap::new();
    if let Some(arr) = list
        .page
        .as_ref()
        .and_then(|p| p.get("tags"))
        .and_then(Value::as_array)
    {
        for raw in arr {
            if let Ok(tag) = serde_json::from_value::<CatalogTag>(raw.clone()) {
                out.insert(canonical_key(&tag.id), tag.count);
                out.insert(canonical_key(&tag.label), tag.count);
            }
        }
    }
    out
}

fn wave_has_playable(store: &Store) -> bool {
    let list = read_list(store, &ListKey::HomeWave);
    let Some(clusters) = list
        .page
        .as_ref()
        .and_then(|p| p.get("clusters"))
        .and_then(Value::as_array)
    else {
        return false;
    };
    clusters.iter().any(|c| {
        cluster_id_matches(c, ClusterId::Wave)
            && c.get("tracks")
                .and_then(Value::as_array)
                .is_some_and(|ts| !ts.is_empty())
    })
}

fn energy_band(energy: f64) -> DiscoverEnergyBand {
    if energy <= 0.35 {
        DiscoverEnergyBand::Calm
    } else if energy >= 0.7 {
        DiscoverEnergyBand::Drive
    } else {
        DiscoverEnergyBand::Mid
    }
}

fn title_case(s: &str) -> String {
    s.split_whitespace()
        .map(|w| {
            let mut chars = w.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}
