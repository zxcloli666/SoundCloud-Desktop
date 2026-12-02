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
        client.connect().map_err(|error| match error {
            Error::IPCNotFound | Error::IPCConnectionFailed => DriverError::NotRunning,
            other => DriverError::Failed(other.to_string()),
        })?;
        self.client = Some(client);
        Ok(())
    }

    fn set(&mut self, shown: &Activity) -> Result<(), DriverError> {
        let payload = payload(shown);
        self.client()?
            .set_activity(payload)
            .map_err(|error| DriverError::Failed(error.to_string()))
    }

    fn clear(&mut self) -> Result<(), DriverError> {
        self.client()?
            .clear_activity()
            .map_err(|error| DriverError::Failed(error.to_string()))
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
