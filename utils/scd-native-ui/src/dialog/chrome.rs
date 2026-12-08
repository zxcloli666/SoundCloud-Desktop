use scd_paint::{
    AccessibilityInfo, AccessibilityRole, Border, ClipShape, Color, CornerRadii, FontFamily,
    FontWeight, GradientStop, Layer, LayerId, LayerKind, LinearGradient, Paint, Point,
    RadialGradient, Rect, Scene, StateOverride, TextAlign, TextLayer,
};

use crate::dialog::text::{maybe_focus, svg_icon, text_mono};
use crate::dialog::theme::{
    DIVIDER, PILL_BG, SHELL_BOT, SHELL_RIM, SHELL_TOP, TEXT_BODY, TEXT_FAINT, TEXT_LABEL,
    TEXT_MUTED,
};

pub fn push_window_base(scene: &mut Scene, width: f32, height: f32, radius: f32) {
    scene.layers.push(Layer::new(
        "shell-bg",
        LayerKind::RoundedRect {
            rect: Rect::new(0.0, 0.0, width, height),
            radii: CornerRadii::uniform(radius),
            fill: Paint::LinearGradient(LinearGradient {
                start: Point::new(0.0, 0.0),
                end: Point::new(1.0, 1.0),
                stops: vec![
                    GradientStop::new(0.0, SHELL_TOP),
                    GradientStop::new(1.0, SHELL_BOT),
                ],
            }),
            border: None,
        },
    ));
}

pub fn push_shell_backdrop(
    scene: &mut Scene,
    width: f32,
    height: f32,
    radius: f32,
    top_color: Color,
    bot_color: Color,
    glow_rect: Rect,
) {
    let rect = Rect::new(0.0, 0.0, width, height);
    let radii = CornerRadii::uniform(radius);
    let bg = Layer::new(
        "dlg-bg",
        LayerKind::RoundedRect {
            rect,
            radii,
            fill: Paint::LinearGradient(LinearGradient {
                start: Point::new(0.5, 0.0),
                end: Point::new(0.5, 1.0),
                stops: vec![
                    GradientStop::new(0.0, top_color),
                    GradientStop::new(1.0, bot_color),
                ],
            }),
            border: None,
        },
    );
    let glow = Layer::new(
        "dlg-glow",
        LayerKind::Ellipse {
            rect: glow_rect,
            fill: Paint::RadialGradient(RadialGradient {
                center: Point::new(0.5, 0.5),
                radius: 0.5,
                focal: None,
                stops: vec![
                    GradientStop::new(0.0, Color::rgba(255, 85, 0, 74)),
                    GradientStop::new(0.55, Color::rgba(255, 85, 0, 22)),
                    GradientStop::new(1.0, Color::TRANSPARENT),
                ],
            }),
            border: None,
        },
    );
    let mut group = Layer::new(
        "dlg-backdrop-group",
        LayerKind::Group {
            bounds: Some(rect),
            children: vec![bg, glow],
        },
    );
    group.style.clip = Some(ClipShape::RoundedRect { rect, radii });
    scene.layers.push(group);
}

pub fn push_window_rim(
    scene: &mut Scene,
    width: f32,
    height: f32,
    radius: f32,
    sheen_inset: f32,
    sheen_color: Color,
) {
    scene.layers.push(Layer::new(
        "shell-top-sheen",
        LayerKind::Rect {
            rect: Rect::new(sheen_inset, 0.0, width - sheen_inset * 2.0, 1.0),
            fill: Paint::LinearGradient(LinearGradient {
                start: Point::new(0.0, 0.5),
                end: Point::new(1.0, 0.5),
                stops: vec![
                    GradientStop::new(0.0, Color::TRANSPARENT),
                    GradientStop::new(0.5, sheen_color),
                    GradientStop::new(1.0, Color::TRANSPARENT),
                ],
            }),
            border: None,
        },
    ));
    scene.layers.push(Layer::new(
        "shell-rim",
        LayerKind::RoundedRect {
            rect: Rect::new(0.5, 0.5, width - 1.0, height - 1.0),
            radii: CornerRadii::uniform(radius),
            fill: Paint::None,
            border: Some(Border::solid(1.0, SHELL_RIM)),
        },
    ));
}

