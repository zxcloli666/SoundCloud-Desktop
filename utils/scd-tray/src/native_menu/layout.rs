use scd_native_ui::{FocusGroup, ThemeTokens, WidgetCtx};
use scd_paint::{
    Border, Color, CornerRadii, GradientStop, Layer, LayerId, LayerKind, LinearGradient, Paint,
    Point, Rect, Scene,
};

use crate::menu_placement::TRAY_MENU_WIDTH_MACOS;
use crate::native_menu::actions::{MenuStar, NativeMenuModel};
use crate::native_menu::activity::draw_activity_section;
use crate::native_menu::empty_card::EMPTY_CARD_HEIGHT;
use crate::native_menu::header::draw_header;
use crate::native_menu::now_playing::{NP_CARD_HEIGHT, NowPlayingRender, draw_now_playing};
use crate::native_menu::sections::{
    CHIP_HEIGHT, METRIC_HEIGHT, QUALITY_HEIGHT, ROW_HEIGHT, SEP_HEIGHT, STAR_FREE_HEIGHT,
    draw_actions_section, draw_star_and_quality,
};

pub(crate) const TOP_PAD: f32 = 8.0;
const HEADER_HEIGHT: f32 = 42.0;

#[derive(Debug, Clone)]
pub struct MenuBuildOptions<'a> {
    pub width: f32,
    pub scale: f32,
    pub shell_radius: f32,
    pub app_icon_key: Option<&'a str>,
    pub app_icon_is_svg: bool,
    pub cover_key: Option<&'a str>,
    pub cover_is_svg: bool,
    pub focused: Option<&'a LayerId>,
    pub focus_visible: bool,
    pub hover_mini_demo: bool,
}

