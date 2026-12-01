use std::io;
use std::sync::Mutex;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use blake2::{Blake2b512, Digest};
use ed25519_dalek::{Signer as _, SigningKey};

use crate::install::{Launch, Runner, Step};

pub struct TestKey {
    key: SigningKey,
    id: [u8; 8],
}

impl TestKey {
    pub fn new(seed: u8) -> Self {
        Self {
            key: SigningKey::from_bytes(&[seed; 32]),
            id: [seed; 8],
        }
    }

    pub fn pubkey(&self) -> String {
        let mut bin = b"Ed".to_vec();
        bin.extend(self.id);
        bin.extend(self.key.verifying_key().to_bytes());
        let text = format!(
            "untrusted comment: minisign public key {:016X}\n{}\n",
            u64::from_le_bytes(self.id),
            STANDARD.encode(bin)
        );
        STANDARD.encode(text)
    }

    pub fn sign(&self, data: &[u8], trusted: &str) -> String {
        self.signature(b"ED", &Blake2b512::digest(data), trusted)
    }

    pub fn sign_legacy(&self, data: &[u8], trusted: &str) -> String {
        self.signature(b"Ed", data, trusted)
    }

    fn signature(&self, algorithm: &[u8], message: &[u8], trusted: &str) -> String {
        let signature = self.key.sign(message).to_bytes();
        let mut bin = algorithm.to_vec();
        bin.extend(self.id);
        bin.extend(signature);
        let mut global = signature.to_vec();
        global.extend(trusted.as_bytes());
        let global = self.key.sign(&global).to_bytes();
        let text = format!(
            "untrusted comment: signature from tauri secret key\n{}\ntrusted comment: {trusted}\n{}\n",
            STANDARD.encode(bin),
            STANDARD.encode(global)
        );
        STANDARD.encode(text)
    }
}

#[derive(Default)]
pub struct RecordingRunner {
    pub fail: bool,
    pub installed: Mutex<Vec<(Step, Vec<u8>)>>,
    pub launched: Mutex<Vec<Launch>>,
}

impl Runner for RecordingRunner {
    fn install(&self, step: &Step) -> io::Result<()> {
        let file = match step {
            Step::Shell { program, .. } => program,
            Step::MacApp { archive, .. } => archive,
            Step::AppImage { file, .. } => file,
        };
        let bytes = std::fs::read(file)?;
        self.installed.lock().unwrap().push((step.clone(), bytes));
        if self.fail {
            Err(io::Error::other("disk full"))
        } else {
            Ok(())
        }
    }

    fn relaunch(&self, launch: &Launch) -> io::Result<()> {
        self.launched.lock().unwrap().push(launch.clone());
        Ok(())
    }
}
