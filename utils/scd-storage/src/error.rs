use std::fmt;
use std::io::ErrorKind;

use sc_rpc::RpcError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RelocateError {
    Busy,
    Missing,
    Same,
    Nested,
    NotWritable,
    NoSpace,
    Sandboxed,
    Failed,
}

impl RelocateError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::Busy => "busy",
            Self::Missing => "missing",
            Self::Same => "same",
            Self::Nested => "nested",
            Self::NotWritable => "not_writable",
            Self::NoSpace => "no_space",
            Self::Sandboxed => "sandboxed",
            Self::Failed => "failed",
        }
    }

    pub(crate) fn from_io(err: &std::io::Error) -> Self {
        match err.kind() {
            ErrorKind::StorageFull | ErrorKind::QuotaExceeded => Self::NoSpace,
            ErrorKind::PermissionDenied | ErrorKind::ReadOnlyFilesystem => Self::NotWritable,
            _ => Self::Failed,
        }
    }
}

impl fmt::Display for RelocateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

impl std::error::Error for RelocateError {}

impl From<RelocateError> for RpcError {
    fn from(err: RelocateError) -> Self {
        RpcError::new(err.code(), err.code())
    }
}
