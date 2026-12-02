use std::fmt;
use std::io;

use sc_net::NetError;
use scd_instance::InstanceError;

#[derive(Debug)]
pub enum StartError {
    NoDataDir,
    Store(sc_store::Error),
    Net(NetError),
    Diag(String),
    Instance(InstanceError),
    Server(io::Error),
}

impl fmt::Display for StartError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoDataDir => f.write_str("this os has no user data directory"),
            Self::Store(error) => write!(f, "app state did not open: {error}"),
            Self::Net(error) => write!(f, "network client did not start: {error}"),
            Self::Diag(error) => write!(f, "diagnostics did not start: {error}"),
            Self::Instance(error) => write!(f, "single instance failed: {error}"),
            Self::Server(error) => write!(f, "local server did not start: {error}"),
        }
    }
}

impl std::error::Error for StartError {}

impl From<sc_store::Error> for StartError {
    fn from(error: sc_store::Error) -> Self {
        Self::Store(error)
    }
}

impl From<NetError> for StartError {
    fn from(error: NetError) -> Self {
        Self::Net(error)
    }
}

impl From<InstanceError> for StartError {
    fn from(error: InstanceError) -> Self {
        Self::Instance(error)
    }
}
