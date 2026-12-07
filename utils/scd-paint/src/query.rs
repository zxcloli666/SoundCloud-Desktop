use std::time::Duration;

use tiny_skia::Transform;

use crate::geom::{Point, Rect};
use crate::scene::{AccessibilityNode, InteractionState, Layer, LayerId, LayerKind};

pub(crate) fn collect_deadline(
    layer: &Layer,
    now: Duration,
    step: Duration,
    earliest: &mut Option<Duration>,
) {
    if !layer.style.visible {
        return;
    }
    for anim in &layer.animations {
        if let Some(d) = anim.next_deadline(now, step) {
            *earliest = Some(match *earliest {
                Some(cur) => cur.min(d),
                None => d,
            });
        }
    }
    if let LayerKind::Group { children, .. } = &layer.kind {
        for child in children {
            collect_deadline(child, now, step, earliest);
        }
    }
}

pub(crate) fn hit_layer(
    layer: &Layer,
    world_pt: Point,
    parent_tf: Transform,
    now: Duration,
    state: &InteractionState,
    out: &mut Option<LayerId>,
) -> bool {
    if !layer.style.visible {
        return false;
    }
    let bounds = layer.local_bounds();
    let local_tf = layer
        .effective_transform(now, state)
        .to_skia(bounds.center());
    let combined = parent_tf.pre_concat(local_tf);
    let Some(inv) = combined.invert() else {
        return false;
    };
    let mut pt = tiny_skia::Point::from_xy(world_pt.x, world_pt.y);
    inv.map_point(&mut pt);
    let local_pt = Point::new(pt.x, pt.y);
    if let Some(clip) = &layer.style.clip
        && !clip.contains(local_pt)
    {
        return false;
    }
    if let LayerKind::Group { children, .. } = &layer.kind {
        for child in children.iter().rev() {
            if hit_layer(child, world_pt, combined, now, state, out) {
                return true;
            }
        }
    }
    if !layer.interactive {
        return false;
    }
    let inside = match &layer.kind {
        LayerKind::RoundedRect { rect, radii, .. } => radii.contains_in_rect(*rect, local_pt),
        LayerKind::Image { rect, radii, .. } => radii.contains_in_rect(*rect, local_pt),
        LayerKind::Ellipse { rect, .. } => ellipse_contains(*rect, local_pt),
        _ => bounds.contains(local_pt),
    };
    if inside {
        *out = Some(layer.id.clone());
        return true;
    }
    false
}

fn ellipse_contains(rect: Rect, pt: Point) -> bool {
    if rect.is_empty() {
        return false;
    }
    let rx = rect.width * 0.5;
    let ry = rect.height * 0.5;
    let dx = (pt.x - (rect.x + rx)) / rx;
    let dy = (pt.y - (rect.y + ry)) / ry;
    dx * dx + dy * dy <= 1.0
}

pub(crate) fn collect_a11y(
    layer: &Layer,
    parent_tf: Transform,
    now: Duration,
    state: &InteractionState,
    out: &mut Vec<AccessibilityNode>,
) {
    if !layer.style.visible {
        return;
    }
    let bounds = layer.local_bounds();
    let local_tf = layer
        .effective_transform(now, state)
        .to_skia(bounds.center());
    let combined = parent_tf.pre_concat(local_tf);
    if let Some(info) = &layer.accessibility {
        out.push(AccessibilityNode {
            id: layer.id.clone(),
            role: info.role,
            name: info.name.clone(),
            value: info.value.clone(),
            bounds: bounds.transform_bounds(combined),
            disabled: info.disabled,
            checked: info.checked,
            hovered: state.hovered.as_ref() == Some(&layer.id),
            pressed: state.pressed.as_ref() == Some(&layer.id),
        });
    }
    if let LayerKind::Group { children, .. } = &layer.kind {
        for child in children {
            collect_a11y(child, combined, now, state, out);
        }
    }
}