impl Default for MenuBuildOptions<'_> {
    fn default() -> Self {
        Self {
            width: TRAY_MENU_WIDTH_MACOS as f32,
            scale: 2.0,
            shell_radius: 16.0,
            app_icon_key: None,
            app_icon_is_svg: false,
            cover_key: None,
            cover_is_svg: false,
            focused: None,
            focus_visible: false,
            hover_mini_demo: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct MenuGeometry {
    pub width: f32,
    pub height: f32,
    pub seek_rail: Option<Rect>,
    pub focus_groups: Vec<FocusGroup>,
}

pub fn measure_menu_height(model: &NativeMenuModel) -> f32 {
    let mut y = TOP_PAD + HEADER_HEIGHT + 4.0;
    if !model.logged_in || model.now_playing.is_none() {
        y += EMPTY_CARD_HEIGHT + 6.0;
    } else {
        y += NP_CARD_HEIGHT + 6.0;
    }
    if model.has_activity_section() {
        y += SEP_HEIGHT;
        y += (model.activities.len() as f32) * (METRIC_HEIGHT + 2.0);
        if model.room.is_some() {
            y += CHIP_HEIGHT + 2.0;
        }
        if model.sleep.is_some() {
            y += CHIP_HEIGHT + 2.0;
        }
    }
    if model.logged_in {
        y += SEP_HEIGHT;
        y += match model.star {
            MenuStar::Active { .. } => METRIC_HEIGHT + 2.0,
            MenuStar::Expired | MenuStar::Free { .. } => STAR_FREE_HEIGHT + 2.0,
        };
        y += QUALITY_HEIGHT;
    }
    y += SEP_HEIGHT
        + (ROW_HEIGHT + 2.0) * if model.disable_mini_player { 1.0 } else { 2.0 }
        + SEP_HEIGHT
        + ROW_HEIGHT
        + 8.0;
    y.ceil()
}

pub fn menu_focus_groups(model: &NativeMenuModel) -> Vec<FocusGroup> {
    let mut groups = vec![FocusGroup::Row(vec![
        LayerId::from("hdr-brand"),
        LayerId::from("hdr-action"),
    ])];
    if !model.logged_in {
        groups.push(FocusGroup::Single(LayerId::from("np-sign-in")));
    } else if let Some(np) = &model.now_playing {
        if !np.is_local {
            groups.push(FocusGroup::Single(LayerId::from("np-like")));
        }
        if np.duration_sec > 0.0 {
            groups.push(FocusGroup::Single(LayerId::from("np-seek-hit")));
        }
        groups.push(FocusGroup::Row(vec![
            LayerId::from("np-prev"),
            LayerId::from("np-toggle"),
            LayerId::from("np-next"),
        ]));
    } else {
        groups.push(FocusGroup::Single(LayerId::from("np-my-wave")));
    }

    if model.has_activity_section() {
        for (idx, item) in model.activities.iter().enumerate() {
            let mut row = Vec::new();
            if item.clickable {
                row.push(LayerId::from(format!("act-{idx}")));
            }
            if item.can_retry {
                row.push(LayerId::from(format!("act-retry-{idx}")));
            } else if item.can_cancel {
                row.push(LayerId::from(format!("act-cancel-{idx}")));
            }
            if row.len() == 1 {
                groups.push(FocusGroup::Single(row.remove(0)));
            } else if !row.is_empty() {
                groups.push(FocusGroup::Row(row));
            }
        }
        if model.room.is_some() {
            groups.push(FocusGroup::Row(vec![
                LayerId::from("act-room"),
                LayerId::from("act-room-leave"),
            ]));
        }
        if model.sleep.is_some() {
            groups.push(FocusGroup::Single(LayerId::from("act-sleep-cancel")));
        }
    }

    if model.logged_in {
        groups.push(FocusGroup::Single(LayerId::from("star-open")));
        let mut q = vec![
            LayerId::from("q-auto"),
            LayerId::from("q-sq"),
            LayerId::from("q-hq"),
        ];
        if model.uq_allowed {
            q.push(LayerId::from("q-uq"));
        }
        groups.push(FocusGroup::Row(q));
    }

    if !model.disable_mini_player {
        groups.push(FocusGroup::Single(LayerId::from("act-mini")));
    }
    groups.push(FocusGroup::Single(LayerId::from("act-settings")));
    groups.push(FocusGroup::Single(LayerId::from("act-quit")));
    groups
}

pub fn build_menu_scene(
    model: &NativeMenuModel,
    tokens: &ThemeTokens,
    opts: &MenuBuildOptions<'_>,
) -> (Scene, MenuGeometry) {
    let width = opts.width;
    let height = measure_menu_height(model);
    let mut scene = Scene::new(width, height, opts.scale);

    scene.layers.push(Layer::new(
        "tm-shell",
        LayerKind::RoundedRect {
            rect: Rect::new(0.0, 0.0, width, height),
            radii: CornerRadii::uniform(opts.shell_radius),
            fill: Paint::Solid(tokens.shell_bg.into()),
            border: Some(Border::solid(1.0, tokens.shell_rim)),
        },
    ));
    scene.layers.push(Layer::new(
        "tm-sheen",
        LayerKind::Rect {
            rect: Rect::new(14.0, 0.5, width - 28.0, 1.0),
            fill: Paint::LinearGradient(LinearGradient {
                start: Point::new(0.0, 0.5),
                end: Point::new(1.0, 0.5),
                stops: vec![
                    GradientStop::new(0.0, Color::TRANSPARENT),
                    GradientStop::new(0.5, tokens.shell_sheen),
                    GradientStop::new(1.0, Color::TRANSPARENT),
                ],
            }),
            border: None,
        },
    ));

    let mut ctx = WidgetCtx::new(&mut scene, tokens, opts.focused, opts.focus_visible);
    draw_header(&mut ctx, model, width, opts);

    let (y, seek_rail) = draw_now_playing(
        &mut ctx,
        model,
        NowPlayingRender {
            width,
            y: TOP_PAD + HEADER_HEIGHT + 4.0,
            scale: opts.scale,
            cover_image_key: opts.cover_key,
            cover_is_svg: opts.cover_is_svg,
        },
    );
    let y = draw_activity_section(&mut ctx, model, width, y);
    let y = draw_star_and_quality(&mut ctx, model, width, y);
    let _end = draw_actions_section(&mut ctx, model, width, y, opts.hover_mini_demo);

    let geom = MenuGeometry {
        width,
        height,
        seek_rail,
        focus_groups: menu_focus_groups(model),
    };
    (scene, geom)
}
