use std::sync::Arc;

use sc_chat::{ChatError, ChatResult, Zeroizing};
use sc_model::{User, UserProfile};
use sc_net::VpnKeyProvider;
use scd_keychain::{Keychain, KeychainConfig, KeychainHandle, Vault};
use tempfile::tempdir;

use super::{KeychainVpnKeyProvider, VPN_DEVICE_KEY_SECRET, extract_user_id};

struct FailingVault;

impl Vault for FailingVault {
    fn load(&self, _name: &str) -> ChatResult<Option<Zeroizing<Vec<u8>>>> {
        Err(ChatError::KeychainDenied)
    }

    fn save(&self, _name: &str, _secret: &[u8]) -> ChatResult<()> {
        Err(ChatError::KeychainDenied)
    }

    fn delete(&self, _name: &str) -> ChatResult<()> {
        Err(ChatError::KeychainDenied)
    }
}

#[test]
fn keychain_provider_generates_persists_and_reloads_32_byte_key() {
    let dir = tempdir().unwrap();
    let keychain = KeychainHandle::in_memory(dir.path().join("keys"), dir.path().join("chat.db"));
    let first = KeychainVpnKeyProvider::new(keychain.clone(), dir.path());
    let key1 = first.device_key();
    let key2 = first.device_key();
    assert_eq!(key1, key2);
    assert_ne!(key1, [0u8; 32]);

    let stored = keychain.get_secret(VPN_DEVICE_KEY_SECRET).unwrap().unwrap();
    assert_eq!(stored.as_slice(), &key1);

    let second = KeychainVpnKeyProvider::new(keychain, dir.path());
    assert_eq!(second.device_key(), key1);
}

#[test]
fn keychain_provider_falls_back_when_keychain_denied() {
    let dir = tempdir().unwrap();
    let cfg = KeychainConfig::with_vault(
        dir.path().join("keys"),
        dir.path().join("chat.db"),
        Box::new(FailingVault),
    );
    let keychain = KeychainHandle::from_keychain(Arc::new(Keychain::new(cfg)));

    let provider = KeychainVpnKeyProvider::new(keychain, dir.path());
    let key1 = provider.device_key();
    let key2 = provider.device_key();
    assert_eq!(key1, key2);
    assert_ne!(key1, [0u8; 32]);
    assert!(dir.path().join(".vpn_salt").exists());
}

#[test]
fn extract_user_id_matches_backend_sc_id_format() {
    let make = |id: i64, urn: &str| UserProfile {
        user: User {
            id,
            urn: urn.to_owned(),
            username: "tester".to_owned(),
            avatar_url: None,
            banner_url: None,
            permalink_url: None,
            verified: None,
            country_code: None,
            city: None,
            description: None,
            followers_count: None,
            followings_count: None,
            track_count: None,
            playlist_count: None,
            public_favorites_count: None,
            likes_count: None,
        },
        permalink: None,
        created_at: None,
        last_modified: None,
        first_name: None,
        last_name: None,
        full_name: None,
        reposts_count: None,
        plan: None,
        website_title: None,
        website: None,
        comments_count: None,
        online: None,
        is_artist: false,
        public_tracks_count: 0,
    };

    assert_eq!(extract_user_id(&make(66001, "soundcloud:users:66001")), "66001");
    assert_eq!(extract_user_id(&make(0, "soundcloud:users:scd_42")), "scd_42");
    assert_eq!(extract_user_id(&make(99, "")), "99");
}
