use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use image::{ImageBuffer, Rgba, RgbaImage, imageops};
use sc_i18n::Lang;
use scd_installer_windows::i18n::t;
use scd_installer_windows::icons::register_setup_assets;
use scd_installer_windows::ui::setup_scene::{build_passive_scene, build_setup_scene};
use scd_installer_windows::ui::uninstall_scene::build_uninstall_scene;
use scd_installer_windows::ui::{
    SetupModel, SetupScreen, TaskRow, TaskStatus, UninstallModel, UninstallScreen,
};
use scd_native_ui::dialog::setup_dialog_palette;
use scd_paint::{InteractionState, Renderer, Scene};

const SAMPLE_DIR: &str = r"C:\Users\Alex\AppData\Local\soundcloud-desktop";
const SAMPLE_APP_BYTES: u64 = 50_751_078;
const SAMPLE_DONE_BYTES: u64 = 32_715_571;
const SAMPLE_DATA_BYTES: u64 = 1_503_238_553;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("usage: render_setup_goldens <out_dir> <mockups_dir>");
        std::process::exit(2);
    }
    let out_dir = PathBuf::from(&args[1]);
    let mockups_dir = PathBuf::from(&args[2]);
    fs::create_dir_all(&out_dir).expect("create out dir");

    let mut renderer = Renderer::new();
    register_setup_assets(renderer.cache());
    let palette = setup_dialog_palette();

    for lang in [Lang::En, Lang::Ru] {
        let code = lang.code();
        let welcome = make_welcome(lang);
        let (scene, _) = build_setup_scene(&welcome, 2.0, None, false);
        save_png(
            &mut renderer,
            &palette,
            &scene,
            &out_dir.join(format!("win-setup-welcome-{code}.png")),
        );

        let progress = make_progress(lang);
        let (scene, _) = build_setup_scene(&progress, 2.0, None, false);
        save_png(
            &mut renderer,
            &palette,
            &scene,
            &out_dir.join(format!("win-setup-progress-{code}.png")),
        );

        let passive = build_passive_scene(&make_passive(lang), 2.0);
        save_png(
            &mut renderer,
            &palette,
            &passive,
            &out_dir.join(format!("win-setup-passive-{code}.png")),
        );

        let done = make_done(lang);
        let (scene, _) = build_setup_scene(&done, 2.0, None, false);
        save_png(
            &mut renderer,
            &palette,
            &scene,
            &out_dir.join(format!("win-setup-done-{code}.png")),
        );

        let err = make_error(lang);
        let (scene, _) = build_setup_scene(&err, 2.0, None, false);
        save_png(
            &mut renderer,
            &palette,
            &scene,
            &out_dir.join(format!("win-setup-error-{code}.png")),
        );

        let uninst = make_uninstall(lang);
        let (scene, _) = build_uninstall_scene(&uninst, 2.0, None, false);
        save_png(
            &mut renderer,
            &palette,
            &scene,
            &out_dir.join(format!("win-uninstall-{code}.png")),
        );
    }

    build_contact_sheet(&out_dir, &mockups_dir);
}

fn save_png(renderer: &mut Renderer, palette: &scd_paint::Palette, scene: &Scene, dest: &Path) {
    renderer.invalidate();
    let png = renderer
        .render_to_png(scene, palette, Duration::ZERO, &InteractionState::default())
        .expect("render scene");
    fs::write(dest, png).expect("write png");
    println!("wrote {}", dest.display());
}

fn make_welcome(lang: Lang) -> SetupModel {
    SetupModel {
        lang,
        version: "9.1.0".to_owned(),
        arch: "Windows x64".to_owned(),
        screen: SetupScreen::Welcome {
            install_dir: SAMPLE_DIR.to_owned(),
            desktop_shortcut: true,
            start_with_windows: true,
            required_bytes: SAMPLE_APP_BYTES,
        },
    }
}

fn make_progress(lang: Lang) -> SetupModel {
    SetupModel {
        lang,
        version: "9.1.0".to_owned(),
        arch: "Windows x64".to_owned(),
        screen: SetupScreen::Progress {
            stage_label: t(lang, "stage_webview2_check"),
            percent: 64,
            current_file: "soundcloud-desktop.exe".to_owned(),
            done_bytes: SAMPLE_DONE_BYTES,
            total_bytes: SAMPLE_APP_BYTES,
            install_dir: SAMPLE_DIR.to_owned(),
            tasks: vec![
                TaskRow {
                    label: t(lang, "task_extract"),
                    detail: t(lang, "status_done"),
                    status: TaskStatus::Done,
                },
                TaskRow {
                    label: t(lang, "task_webview2"),
                    detail: "v131.0".to_owned(),
                    status: TaskStatus::Active,
                },
                TaskRow {
                    label: t(lang, "task_shortcuts"),
                    detail: t(lang, "status_queued"),
                    status: TaskStatus::Queued,
                },
            ],
            is_update: false,
        },
    }
}

