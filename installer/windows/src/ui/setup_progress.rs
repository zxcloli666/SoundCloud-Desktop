use std::path::Path;

use sc_i18n::Lang;
use scd_native_ui::dialog::theme::{
    ACCENT_HI, CARD_BG, CARD_BORDER, OK, TEXT_BRIGHT, TEXT_FAINT, TEXT_MID, TEXT_MUTED,
    TEXT_PRIMARY, TEXT_STRONG, TEXT_SUBTLE, button_width,
};
use scd_native_ui::dialog::{
    ButtonTone, DialogButtonSpec, push_button, push_footer_with_width, push_progress_bar, svg_icon,
    text_mono, text_sans,
};
use scd_paint::{
    Border, Color, CornerRadii, FontWeight, Layer, LayerKind, Paint, Rect, Scene, TextAlign,
};

use crate::i18n::{format_mb_progress, t};
use crate::icons::SetupIcon;
use crate::ui::{TaskRow, TaskStatus};

#[allow(clippy::too_many_arguments)]
pub fn draw_setup_progress(
    scene: &mut Scene,
    lang: Lang,
    stage_label: &str,
    percent: u8,
    current_file: &str,
    done_bytes: u64,
    total_bytes: u64,
    install_dir: &str,
    tasks: &[TaskRow],
    is_update: bool,
) {
    let heading = if is_update {
        t(lang, "updating_title")
    } else {
        t(lang, "installing_title")
    };
    scene.layers.push(text_sans(
        "prog-h1",
        &heading,
        Rect::new(250.0, 62.0, 364.0, 26.0),
        20.0,
        FontWeight::BOLD,
        TEXT_BRIGHT,
        TextAlign::Left,
    ));
    scene.layers.push(text_sans(
        "prog-sub",
        t(lang, "installing_sub"),
        Rect::new(250.0, 91.0, 364.0, 18.0),
        12.5,
        FontWeight::NORMAL,
        TEXT_MUTED,
        TextAlign::Left,
    ));
    scene.layers.push(Layer::new(
        "prog-card",
        LayerKind::RoundedRect {
            rect: Rect::new(250.0, 124.0, 364.0, 86.0),
            radii: CornerRadii::uniform(10.0),
            fill: Paint::Solid(CARD_BG.into()),
            border: Some(Border::solid(1.0, CARD_BORDER)),
        },
    ));
    scene.layers.push(text_sans(
        "prog-stage",
        stage_label,
        Rect::new(264.0, 137.0, 280.0, 18.0),
        13.0,
        FontWeight::SEMIBOLD,
        TEXT_STRONG,
        TextAlign::Left,
    ));
    scene.layers.push(text_mono(
        "prog-pct",
        format!("{}%", percent.min(100)),
        Rect::new(544.0, 136.0, 56.0, 20.0),
        15.0,
        FontWeight::BOLD,
        ACCENT_HI,
        TextAlign::Right,
    ));
    push_progress_bar(
        scene,
        "prog-bar",
        Rect::new(264.0, 165.0, 336.0, 6.0),
        "prog-bar",
        percent,
        false,
    );
    scene.layers.push(text_mono(
        "prog-file",
        current_file,
        Rect::new(264.0, 182.0, 210.0, 15.0),
        10.5,
        FontWeight::NORMAL,
        TEXT_SUBTLE,
        TextAlign::Left,
    ));
    let bytes_lbl = if total_bytes > 0 {
        format_mb_progress(done_bytes, total_bytes)
    } else {
        String::new()
    };
    scene.layers.push(text_mono(
        "prog-bytes",
        &bytes_lbl,
        Rect::new(476.0, 182.0, 124.0, 15.0),
        10.5,
        FontWeight::NORMAL,
        TEXT_SUBTLE,
        TextAlign::Right,
    ));

    let mut y = 228.0;
    for (idx, task) in tasks.iter().take(3).enumerate() {
        draw_task_row(scene, idx, task, y);
        y += 26.0;
    }

    let cancel_lbl = t(lang, "cancel");
    let cancel_w = button_width(&cancel_lbl, false, 76.0);
    push_footer_with_width(
        scene,
        250.0,
        332.0,
        364.0,
        &crate::compact_display_path(Path::new(install_dir)),
        (364.0 - cancel_w - 14.0).max(168.0),
    );
    push_button(
        scene,
        DialogButtonSpec {
            id: "btn-cancel-dim",
            rect: Rect::new(614.0 - cancel_w, 344.0, cancel_w, 34.0),
            radius: 8.0,
            label: &cancel_lbl,
            icon_key: None,
            tone: ButtonTone::GhostDim,
        },
        None,
        false,
    );
}

fn draw_task_row(scene: &mut Scene, idx: usize, task: &TaskRow, y: f32) {
    let mark_rect = Rect::new(250.0, y + 1.0, 16.0, 16.0);
    let (lbl_color, lbl_weight) = match task.status {
        TaskStatus::Done => {
            scene.layers.push(Layer::new(
                format!("task-mk-{idx}"),
                LayerKind::Ellipse {
                    rect: mark_rect,
                    fill: Paint::Solid(Color::rgba(48, 209, 88, 51).into()),
                    border: None,
                },
            ));
            scene.layers.push(svg_icon(
                format!("task-ic-{idx}"),
                Rect::new(mark_rect.x + 3.0, mark_rect.y + 3.0, 10.0, 10.0),
                SetupIcon::Check.key(),
                OK,
            ));
            (TEXT_MID, FontWeight::NORMAL)
        }
        TaskStatus::Active => {
            scene.layers.push(Layer::new(
                format!("task-mk-{idx}"),
                LayerKind::Ellipse {
                    rect: mark_rect,
                    fill: Paint::Solid(Color::rgba(255, 85, 0, 56).into()),
                    border: None,
                },
            ));
            scene.layers.push(svg_icon(
                format!("task-ic-{idx}"),
                Rect::new(mark_rect.x + 3.0, mark_rect.y + 3.0, 10.0, 10.0),
                SetupIcon::Spinner.key(),
                ACCENT_HI,
            ));
            (TEXT_PRIMARY, FontWeight::SEMIBOLD)
        }
        TaskStatus::Queued => {
            scene.layers.push(Layer::new(
                format!("task-mk-{idx}"),
                LayerKind::Ellipse {
                    rect: mark_rect,
                    fill: Paint::None,
                    border: Some(Border::solid(1.5, Color::rgba(255, 255, 255, 46))),
                },
            ));
            (TEXT_FAINT, FontWeight::NORMAL)
        }
    };
    scene.layers.push(text_sans(
        format!("task-lbl-{idx}"),
        &task.label,
        Rect::new(274.0, y, 256.0, 18.0),
        12.0,
        lbl_weight,
        lbl_color,
        TextAlign::Left,
    ));
    scene.layers.push(text_mono(
        format!("task-det-{idx}"),
        &task.detail,
        Rect::new(530.0, y, 84.0, 18.0),
        10.5,
        FontWeight::NORMAL,
        TEXT_FAINT,
        TextAlign::Right,
    ));
}
