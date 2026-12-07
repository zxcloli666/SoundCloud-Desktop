use std::collections::HashMap;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::time::Duration;

use tiny_skia::Transform;

use crate::anim::KeyframeValue;
use crate::assets::ImageCache;
use crate::cache_keys::{hash_clip_shape, hash_state_override};
use crate::color::ColorResolver;
use crate::damage_hash::{
    effect_padding, hash_glow, hash_kind, hash_scene_header, hash_shadow, hash_transform,
};
use crate::geom::Rect;
use crate::scene::{InteractionState, Layer, LayerId, LayerKind, Scene};

#[derive(Debug, Clone)]
pub(crate) struct LayerEvalEntry {
    pub id: LayerId,
    pub hash: u64,
    pub body_hash: u64,
    pub subtree_hash: u64,
    pub bounds: Rect,
    pub subtree_count: usize,
    pub has_animations: bool,
    pub has_backdrop_blur: bool,
}

#[derive(Debug, Clone)]
struct LayerSnapshot {
    hash: u64,
    bounds: Rect,
}

#[derive(Debug, Default)]
pub(crate) struct DamageTracker {
    scene_hash: u64,
    font_rev: u64,
    layers: HashMap<LayerId, LayerSnapshot>,
    next_layers: HashMap<LayerId, LayerSnapshot>,
    order: Vec<LayerId>,
    next_order: Vec<LayerId>,
    entries: Vec<LayerEvalEntry>,
    has_frame: bool,
}

impl DamageTracker {
    pub(crate) fn invalidate(&mut self) {
        self.has_frame = false;
        self.layers.clear();
        self.order.clear();
    }

    pub(crate) fn entries(&self) -> &[LayerEvalEntry] {
        &self.entries
    }

    pub(crate) fn scene_hash(&self) -> u64 {
        self.scene_hash
    }

    pub(crate) fn evaluate(
        &mut self,
        scene: &Scene,
        resolver: &dyn ColorResolver,
        cache: &ImageCache,
        font_rev: u64,
        now: Duration,
        state: &InteractionState,
    ) -> Option<Rect> {
        let canvas = Rect::new(0.0, 0.0, scene.size.width, scene.size.height);
        let scene_hash = hash_scene_header(scene, resolver);
        self.next_layers.clear();
        self.next_order.clear();
        self.entries.clear();
        for layer in &scene.layers {
            snapshot_layer(
                layer,
                Transform::identity(),
                resolver,
                cache,
                font_rev,
                now,
                state,
                &mut self.next_layers,
                &mut self.next_order,
                &mut self.entries,
            );
        }

        if !self.has_frame || self.scene_hash != scene_hash || self.font_rev != font_rev {
            self.scene_hash = scene_hash;
            self.font_rev = font_rev;
            std::mem::swap(&mut self.layers, &mut self.next_layers);
            std::mem::swap(&mut self.order, &mut self.next_order);
            self.has_frame = true;
            return Some(canvas);
        }

        let mut damage = Rect::default();
        if self.order != self.next_order {
            for snap in self.layers.values() {
                damage = damage.union(snap.bounds);
            }
            for snap in self.next_layers.values() {
                damage = damage.union(snap.bounds);
            }
        } else {
            for (id, next) in &self.next_layers {
                match self.layers.get(id) {
                    Some(prev) if prev.hash == next.hash => {}
                    Some(prev) => damage = damage.union(prev.bounds).union(next.bounds),
                    None => damage = damage.union(next.bounds),
                }
            }
            for (id, prev) in &self.layers {
                if !self.next_layers.contains_key(id) {
                    damage = damage.union(prev.bounds);
                }
            }
        }

        std::mem::swap(&mut self.layers, &mut self.next_layers);
        std::mem::swap(&mut self.order, &mut self.next_order);
        if damage.is_empty() {
            None
        } else {
            damage.intersect(canvas)
        }
    }
}

pub(crate) fn compute_under_hash(
    entries: &[LayerEvalEntry],
    my_idx: usize,
    world_rect: Rect,
    scene_hash: u64,
) -> u64 {
    let mut h = DefaultHasher::new();
    scene_hash.hash(&mut h);
    for (idx, e) in entries[..my_idx].iter().enumerate() {
        if e.bounds.intersect(world_rect).is_some() {
            (idx, &e.id, e.hash).hash(&mut h);
        }
    }
    h.finish()
}

