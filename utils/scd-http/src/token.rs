use std::sync::Mutex;
use std::time::Duration;

use subtle::ConstantTimeEq;
use tokio::time::Instant;

const TTL: Duration = Duration::from_secs(120);

struct Issued {
    value: String,
    expires_at: Instant,
}

#[derive(Default)]
pub struct Pending {
    tokens: Mutex<Vec<Issued>>,
}

impl Pending {
    pub fn issue(&self) -> String {
        let now = Instant::now();
        let value = random_hex();
        let mut tokens = self.tokens.lock().unwrap();
        tokens.retain(|entry| entry.expires_at > now);
        tokens.push(Issued {
            value: value.clone(),
            expires_at: now + TTL,
        });
        value
    }

    pub fn take(&self, candidate: &str) -> bool {
        let now = Instant::now();
        let mut tokens = self.tokens.lock().unwrap();
        tokens.retain(|entry| entry.expires_at > now);
        let mut matched = None;
        for (index, entry) in tokens.iter().enumerate() {
            if same(&entry.value, candidate) {
                matched = Some(index);
            }
        }
        match matched {
            Some(index) => {
                tokens.swap_remove(index);
                true
            }
            None => false,
        }
    }
}

pub fn random_hex() -> String {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).expect("the os has no random source");
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub fn same(left: &str, right: &str) -> bool {
    left.as_bytes().ct_eq(right.as_bytes()).into()
}
