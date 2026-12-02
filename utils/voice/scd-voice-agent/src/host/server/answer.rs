use sc_api::{ApiError, Reply};
use serde_json::Value;
use voice_engine::Said;

use super::opus;

pub const CLIP_MOST: usize = 2 << 20;
pub const REVISION: &str = "x-voice-revision";
pub const NETWORK: &str = "network";
const REVISION_MOST: usize = 64;

pub enum Made {
    Clip(Said),
    Ticket(String),
}

pub fn failed(error: &ApiError) -> String {
    match error {
        ApiError::Status { status, body, .. } => refused(*status, body.as_bytes()),
        ApiError::Net { .. } | ApiError::Decode(_) => NETWORK.to_owned(),
    }
}

pub fn posted(reply: &Reply) -> Result<Made, String> {
    match reply.status {
        200 => clip(reply).map(Made::Clip),
        202 => ticket(&reply.body)
            .map(Made::Ticket)
            .ok_or_else(|| stranger(reply.status)),
        status => Err(refused(status, &reply.body)),
    }
}

pub fn polled(reply: &Reply) -> Result<Option<Said>, String> {
    match reply.status {
        200 => clip(reply).map(Some),
        204 => Ok(None),
        status => Err(refused(status, &reply.body)),
    }
}

fn clip(reply: &Reply) -> Result<Said, String> {
    let clip = if reply.body.len() > CLIP_MOST {
        Err(format!("over {CLIP_MOST} bytes"))
    } else {
        opus::clip(&reply.body)
    };
    match clip {
        Ok(clip) => Ok(Said {
            clip,
            revision: revision(reply),
        }),
        Err(why) => Err(format!("bad_clip: {why}")),
    }
}

fn revision(reply: &Reply) -> Option<String> {
    let named = reply.header(REVISION)?;
    (!named.is_empty() && named.len() <= REVISION_MOST).then(|| named.to_owned())
}

fn ticket(body: &[u8]) -> Option<String> {
    let plain = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    field(body, "id").filter(|id| !id.is_empty() && id.chars().all(plain))
}

fn refused(status: u16, body: &[u8]) -> String {
    field(body, "code").unwrap_or_else(|| stranger(status))
}

fn field(body: &[u8], name: &str) -> Option<String> {
    let said: Value = serde_json::from_slice(body).ok()?;
    Some(said.get(name)?.as_str()?.to_owned())
}

fn stranger(status: u16) -> String {
    format!("http_{status}")
}
