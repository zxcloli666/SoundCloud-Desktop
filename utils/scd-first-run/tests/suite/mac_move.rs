use std::path::{Path, PathBuf};
use std::time::Duration;

use sc_i18n::Lang;
use scd_first_run::i18n::all_keys;
use scd_first_run::icons::register_first_run_assets;
use scd_first_run::mac_detect::{
    MoveOrigin, classify_bundle_origin, enclosing_app_bundle, parse_hdiutil_mount_points,
    plist_string_value, strip_psn_args,
};
use scd_first_run::prefs::{FirstRunPrefs, load_prefs, save_prefs};
use scd_first_run::ui::mac_scene::build_mac_move_scene;
use scd_first_run::ui::{DialogAction, DialogController, MoveDialogModel, MoveDialogScreen};
use scd_native_ui::dialog::modal_dialog_palette;
use scd_paint::{InteractionState, Renderer};
use scd_surface::{KeyCode, Modifiers, SurfaceInput};

#[test]
fn detects_enclosing_app_bundle() {
    let exe =
        Path::new("/Volumes/SoundCloud/soundcloud-desktop.app/Contents/MacOS/soundcloud-desktop");
    assert_eq!(
        enclosing_app_bundle(exe),
        Some(PathBuf::from("/Volumes/SoundCloud/soundcloud-desktop.app"))
    );
    assert_eq!(
        enclosing_app_bundle(Path::new("/usr/local/bin/soundcloud-desktop")),
        None
    );
}

#[test]
fn classifies_dmg_downloads_translocation_and_skips_applications() {
    let home = Path::new("/Users/alex");
    let apps = Path::new("/Applications");
    let mounts = vec![PathBuf::from("/Volumes/SoundCloud 9.1.0")];

    assert_eq!(
        classify_bundle_origin(
            Path::new("/Applications/soundcloud-desktop.app"),
            None,
            Some(home),
            apps,
            &mounts,
        ),
        None
    );
    assert_eq!(
        classify_bundle_origin(
            Path::new("/Users/alex/Applications/soundcloud-desktop.app"),
            None,
            Some(home),
            apps,
            &mounts,
        ),
        None
    );
    assert_eq!(
        classify_bundle_origin(
            Path::new("/Users/alex/Downloads/soundcloud-desktop.app"),
            None,
            Some(home),
            apps,
            &mounts,
        ),
        Some(MoveOrigin::Downloads)
    );
    assert_eq!(
        classify_bundle_origin(
            Path::new("/Volumes/SoundCloud 9.1.0/soundcloud-desktop.app"),
            None,
            Some(home),
            apps,
            &mounts,
        ),
        Some(MoveOrigin::DmgVolume {
            volume_name: "SoundCloud 9.1.0".to_owned(),
            mount_point: PathBuf::from("/Volumes/SoundCloud 9.1.0"),
        })
    );
    assert_eq!(
        classify_bundle_origin(
            Path::new(
                "/private/var/folders/aa/bb/T/AppTranslocation/1234/d/soundcloud-desktop.app"
            ),
            Some(Path::new(
                "/Volumes/SoundCloud 9.1.0/soundcloud-desktop.app"
            )),
            Some(home),
            apps,
            &mounts,
        ),
        Some(MoveOrigin::AppTranslocation {
            dmg_mount_point: Some(PathBuf::from("/Volumes/SoundCloud 9.1.0")),
        })
    );
}

#[test]
fn parses_hdiutil_info_mount_points_and_plist_and_psn_args() {
    let sample = "image-path      : /tmp/test.dmg\n\
/dev/disk5\tGUID_partition_scheme\n\
/dev/disk5s1\tApple_HFS\t/Volumes/SoundCloud Proof\n";
    assert_eq!(
        parse_hdiutil_mount_points(sample),
        vec![PathBuf::from("/Volumes/SoundCloud Proof")]
    );

    let plist = "<dict><key>CFBundleExecutable</key><string>soundcloud-desktop</string></dict>";
    assert_eq!(
        plist_string_value(plist, "CFBundleExecutable"),
        Some("soundcloud-desktop".to_owned())
    );
    assert_eq!(
        strip_psn_args(&[
            "bin".to_owned(),
            "-psn_0_12345".to_owned(),
            "--data-dir".to_owned(),
            "/tmp/d".to_owned(),
        ]),
        vec!["--data-dir".to_owned(), "/tmp/d".to_owned()]
    );
}

#[test]
fn prefs_atomic_roundtrip_persists_dont_ask_setting() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(load_prefs(dir.path()), FirstRunPrefs::default());

    let next = FirstRunPrefs {
        skip_move_to_applications: true,
        skip_appimage_integration: false,
    };
    save_prefs(dir.path(), &next).unwrap();
    assert_eq!(load_prefs(dir.path()), next);
}

#[test]
fn all_seven_locales_are_complete() {
    let en = all_keys(Lang::En);
    assert!(!en.is_empty());
    for lang in Lang::ALL {
        let tbl = all_keys(lang);
        for key in en.keys() {
            let val = tbl
                .get(key)
                .unwrap_or_else(|| panic!("missing key {key} in {lang}"));
            assert!(!val.trim().is_empty(), "empty key {key} in {lang}");
        }
        assert_eq!(tbl.len(), en.len(), "extra keys in {lang}");
    }
}

#[test]
fn mac_move_scene_renders_and_supports_keyboard_and_a11y() {
    let mut renderer = Renderer::new();
    register_first_run_assets(renderer.cache());
    let palette = modal_dialog_palette();

    let model = MoveDialogModel {
        lang: Lang::En,
        screen: MoveDialogScreen::Prompt {
            origin_label: MoveOrigin::Downloads.pill_label(Lang::En),
            needs_admin: false,
            dont_ask_again: false,
        },
    };
    let (scene, groups) = build_mac_move_scene(&model, 2.0, None, false);
    let a11y = scene.accessibility_list(Duration::ZERO, &InteractionState::default());
    assert!(a11y.iter().any(|n| n.id.as_str() == "opt-dont-ask"));
    assert!(a11y.iter().any(|n| n.id.as_str() == "btn-not-now"));
    assert!(a11y.iter().any(|n| n.id.as_str() == "btn-move"));

    let mut ctrl = DialogController::default();
    ctrl.set_focus_groups(groups);
    let (moved, _) = ctrl.handle_input(
        &scene,
        &SurfaceInput::KeyDown {
            key: KeyCode::Tab,
            text: None,
            modifiers: Modifiers::default(),
        },
    );
    assert!(moved);
    assert_eq!(ctrl.focused().map(|i| i.as_str()), Some("opt-dont-ask"));
    let (_, act) = ctrl.handle_input(
        &scene,
        &SurfaceInput::KeyDown {
            key: KeyCode::Space,
            text: None,
            modifiers: Modifiers::default(),
        },
    );
    assert_eq!(act, Some(DialogAction::ToggleDontAsk));

    let png = renderer
        .render_to_png(
            &scene,
            &palette,
            Duration::ZERO,
            &InteractionState::default(),
        )
        .unwrap();
    assert!(png.starts_with(b"\x89PNG"));
}
