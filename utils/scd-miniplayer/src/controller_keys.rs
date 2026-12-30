use scd_native_ui::{FocusGroup, FocusOutcome, FocusState, seek_ratio_from_x};
use scd_paint::{LayerId, Rect};
use scd_surface::{KeyCode, Modifiers};

use crate::model::{MiniPlayerAction, MiniPlayerMode, MiniPlayerModel};
use crate::slots::SlotId;

pub(crate) fn handle_key_down(
    focus: &mut FocusState,
    focus_groups: &[FocusGroup],
    key: KeyCode,
    mods: Modifiers,
    model: &MiniPlayerModel,
) -> (bool, Option<MiniPlayerAction>) {
    if mods.ctrl || mods.alt || mods.meta {
        return (false, None);
    }
    if key == KeyCode::Escape {
        return (false, Some(MiniPlayerAction::Close));
    }
    if key == KeyCode::Tab {
        return match focus.handle_key(key, mods.shift, focus_groups) {
            FocusOutcome::Moved(_) => (true, None),
            _ => (false, None),
        };
    }
    if key == KeyCode::Enter {
        return match focus.handle_key(key, mods.shift, focus_groups) {
            FocusOutcome::Activate(id) => (false, action_for_layer_id(id.as_str(), model, false)),
            _ => (false, None),
        };
    }
    if key == KeyCode::Space {
        if let Some(id) = focus.focused()
            && focus.is_keyboard_visible()
        {
            return (false, action_for_layer_id(id.as_str(), model, false));
        }
        if model.track.is_some() {
            return (false, Some(MiniPlayerAction::TogglePlay));
        }
        return (false, None);
    }
    match key {
        KeyCode::Char('k') => (
            false,
            model.track.as_ref().map(|_| MiniPlayerAction::TogglePlay),
        ),
        KeyCode::Char('n') => (false, model.track.as_ref().map(|_| MiniPlayerAction::Next)),
        KeyCode::Char('p') => (false, model.track.as_ref().map(|_| MiniPlayerAction::Prev)),
        KeyCode::Char('s') => (
            false,
            model
                .track
                .as_ref()
                .map(|_| MiniPlayerAction::ToggleShuffle),
        ),
        KeyCode::Char('r') => (
            false,
            model.track.as_ref().map(|_| MiniPlayerAction::ToggleRepeat),
        ),
        KeyCode::Char('m') => (false, Some(MiniPlayerAction::ToggleMute)),
        KeyCode::Char('o') => (false, Some(MiniPlayerAction::OpenMainWindow)),
        KeyCode::Char('g') => (false, Some(MiniPlayerAction::ToggleGameMode)),
        KeyCode::Char('l') => (
            false,
            action_for_layer_id(SlotId::Like.as_str(), model, false),
        ),
        KeyCode::Char('d') => (
            false,
            action_for_layer_id(SlotId::Dislike.as_str(), model, false),
        ),
        KeyCode::ArrowLeft | KeyCode::ArrowRight => {
            if focus.focused().map(LayerId::as_str) == Some(SlotId::VolumeMeter.as_str()) {
                let step = if mods.shift { 1i16 } else { 5 };
                let dir = if key == KeyCode::ArrowRight { 1 } else { -1 };
                let max_vol = i16::from(model.max_volume());
                let next = (i16::from(model.volume) + dir * step).clamp(0, max_vol) as u8;
                return (false, Some(MiniPlayerAction::SetVolume(next)));
            }
            let Some(track) = &model.track else {
                return (false, None);
            };
            if track.duration_sec <= 0.0 {
                return (false, None);
            }
            let step = if mods.shift { 15.0 } else { 5.0 };
            let delta = if key == KeyCode::ArrowRight {
                step
            } else {
                -step
            };
            let next = (track.position_sec + delta).clamp(0.0, track.duration_sec);
            (false, Some(MiniPlayerAction::Seek(next)))
        }
        KeyCode::ArrowUp | KeyCode::ArrowDown => {
            let step = if mods.shift { 1i16 } else { 5 };
            let dir = if key == KeyCode::ArrowUp { 1 } else { -1 };
            let max_vol = i16::from(model.max_volume());
            let next = (i16::from(model.volume) + dir * step).clamp(0, max_vol) as u8;
            (false, Some(MiniPlayerAction::SetVolume(next)))
        }
        _ => (false, None),
    }
}

