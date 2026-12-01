use std::fs::File;
use std::io::{Read, Seek, SeekFrom};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use minisign_verify::{Error as MinisignError, PublicKey, Signature};

use crate::manifest::parse_version;

const CHUNK: usize = 64 * 1024;

pub fn verify(file: &mut File, signature: &str, pubkey: &str, version: &str) -> Result<(), String> {
    if signature.trim().is_empty() {
        return Err("the update is not signed".to_owned());
    }
    let key = PublicKey::decode(&base64_text(pubkey)?).map_err(|error| error.to_string())?;
    let signature =
        Signature::decode(&base64_text(signature)?).map_err(|error| error.to_string())?;
    file.seek(SeekFrom::Start(0))
        .map_err(|error| error.to_string())?;
    match key.verify_stream(&signature) {
        Ok(mut stream) => {
            let mut buffer = vec![0u8; CHUNK];
            loop {
                let read = file.read(&mut buffer).map_err(|error| error.to_string())?;
                if read == 0 {
                    break;
                }
                stream.update(&buffer[..read]);
            }
            stream.finalize().map_err(|error| error.to_string())?;
        }
        Err(MinisignError::UnsupportedLegacyMode) => {
            let mut bytes = Vec::new();
            file.read_to_end(&mut bytes)
                .map_err(|error| error.to_string())?;
            key.verify(&bytes, &signature, true)
                .map_err(|error| error.to_string())?;
        }
        Err(error) => return Err(error.to_string()),
    }
    signed_version_matches(signature.trusted_comment(), version)
}

fn signed_version_matches(trusted_comment: &str, announced: &str) -> Result<(), String> {
    let Some(signed) = trusted_comment
        .split('\t')
        .find_map(|field| field.strip_prefix("version:"))
    else {
        return Err("the signature does not name a version".to_owned());
    };
    let matches = match (parse_version(signed), parse_version(announced)) {
        (Ok(signed), Ok(announced)) => signed == announced,
        _ => signed == announced,
    };
    if matches {
        Ok(())
    } else {
        Err(format!("signed for {signed}, announced as {announced}"))
    }
}

fn base64_text(value: &str) -> Result<String, String> {
    let bytes = STANDARD
        .decode(value.trim())
        .map_err(|error| error.to_string())?;
    String::from_utf8(bytes).map_err(|_| "the key or signature is not utf-8".to_owned())
}

pub(crate) fn usable_key(pubkey: &str) -> bool {
    base64_text(pubkey)
        .ok()
        .is_some_and(|text| PublicKey::decode(&text).is_ok())
}
