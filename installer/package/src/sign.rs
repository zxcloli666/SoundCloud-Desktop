use std::fs::{self, File};
use std::io::{BufReader, Read};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use minisign::{SecretKey, SecretKeyBox, sign};
use minisign_verify::{Error as VerifyError, PublicKey, Signature};

use crate::strip_v_prefix;

const UNTRUSTED_COMMENT: &str = "signature from tauri secret key";

pub fn decode_secret_key(raw: &str, password: Option<String>) -> Result<SecretKey, String> {
    let text = decode_maybe_base64(raw)?;
    if let Ok(sk) = SecretKeyBox::from_string(&text).and_then(|b| b.into_unencrypted_secret_key()) {
        return Ok(sk);
    }
    let pwd = password.unwrap_or_default();
    SecretKeyBox::from_string(&text)
        .and_then(|b| b.into_secret_key(Some(pwd)))
        .map_err(|e| format!("failed to decrypt minisign secret key: {e}"))
}

pub fn sign_file(
    secret_key: &SecretKey,
    path: &Path,
    version: &str,
) -> Result<(PathBuf, String), String> {
    let version = strip_v_prefix(version);
    if version.is_empty() || version.contains(['\t', '\r', '\n']) {
        return Err(format!("invalid version for signature: {version:?}"));
    }
    let file_name = path
        .file_name()
        .ok_or_else(|| format!("{} has no file name", path.display()))?
        .to_string_lossy();
    if file_name.contains(['\t', '\r', '\n']) {
        return Err(format!("invalid file name for signature: {file_name:?}"));
    }
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| format!("system clock error: {e}"))?
        .as_secs();
    let trusted = format!("timestamp:{ts}\tfile:{file_name}\tversion:{version}");
    let reader = BufReader::new(
        File::open(path).map_err(|e| format!("open {} for signing: {e}", path.display()))?,
    );
    let sig_box = sign(
        None,
        secret_key,
        reader,
        Some(trusted.as_str()),
        Some(UNTRUSTED_COMMENT),
    )
    .map_err(|e| format!("minisign sign failed for {}: {e}", path.display()))?;
    let encoded = STANDARD.encode(sig_box.to_string());
    let sig_path = PathBuf::from(format!("{}.sig", path.display()));
    fs::write(&sig_path, encoded.as_bytes())
        .map_err(|e| format!("write {}: {e}", sig_path.display()))?;
    Ok((sig_path, encoded))
}

pub fn verify_file(
    path: &Path,
    signature_b64: &str,
    pubkey_b64: &str,
    expected_version: &str,
) -> Result<(), String> {
    let pubkey_text = decode_maybe_base64(pubkey_b64)?;
    let pubkey =
        PublicKey::decode(&pubkey_text).map_err(|e| format!("invalid minisign public key: {e}"))?;
    let sig_text = decode_maybe_base64(signature_b64)?;
    let sig =
        Signature::decode(&sig_text).map_err(|e| format!("invalid minisign signature: {e}"))?;
    let mut file =
        File::open(path).map_err(|e| format!("open {} for verify: {e}", path.display()))?;
    match pubkey.verify_stream(&sig) {
        Ok(mut stream) => {
            let mut buf = [0u8; 64 * 1024];
            loop {
                let n = file
                    .read(&mut buf)
                    .map_err(|e| format!("read {}: {e}", path.display()))?;
                if n == 0 {
                    break;
                }
                stream.update(&buf[..n]);
            }
            stream.finalize().map_err(|e| {
                format!("signature verification failed for {}: {e}", path.display())
            })?;
        }
        Err(VerifyError::UnsupportedLegacyMode) => {
            let mut bytes = Vec::new();
            file.read_to_end(&mut bytes)
                .map_err(|e| format!("read {}: {e}", path.display()))?;
            pubkey.verify(&bytes, &sig, true).map_err(|e| {
                format!("signature verification failed for {}: {e}", path.display())
            })?;
        }
        Err(e) => {
            return Err(format!(
                "signature verification failed for {}: {e}",
                path.display()
            ));
        }
    }
    let expected = strip_v_prefix(expected_version);
    let signed_ver = sig
        .trusted_comment()
        .split('\t')
        .find_map(|part| part.strip_prefix("version:"))
        .ok_or_else(|| format!("signature for {} has no version field", path.display()))?;
    if strip_v_prefix(signed_ver) != expected {
        return Err(format!(
            "signature version mismatch for {}: signed {signed_ver}, expected {expected}",
            path.display()
        ));
    }
    Ok(())
}

