use sc_app::Store;
use sc_chat::{ConversationKind, Millis, UploadState};
use sc_chat_app::{CONV_FAMILY, ChatBackdrop, ChatConv};
use sc_rooms::{
    CHAT_KEY as ROOM_CHAT_KEY, RoomChatState, RoomRole, RoomState, STATE_KEY as ROOM_STATE_KEY,
};

use crate::ui_chat::build::read_slice;
use crate::ui_together::{resolve_track_cover, valid_cover};

use super::build::{active_scheme, backdrop_of, conv_access, room_live, scene_of, upload_of};
use super::errors::{chat_error_code_and_until, left_s, problem_from_code};
use super::presets::ordered_presets;
use super::state::BackdropLocalState;
use super::types::{
    BackdropAccess, BackdropDialogKind, BackdropFix, BackdropLock, BackdropPhotoStateView,
    BackdropProblemView, BackdropScene, ChatBackdropDialogView,
};

struct TargetInfo {
    scene: BackdropScene,
    conv_id: Option<String>,
    access: BackdropAccess,
    free_presets: bool,
    cooldown_until: Option<Millis>,
    title: String,
    cover_raw: Option<String>,
    count: Option<u32>,
}

fn resolve_target(
    store: &Store,
    local: &BackdropLocalState,
    scope: Option<&str>,
) -> Option<TargetInfo> {
    if let Some(conv_id) = scope {
        let conv = read_slice::<ChatConv>(store, &format!("{CONV_FAMILY}{conv_id}"))?;
        let access = conv_access(store, local, &conv);
        let count = matches!(
            conv.kind,
            ConversationKind::Group | ConversationKind::Public
        )
        .then_some(conv.members);
        return Some(TargetInfo {
            scene: scene_of(conv.kind),
            conv_id: Some(conv_id.to_owned()),
            access,
            free_presets: conv.kind == ConversationKind::Public,
            cooldown_until: None,
            title: conv.title.unwrap_or_default(),
            cover_raw: conv.avatar,
            count,
        });
    }
    let state = read_slice::<RoomState>(store, ROOM_STATE_KEY)?;
    if !room_live(state.phase) {
        return None;
    }
    let chat = read_slice::<RoomChatState>(store, ROOM_CHAT_KEY).unwrap_or_default();
    let is_host = state.role == Some(RoomRole::Host);
    let access = if !is_host {
        BackdropAccess::Role
    } else if state.perks.star_host {
        BackdropAccess::Ready
    } else {
        BackdropAccess::Star
    };
    let custom_cover = valid_cover(state.cover.as_ref(), state.perks.star_host);
    let track_cover = state
        .playback
        .as_ref()
        .and_then(|pb| pb.track.as_ref())
        .and_then(resolve_track_cover);
    let title = state
        .title
        .clone()
        .or_else(|| state.code.clone())
        .unwrap_or_default();
    Some(TargetInfo {
        scene: BackdropScene::Room,
        conv_id: chat.conversation_id.map(|id| id.to_string()),
        access,
        free_presets: false,
        cooldown_until: state.backdrop_cooldown_until,
        title,
        cover_raw: custom_cover.map(|c| c.url.clone()).or(track_cover),
        count: Some(state.members.len().min(u32::MAX as usize) as u32),
    })
}

fn current_key_of(bg: Option<&ChatBackdrop>) -> String {
    match bg {
        Some(b) if b.media_id.is_some() => "photo".to_owned(),
        Some(b) if b.preset.is_some() => b.preset.clone().unwrap_or_else(|| "none".to_owned()),
        _ => "none".to_owned(),
    }
}

fn image_waiting(
    local: &BackdropLocalState,
    conv_id: Option<&str>,
    bg: Option<&ChatBackdrop>,
    now: Millis,
) -> bool {
    let media = bg.and_then(|b| b.media_id).map(|id| id.to_string());
    conv_id
        .and_then(|id| local.failed_imgs.get(id))
        .is_some_and(|f| Some(&f.media_id) == media.as_ref() && f.retry_at > now)
}

fn lock_of(access: BackdropAccess, problem: Option<&BackdropProblemView>) -> Option<BackdropLock> {
    if access == BackdropAccess::Role || problem.is_some_and(|p| p.fix == BackdropFix::Role) {
        return Some(BackdropLock::Role);
    }
    if access == BackdropAccess::Pending {
        return Some(BackdropLock::Pending);
    }
    if access == BackdropAccess::Star || problem.is_some_and(|p| p.fix == BackdropFix::Star) {
        return Some(BackdropLock::Star);
    }
    None
}

