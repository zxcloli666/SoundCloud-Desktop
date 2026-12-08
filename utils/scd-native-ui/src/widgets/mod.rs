mod button;
mod progress;
mod row;
mod seek;
mod segmented;

use scd_paint::{
    Color, FontWeight, ImageFit, Layer, LayerId, LayerKind, Rect, Scene, TextAlign, TextLayer,
    TextOverflow,
};

use crate::focus::push_focus_ring;
use crate::icons::UiIcon;
use crate::theme::ThemeTokens;

pub use button::{
    IconButtonSpec, PillButtonSpec, RoundPlaySpec, XsButtonSpec, badge, icon_button, pill_button,
    round_play_button, xs_icon_button,
};
pub use progress::{MetricAction, MetricRowSpec, ProgressTone, metric_row, progress_bar};
pub use row::{ChipAction, ChipRowSpec, MenuRowSpec, chip_row, menu_row, separator};
pub use seek::{SeekBarSpec, seek_bar, seek_ratio_from_x};
pub use segmented::{SegmentItem, segmented_control, segmented_total_width};

pub struct WidgetCtx<'a> {
    pub scene: &'a mut Scene,
    pub tokens: &'a ThemeTokens,
    pub focused: Option<&'a LayerId>,
    pub focus_visible: bool,
}

impl<'a> WidgetCtx<'a> {
    pub fn new(
        scene: &'a mut Scene,
        tokens: &'a ThemeTokens,
        focused: Option<&'a LayerId>,
        focus_visible: bool,
    ) -> Self {
        Self {
            scene,
            tokens,
            focused,
            focus_visible,
        }
    }

    pub fn is_focused(&self, id: &str) -> bool {
        self.focus_visible && self.focused.is_some_and(|f| f.as_str() == id)
    }

    pub fn maybe_focus_ring(&mut self, id: &str, rect: Rect, radius: f32) {
        if self.is_focused(id) {
            push_focus_ring(self.scene, id, rect, radius, self.tokens);
        }
    }
}

pub fn icon_layer(id: impl Into<LayerId>, rect: Rect, icon: UiIcon, tint: Color) -> Layer {
    Layer::new(
        id,
        LayerKind::Svg {
            rect,
            key: icon.key().to_owned(),
            tint: Some(tint.into()),
            fit: ImageFit::Contain,
        },
    )
}

#[allow(clippy::too_many_arguments)]
pub fn text_layer(
    id: impl Into<LayerId>,
    text: impl Into<String>,
    rect: Rect,
    size: f32,
    weight: FontWeight,
    color: Color,
    align: TextAlign,
    tokens: &ThemeTokens,
) -> Layer {
    let mut t = TextLayer::new(text, rect, size, color);
    t.font = tokens.font.clone();
    t.weight = weight;
    t.align = align;
    t.line_height = Some(rect.height.max(size));
    t.max_lines = Some(1);
    t.overflow = TextOverflow::Ellipsis;
    Layer::new(id, LayerKind::Text(t))
}
