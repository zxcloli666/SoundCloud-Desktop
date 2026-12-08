use std::time::Duration;

use sc_i18n::Lang;
use scd_installer_windows::i18n::{format_bytes, t};
use scd_installer_windows::icons::register_setup_assets;
use scd_installer_windows::ui::setup_scene::{build_passive_scene, build_setup_scene};
use scd_installer_windows::ui::uninstall_scene::build_uninstall_scene;
use scd_installer_windows::ui::{
    SetupModel, SetupScreen, TaskRow, TaskStatus, UiAction, UiController, UninstallModel,
    UninstallScreen,
};
use scd_native_ui::dialog::setup_dialog_palette;
use scd_paint::{InteractionState, Renderer};
use scd_surface::{KeyCode, Modifiers, SurfaceInput};

#[test]
fn setup_and_uninstall_scenes_render_and_support_keyboard_focus() {
    let mut renderer = Renderer::new();
    register_setup_assets(renderer.cache());
    let palette = setup_dialog_palette();

    let welcome = SetupModel {
        lang: Lang::En,
        version: "9.1.0".to_owned(),
        arch: "Windows x64".to_owned(),
        screen: SetupScreen::Welcome {
            install_dir: r"C:\Users\Alex\AppData\Local\soundcloud-desktop".to_owned(),
            desktop_shortcut: true,
            start_with_windows: true,
            required_bytes: 50_751_078,
        },
    };
    let (scene, groups) = build_setup_scene(&welcome, 2.0, None, false);
    assert!(!groups.is_empty());
    let a11y = scene.accessibility_list(Duration::ZERO, &InteractionState::default());
    assert!(a11y.iter().any(|n| n.id.as_str() == "btn-install"));
    assert!(a11y.iter().any(|n| n.id.as_str() == "opt-desktop"));

    let mut ctrl = UiController::default();
    ctrl.set_focus_groups(groups);
    let (moved, act) = ctrl.handle_input(
        &scene,
        &SurfaceInput::KeyDown {
            key: KeyCode::Tab,
            text: None,
            modifiers: Modifiers::default(),
        },
    );
    assert!(moved);
    assert!(act.is_none());
    assert_eq!(ctrl.focused().map(|id| id.as_str()), Some("path-box"));
    let (_, activate) = ctrl.handle_input(
        &scene,
        &SurfaceInput::KeyDown {
            key: KeyCode::Enter,
            text: None,
            modifiers: Modifiers::default(),
        },
    );
    assert_eq!(activate, Some(UiAction::BrowseFolder));

    let png = renderer
        .render_to_png(
            &scene,
            &palette,
            Duration::ZERO,
            &InteractionState::default(),
        )
        .unwrap();
    assert!(png.starts_with(b"\x89PNG"));

    let prog = SetupModel {
        screen: SetupScreen::Progress {
            stage_label: t(Lang::Ru, "stage_webview2_check"),
            percent: 64,
            current_file: "soundcloud-desktop.exe".to_owned(),
            done_bytes: 32_715_571,
            total_bytes: 50_751_078,
            install_dir: r"C:\Users\Alex\AppData\Local\soundcloud-desktop".to_owned(),
            tasks: vec![
                TaskRow {
                    label: t(Lang::Ru, "task_extract"),
                    detail: t(Lang::Ru, "status_done"),
                    status: TaskStatus::Done,
                },
                TaskRow {
                    label: t(Lang::Ru, "task_webview2"),
                    detail: "v131.0".to_owned(),
                    status: TaskStatus::Active,
                },
                TaskRow {
                    label: t(Lang::Ru, "task_shortcuts"),
                    detail: t(Lang::Ru, "status_queued"),
                    status: TaskStatus::Queued,
                },
            ],
            is_update: false,
        },
        lang: Lang::Ru,
        ..welcome
    };
    let passive = build_passive_scene(&prog, 2.0);
    let p_png = renderer
        .render_to_png(
            &passive,
            &palette,
            Duration::ZERO,
            &InteractionState::default(),
        )
        .unwrap();
    assert!(p_png.starts_with(b"\x89PNG"));

    let uninst = UninstallModel {
        lang: Lang::En,
        version: "9.1.0".to_owned(),
        screen: UninstallScreen::Confirm {
            install_dir: r"C:\Users\Alex\AppData\Local\soundcloud-desktop".to_owned(),
            app_bytes: 50_751_078,
            data_bytes: 1_503_238_553,
            keep_data: true,
        },
    };
    let (u_scene, _) = build_uninstall_scene(&uninst, 2.0, None, false);
    let u_png = renderer
        .render_to_png(
            &u_scene,
            &palette,
            Duration::ZERO,
            &InteractionState::default(),
        )
        .unwrap();
    assert!(u_png.starts_with(b"\x89PNG"));
    assert_eq!(format_bytes(1_503_238_553), "1.4 GB");
}
