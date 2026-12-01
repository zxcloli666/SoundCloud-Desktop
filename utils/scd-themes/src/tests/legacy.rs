use serde_json::json;

use crate::legacy::import_v1_bytes;
use crate::rules::ThemeScheme;

fn sha(ch: char) -> String {
    std::iter::repeat_n(ch, 64).collect()
}

fn rev(ch: char) -> String {
    std::iter::repeat_n(ch, 40).collect()
}

#[test]
fn migrates_real_sc_themes_v1_json_and_skips_bad_entries() {
    let sample = json!({
        "state": {
            "installed": {
                "bonbon": {
                    "version": "2.0.0",
                    "hash": sha('1'),
                    "rev": rev('a'),
                    "name": "Bonbon",
                    "accent": "#c0256a",
                    "background": "#fff7fb",
                    "font": "nunito",
                    "scheme": "white",
                    "files": {
                        "css": format!("{}.css", sha('2')),
                        "assets": {
                            "sticker.webp": format!("{}.webp", sha('3'))
                        }
                    },
                    "pinned": true,
                    "installedAt": 1730000000000u64,
                    "previous": {
                        "version": "1.0.0",
                        "hash": sha('4'),
                        "rev": rev('b'),
                        "name": "Bonbon",
                        "files": {
                            "css": format!("{}.css", sha('5')),
                            "assets": {}
                        }
                    },
                    "brokenFor": null
                },
                "Bad_Id": {
                    "version": "1.0.0",
                    "hash": sha('6'),
                    "rev": rev('c'),
                    "name": "Bad",
                    "files": { "css": format!("{}.css", sha('7')), "assets": {} }
                },
                "corrupt": {
                    "version": "not-semver",
                    "hash": sha('8'),
                    "rev": rev('d'),
                    "name": "Corrupt",
                    "files": { "css": format!("{}.css", sha('9')), "assets": {} }
                }
            },
            "activeId": "bonbon",
            "enabled": true,
            "autoUpdate": false,
            "checkedAt": 1730000005000u64
        },
        "version": 1
    });

    let migrated = import_v1_bytes(sample.to_string().as_bytes()).unwrap();
    assert_eq!(migrated.installed.len(), 1);
    assert_eq!(migrated.active_id.as_deref(), Some("bonbon"));
    assert!(migrated.enabled);
    assert!(!migrated.auto_update);
    assert_eq!(migrated.checked_at, 1_730_000_005_000);

    let bonbon = &migrated.installed["bonbon"];
    assert_eq!(bonbon.current.version, "2.0.0");
    assert_eq!(bonbon.current.scheme, Some(ThemeScheme::White));
    assert_eq!(bonbon.current.font.as_deref(), Some("nunito"));
    assert!(bonbon.pinned);
    assert_eq!(bonbon.previous.as_ref().unwrap().version, "1.0.0");
    assert_eq!(
        bonbon
            .current
            .files
            .assets
            .get("sticker.webp")
            .map(String::as_str),
        Some(format!("{}.webp", sha('3')).as_str())
    );
}

#[test]
fn drops_dangling_active_id_and_rejects_future_version() {
    let dangling = json!({
        "state": {
            "installed": {},
            "activeId": "missing",
            "enabled": true,
            "autoUpdate": true,
            "checkedAt": 0
        },
        "version": 1
    });
    let migrated = import_v1_bytes(dangling.to_string().as_bytes()).unwrap();
    assert_eq!(migrated.active_id, None);

    let future = json!({
        "state": { "installed": {} },
        "version": 2
    });
    assert!(import_v1_bytes(future.to_string().as_bytes()).is_none());
}
