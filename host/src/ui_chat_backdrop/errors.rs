use sc_chat::{ChatError, Millis};

use super::types::{BackdropFix, BackdropProblemView};

pub(crate) const LIMIT_PAUSE_MS: Millis = 60_000;

pub(crate) fn left_s(until: Option<Millis>, now: Millis) -> u32 {
    let Some(until) = until else {
        return 0;
    };
    let diff = until.saturating_sub(now);
    if diff <= 0 {
        0
    } else {
        ((diff + 999) / 1000) as u32
    }
}

pub(crate) fn problem_from_code(
    code: &str,
    from_stored: bool,
    until: Option<Millis>,
    now: Millis,
) -> BackdropProblemView {
    if from_stored && code == "media_missing" {
        return BackdropProblemView {
            code: "stored_gone".to_owned(),
            fix: BackdropFix::Stored,
            left_s: 0,
            time_in_text: false,
        };
    }
    let fix = match code {
        "room_star_required" | "media_star_required" | "backdrop_star_required" => {
            BackdropFix::Star
        }
        "not_member" => BackdropFix::Role,
        "invalid" => BackdropFix::None,
        "media_missing" => BackdropFix::Photo,
        "backdrop_cooldown" | "request_limit" => BackdropFix::Wait,
        "quota_exceeded" => BackdropFix::Storage,
        _ => BackdropFix::Retry,
    };
    let known = matches!(
        code,
        "room_star_required"
            | "media_star_required"
            | "backdrop_star_required"
            | "not_member"
            | "invalid"
            | "media_missing"
            | "backdrop_cooldown"
            | "request_limit"
            | "quota_exceeded"
            | "media_uploads_paused"
            | "offline"
    );
    BackdropProblemView {
        code: if known {
            code.to_owned()
        } else {
            "generic".to_owned()
        },
        fix,
        left_s: if fix == BackdropFix::Wait {
            left_s(until, now)
        } else {
            0
        },
        time_in_text: code == "backdrop_cooldown",
    }
}

pub(crate) fn chat_error_code_and_until(
    error: &ChatError,
    now: Millis,
) -> (String, Option<Millis>) {
    match error {
        ChatError::RoomStarRequired => ("room_star_required".to_owned(), None),
        ChatError::MediaStarRequired => ("media_star_required".to_owned(), None),
        ChatError::BackdropStarRequired => ("backdrop_star_required".to_owned(), None),
        ChatError::NotMember => ("not_member".to_owned(), None),
        ChatError::Invalid => ("invalid".to_owned(), None),
        ChatError::MediaMissing { .. } => ("media_missing".to_owned(), None),
        ChatError::BackdropCooldown { until } => ("backdrop_cooldown".to_owned(), Some(*until)),
        ChatError::RequestLimit => ("request_limit".to_owned(), Some(now + LIMIT_PAUSE_MS)),
        ChatError::Busy { retry_ms } => (
            "request_limit".to_owned(),
            Some(
                now + if *retry_ms > 0 {
                    *retry_ms as Millis
                } else {
                    LIMIT_PAUSE_MS
                },
            ),
        ),
        ChatError::QuotaExceeded { .. } => ("quota_exceeded".to_owned(), None),
        ChatError::MediaUploadsPaused => ("media_uploads_paused".to_owned(), None),
        ChatError::Offline => ("offline".to_owned(), None),
        _ => ("generic".to_owned(), None),
    }
}
