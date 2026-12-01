use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use sha2::{Digest, Sha256};

use crate::files::{ThemeFileStore, is_served_name};
use crate::rules::{ASSET_MAX_BYTES, CSS_MAX_BYTES};

fn sha(body: &[u8]) -> String {
    hex::encode(Sha256::digest(body))
}

fn age(path: &Path, by: Duration) {
    let file = std::fs::File::options().write(true).open(path).unwrap();
    file.set_modified(SystemTime::now() - by).unwrap();
}

#[test]
fn stores_by_hash_and_rejects_wrong_hash_leaving_no_file() {
    let dir = tempfile::tempdir().unwrap();
    let store = ThemeFileStore::new(dir.path());
    let body = b"a{color:red}";
    let name = store.store_checked(&sha(body), "css", body).unwrap();
    assert_eq!(name, format!("{}.css", sha(body)));
    assert_eq!(std::fs::read(store.dir().join(&name)).unwrap(), body);

    let dir2 = tempfile::tempdir().unwrap();
    let store2 = ThemeFileStore::new(dir2.path());
    let err = store2
        .store_checked(&sha(b"other"), "css", b"a{}")
        .unwrap_err();
    assert!(err.to_string().contains("mismatch"));
    assert!(!store2.dir().exists() || std::fs::read_dir(store2.dir()).unwrap().count() == 0);
}

#[test]
fn rejects_bad_ext_traversal_and_oversize() {
    let dir = tempfile::tempdir().unwrap();
    let store = ThemeFileStore::new(dir.path());
    let body = b"a{}";
    assert!(store.store_checked(&sha(body), "js", body).is_err());
    assert!(store.store_checked(&sha(body), "css/../x", body).is_err());
    assert!(store.store_checked("../../escape", "css", body).is_err());
    assert!(
        store
            .store_checked(&sha(body).to_uppercase(), "css", body)
            .is_err()
    );
    assert!(!store.dir().exists());

    let css = vec![b' '; CSS_MAX_BYTES + 1];
    assert!(store.store_checked(&sha(&css), "css", &css).is_err());
    let image = vec![0u8; ASSET_MAX_BYTES + 1];
    assert!(store.store_checked(&sha(&image), "png", &image).is_err());
    let fits = vec![0u8; CSS_MAX_BYTES + 1];
    assert!(store.store_checked(&sha(&fits), "png", &fits).is_ok());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn same_content_twice_and_concurrently() {
    let dir = tempfile::tempdir().unwrap();
    let store = Arc::new(ThemeFileStore::new(dir.path()));
    let body = vec![7u8; 64 * 1024];
    let hash = sha(&body);
    let first = store.store_checked(&hash, "webp", &body).unwrap();
    assert_eq!(store.store_checked(&hash, "webp", &body).unwrap(), first);
    std::fs::remove_file(store.dir().join(&first)).unwrap();

    let tasks: Vec<_> = (0..2)
        .map(|_| {
            let store = Arc::clone(&store);
            let hash = hash.clone();
            let body = body.clone();
            tokio::task::spawn_blocking(move || store.store_checked(&hash, "webp", &body))
        })
        .collect();
    for task in tasks {
        assert_eq!(task.await.unwrap().unwrap(), first);
    }
    let names: Vec<_> = std::fs::read_dir(store.dir())
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, vec![first]);
}

#[test]
fn gc_keeps_listed_skips_fresh_tmp_and_served_names_exclude_css() {
    let dir = tempfile::tempdir().unwrap();
    let store = ThemeFileStore::new(dir.path());
    let kept = store.store_checked(&sha(b"kept"), "css", b"kept").unwrap();
    let dropped = store
        .store_checked(&sha(b"dropped"), "svg", b"dropped")
        .unwrap();
    let fresh = store.dir().join(format!("{dropped}.1-1.tmp"));
    let old = store.dir().join(format!("{dropped}.2-2.tmp"));
    let foreign = store.dir().join("notes.txt");
    for path in [&fresh, &old, &foreign] {
        std::fs::write(path, b"x").unwrap();
    }
    age(&old, Duration::from_secs(2 * 60 * 60));
    age(&foreign, Duration::from_secs(2 * 60 * 60));

    assert_eq!(
        store
            .collect_garbage(std::slice::from_ref(&kept), SystemTime::now())
            .unwrap(),
        2
    );
    assert!(store.dir().join(&kept).exists());
    assert!(!store.dir().join(&dropped).exists());
    assert!(fresh.exists());
    assert!(!old.exists());
    assert!(foreign.exists());

    let hash = sha(b"x");
    assert!(is_served_name(&format!("{hash}.svg")));
    assert!(is_served_name(&format!("{hash}.woff2")));
    assert!(!is_served_name(&format!("{hash}.css")));
    assert!(!is_served_name(&format!("{hash}.svg.1-1.tmp")));
    assert!(!is_served_name("x.svg"));
}
