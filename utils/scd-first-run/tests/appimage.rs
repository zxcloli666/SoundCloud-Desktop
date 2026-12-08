#![cfg(unix)]

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use sc_i18n::Lang;
use scd_first_run::appimage::{
    AppImagePlan, desktop_entry_path, inspect_appimage_state, install_appimage_integration,
    parse_desktop_exec_path, quote_desktop_exec_arg, render_desktop_entry,
};
use scd_first_run::icons::register_first_run_assets;
use scd_first_run::prefs::{FirstRunPrefs, save_prefs};
use scd_first_run::ui::appimage_scene::build_appimage_scene;
use scd_first_run::ui::{
    AppImageDialogModel, AppImageDialogScreen, DialogAction, DialogController,
};
use scd_native_ui::dialog::modal_dialog_palette;
use scd_paint::{InteractionState, Renderer};
use scd_surface::{KeyCode, Modifiers, SurfaceInput};

#[test]
fn desktop_entry_quotes_spaces_and_roundtrips_exec_path() {
    let simple = Path::new("/home/alex/Apps/SoundCloud.AppImage");
    let spaced = Path::new("/home/alex/My Apps/SoundCloud 9.1.0.AppImage");

    assert_eq!(
        quote_desktop_exec_arg("/home/alex/Apps/SoundCloud.AppImage"),
        "/home/alex/Apps/SoundCloud.AppImage"
    );
    assert_eq!(
        quote_desktop_exec_arg("/home/alex/My Apps/SoundCloud 9.1.0.AppImage"),
        "\"/home/alex/My Apps/SoundCloud 9.1.0.AppImage\""
    );

    let simple_entry = render_desktop_entry(simple);
    assert!(simple_entry.contains("MimeType=x-scheme-handler/sc;\n"));
    assert_eq!(
        parse_desktop_exec_path(&simple_entry).as_deref(),
        Some(simple)
    );

    let spaced_entry = render_desktop_entry(spaced);
    assert_eq!(
        parse_desktop_exec_path(&spaced_entry).as_deref(),
        Some(spaced)
    );
}

#[test]
fn appimage_lifecycle_prompt_noop_on_same_path_and_refresh_on_move() {
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().join("home");
    let xdg = home.join(".local/share");
    let data = tmp.path().join("data");
    let path_v1 = home.join("Apps/SoundCloud.AppImage");
    let path_v2 = home.join("Moved Apps/SoundCloud-9.1.0.AppImage");

    assert_eq!(
        inspect_appimage_state(None, &xdg, &data, Some(&home)),
        AppImagePlan::Nothing
    );

    assert_eq!(
        inspect_appimage_state(Some(&path_v1), &xdg, &data, Some(&home)),
        AppImagePlan::PromptUser {
            appimage_path: path_v1.clone(),
            xdg_data_home: xdg.clone(),
            display_desktop_path: "~/.local/share/applications/soundcloud-desktop.desktop"
                .to_owned(),
        }
    );

    let entry = install_appimage_integration(&path_v1, &xdg).unwrap();
    assert_eq!(entry, desktop_entry_path(&xdg));
    assert!(entry.is_file());
    for size in [48, 64, 128, 256] {
        let icon = xdg.join(format!(
            "icons/hicolor/{size}x{size}/apps/soundcloud-desktop.png"
        ));
        assert!(icon.is_file(), "missing icon {}", icon.display());
    }

    assert_eq!(
        inspect_appimage_state(Some(&path_v1), &xdg, &data, Some(&home)),
        AppImagePlan::Nothing
    );

    assert_eq!(
        inspect_appimage_state(Some(&path_v2), &xdg, &data, Some(&home)),
        AppImagePlan::RefreshInPlace {
            appimage_path: path_v2.clone(),
            xdg_data_home: xdg.clone(),
        }
    );

    install_appimage_integration(&path_v2, &xdg).unwrap();
    let updated = fs::read_to_string(&entry).unwrap();
    assert_eq!(
        parse_desktop_exec_path(&updated),
        Some(PathBuf::from(&path_v2))
    );
    assert_eq!(
        inspect_appimage_state(Some(&path_v2), &xdg, &data, Some(&home)),
        AppImagePlan::Nothing
    );
}

#[test]
fn dont_ask_again_suppresses_prompt_when_not_installed() {
    let tmp = tempfile::tempdir().unwrap();
    let xdg = tmp.path().join("share");
    let data = tmp.path().join("data");
    let app = tmp.path().join("SoundCloud.AppImage");

    save_prefs(
        &data,
        &FirstRunPrefs {
            skip_move_to_applications: false,
            skip_appimage_integration: true,
        },
    )
    .unwrap();
    assert_eq!(
        inspect_appimage_state(Some(&app), &xdg, &data, None),
        AppImagePlan::Nothing
    );
}

#[test]
fn appimage_scene_renders_and_supports_keyboard_focus() {
    let mut renderer = Renderer::new();
    register_first_run_assets(renderer.cache());
    let palette = modal_dialog_palette();

    let model = AppImageDialogModel {
        lang: Lang::En,
        display_desktop_path: "~/.local/share/applications/soundcloud-desktop.desktop".to_owned(),
        screen: AppImageDialogScreen::Prompt,
    };
    let (scene, groups) = build_appimage_scene(&model, 2.0, None, false);
    let a11y = scene.accessibility_list(Duration::ZERO, &InteractionState::default());
    assert!(a11y.iter().any(|n| n.id.as_str() == "btn-dont-ask"));
    assert!(a11y.iter().any(|n| n.id.as_str() == "btn-not-now"));
    assert!(a11y.iter().any(|n| n.id.as_str() == "btn-add"));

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
    assert_eq!(ctrl.focused().map(|i| i.as_str()), Some("btn-dont-ask"));
    let (_, act) = ctrl.handle_input(
        &scene,
        &SurfaceInput::KeyDown {
            key: KeyCode::Enter,
            text: None,
            modifiers: Modifiers::default(),
        },
    );
    assert_eq!(act, Some(DialogAction::DontAskAndClose));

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
