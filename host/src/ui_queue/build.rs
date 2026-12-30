use std::collections::HashMap;
use std::sync::Arc;

use sc_app::Store;
use sc_model::Track;
use sc_player::{Player, QueueContextKind, QueueOrigin};

use super::read::{
    has_current_track, read_album_title, read_autoplay, read_playlist_title, read_queue, row_meta,
    track_duration, upcoming_start,
};
use super::types::{QueueGroup, QueueHeadView, QueueListItem, QueueListView, QueueRowTone};

pub(crate) const ROW_HEIGHT: u32 = 56;
pub(crate) const SECTION_HEIGHT: u32 = 44;
pub(crate) const PLAYED_HEIGHT: u32 = 46;
pub(crate) const HINT_HEIGHT: u32 = 40;

pub(crate) fn build_head(store: &Store, player: &Player, starting_wave: bool) -> QueueHeadView {
    let raw = read_queue(store);
    let tracks = player.tracks();
    let has_current = has_current_track(store);
    let empty = raw.tracks.is_empty() && !has_current;
    let start = upcoming_start(&raw);
    let upcoming_count = raw.tracks.len().saturating_sub(start);
    let upcoming_duration_ms = tracks
        .get(start..)
        .unwrap_or(&[])
        .iter()
        .map(|t| track_duration(t))
        .sum();
    let autoplay = read_autoplay(store);
    let playlist_title = match (raw.context_kind, raw.context_id.as_deref()) {
        (Some(QueueContextKind::Playlist), Some(id)) => read_playlist_title(store, id),
        (Some(QueueContextKind::Album), Some(id)) => read_album_title(store, id),
        _ => None,
    };
    let cover_at = |index: usize| {
        let urn = raw.tracks.get(index)?;
        let track = tracks.get(index).map(Arc::as_ref);
        row_meta(store, urn, track).cover_raw
    };
    let prev_cover_raw = raw
        .index
        .and_then(|index| index.checked_sub(1))
        .and_then(cover_at);
    let next_cover_raw = raw
        .index
        .and_then(|index| index.checked_add(1))
        .and_then(cover_at);

    QueueHeadView {
        empty,
        has_tracks: !raw.tracks.is_empty(),
        upcoming_count,
        upcoming_duration_ms,
        autoplay,
        starting_wave,
        context_kind: raw.context_kind,
        playlist_title,
        prev_cover_raw,
        next_cover_raw,
    }
}

struct ListBuilder<'a> {
    store: &'a Store,
    raw: &'a super::read::RawQueue,
    tracks: &'a [Arc<Track>],
    ids: &'a [String],
    groups: &'a [QueueGroup],
    items: Vec<QueueListItem>,
    y: u32,
}

impl<'a> ListBuilder<'a> {
    fn push_track(&mut self, index: usize, tone: QueueRowTone, sortable: bool) {
        let urn = &self.raw.tracks[index];
        let meta = row_meta(self.store, urn, self.tracks.get(index).map(Arc::as_ref));
        self.items.push(QueueListItem::Track {
            key: self.ids[index].clone(),
            y: self.y,
            height: ROW_HEIGHT,
            index,
            urn: urn.clone(),
            title: meta.title,
            artist: meta.artist,
            artist_route: meta.artist_route,
            cover_raw: meta.cover_raw,
            duration_ms: meta.duration_ms,
            rating: meta.rating,
            liked: meta.liked,
            superliked: meta.superliked,
            has_video: meta.has_video,
            local: meta.local,
            tone,
            group: self.groups[index],
            sortable,
        });
        self.y += ROW_HEIGHT;
    }
}

pub(crate) fn build_list(store: &Store, player: &Player, played_open: bool) -> QueueListView {
    let raw = read_queue(store);
    let tracks = player.tracks();
    let has_current = has_current_track(store);
    if raw.tracks.is_empty() && !has_current {
        return QueueListView {
            played_open,
            total_height: 0,
            items: Vec::new(),
        };
    }

    let ids = unique_ids(&raw.tracks);
    let groups: Vec<QueueGroup> = raw
        .tracks
        .iter()
        .map(|urn| match raw.origins.get(urn).copied() {
            Some(QueueOrigin::Added) => QueueGroup::Added,
            Some(QueueOrigin::Auto) => QueueGroup::Auto,
            None => QueueGroup::Context,
        })
        .collect();

    let mut out = ListBuilder {
        store,
        raw: &raw,
        tracks: &tracks,
        ids: &ids,
        groups: &groups,
        items: Vec::with_capacity(raw.tracks.len() + 6),
        y: 0,
    };

    let played = raw.index.unwrap_or(0).min(raw.tracks.len());
    if played > 0 {
        out.items.push(QueueListItem::Played {
            key: "played".to_owned(),
            y: out.y,
            height: PLAYED_HEIGHT,
            count: played,
            open: played_open,
        });
        out.y += PLAYED_HEIGHT;
        if played_open {
            for idx in 0..played {
                out.push_track(idx, QueueRowTone::Played, false);
            }
        }
    }

    if let Some(cur) = raw.index
        && cur < raw.tracks.len()
        && !raw.detached
    {
        out.push_track(cur, QueueRowTone::Now, false);
    }

    let start = upcoming_start(&raw);
    let runs = group_runs(&groups, start);
    let run_count = runs.len();
    for (run_idx, run) in runs.iter().enumerate() {
        let is_last = run_idx + 1 == run_count;
        out.items.push(QueueListItem::Section {
            key: format!("section:{}", run.from),
            y: out.y,
            height: SECTION_HEIGHT,
            group: run.group,
            count: run.to - run.from,
            autoplay: run.group == QueueGroup::Auto && is_last,
        });
        out.y += SECTION_HEIGHT;
        for idx in run.from..run.to {
            out.push_track(idx, QueueRowTone::Next, true);
        }
    }

    let last_is_auto = runs.last().is_some_and(|r| r.group == QueueGroup::Auto);
    if has_current && !last_is_auto {
        out.items.push(QueueListItem::Section {
            key: "section:autoplay".to_owned(),
            y: out.y,
            height: SECTION_HEIGHT,
            group: QueueGroup::Auto,
            count: 0,
            autoplay: true,
        });
        out.y += SECTION_HEIGHT;
        out.items.push(QueueListItem::Hint {
            key: "hint".to_owned(),
            y: out.y,
            height: HINT_HEIGHT,
        });
        out.y += HINT_HEIGHT;
    }

    QueueListView {
        played_open,
        total_height: out.y,
        items: out.items,
    }
}

struct Run {
    group: QueueGroup,
    from: usize,
    to: usize,
}

fn group_runs(groups: &[QueueGroup], start: usize) -> Vec<Run> {
    let mut runs: Vec<Run> = Vec::new();
    for (idx, &group) in groups.iter().enumerate().skip(start) {
        if let Some(last) = runs.last_mut()
            && last.group == group
        {
            last.to = idx + 1;
        } else {
            runs.push(Run {
                group,
                from: idx,
                to: idx + 1,
            });
        }
    }
    runs
}

fn unique_ids(tracks: &[String]) -> Vec<String> {
    let mut seen: HashMap<&str, usize> = HashMap::with_capacity(tracks.len());
    tracks
        .iter()
        .map(|urn| {
            let count = seen.entry(urn.as_str()).or_insert(0);
            let id = format!("{urn}#{count}");
            *count += 1;
            id
        })
        .collect()
}
