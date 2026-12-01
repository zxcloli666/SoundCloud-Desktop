use std::fmt;

use crate::activity::Activity;

#[derive(Debug)]
pub enum DriverError {
    NotRunning,
    Failed(String),
}

impl fmt::Display for DriverError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotRunning => f.write_str("discord is not running"),
            Self::Failed(reason) => f.write_str(reason),
        }
    }
}

impl std::error::Error for DriverError {}

pub trait PresenceDriver: Send {
    fn connect(&mut self) -> Result<(), DriverError>;

    fn set(&mut self, activity: &Activity) -> Result<(), DriverError>;

    fn clear(&mut self) -> Result<(), DriverError>;

    fn close(&mut self);
}