#[allow(clippy::too_many_arguments)]
pub fn push_window_chrome(
    scene: &mut Scene,
    min_rect: Rect,
    close_rect: Rect,
    min_icon_key: &str,
    close_icon_key: &str,
    min_label: &str,
    close_label: &str,
    focused: Option<&LayerId>,
    show_focus: bool,
) {
    push_chrome_btn(
        scene,
        "chrome-min",
        min_rect,
        min_icon_key,
        min_label,
        Color::rgba(255, 255, 255, 22),
        focused,
        show_focus,
    );
    push_chrome_btn(
        scene,
        "chrome-close",
        close_rect,
        close_icon_key,
        close_label,
        Color::rgba(239, 68, 68, 72),
        focused,
        show_focus,
    );
}

#[allow(clippy::too_many_arguments)]
fn push_chrome_btn(
    scene: &mut Scene,
    id: &str,
    rect: Rect,
    icon_key: &str,
    label: &str,
    hover: Color,
    focused: Option<&LayerId>,
    show_focus: bool,
) {
    let mut btn = Layer::new(
        id,
        LayerKind::RoundedRect {
            rect,
            radii: CornerRadii::uniform(6.0),
            fill: Paint::None,
            border: None,
        },
    )
    .with_interactive(AccessibilityInfo::new(AccessibilityRole::Button, label));
    btn.hover_style = Some(StateOverride {
        fill: Some(Paint::Solid(hover.into())),
        ..StateOverride::default()
    });
    scene.layers.push(btn);
    scene.layers.push(svg_icon(
        format!("{id}-ic"),
        Rect::new(rect.x + 10.0, rect.y + 6.0, 12.0, 12.0),
        icon_key,
        TEXT_MUTED,
    ));
    maybe_focus(scene, id, rect, 6.0, focused, show_focus);
}

pub fn push_close_button(
    scene: &mut Scene,
    id: &str,
    rect: Rect,
    close_icon_key: &str,
    a11y_label: &str,
    focused: Option<&LayerId>,
    show_focus: bool,
) {
    let mut btn = Layer::new(
        id,
        LayerKind::RoundedRect {
            rect,
            radii: CornerRadii::uniform(6.0),
            fill: Paint::None,
            border: None,
        },
    )
    .with_interactive(AccessibilityInfo::new(
        AccessibilityRole::Button,
        a11y_label,
    ));
    btn.hover_style = Some(StateOverride {
        fill: Some(Paint::Solid(Color::rgba(255, 255, 255, 20).into())),
        ..StateOverride::default()
    });
    scene.layers.push(btn);
    scene.layers.push(svg_icon(
        format!("{id}-ic"),
        Rect::new(rect.x + 6.0, rect.y + 6.0, 12.0, 12.0),
        close_icon_key,
        Color::rgba(255, 255, 255, 114),
    ));
    maybe_focus(scene, id, rect, 6.0, focused, show_focus);
}

pub fn push_footer_with_width(
    scene: &mut Scene,
    x: f32,
    sep_y: f32,
    sep_width: f32,
    meta: &str,
    meta_width: f32,
) {
    scene.layers.push(Layer::new(
        "footer-sep",
        LayerKind::Rect {
            rect: Rect::new(x, sep_y, sep_width, 1.0),
            fill: Paint::Solid(DIVIDER.into()),
            border: None,
        },
    ));
    scene.layers.push(text_mono(
        "footer-meta",
        meta,
        Rect::new(x, sep_y + 12.0, meta_width, 34.0),
        10.5,
        FontWeight::NORMAL,
        TEXT_FAINT,
        TextAlign::Left,
    ));
}

pub fn push_field_label(scene: &mut Scene, id: &str, label: &str, x: f32, y: f32, width: f32) {
    let mut tl = TextLayer::new(
        label,
        Rect::new(x, y, width, 15.0),
        11.0,
        TEXT_BODY.with_alpha(0.54),
    );
    tl.font = FontFamily::SansSerif;
    tl.weight = FontWeight::SEMIBOLD;
    tl.letter_spacing = 0.45;
    tl.line_height = Some(15.0);
    tl.max_lines = Some(1);
    scene.layers.push(Layer::new(id, LayerKind::Text(tl)));
}

pub fn push_size_pill(scene: &mut Scene, id: &str, rect: Rect, label: &str) {
    scene.layers.push(Layer::new(
        id,
        LayerKind::RoundedRect {
            rect,
            radii: CornerRadii::uniform(5.0),
            fill: Paint::Solid(PILL_BG.into()),
            border: None,
        },
    ));
    scene.layers.push(text_mono(
        format!("{id}-txt"),
        label,
        rect,
        10.5,
        FontWeight::SEMIBOLD,
        TEXT_LABEL,
        TextAlign::Center,
    ));
}