pub fn sign_from_env(files: &[PathBuf], version: &str) -> Result<Vec<PathBuf>, String> {
    let raw_key = std::env::var("TAURI_SIGNING_PRIVATE_KEY")
        .map_err(|_| "TAURI_SIGNING_PRIVATE_KEY is not set".to_owned())?;
    let password = std::env::var("TAURI_SIGNING_PRIVATE_KEY_PASSWORD").ok();
    let sk = decode_secret_key(&raw_key, password)?;
    let mut out = Vec::with_capacity(files.len());
    for file in files {
        let (sig_path, _) = sign_file(&sk, file, version)?;
        out.push(sig_path);
    }
    Ok(out)
}

fn decode_maybe_base64(input: &str) -> Result<String, String> {
    let trimmed = input.trim();
    if trimmed.starts_with("untrusted comment:") {
        return Ok(trimmed.to_owned());
    }
    let bytes = STANDARD
        .decode(trimmed)
        .map_err(|e| format!("base64 decode failed: {e}"))?;
    String::from_utf8(bytes).map_err(|_| "decoded minisign text is not valid UTF-8".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use minisign::KeyPair;

    #[test]
    fn signs_and_verifies_tauri_compatible_signature() {
        let dir = tempfile::tempdir().unwrap();
        let payload = dir.path().join("soundcloud-desktop_x64-setup.exe");
        fs::write(&payload, b"installer-payload-bytes").unwrap();

        let kp = KeyPair::generate_encrypted_keypair(Some("test-pass".to_owned())).unwrap();
        let sk_b64 = STANDARD.encode(kp.sk.to_box(None).unwrap().to_string());
        let pk_b64 = STANDARD.encode(kp.pk.to_box().unwrap().to_string());

        let sk = decode_secret_key(&sk_b64, Some("test-pass".to_owned())).unwrap();
        let (sig_path, sig_b64) = sign_file(&sk, &payload, "9.2.0").unwrap();
        assert!(sig_path.is_file());

        let sig_text = decode_maybe_base64(&sig_b64).unwrap();
        assert!(sig_text.starts_with("untrusted comment: signature from tauri secret key\n"));
        assert!(sig_text.contains("\tfile:soundcloud-desktop_x64-setup.exe\tversion:9.2.0\n"));

        verify_file(&payload, &sig_b64, &pk_b64, "9.2.0").unwrap();
        assert!(verify_file(&payload, &sig_b64, &pk_b64, "9.2.1").is_err());

        fs::write(&payload, b"tampered").unwrap();
        assert!(verify_file(&payload, &sig_b64, &pk_b64, "9.2.0").is_err());

        let plain_kp = KeyPair::generate_unencrypted_keypair().unwrap();
        let plain_sk_b64 = STANDARD.encode(plain_kp.sk.to_box(None).unwrap().to_string());
        let plain_pk_b64 = STANDARD.encode(plain_kp.pk.to_box().unwrap().to_string());
        let plain_sk = decode_secret_key(&plain_sk_b64, None).unwrap();
        let (_, plain_sig) = sign_file(&plain_sk, &payload, "9.2.0").unwrap();
        verify_file(&payload, &plain_sig, &plain_pk_b64, "9.2.0").unwrap();
    }
}
