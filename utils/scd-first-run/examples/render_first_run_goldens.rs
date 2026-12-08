use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use image::{Rgba, RgbaImage, imageops};
use sc_i18n::Lang;
use scd_first_run::i18n::t;
use scd_first_run::icons::register_first_run_assets;
use scd_first_run::mac_detect::MoveOrigin;
use scd_first_run::ui::appimage_scene::build_appimage_scene;
use scd_first_run::ui::mac_scene::build_mac_move_scene;
use scd_first_run::ui::{
    AppImageDialogModel, AppImageDialogScreen, MoveDialogModel, MoveDialogScreen,
};
use scd_native_ui::dialog::modal_dialog_palette;
use scd_paint::{InteractionState, Renderer};

fn main() {
    let mut args = std::env::args().skip(1);
    let out_dir = args
        .next()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(".desktop-rewrite/shots/setup-ui"));
    let mockups_dir = args
        .next()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(".desktop-rewrite/mockups/native"));
    fs::create_dir_all(&out_dir).expect("create shots dir");

    let mut renderer = Renderer::new();
    register_first_run_assets(renderer.cache());
    let palette = modal_dialog_palette();

    for (lang, suffix) in [(Lang::En, "en"), (Lang::Ru, "ru")] {
        let prompt = MoveDialogModel {
            lang,
            screen: MoveDialogScreen::Prompt {
                origin_label: MoveOrigin::Downloads.pill_label(lang),
                needs_admin: false,
                dont_ask_again: false,
            },
        };
        let (scene, _) = build_mac_move_scene(&prompt, 2.0, None, false);
        write_png(
            &mut renderer,
            &scene,
            &palette,
            &out_dir.join(format!("mac-move-dialog-{suffix}.png")),
        );

        let err = MoveDialogModel {
            lang,
            screen: MoveDialogScreen::Error {
                detail: t(lang, "mac_error_admin_cancelled"),
                dont_ask_again: false,
            },
        };
        let (err_scene, _) = build_mac_move_scene(&err, 2.0, None, false);
        write_png(
            &mut renderer,
            &err_scene,
            &palette,
            &out_dir.join(format!("mac-move-error-{suffix}.png")),
        );

        let appimg = AppImageDialogModel {
            lang,
            display_desktop_path: "~/.local/share/applications/soundcloud-desktop.desktop"
                .to_owned(),
            screen: AppImageDialogScreen::Prompt,
        };
        let (ai_scene, _) = build_appimage_scene(&appimg, 2.0, None, false);
        write_png(
            &mut renderer,
            &ai_scene,
            &palette,
            &out_dir.join(format!("appimage-dialog-{suffix}.png")),
        );
    }

    compose_combined_contact_sheet(&out_dir, &mockups_dir);
}

fn write_png(
    renderer: &mut Renderer,
    scene: &scd_paint::Scene,
    palette: &scd_paint::Palette,
    path: &Path,
) {
    let bytes = renderer
        .render_to_png(scene, palette, Duration::ZERO, &InteractionState::default())
        .expect("render png");
    fs::write(path, bytes).expect("write png");
    println!("wrote {}", path.display());
}

fn compose_combined_contact_sheet(out_dir: &Path, mockups_dir: &Path) {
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
        (
            "mac-move-dialog.png",
            "mac-move-dialog-en.png",
            "mac-move-dialog-ru.png",
        ),
        (
            "appimage-dialog.png",
            "appimage-dialog-en.png",
            "appimage-dialog-ru.png",
        ),
    ];

    let mut present = Vec::new();
    for (mock, en, ru) in rows {
        let p_mock = mockups_dir.join(mock);
        let p_en = out_dir.join(en);
        let p_ru = out_dir.join(ru);
        if p_mock.is_file() && p_en.is_file() && p_ru.is_file() {
            present.push((p_mock, p_en, p_ru));
        }
    }
    if present.is_empty() {
        return;
    }

    let cell_w: u32 = 640;
    let cell_h: u32 = 400;
    let pad: u32 = 24;
    let total_w = cell_w * 3 + pad * 4;
    let total_h = cell_h * (present.len() as u32) + pad * (present.len() as u32 + 1);
    let mut sheet = RgbaImage::from_pixel(total_w, total_h, Rgba([16, 17, 22, 255]));

    for (row_idx, (p_mock, p_en, p_ru)) in present.iter().enumerate() {
        let y = pad + (row_idx as u32) * (cell_h + pad);
        for (col_idx, path) in [p_mock, p_en, p_ru].iter().enumerate() {
            let x = pad + (col_idx as u32) * (cell_w + pad);
            if let Ok(img) = image::open(path) {
                let rgba = img.to_rgba8();
                let scaled = fit_into(&rgba, cell_w, cell_h);
                let ox = x + (cell_w.saturating_sub(scaled.width())) / 2;
                let oy = y + (cell_h.saturating_sub(scaled.height())) / 2;
                imageops::overlay(&mut sheet, &scaled, i64::from(ox), i64::from(oy));
            }
        }
    }

    let sheet_path = out_dir.join("setup-ui-contact-sheet.png");
    sheet
        .save(&sheet_path)
        .expect("save combined contact sheet");
    println!("wrote {}", sheet_path.display());
}

fn fit_into(img: &RgbaImage, max_w: u32, max_h: u32) -> RgbaImage {
    let rw = f64::from(max_w) / f64::from(img.width().max(1));
    let rh = f64::from(max_h) / f64::from(img.height().max(1));
    let ratio = rw.min(rh).min(1.0);
    let nw = ((f64::from(img.width()) * ratio).round() as u32).max(1);
    let nh = ((f64::from(img.height()) * ratio).round() as u32).max(1);
    if nw == img.width() && nh == img.height() {
        return img.clone();
    }
    imageops::resize(img, nw, nh, imageops::FilterType::Lanczos3)
}
