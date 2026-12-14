use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use serde::{Deserialize, Serialize};

use crate::guard;

const DOMAIN: &[u8] = b"scd-mobile-sync-bundle-v1";
pub const CONTRACT: i64 = 1;
pub const SERIAL_FLOOR: i64 = 10_000_000_000;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bundle {
    pub contract: i64,
    pub serial: i64,
    pub not_after: i64,
    pub kid: String,
    #[serde(default)]
    pub min_app_version: Option<String>,
    #[serde(default)]
    pub allowed_hosts: Vec<String>,
    #[serde(default)]
    pub page_hosts: Vec<String>,
    pub script: String,
    pub sig: String,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum Reject {
    #[error("contract")]
    Contract,
    #[error("min_app_version")]
    MinAppVersion,
    #[error("unknown_key")]
    UnknownKey,
    #[error("bad_signature")]
    BadSignature,
    #[error("expired")]
    Expired,
    #[error("old_serial")]
    OldSerial,
    #[error("bad_hosts")]
    BadHosts,
    #[error("serial_not_saved")]
    SerialNotSaved,
}

impl Reject {
    pub fn code(&self) -> &'static str {
        match self {
            Reject::Contract => "contract",
            Reject::MinAppVersion => "min_app_version",
            Reject::UnknownKey => "unknown_key",
            Reject::BadSignature => "bad_signature",
            Reject::Expired => "expired",
            Reject::OldSerial => "old_serial",
            Reject::BadHosts => "bad_hosts",
            Reject::SerialNotSaved => "serial_not_saved",
        }
    }
}

#[derive(Clone, Default)]
pub struct Keys(Vec<(String, VerifyingKey)>);

impl Keys {
    pub fn parse(csv: &str) -> Self {
        let pairs = csv.split(',').filter_map(|pair| {
            let (kid, key) = pair.trim().split_once(':')?;
            let bytes: [u8; 32] = STANDARD.decode(key.trim()).ok()?.try_into().ok()?;
            Some((
                kid.trim().to_string(),
                VerifyingKey::from_bytes(&bytes).ok()?,
            ))
        });
        Self(pairs.collect())
    }

    pub fn from_pair(kid: impl Into<String>, key: VerifyingKey) -> Self {
        Self(vec![(kid.into(), key)])
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(crate) fn find(&self, kid: &str) -> Option<&VerifyingKey> {
        self.0
            .iter()
            .find(|(known, _)| known == kid)
            .map(|(_, key)| key)
    }
}

impl Bundle {
    pub fn signing_input(&self) -> Vec<u8> {
        let mut out = DOMAIN.to_vec();
        let min_ver = self.min_app_version.as_deref().unwrap_or("");
        for part in [
            self.contract.to_string().as_bytes(),
            self.serial.to_string().as_bytes(),
            self.not_after.to_string().as_bytes(),
            self.kid.as_bytes(),
            min_ver.as_bytes(),
            self.allowed_hosts.join("\n").as_bytes(),
            self.page_hosts.join("\n").as_bytes(),
            self.script.as_bytes(),
        ] {
            field(&mut out, part);
        }
        out
    }

    pub fn sign(&mut self, key: &SigningKey) {
        let sig = key.sign(&self.signing_input());
        self.sig = STANDARD.encode(sig.to_bytes());
    }

    fn signed_by(&self, key: &VerifyingKey) -> bool {
        let Ok(bytes) = STANDARD.decode(&self.sig) else {
            return false;
        };
        let Ok(sig) = Signature::from_slice(&bytes) else {
            return false;
        };
        key.verify(&self.signing_input(), &sig).is_ok()
    }
}

fn field(out: &mut Vec<u8>, bytes: &[u8]) {
    out.extend_from_slice(&(bytes.len() as u32).to_be_bytes());
    out.extend_from_slice(bytes);
}

pub fn check(
    bundle: &Bundle,
    keys: &Keys,
    app_version: &str,
    now: i64,
    highest_serial: i64,
) -> Result<(), Reject> {
    if bundle.contract != CONTRACT || bundle.serial <= SERIAL_FLOOR {
        return Err(Reject::Contract);
    }
    if let Some(min_ver) = bundle.min_app_version.as_deref()
        && !min_ver.is_empty()
        && !version_at_least(app_version, min_ver)
    {
        return Err(Reject::MinAppVersion);
    }
    let key = keys.find(&bundle.kid).ok_or(Reject::UnknownKey)?;
    if !bundle.signed_by(key) {
        return Err(Reject::BadSignature);
    }
    if bundle.not_after <= now {
        return Err(Reject::Expired);
    }
    if bundle.serial < highest_serial {
        return Err(Reject::OldSerial);
    }
    if !guard::valid_host_list(&bundle.allowed_hosts) || !guard::valid_host_list(&bundle.page_hosts)
    {
        return Err(Reject::BadHosts);
    }
    Ok(())
}

pub fn version_at_least(actual: &str, required: &str) -> bool {
    let Some(a) = parse_semver(actual) else {
        return false;
    };
    let Some(r) = parse_semver(required) else {
        return false;
    };
    a >= r
}

fn parse_semver(raw: &str) -> Option<(u64, u64, u64)> {
    let core = raw.trim().trim_start_matches('v').split('-').next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch = parts.next().unwrap_or("0").parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch))
}

#[cfg(test)]
#[path = "bundle_tests.rs"]
mod tests;
