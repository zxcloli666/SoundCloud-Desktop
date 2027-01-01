use sc_app::App;
use sc_recap::{RecapData, RecapState};
use serde_json::Value;

use crate::ui_collection::helpers::set_if_changed;

use super::controller::State;
use super::types::RecapView;

pub(super) fn sync_locked(g: &State, app: &App) {
    let Some(slice) = g.slice.as_ref() else {
        return;
    };
    if !g.mounted {
        return;
    }
    let logged_in = app
        .store()
        .get(sc_auth::SLICE_KEY)
        .and_then(|s| s.value.get("logged_in").and_then(Value::as_bool))
        .unwrap_or(true);
    let state = read_recap_state(app);
    let clamped = if state.acts.is_empty() {
        0
    } else {
        g.index.min(state.acts.len() - 1)
    };
    let mobile = !app
        .state::<crate::capabilities::Capabilities>()
        .desktop_layout;
    let share_text = state
        .data
        .as_ref()
        .map(|data| format_share_text(data, mobile))
        .unwrap_or_default();

    let view = RecapView {
        status: state.status,
        logged_in,
        window: state.window,
        window_year: state.window_year,
        selected_year: state.selected_year,
        available_years: state.available_years,
        mode: g.mode,
        explorer_tab: g.explorer_tab,
        acts: state.acts,
        index: clamped,
        held: g.held,
        muted: g.muted,
        quiz: g.quiz.clone(),
        card_template: g.card_template,
        card_aspect: g.card_aspect,
        share_copied: g.share_copied,
        share_saved: g.share_saved,
        share_text,
        data: state.data,
        error: state.error,
    };
    set_if_changed(slice, view);
}

pub(super) fn read_recap_state(app: &App) -> RecapState {
    app.store()
        .get(sc_recap::SLICE_KEY)
        .and_then(|s| serde_json::from_value::<RecapState>((*s.value).clone()).ok())
        .unwrap_or_default()
}

fn format_share_text(data: &RecapData, mobile: bool) -> String {
    let brand = if mobile {
        "SoundCloud"
    } else {
        "SoundCloud Desktop"
    };
    let mut lines = vec![
        format!("{brand} {} Recap [{}]", data.year, data.archetype.dna_code),
        format!(
            "{} min · {} plays · {} artists",
            data.totals.minutes, data.totals.plays, data.totals.unique_artists
        ),
    ];
    if let Some(pct) = data.totals.top_listener_pct {
        lines.push(format!("Top {}% of {brand} listeners", format_pct(pct)));
    }
    if let Some(artist) = data.top_artists.first() {
        let mut line = format!("Top artist: {}", artist.name);
        if let Some(pct) = artist.top_listener_pct {
            line.push_str(&format!(" (Top {}%)", format_pct(pct)));
        }
        lines.push(line);
    }
    if let Some(track) = data.top_tracks.first() {
        let mut line = format!("Top track: {} - {}", track.artist_name, track.title);
        if let Some(pct) = track.top_listener_pct {
            line.push_str(&format!(" (Top {}%)", format_pct(pct)));
        }
        lines.push(line);
    }
    lines.join("\n")
}

fn format_pct(pct: f32) -> String {
    if !pct.is_finite() || pct <= 0.0 {
        return "0.001".to_owned();
    }
    let raw = if pct < 0.01 {
        format!("{pct:.3}")
    } else if pct < 0.1 {
        format!("{pct:.2}")
    } else if pct < 1.0 {
        format!("{pct:.1}")
    } else {
        return format!("{}", pct.round() as u32);
    };
    raw.trim_end_matches('0').trim_end_matches('.').to_owned()
}

#[cfg(test)]
mod tests {
    use super::format_pct;

    #[test]
    fn format_pct_preserves_thousandths_and_hundredths() {
        assert_eq!(format_pct(0.001), "0.001");
        assert_eq!(format_pct(0.002), "0.002");
        assert_eq!(format_pct(0.005), "0.005");
        assert_eq!(format_pct(0.01), "0.01");
        assert_eq!(format_pct(0.05), "0.05");
        assert_eq!(format_pct(0.1), "0.1");
        assert_eq!(format_pct(0.5), "0.5");
        assert_eq!(format_pct(2.0), "2");
        assert_eq!(format_pct(15.0), "15");
    }
}
