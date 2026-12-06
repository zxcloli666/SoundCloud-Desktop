use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::texts::ReplyKey;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum Failure {
    Busy,
    Down,
    NoStar,
    Lost,
}

pub fn failure_of(code: &str) -> Failure {
    match code {
        "rate_limited" => Failure::Busy,
        "unavailable" => Failure::Down,
        "star_required" => Failure::NoStar,
        _ => Failure::Lost,
    }
}

pub fn away_key(code: Option<&str>) -> ReplyKey {
    let Some(code) = code else {
        return ReplyKey::ChatAway;
    };
    match failure_of(code) {
        Failure::Busy => ReplyKey::ChatBusy,
        Failure::Lost => ReplyKey::ChatLost,
        Failure::Down | Failure::NoStar => ReplyKey::ChatAway,
    }
}
