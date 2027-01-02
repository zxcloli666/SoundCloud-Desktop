use std::path::Path;
use std::sync::{Mutex, PoisonError};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use sc_app::{Builder, Change};
use sc_auth::{Auth, AuthChange};
use sc_model::UserProfile;
use sc_net::sc_vless::hash_user_id;
use sc_net::{FallbackFileKeyProvider, Net, VpnAccountSnapshot, VpnKeyProvider};
use sc_store::{Doc, Migrations, Store};
use scd_keychain::KeychainHandle;
use serde::{Deserialize, Serialize};
use tokio::sync::{broadcast, watch};
use tokio::task::AbortHandle;

use crate::error::StartError;

const VPN_DEVICE_KEY_SECRET: &str = "vpn_device_key";
const ACCOUNT_DOC: &str = "vpn_account";
const ACCOUNT_DOC_VERSION: u32 = 1;

pub struct KeychainVpnKeyProvider {
    keychain: KeychainHandle,
    fallback: FallbackFileKeyProvider,
    cached: Mutex<Option<[u8; 32]>>,
}

impl KeychainVpnKeyProvider {
    pub fn new(keychain: KeychainHandle, data_dir: &Path) -> Self {
        Self {
            keychain,
            fallback: FallbackFileKeyProvider::in_dir(data_dir),
            cached: Mutex::new(None),
        }
    }
}