fn make_passive(lang: Lang) -> SetupModel {
    let mut m = make_progress(lang);
    if let SetupScreen::Progress {
        stage_label,
        is_update,
        ..
    } = &mut m.screen
    {
        *stage_label = t(lang, "stage_extracting");
        *is_update = true;
    }
    m
}

fn make_done(lang: Lang) -> SetupModel {
    SetupModel {
        lang,
        version: "9.1.0".to_owned(),
        arch: "Windows x64".to_owned(),
        screen: SetupScreen::Done {
            install_dir: SAMPLE_DIR.to_owned(),
            desktop_shortcut: true,
            start_with_windows: true,
            elapsed_secs: 3.8,
        },
    }
}

fn make_error(lang: Lang) -> SetupModel {
    SetupModel {
        lang,
        version: "9.1.0".to_owned(),
        arch: "Windows x64".to_owned(),
        screen: SetupScreen::Error {
            title: t(lang, "error_webview2_title"),
            subtitle: t(lang, "error_webview2_sub"),
            detail: "images.scnative.dev: DNS lookup failed; go.microsoft.com: network unreachable"
                .to_owned(),
            show_guide: true,
        },
    }
}

fn make_uninstall(lang: Lang) -> UninstallModel {
    UninstallModel {
        lang,
        version: "9.1.0".to_owned(),
        screen: UninstallScreen::Confirm {
            install_dir: SAMPLE_DIR.to_owned(),
            app_bytes: SAMPLE_APP_BYTES,
            data_bytes: SAMPLE_DATA_BYTES,
            keep_data: true,
        },
    }
}

fn build_contact_sheet(out_dir: &Path, mockups_dir: &Path) {
    let rows = [
        (
            "win-setup-welcome.png",
            "win-setup-welcome-en.png",
            "win-setup-welcome-ru.png",
        ),
        (
            "win-setup-progress.png",
            "win-setup-progress-en.png",
            "win-setup-progress-ru.png",
        ),
        (
            "win-setup-done.png",
            "win-setup-done-en.png",
            "win-setup-done-ru.png",
        ),
        (
            "win-uninstall.png",
            "win-uninstall-en.png",
            "win-uninstall-ru.png",
        ),
    ];
    let cell_w = 640u32;
    let cell_h = 400u32;
    let gap = 24u32;
    let pad = 24u32;
    let sheet_w = pad * 2 + cell_w * 3 + gap * 2;
    let sheet_h = pad * 2 + cell_h * rows.len() as u32 + gap * (rows.len() as u32 - 1);
    let mut sheet: RgbaImage = ImageBuffer::from_pixel(sheet_w, sheet_h, Rgba([18, 19, 26, 255]));

    for (r, (mock, en, ru)) in rows.iter().enumerate() {
        let y = pad + r as u32 * (cell_h + gap);
        let cols = [mockups_dir.join(mock), out_dir.join(en), out_dir.join(ru)];
        for (c, path) in cols.iter().enumerate() {
            if let Ok(img) = image::open(path) {
                let rgba = img.to_rgba8();
                let resized = fit_in_cell(&rgba, cell_w, cell_h);
                let x = pad + c as u32 * (cell_w + gap);
                let ox = x + (cell_w.saturating_sub(resized.width())) / 2;
                let oy = y + (cell_h.saturating_sub(resized.height())) / 2;
                imageops::overlay(&mut sheet, &resized, i64::from(ox), i64::from(oy));
            }
        }
    }

    let dest = out_dir.join("win-setup-contact-sheet.png");
    sheet.save(&dest).expect("save contact sheet");
    println!("wrote {}", dest.display());
}

fn fit_in_cell(img: &RgbaImage, max_w: u32, max_h: u32) -> RgbaImage {
    let scale = (max_w as f32 / img.width() as f32).min(max_h as f32 / img.height() as f32);
    let nw = ((img.width() as f32 * scale).round() as u32).max(1);
    let nh = ((img.height() as f32 * scale).round() as u32).max(1);
    imageops::resize(img, nw, nh, imageops::FilterType::Lanczos3)
}