pub(crate) fn action_for_layer_id(
    id: &str,
    model: &MiniPlayerModel,
    superlike: bool,
) -> Option<MiniPlayerAction> {
    if id == SlotId::Close.as_str() {
        return Some(MiniPlayerAction::Close);
    }
    if id == SlotId::OpenMain.as_str()
        || id == SlotId::Cover.as_str()
        || id == SlotId::EmptyOpen.as_str()
    {
        return Some(MiniPlayerAction::OpenMainWindow);
    }
    if id == SlotId::EmptyWave.as_str() {
        return Some(MiniPlayerAction::PlayMyWave);
    }
    if id == SlotId::GameToggle.as_str() {
        return Some(MiniPlayerAction::ToggleGameMode);
    }
    if id == SlotId::ClickThroughToggle.as_str() {
        return (model.mode == MiniPlayerMode::Game)
            .then_some(MiniPlayerAction::EnableClickThrough);
    }
    if id == SlotId::VolumeMute.as_str() {
        return Some(MiniPlayerAction::ToggleMute);
    }
    if id == SlotId::UpNext.as_str() {
        return model
            .up_next
            .as_ref()
            .map(|u| MiniPlayerAction::PlayUpNext {
                is_loop: u.is_loop,
                queue_index: u.queue_index,
            });
    }
    let track = model.track.as_ref()?;
    if id == SlotId::Play.as_str() {
        return Some(MiniPlayerAction::TogglePlay);
    }
    if id == SlotId::Prev.as_str() {
        return Some(MiniPlayerAction::Prev);
    }
    if id == SlotId::Next.as_str() {
        return Some(MiniPlayerAction::Next);
    }
    if id == SlotId::Shuffle.as_str() {
        return Some(MiniPlayerAction::ToggleShuffle);
    }
    if id == SlotId::Repeat.as_str() {
        return Some(MiniPlayerAction::ToggleRepeat);
    }
    if track.is_local {
        return None;
    }
    if id == SlotId::Like.as_str() {
        return if superlike {
            Some(MiniPlayerAction::ToggleSuperlike {
                urn: track.urn.clone(),
                on: !track.superliked,
            })
        } else {
            Some(MiniPlayerAction::ToggleLike {
                urn: track.urn.clone(),
                on: !track.liked,
            })
        };
    }
    if id == SlotId::Dislike.as_str() {
        return Some(MiniPlayerAction::ToggleDislike {
            urn: track.urn.clone(),
            on: !track.disliked,
        });
    }
    if id == SlotId::AddPlaylist.as_str() {
        return Some(MiniPlayerAction::OpenPlaylistPicker {
            urn: track.urn.clone(),
        });
    }
    None
}

pub(crate) fn seek_at_x(rect: Rect, model: &MiniPlayerModel, x: f32) -> Option<MiniPlayerAction> {
    let track = model.track.as_ref()?;
    if track.duration_sec <= 0.0 {
        return None;
    }
    let ratio = seek_ratio_from_x(rect, x);
    Some(MiniPlayerAction::Seek(
        f64::from(ratio) * track.duration_sec,
    ))
}

pub(crate) fn volume_at_x(
    meter: Rect,
    x: f32,
    bypass_snap: bool,
    max_volume: u8,
) -> MiniPlayerAction {
    let ratio = seek_ratio_from_x(meter, x);
    let cap = i32::from(max_volume.max(100));
    let clamped = (ratio * cap as f32).round().clamp(0.0, cap as f32) as i32;
    let snapped = if bypass_snap {
        clamped
    } else if (clamped - 50).abs() <= 3 {
        50
    } else if (clamped - 100).abs() <= 3 {
        100
    } else if clamped >= cap - 3 {
        cap
    } else {
        clamped
    };
    MiniPlayerAction::SetVolume(snapped as u8)
}
