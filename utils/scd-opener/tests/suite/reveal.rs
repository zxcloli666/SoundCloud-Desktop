use crate::common;

use scd_opener::OpenAction;
use serde_json::json;

use common::Harness;

#[tokio::test]
async fn reveal_and_open_dir_enforce_allowed_roots_and_types() {
    let h = Harness::new();
    let log_file = h.log_dir.join("desktop.log");
    let cache_sub = h.cache_dir.join("tracks");
    let outside_file = h.outside_dir.join("secret.txt");
    std::fs::write(&log_file, "log").unwrap();
    std::fs::create_dir_all(&cache_sub).unwrap();
    std::fs::write(&outside_file, "secret").unwrap();

    h.app
        .dispatch(
            "opener.reveal",
            json!({ "path": log_file.to_string_lossy() }),
        )
        .await
        .unwrap();
    h.app
        .dispatch(
            "opener.open_dir",
            json!({ "path": cache_sub.to_string_lossy() }),
        )
        .await
        .unwrap();
    assert_eq!(
        h.taken(),
        vec![
            OpenAction::Reveal(std::fs::canonicalize(&log_file).unwrap()),
            OpenAction::OpenDir(std::fs::canonicalize(&cache_sub).unwrap()),
        ]
    );

    let not_dir = h
        .app
        .dispatch(
            "opener.open_dir",
            json!({ "path": log_file.to_string_lossy() }),
        )
        .await
        .unwrap_err();
    assert_eq!(not_dir.code, "not_dir");

    let outside = h
        .app
        .dispatch(
            "opener.reveal",
            json!({ "path": outside_file.to_string_lossy() }),
        )
        .await
        .unwrap_err();
    assert_eq!(outside.code, "outside_roots");

    let dotdot = h.data_dir.join("..").join("outside").join("secret.txt");
    let escaped = h
        .app
        .dispatch("opener.reveal", json!({ "path": dotdot.to_string_lossy() }))
        .await
        .unwrap_err();
    assert_eq!(escaped.code, "outside_roots");

    let missing = h
        .app
        .dispatch(
            "opener.reveal",
            json!({ "path": h.log_dir.join("none.log").to_string_lossy() }),
        )
        .await
        .unwrap_err();
    assert_eq!(missing.code, "not_found");

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let escape_link = h.data_dir.join("escape");
        symlink(&outside_file, &escape_link).unwrap();
        let sym_err = h
            .app
            .dispatch(
                "opener.reveal",
                json!({ "path": escape_link.to_string_lossy() }),
            )
            .await
            .unwrap_err();
        assert_eq!(sym_err.code, "outside_roots");
    }

    assert!(h.taken().is_empty());
}

#[tokio::test]
async fn trusted_reveal_allows_outside_roots_while_ui_rpc_refuses() {
    let h = Harness::new();
    let outside_file = h.outside_dir.join("scd-diagnostics-20261202-120000.json");
    std::fs::write(&outside_file, "{}").unwrap();

    let err = h
        .app
        .dispatch(
            "opener.reveal",
            json!({ "path": outside_file.to_string_lossy() }),
        )
        .await
        .unwrap_err();
    assert_eq!(err.code, "outside_roots");
    assert!(h.taken().is_empty());

    h.handle.reveal_trusted(&outside_file).unwrap();
    assert_eq!(
        h.taken(),
        vec![OpenAction::Reveal(
            std::fs::canonicalize(&outside_file).unwrap()
        )]
    );

    assert!(matches!(
        h.handle.reveal_trusted(&h.outside_dir.join("missing.json")),
        Err(scd_opener::OpenerError::NotFound(_))
    ));
    assert!(matches!(
        h.handle
            .reveal_trusted(std::path::Path::new("relative.json")),
        Err(scd_opener::OpenerError::OutsideRoots(_))
    ));
    assert!(h.taken().is_empty());
}
