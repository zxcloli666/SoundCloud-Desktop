use scd_paint::{
    AccessibilityInfo, AccessibilityRole, Border, Color, CornerRadii, FontFamily, FontWeight,
    GradientStop, Layer, LayerId, LayerKind, LinearGradient, Paint, Point, Rect, Scene,
    StateOverride, TextAlign,
};

use crate::dialog::chrome::push_size_pill;
use crate::dialog::text::{maybe_focus, svg_icon, text_line, text_sans};
use crate::dialog::theme::{
    ACCENT, ACCENT_HI, CHECK_HOVER_BG, CHECK_OFF_BG, CHECK_OFF_BORDER, CHECK_ON_BG,
    CHECK_ON_BORDER, TEXT_BODY_SOFT, TEXT_MUTED, TEXT_MUTED_SOFT, TEXT_STRONG, estimate_sans_width,
};

#[allow(clippy::too_many_arguments)]
pub fn push_checkbox_row(
    scene: &mut Scene,
    id: &str,
    rect: Rect,
    title: &str,
    subtitle: Option<&str>,
    size_pill: Option<&str>,
    check_icon_key: &str,
    checked: bool,
    focused: Option<&LayerId>,
    show_focus: bool,
) {
    let mut a11y = AccessibilityInfo::new(AccessibilityRole::Checkbox, title);
    a11y.checked = Some(checked);
    let mut row = Layer::new(
        id,
        LayerKind::RoundedRect {
            rect,
            radii: CornerRadii::uniform(9.0),
            fill: Paint::Solid(if checked { CHECK_ON_BG } else { CHECK_OFF_BG }.into()),
            border: Some(Border::solid(
                1.0,
                if checked {
                    CHECK_ON_BORDER
                } else {
                    CHECK_OFF_BORDER
                },
            )),
        },
    )
    .with_interactive(a11y);
    row.hover_style = Some(StateOverride {
        fill: Some(Paint::Solid(
            if checked {
                Color::rgba(255, 85, 0, 28)
            } else {
                CHECK_HOVER_BG
            }
            .into(),
        )),
        ..StateOverride::default()
    });
    scene.layers.push(row);

    let box_rect = Rect::new(
        rect.x + 11.0,
        rect.y + (rect.height - 17.0) * 0.5,
        17.0,
        17.0,
    );
    push_check_box(
        scene,
        id,
        box_rect,
        5.0,
        11.0,
        3.0,
        check_icon_key,
        checked,
        Color::rgba(255, 255, 255, 12),
        1.2,
        Color::rgba(255, 255, 255, 56),
    );

    let mut text_right = rect.right() - 12.0;
    if let Some(pill) = size_pill {
        let pw = (pill.chars().count() as f32 * 6.5 + 14.0).clamp(48.0, 82.0);
        let pr = Rect::new(
            rect.right() - 11.0 - pw,
            rect.y + (rect.height - 20.0) * 0.5,
            pw,
            20.0,
        );
        push_size_pill(scene, &format!("{id}-size"), pr, pill);
        text_right = pr.x - 10.0;
    }

    let text_x = box_rect.right() + 10.0;
    let text_w = (text_right - text_x).max(60.0);
    if let Some(sub) = subtitle {
        scene.layers.push(text_sans(
            format!("{id}-title"),
            title,
            Rect::new(text_x, rect.y + 9.0, text_w, 17.0),
            12.5,
            FontWeight::SEMIBOLD,
            TEXT_STRONG,
            TextAlign::Left,
        ));
        scene.layers.push(text_sans(
            format!("{id}-sub"),
            sub,
            Rect::new(text_x, rect.y + 27.0, text_w, 16.0),
            11.0,
            FontWeight::NORMAL,
            TEXT_MUTED,
            TextAlign::Left,
        ));
    } else {
        scene.layers.push(text_sans(
            format!("{id}-title"),
            title,
            Rect::new(text_x, rect.y, text_w, rect.height),
            12.5,
            FontWeight::SEMIBOLD,
            TEXT_STRONG,
            TextAlign::Left,
        ));
    }
    maybe_focus(scene, id, rect, 9.0, focused, show_focus);
}

#[allow(clippy::too_many_arguments)]
pub fn push_inline_checkbox(
    scene: &mut Scene,
    id: &str,
    label: &str,
    width: f32,
    y: f32,
    check_icon_key: &str,
    checked: bool,
    focused: Option<&LayerId>,
    show_focus: bool,
) {
    let text_w = estimate_sans_width(label, 11.5).min(width - 90.0);
    let row_w = (15.0 + 7.0 + text_w + 14.0).clamp(110.0, width - 44.0);
    let rect = Rect::new((width - row_w) * 0.5, y, row_w, 24.0);
    let mut a11y = AccessibilityInfo::new(AccessibilityRole::Checkbox, label);
    a11y.checked = Some(checked);
    let mut hit = Layer::new(
        id,
        LayerKind::RoundedRect {
            rect,
            radii: CornerRadii::uniform(6.0),
            fill: Paint::None,
            border: None,
        },
    )
    .with_interactive(a11y);
    hit.hover_style = Some(StateOverride {
        fill: Some(Paint::Solid(Color::rgba(255, 255, 255, 14).into())),
        ..StateOverride::default()
    });
    scene.layers.push(hit);

    let bx = rect.x + 7.0;
    let by = rect.y + 4.5;
    push_check_box(
        scene,
        id,
        Rect::new(bx, by, 15.0, 15.0),
        4.0,
        10.0,
        2.5,
        check_icon_key,
        checked,
        Color::rgba(255, 255, 255, 14),
        1.1,
        Color::rgba(255, 255, 255, 64),
    );
    scene.layers.push(text_line(
        format!("{id}-lbl"),
        label,
        Rect::new(
            bx + 22.0,
            rect.y,
            (rect.right() - (bx + 26.0)).max(40.0),
            rect.height,
        ),
        11.5,
        FontWeight::MEDIUM,
        if checked {
            TEXT_BODY_SOFT
        } else {
            TEXT_MUTED_SOFT
        },
        FontFamily::SansSerif,
        TextAlign::Left,
    ));
    maybe_focus(scene, id, rect, 6.0, focused, show_focus);
}

#[allow(clippy::too_many_arguments)]
fn push_check_box(
    scene: &mut Scene,
    id: &str,
    rect: Rect,
    radius: f32,
    icon_size: f32,
    icon_inset: f32,
    check_icon_key: &str,
    checked: bool,
    off_bg: Color,
    border_w: f32,
    border_c: Color,
) {
    let fill = if checked {
        Paint::LinearGradient(LinearGradient {
            start: Point::new(0.5, 0.0),
            end: Point::new(0.5, 1.0),
            stops: vec![
                GradientStop::new(0.0, ACCENT_HI),
                GradientStop::new(1.0, ACCENT),
            ],
        })
    } else {
        Paint::Solid(off_bg.into())
    };
    let border = (!checked).then(|| Border::solid(border_w, border_c));
    scene.layers.push(Layer::new(
        format!("{id}-box"),
        LayerKind::RoundedRect {
            rect,
            radii: CornerRadii::uniform(radius),
            fill,
            border,
        },
    ));
    if checked {
        scene.layers.push(svg_icon(
            format!("{id}-chk"),
            Rect::new(
                rect.x + icon_inset,
                rect.y + icon_inset,
                icon_size,
                icon_size,
            ),
            check_icon_key,
            Color::WHITE,
        ));
    }
}