pub(crate) fn build_dialog(
    store: &Store,
    local: &BackdropLocalState,
    now: Millis,
) -> ChatBackdropDialogView {
    let Some(kind) = local.dialog else {
        return ChatBackdropDialogView::default();
    };
    let Some(target) = resolve_target(store, local, local.scope.as_deref()) else {
        return ChatBackdropDialogView::default();
    };
    let conv_id = target.conv_id.clone();
    let bg = conv_id.as_deref().and_then(|id| backdrop_of(store, id));
    let current_key = current_key_of(bg.as_ref());
    let image_waiting = image_waiting(local, conv_id.as_deref(), bg.as_ref(), now);
    let image_src = bg
        .as_ref()
        .and_then(|b| b.src.clone())
        .filter(|_| !image_waiting);
    let upload = bg.as_ref().and_then(|b| upload_of(store, b.upload));

    let pending_key = conv_id
        .as_deref()
        .and_then(|id| local.pending.get(id))
        .filter(|p| p.until > now && p.prev_key == current_key)
        .map(|p| p.key.clone());

    let local_limit_until = conv_id
        .as_deref()
        .and_then(|id| local.limited.get(id).copied())
        .filter(|u| *u > now);
    let limited = local_limit_until.is_some();

    let action_problem = local
        .problem
        .as_ref()
        .map(|p| problem_from_code(&p.code, p.from_stored, p.until, now));
    let stored_problem = bg
        .as_ref()
        .and_then(|b| b.stored_error.as_ref())
        .map(|err| {
            let (code, until) = chat_error_code_and_until(err, now);
            problem_from_code(&code, true, until, now)
        });
    let upload_problem = upload
        .as_ref()
        .filter(|u| u.state == UploadState::Failed || u.error.is_some())
        .map(|u| match u.error.as_ref() {
            Some(err) => {
                let (code, until) = chat_error_code_and_until(err, now);
                problem_from_code(&code, false, until, now)
            }
            None => problem_from_code("generic", false, None, now),
        });
    let limit_problem =
        local_limit_until.map(|u| problem_from_code("request_limit", false, Some(u), now));

    let shown_problem = limit_problem
        .clone()
        .or_else(|| action_problem.clone())
        .or_else(|| stored_problem.clone())
        .or_else(|| upload_problem.clone());

    let waiting = target.access == BackdropAccess::Loading || conv_id.is_none();
    let lock = if waiting {
        None
    } else {
        lock_of(target.access, action_problem.as_ref())
    };
    let locks_all = matches!(lock, Some(BackdropLock::Role | BackdropLock::Pending));
    let closed = lock.is_some() && (locks_all || !target.free_presets);
    let presets_enabled = !waiting && !closed && !limited;
    let ready = presets_enabled && lock.is_none();

    let active_upload = bg.as_ref().is_some_and(|b| b.preparing)
        || upload
            .as_ref()
            .is_some_and(|u| !matches!(u.state, UploadState::Failed | UploadState::Committed));
    let uploading_percent = if bg.as_ref().is_some_and(|b| b.preparing) {
        Some(0)
    } else if active_upload {
        Some(upload.as_ref().map_or(0, |u| u.percent))
    } else {
        None
    };

    let cooldown_until = [
        target.cooldown_until,
        bg.as_ref().and_then(|b| b.limited_until),
        local
            .problem
            .as_ref()
            .filter(|p| p.code == "backdrop_cooldown")
            .and_then(|p| p.until),
    ]
    .into_iter()
    .flatten()
    .max();
    let cooldown_left = left_s(cooldown_until, now);

    let photo = if let Some(percent) = uploading_percent {
        BackdropPhotoStateView::Uploading { percent }
    } else if cooldown_left > 0 {
        BackdropPhotoStateView::Cooldown {
            left_s: cooldown_left,
        }
    } else if upload_problem.is_some() || stored_problem.is_some() {
        BackdropPhotoStateView::Failed
    } else if image_waiting {
        BackdropPhotoStateView::Waiting
    } else if let (Some(src), Some(media_id)) =
        (image_src.clone(), bg.as_ref().and_then(|b| b.media_id))
    {
        BackdropPhotoStateView::Current {
            src,
            media_id: media_id.to_string(),
        }
    } else {
        BackdropPhotoStateView::Idle
    };

    let photo_busy = matches!(
        photo,
        BackdropPhotoStateView::Uploading { .. } | BackdropPhotoStateView::Cooldown { .. }
    );
    let image_disabled = waiting || photo_busy || closed || lock == Some(BackdropLock::Star);
    let image_acts = ready && !photo_busy;
    let can_drop = action_problem.is_none()
        && limit_problem.is_none()
        && (stored_problem.is_some() || upload_problem.is_some() || uploading_percent.is_some());

    let report_media_id = if kind == BackdropDialogKind::Report {
        local.report_media_id.clone().or_else(|| {
            bg.as_ref()
                .and_then(|b| b.media_id.map(|id| id.to_string()))
        })
    } else {
        None
    };

    ChatBackdropDialogView {
        kind: Some(kind),
        scope: local.scope.clone(),
        scene: target.scene,
        conversation_id: conv_id,
        title: target.title,
        cover_raw: target.cover_raw,
        count: target.count,
        access: target.access,
        lock,
        waiting,
        presets_enabled,
        image_disabled,
        image_acts,
        current_key,
        pending_key,
        image_src,
        presets: ordered_presets(active_scheme(store)),
        photo,
        uploading_percent,
        problem: shown_problem,
        can_drop,
        stored_open: local.stored_open,
        report_media_id,
        report_hidden: bg.as_ref().is_some_and(|b| b.hidden),
        report_phase: local.report_phase,
        report_error: local.report_error.clone(),
    }
}
