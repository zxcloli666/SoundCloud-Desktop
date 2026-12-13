use crate::common;

use scd_keychain::{
    ChatError, KeyName, KeyStore, KeychainStatus, ResetPlan, SLICE_KEY, StorageKind,
};
use serde_json::Value;

use common::{Broken, Refusing, SharedVault, app_with};

#[tokio::test]
async fn slice_and_rpc_track_refusal_retry_and_reset() {
    let dir = tempfile::tempdir().unwrap();
    let refusing = Refusing {
        allow_after: Some(1),
        ..Refusing::default()
    };
    let (app, handle) = app_with(dir.path(), Box::new(refusing.clone()));

    let initial: KeychainStatus =
        serde_json::from_value(app.dispatch("keychain.status", Value::Null).await.unwrap())
            .unwrap();
    assert_eq!(
        initial,
        KeychainStatus {
            storage: StorageKind::Os,
            denied: false,
        }
    );
    assert_eq!(handle.slice().unwrap().get(), initial);

    assert_eq!(
        handle.load(KeyName::Database).err(),
        Some(ChatError::KeychainDenied)
    );
    let denied = KeychainStatus {
        storage: StorageKind::Os,
        denied: true,
    };
    assert_eq!(handle.slice().unwrap().get(), denied);
    let via_rpc: KeychainStatus =
        serde_json::from_value(app.dispatch("keychain.status", Value::Null).await.unwrap())
            .unwrap();
    assert_eq!(via_rpc, denied);

    let retried: KeychainStatus =
        serde_json::from_value(app.dispatch("keychain.retry", Value::Null).await.unwrap()).unwrap();
    assert_eq!(
        retried,
        KeychainStatus {
            storage: StorageKind::Os,
            denied: false,
        }
    );
    assert_eq!(handle.slice().unwrap().get(), retried);
    assert!(handle.load(KeyName::Database).unwrap().is_none());
    assert_eq!(refusing.asked(), 2);

    handle.reset(ResetPlan::File).unwrap();
    let on_file = KeychainStatus {
        storage: StorageKind::File,
        denied: false,
    };
    assert_eq!(handle.slice().unwrap().get(), on_file);
    let snap = app.snapshot(&[SLICE_KEY.to_owned()]);
    assert_eq!(snap.slices.len(), 1);
    assert_eq!(
        serde_json::from_value::<KeychainStatus>((*snap.slices[0].value).clone()).unwrap(),
        on_file
    );
}

#[tokio::test]
async fn slice_updates_when_broken_os_vault_falls_back_to_file() {
    let dir = tempfile::tempdir().unwrap();
    let (app, handle) = app_with(dir.path(), Box::new(Broken));
    assert_eq!(handle.status().storage, StorageKind::Os);

    handle.set_secret("wallhaven-api-key", b"value").unwrap();
    let expected = KeychainStatus {
        storage: StorageKind::File,
        denied: false,
    };
    assert_eq!(handle.slice().unwrap().get(), expected);
    let via_rpc: KeychainStatus =
        serde_json::from_value(app.dispatch("keychain.status", Value::Null).await.unwrap())
            .unwrap();
    assert_eq!(via_rpc, expected);
}

#[tokio::test]
async fn typescript_exports_keychain_slice_and_rpcs() {
    let dir = tempfile::tempdir().unwrap();
    let (app, _handle) = app_with(dir.path(), Box::new(SharedVault::default()));
    let ts = app.typescript();
    assert!(ts.contains("\"keychain.status\": "), "{ts}");
    assert!(ts.contains("\"keychain.retry\": "), "{ts}");
    assert!(ts.contains("StorageKind"), "{ts}");
    assert!(ts.contains("KeychainStatus"), "{ts}");
}