impl VpnKeyProvider for KeychainVpnKeyProvider {
    fn device_key(&self) -> [u8; 32] {
        if let Some(key) = *self.cached.lock().unwrap_or_else(PoisonError::into_inner) {
            return key;
        }
        match self.keychain.get_secret(VPN_DEVICE_KEY_SECRET) {
            Ok(Some(bytes)) if bytes.len() == 32 => {
                let mut key = [0u8; 32];
                key.copy_from_slice(&bytes);
                *self.cached.lock().unwrap_or_else(PoisonError::into_inner) = Some(key);
                key
            }
            Ok(_) => match random_key() {
                Some(key) => match self.keychain.set_secret(VPN_DEVICE_KEY_SECRET, &key) {
                    Ok(()) => {
                        *self.cached.lock().unwrap_or_else(PoisonError::into_inner) = Some(key);
                        key
                    }
                    Err(error) => {
                        tracing::warn!(%error, "vpn device key save failed, using fallback");
                        self.fallback.device_key()
                    }
                },
                None => self.fallback.device_key(),
            },
            Err(error) => {
                tracing::warn!(%error, "vpn device key load failed, using fallback");
                self.fallback.device_key()
            }
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
struct StoredVpnAccount {
    token_hash: Option<String>,
    user_id: Option<String>,
}

enum Desired {
    LoggedOut,
    WaitingForUser,
    Ready(VpnAccountSnapshot),
}

pub fn follow(
    app: &Builder,
    store: Store,
    net: Net,
    auth: Auth,
) -> Result<AbortHandle, StartError> {
    let doc = store.doc_with::<StoredVpnAccount>(ACCOUNT_DOC, Migrations::new(ACCOUNT_DOC_VERSION))?;
    let mut changes = auth.subscribe();
    let mut tokens = auth.token();
    let mut bus = app.store().bus().subscribe();
    Ok(app
        .runtime()
        .spawn(async move {
            let mut last_sent: Option<VpnAccountSnapshot> = None;
            let mut initialized = false;
            sync_now(&net, &auth, &tokens, &doc, &mut last_sent, &mut initialized, true).await;
            loop {
                let mut force = false;
                tokio::select! {
                    event = changes.recv() => match event {
                        Ok(AuthChange::SignedIn | AuthChange::SignedOut) => {}
                        Ok(AuthChange::Premium(_) | AuthChange::Recovered) => {
                            force = true;
                        }
                        Err(broadcast::error::RecvError::Lagged(_)) => {
                            force = true;
                        }
                        Err(broadcast::error::RecvError::Closed) => break,
                    },
                    changed = tokens.changed() => {
                        if changed.is_err() {
                            break;
                        }
                    }
                    event = bus.recv() => match event {
                        Ok(Change::Slice(slice)) if slice.key.as_ref() == sc_auth::SLICE_KEY => {}
                        Ok(_) => continue,
                        Err(broadcast::error::RecvError::Lagged(_)) => {}
                        Err(broadcast::error::RecvError::Closed) => break,
                    },
                }
                sync_now(&net, &auth, &tokens, &doc, &mut last_sent, &mut initialized, force).await;
            }
        })
        .abort_handle())
}

async fn sync_now(
    net: &Net,
    auth: &Auth,
    tokens: &watch::Receiver<Option<String>>,
    doc: &Doc<StoredVpnAccount>,
    last_sent: &mut Option<VpnAccountSnapshot>,
    initialized: &mut bool,
    force: bool,
) {
    match resolve_desired(auth, tokens, doc) {
        Desired::LoggedOut => {
            clear_stored(doc).await;
            if !*initialized || last_sent.is_some() {
                *last_sent = None;
                *initialized = true;
                if let Err(error) = net.on_vpn_account_change(None).await {
                    tracing::debug!(%error, "vpn account clear failed");
                }
            }
        }
        Desired::WaitingForUser => {
            if last_sent.is_some() {
                clear_stored(doc).await;
                *last_sent = None;
                *initialized = true;
                if let Err(error) = net.on_vpn_account_change(None).await {
                    tracing::debug!(%error, "vpn account reset failed");
                }
            }
        }
        Desired::Ready(snapshot) => {
            let changed = last_sent.as_ref() != Some(&snapshot);
            if force || changed || !*initialized {
                *last_sent = Some(snapshot.clone());
                *initialized = true;
                if let Err(error) = net.on_vpn_account_change(Some(snapshot)).await {
                    tracing::debug!(%error, "vpn account refresh failed");
                }
            }
        }
    }
}

fn resolve_desired(
    auth: &Auth,
    tokens: &watch::Receiver<Option<String>>,
    doc: &Doc<StoredVpnAccount>,
) -> Desired {
    let Some(session_id) = tokens
        .borrow()
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
    else {
        return Desired::LoggedOut;
    };
    let digest = token_digest(&session_id);
    if let Some(user) = auth.session().user {
        let user_id = extract_user_id(&user);
        let next = StoredVpnAccount {
            token_hash: Some(digest),
            user_id: Some(user_id.clone()),
        };
        if doc.get() != next {
            doc.set(next);
        }
        return Desired::Ready(VpnAccountSnapshot {
            user_id,
            session_id,
            is_star: auth.premium(),
        });
    }
    let stored = doc.get();
    if stored.token_hash.as_deref() == Some(digest.as_str())
        && let Some(user_id) = stored.user_id.filter(|s| !s.is_empty())
    {
        return Desired::Ready(VpnAccountSnapshot {
            user_id,
            session_id,
            is_star: auth.premium(),
        });
    }
    Desired::WaitingForUser
}

async fn clear_stored(doc: &Doc<StoredVpnAccount>) {
    if doc.get() != StoredVpnAccount::default() {
        doc.set(StoredVpnAccount::default());
        let _ = doc.flush().await;
    }
}

pub(crate) fn extract_user_id(user: &UserProfile) -> String {
    let urn = user.user.urn.trim();
    let bare = urn.rsplit_once(':').map(|(_, id)| id).unwrap_or(urn);
    if !bare.is_empty() {
        bare.to_owned()
    } else {
        user.user.id.to_string()
    }
}

fn token_digest(token: &str) -> String {
    BASE64.encode(hash_user_id(token))
}

fn random_key() -> Option<[u8; 32]> {
    let mut key = [0u8; 32];
    rustls::crypto::ring::default_provider()
        .secure_random
        .fill(&mut key)
        .ok()?;
    Some(key)
}

#[cfg(test)]
#[path = "vpn_tests.rs"]
mod tests;
