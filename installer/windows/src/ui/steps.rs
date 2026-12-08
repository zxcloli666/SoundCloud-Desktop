use scd_native_ui::dialog::theme::{
    ACCENT_HI, DANGER_TEXT, OK, TEXT_FAINT, TEXT_LABEL, TEXT_PRIMARY,
};
use scd_native_ui::dialog::{svg_icon, text_mono, text_sans};
use scd_paint::{
    Border, Color, FontWeight, Layer, LayerKind, Paint, Rect, Scene, Shadow, TextAlign,
};

use crate::icons::SetupIcon;
use crate::ui::WIN_HEIGHT;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepState {
    Pending,
    Active,
    Done,
    DoneHighlight,
}

pub struct StepSpec {
    pub num: &'static str,
    pub label: String,
    pub state: StepState,
}

pub fn push_steps(scene: &mut Scene, steps: &[StepSpec], danger: bool) {
    let total_h = steps.len() as f32 * 18.0 + (steps.len().saturating_sub(1)) as f32 * 10.0;
    let mut y = WIN_HEIGHT - 22.0 - total_h;
    for (idx, step) in steps.iter().enumerate() {
        let dot_rect = Rect::new(22.0, y, 18.0, 18.0);
        let (bg, border, fg, text_c, weight, glow) = step_palette(step.state, danger);
        let mut dot = Layer::new(
            format!("step-dot-{idx}"),
            LayerKind::Ellipse {
                rect: dot_rect,
                fill: Paint::Solid(bg.into()),
                border: Some(Border::solid(1.5, border)),
            },
        );
        if let Some(sh) = glow {
            dot.style.shadows.push(sh);
        }
        scene.layers.push(dot);

        if matches!(step.state, StepState::Done | StepState::DoneHighlight) {
            scene.layers.push(svg_icon(
                format!("step-chk-{idx}"),
                Rect::new(dot_rect.x + 4.0, dot_rect.y + 4.0, 10.0, 10.0),
                SetupIcon::Check.key(),
                fg,
            ));
        } else {
            scene.layers.push(text_mono(
                format!("step-num-{idx}"),
                step.num,
                dot_rect,
                9.5,
                FontWeight::BOLD,
                fg,
                TextAlign::Center,
            ));
        }
        scene.layers.push(text_sans(
            format!("step-lbl-{idx}"),
            &step.label,
            Rect::new(dot_rect.right() + 9.0, y, 152.0, 18.0),
            12.0,
            weight,
            text_c,
            TextAlign::Left,
        ));
        y += 28.0;
    }
}

fn step_palette(
    state: StepState,
    danger: bool,
) -> (Color, Color, Color, Color, FontWeight, Option<Shadow>) {
    match state {
        StepState::Pending => (
            Color::rgba(255, 255, 255, 10),
            Color::rgba(255, 255, 255, 46),
            TEXT_FAINT,
            TEXT_FAINT,
            FontWeight::MEDIUM,
            None,
        ),
        StepState::Active if danger => (
            Color::rgba(255, 92, 92, 46),
            Color::rgba(255, 92, 92, 179),
            DANGER_TEXT,
            TEXT_PRIMARY,
            FontWeight::SEMIBOLD,
            None,
        ),
        StepState::Active => (
            Color::rgba(255, 85, 0, 56),
            ACCENT_HI,
            ACCENT_HI,
            TEXT_PRIMARY,
            FontWeight::SEMIBOLD,
            None,
        ),
        StepState::Done => (
            Color::rgba(48, 209, 88, 51),
            Color::rgba(48, 209, 88, 166),
            OK,
            TEXT_LABEL,
            FontWeight::MEDIUM,
            None,
        ),
        StepState::DoneHighlight => (
            Color::rgba(48, 209, 88, 61),
            Color::rgba(48, 209, 88, 217),
            OK,
            TEXT_PRIMARY,
            FontWeight::SEMIBOLD,
            Some(Shadow::new(
                0.0,
                0.0,
                10.0,
                0.0,
                Color::rgba(48, 209, 88, 90),
            )),
        ),
    }
}
