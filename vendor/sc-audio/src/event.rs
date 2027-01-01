use serde::Serialize;

use crate::error::Error;

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    Loaded { duration: Option<f64> },
    Playing,
    Paused,
    Stopped,
    Seeked { position: f64 },
    Ended { silence_skipped: bool },
    LeadSkipped { target: f64 },
    DeviceLost,
    DeviceRestored,
    DefaultOutputChanged { name: String },
    Error { message: String },
}

impl From<Error> for Event {
    fn from(error: Error) -> Self {
        Event::Error {
            message: error.to_string(),
        }
    }
}
