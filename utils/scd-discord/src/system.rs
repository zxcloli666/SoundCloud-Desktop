use discord_rich_presence::activity::{
    self, ActivityType, Assets, Button, Party, StatusDisplayType, Timestamps,
};
use discord_rich_presence::error::Error;
use discord_rich_presence::{DiscordIpc, DiscordIpcClient};

use crate::activity::{Activity, StatusLine};
use crate::driver::{DriverError, PresenceDriver};

pub(crate) struct SystemDriver {
    client_id: String,
    client: Option<DiscordIpcClient>,
}

impl SystemDriver {
    pub(crate) fn new(client_id: String) -> Self {
        Self {
            client_id,
            client: None,
        }
    }

    fn client(&mut self) -> Result<&mut DiscordIpcClient, DriverError> {
        self.client
            .as_mut()
            .ok_or_else(|| DriverError::Failed("not connected".to_owned()))
    }
}

impl PresenceDriver for SystemDriver {
    fn connect(&mut self) -> Result<(), DriverError> {
        let mut client = DiscordIpcClient::new(&self.client_id);
        client.connect_ipc().map_err(map_connect_error)?;
        client
            .send(
                serde_json::json!({
                    "v": 1,
                    "client_id": self.client_id
                }),
                0,
            )
            .map_err(|error| DriverError::Failed(error.to_string()))?;
        check_reply(client.recv())?;
        self.client = Some(client);
        Ok(())
    }

    fn set(&mut self, shown: &Activity) -> Result<(), DriverError> {
        let payload = payload(shown);
        let client = self.client()?;
        client
            .set_activity(payload)
            .map_err(|error| DriverError::Failed(error.to_string()))?;
        check_reply(client.recv())
    }

    fn clear(&mut self) -> Result<(), DriverError> {
        let client = self.client()?;
        client
            .clear_activity()
            .map_err(|error| DriverError::Failed(error.to_string()))?;
        check_reply(client.recv())
    }

    fn close(&mut self) {
        if let Some(mut client) = self.client.take() {
            let _ = client.close();
        }
    }
}

fn payload(shown: &Activity) -> activity::Activity<'_> {
    let mut assets = Assets::new().large_image(shown.large_image.as_str());
    if let Some(text) = &shown.large_text {
        assets = assets.large_text(text.as_str());
    }
    let mut out = activity::Activity::new()
        .activity_type(ActivityType::Listening)
        .status_display_type(match shown.status_line {
            StatusLine::Name => StatusDisplayType::Name,
            StatusLine::State => StatusDisplayType::State,
            StatusLine::Details => StatusDisplayType::Details,
        })
        .assets(assets);
    if let Some(name) = &shown.name {
        out = out.name(name.as_str());
    }
    if let Some(details) = &shown.details {
        out = out.details(details.as_str());
    }
    if let Some(state) = &shown.state {
        out = out.state(state.as_str());
    }
    if let Some(start) = shown.start {
        let mut stamps = Timestamps::new().start(start);
        if let Some(end) = shown.end {
            stamps = stamps.end(end);
        }
        out = out.timestamps(stamps);
    }
    if let Some(party) = &shown.party {
        out = out.party(
            Party::new()
                .id(party.id.as_str())
                .size([party.size, party.max]),
        );
    }
    if let Some(button) = &shown.button {
        out = out.buttons(vec![Button::new(
            button.label.as_str(),
            button.url.as_str(),
        )]);
    }
    out
}

fn check_reply(reply: Result<(u32, serde_json::Value), Error>) -> Result<(), DriverError> {
    let (op, value) = reply.map_err(|error| DriverError::Failed(error.to_string()))?;
    if op == 2 {
        return Err(DriverError::Failed("discord closed ipc".to_owned()));
    }
    if value.get("evt").and_then(|v| v.as_str()) == Some("ERROR") {
        let msg = value
            .get("data")
            .and_then(|d| d.get("message"))
            .and_then(|m| m.as_str())
            .unwrap_or("unknown ipc error");
        return Err(DriverError::Failed(format!("discord ipc error: {msg}")));
    }
    Ok(())
}

fn map_connect_error(error: Error) -> DriverError {
    match error {
        Error::IPCNotFound => DriverError::NotRunning,
        Error::IPCConnectionFailed => DriverError::Failed(format!(
            "discord ipc connection failed: {error} (Discord may be running with different permissions)"
        )),
        other => DriverError::Failed(other.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::{check_reply, map_connect_error};
    use crate::driver::DriverError;
    use discord_rich_presence::error::Error;
    use serde_json::json;

    #[test]
    fn ipc_connection_failed_is_preserved_as_failed_error() {
        assert!(matches!(
            map_connect_error(Error::IPCNotFound),
            DriverError::NotRunning
        ));
        let mapped = map_connect_error(Error::IPCConnectionFailed);
        assert!(matches!(
            mapped,
            DriverError::Failed(ref msg) if msg.contains("ipc connection failed")
        ));
    }

    #[test]
    fn check_reply_accepts_frame_ok() {
        assert!(check_reply(Ok((1, json!({ "cmd": "SET_ACTIVITY", "data": {} })))).is_ok());
    }

    #[test]
    fn check_reply_rejects_close_frame() {
        let err = check_reply(Ok((2, json!({})))).unwrap_err();
        assert!(err.to_string().contains("closed"));
    }

    #[test]
    fn check_reply_rejects_error_event() {
        let err = check_reply(Ok((
            1,
            json!({ "evt": "ERROR", "data": { "message": "not authenticated" } }),
        )))
        .unwrap_err();
        assert!(err.to_string().contains("not authenticated"));
    }

    #[test]
    fn check_reply_rejects_read_error() {
        assert!(check_reply(Err(Error::NotConnected)).is_err());
    }
}