#[allow(clippy::too_many_arguments)]
fn snapshot_layer(
    layer: &Layer,
    parent_tf: Transform,
    resolver: &dyn ColorResolver,
    cache: &ImageCache,
    font_rev: u64,
    now: Duration,
    state: &InteractionState,
    out: &mut HashMap<LayerId, LayerSnapshot>,
    order: &mut Vec<LayerId>,
    entries: &mut Vec<LayerEvalEntry>,
) -> (u64, bool, bool) {
    let bounds = layer.local_bounds();
    let local_tf = layer
        .effective_transform(now, state)
        .to_skia(bounds.center());
    let combined = parent_tf.pre_concat(local_tf);

    let mut body_h = DefaultHasher::new();
    font_rev.hash(&mut body_h);
    layer.style.visible.hash(&mut body_h);
    if let Some(clip) = &layer.style.clip {
        true.hash(&mut body_h);
        hash_clip_shape(clip, &mut body_h);
    } else {
        false.hash(&mut body_h);
    }
    let hovered = state.hovered.as_ref() == Some(&layer.id);
    let pressed = state.pressed.as_ref() == Some(&layer.id);
    hovered.hash(&mut body_h);
    pressed.hash(&mut body_h);
    if hovered && let Some(ov) = &layer.hover_style {
        hash_state_override(ov, resolver, cache, &mut body_h);
    }
    if pressed && let Some(ov) = &layer.pressed_style {
        hash_state_override(ov, resolver, cache, &mut body_h);
    }
    for anim in &layer.animations {
        if anim.property != crate::anim::AnimProperty::Opacity {
            anim.property.hash(&mut body_h);
            match anim.sample(now) {
                Some(KeyframeValue::Float(v)) => (1u8, v.to_bits()).hash(&mut body_h),
                Some(KeyframeValue::Color(c)) => (2u8, c).hash(&mut body_h),
                None => 0u8.hash(&mut body_h),
            }
        }
    }
    hash_kind(&layer.kind, resolver, cache, &mut body_h);
    let mut body_hash = body_h.finish();

    let mut h = DefaultHasher::new();
    layer.id.hash(&mut h);
    body_hash.hash(&mut h);
    layer.style.opacity.to_bits().hash(&mut h);
    layer.style.blur.to_bits().hash(&mut h);
    layer.style.backdrop_blur.to_bits().hash(&mut h);
    hash_transform(combined, &mut h);
    for sh in &layer.style.shadows {
        hash_shadow(sh, resolver, &mut h);
    }
    for gl in &layer.style.glows {
        hash_glow(gl, resolver, &mut h);
    }
    for anim in &layer.animations {
        if anim.property == crate::anim::AnimProperty::Opacity {
            match anim.sample(now) {
                Some(KeyframeValue::Float(v)) => (1u8, v.to_bits()).hash(&mut h),
                _ => 0u8.hash(&mut h),
            }
        }
    }
    let self_hash = h.finish();

    let mut world = bounds.transform_bounds(combined);
    let pad = effect_padding(layer);
    if pad > 0.0 {
        world = world.inflate(pad, pad);
    }
    order.push(layer.id.clone());
    out.insert(
        layer.id.clone(),
        LayerSnapshot {
            hash: self_hash,
            bounds: world,
        },
    );

    let my_idx = entries.len();
    let mut has_anim = layer.animations.iter().any(|a| !a.paused);
    let mut has_backdrop = layer.style.backdrop_blur >= 0.25;
    entries.push(LayerEvalEntry {
        id: layer.id.clone(),
        hash: self_hash,
        body_hash,
        subtree_hash: self_hash,
        bounds: world,
        subtree_count: 1,
        has_animations: has_anim,
        has_backdrop_blur: has_backdrop,
    });

    let mut sub_h = DefaultHasher::new();
    self_hash.hash(&mut sub_h);
    let mut group_body_h = DefaultHasher::new();
    body_hash.hash(&mut group_body_h);
    if let LayerKind::Group { children, .. } = &layer.kind {
        for child in children {
            let (ch_sub, ch_anim, ch_bd) = snapshot_layer(
                child, combined, resolver, cache, font_rev, now, state, out, order, entries,
            );
            ch_sub.hash(&mut sub_h);
            ch_sub.hash(&mut group_body_h);
            has_anim |= ch_anim;
            has_backdrop |= ch_bd;
        }
        body_hash = group_body_h.finish();
    }
    let subtree_hash = sub_h.finish();
    let count = entries.len() - my_idx;
    let slot = &mut entries[my_idx];
    slot.body_hash = body_hash;
    slot.subtree_hash = subtree_hash;
    slot.subtree_count = count;
    slot.has_animations = has_anim;
    slot.has_backdrop_blur = has_backdrop;
    (subtree_hash, has_anim, has_backdrop)
}
