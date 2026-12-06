use super::types::DiscoverAtlasNode;

pub(crate) const DEFAULT_BOX_W: f32 = 556.0;
pub(crate) const DEFAULT_BOX_H: f32 = 268.0;
pub(crate) const MIN_ORB_PX: u32 = 22;
pub(crate) const MAX_ORB_PX: u32 = 54;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Rect {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
}

impl Rect {
    fn new(x0: f32, y0: f32, x1: f32, y1: f32) -> Self {
        Self { x0, y0, x1, y1 }
    }

    pub(crate) fn overlaps(self, other: Self, pad: f32) -> bool {
        !(self.x1 + pad <= other.x0
            || other.x1 + pad <= self.x0
            || self.y1 + pad <= other.y0
            || other.y1 + pad <= self.y0)
    }

    pub(crate) fn inside(self, w: f32, h: f32, margin: f32) -> bool {
        self.x0 >= margin && self.y0 >= margin && self.x1 <= w - margin && self.y1 <= h - margin
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Tier {
    pub orb_scale: f32,
    pub font_scale: f32,
    pub ring_pad: f32,
    pub gap: f32,
    pub label_h: f32,
    pub pad: f32,
    pub compact: bool,
}

const NORMAL: Tier = Tier {
    orb_scale: 1.0,
    font_scale: 1.0,
    ring_pad: 9.0,
    gap: 10.0,
    label_h: 20.0,
    pad: 3.0,
    compact: false,
};

const COMPACT_BASE: Tier = Tier {
    orb_scale: 0.88,
    font_scale: 0.81,
    ring_pad: 5.5,
    gap: 6.0,
    label_h: 16.0,
    pad: 2.0,
    compact: true,
};

pub(crate) const TIERS: [Tier; 5] = [
    NORMAL,
    COMPACT_BASE,
    Tier {
        orb_scale: 0.74,
        pad: 1.5,
        ..COMPACT_BASE
    },
    Tier {
        orb_scale: 0.62,
        pad: 1.0,
        ..COMPACT_BASE
    },
    Tier {
        orb_scale: 0.50,
        pad: 1.0,
        ..COMPACT_BASE
    },
];

pub(crate) fn orb_size_px(share_pct: Option<u32>, max_share: u32, orb_scale: f32) -> u32 {
    let base = match share_pct {
        None => MIN_ORB_PX as f32,
        Some(pct) => {
            let denom = max_share.max(20) as f32;
            let t = (pct as f32 / denom).clamp(0.0, 1.0);
            let floor = MIN_ORB_PX as f32 + 2.0;
            floor + t * (MAX_ORB_PX as f32 - floor)
        }
    };
    (base * orb_scale).round().max(12.0) as u32
}

pub(crate) fn est_label_width(label: &str, share_pct: Option<u32>, font_scale: f32) -> f32 {
    let text_w: f32 = label
        .chars()
        .map(|c| {
            if c.is_uppercase() || !c.is_ascii() || matches!(c, 'm' | 'w') {
                6.8
            } else {
                5.9
            }
        })
        .sum();
    let share_w = share_pct.map_or(0.0, |pct| {
        let digits = if pct >= 100 {
            3.0
        } else if pct >= 10 {
            2.0
        } else {
            1.0
        };
        4.0 + (digits + 1.0) * 5.6
    });
    (16.0 + text_w + share_w) * font_scale
}

pub(crate) fn node_rects(cx: f32, cy: f32, sz: u32, label_w: f32, tier: Tier) -> (Rect, Rect) {
    let s = sz as f32;
    let total_h = s + tier.gap + tier.label_h;
    let top = cy - total_h * 0.5;
    let core_cy = top + s * 0.5;
    let rr = s * 0.5 + tier.ring_pad;
    let ring = Rect::new(cx - rr, core_cy - rr, cx + rr, core_cy + rr);
    let l_top = top + s + tier.gap;
    let label = Rect::new(
        cx - label_w * 0.5,
        l_top,
        cx + label_w * 0.5,
        l_top + tier.label_h,
    );
    (ring, label)
}

pub(crate) fn axis_rects(box_w: f32, box_h: f32) -> [Rect; 4] {
    let narrow = box_w < 400.0;
    let top_w = if narrow { 102.0 } else { 114.0 };
    let left_w = if narrow { 76.0 } else { 88.0 };
    let right_w = if narrow { 70.0 } else { 82.0 };
    let mid_x = box_w * 0.5;
    let mid_y = box_h * 0.5;
    [
        Rect::new(mid_x - top_w * 0.5, 0.0, mid_x + top_w * 0.5, 24.0),
        Rect::new(
            mid_x - top_w * 0.5,
            box_h - 24.0,
            mid_x + top_w * 0.5,
            box_h,
        ),
        Rect::new(0.0, mid_y - 13.0, left_w, mid_y + 13.0),
        Rect::new(box_w - right_w, mid_y - 13.0, box_w, mid_y + 13.0),
    ]
}

pub(crate) fn place_nodes(nodes: &mut [DiscoverAtlasNode], box_w: f32, box_h: f32) -> bool {
    let w = box_w.clamp(240.0, 1600.0);
    let h = box_h.clamp(200.0, 800.0);
    let max_share = nodes.iter().filter_map(|n| n.share_pct).max().unwrap_or(0);
    let width_scale = (w / DEFAULT_BOX_W).sqrt().clamp(0.68, 1.0);
    let mut order: Vec<usize> = (0..nodes.len()).collect();
    order.sort_by(|&a, &b| {
        nodes[b]
            .share_pct
            .unwrap_or(0)
            .cmp(&nodes[a].share_pct.unwrap_or(0))
            .then_with(|| nodes[b].in_taste.cmp(&nodes[a].in_taste))
            .then_with(|| nodes[a].key.cmp(&nodes[b].key))
    });

    for tier in TIERS {
        if let Some(coords) = try_tier(nodes, &order, w, h, max_share, width_scale, tier) {
            for (idx, cx, cy, sz) in coords {
                nodes[idx].x = ((cx / w) * 1000.0).round() / 10.0;
                nodes[idx].y = ((cy / h) * 1000.0).round() / 10.0;
                nodes[idx].size_px = sz;
            }
            return tier.compact;
        }
    }
    true
}

fn try_tier(
    nodes: &[DiscoverAtlasNode],
    order: &[usize],
    w: f32,
    h: f32,
    max_share: u32,
    width_scale: f32,
    tier: Tier,
) -> Option<Vec<(usize, f32, f32, u32)>> {
    let axes = axis_rects(w, h);
    let step = if nodes.len() > 12 { 4i32 } else { 6i32 };
    let mut placed: Vec<(usize, f32, f32, u32, Rect, Rect)> = Vec::with_capacity(nodes.len());

    for &idx in order {
        let node = &nodes[idx];
        let sz = orb_size_px(node.share_pct, max_share, tier.orb_scale * width_scale);
        let lw = est_label_width(&node.label, node.share_pct, tier.font_scale);
        let (tx, ty) = target_point(node, idx, w, h);

        let mut best: Option<(f32, f32, f32, Rect, Rect)> = None;
        let mut x_i = 6;
        while (x_i as f32) <= w - 6.0 {
            let cx = x_i as f32;
            let mut y_i = 10;
            while (y_i as f32) <= h - 10.0 {
                let cy = y_i as f32;
                let (ring, lbl) = node_rects(cx, cy, sz, lw, tier);
                if ring.inside(w, h, 2.0)
                    && lbl.inside(w, h, 2.0)
                    && !axes
                        .iter()
                        .any(|ax| ring.overlaps(*ax, tier.pad) || lbl.overlaps(*ax, tier.pad))
                    && !placed.iter().any(|p| {
                        ring.overlaps(p.4, tier.pad)
                            || ring.overlaps(p.5, tier.pad)
                            || lbl.overlaps(p.4, tier.pad)
                            || lbl.overlaps(p.5, tier.pad)
                    })
                {
                    let dx = (cx - tx) / w;
                    let dy = (cy - ty) / h;
                    let x_cross = if (node.energy >= 0.7 && cx < w * 0.52)
                        || (node.energy <= 0.35 && cx > w * 0.48)
                    {
                        0.65
                    } else {
                        0.0
                    };
                    let y_cross =
                        if (node.in_taste && cy > h * 0.52) || (!node.in_taste && cy < h * 0.48) {
                            0.65 + ((cy - h * 0.5).abs() / h) * 1.6
                        } else {
                            0.0
                        };
                    let cost = dx * dx * 1.4 + dy * dy * 1.15 + x_cross + y_cross;
                    if best.is_none_or(|b| cost < b.0) {
                        best = Some((cost, cx, cy, ring, lbl));
                    }
                }
                y_i += step;
            }
            x_i += step;
        }
        let (_, cx, cy, ring, lbl) = best?;
        placed.push((idx, cx, cy, sz, ring, lbl));
    }

    Some(
        placed
            .into_iter()
            .map(|(i, cx, cy, sz, _, _)| (i, cx, cy, sz))
            .collect(),
    )
}

fn target_point(node: &DiscoverAtlasNode, idx: usize, w: f32, h: f32) -> (f32, f32) {
    let hash = fnv(&node.key);
    let jx = ((hash % 100) as f32 / 100.0 - 0.5) * (w * 0.06);
    let jy = (((hash / 100) % 100) as f32 / 100.0 - 0.5) * (h * 0.06);
    let ex = ((node.energy as f32 - 0.2) / 0.65).clamp(0.0, 1.0);
    let tx = (24.0 + ex * (w - 48.0) + jx).clamp(24.0, w - 24.0);
    let ty = if node.in_taste {
        let share_t = (node.share_pct.unwrap_or(0) as f32 / 38.0).clamp(0.0, 1.0);
        42.0 + (1.0 - share_t) * (h * 0.43 - 42.0) + jy
    } else {
        h * 0.57 + 12.0 + ((idx % 3) as f32) * (h * 0.1) + jy
    };
    (tx, ty.clamp(30.0, h - 30.0))
}

fn fnv(s: &str) -> u32 {
    let mut h = 2_166_136_261u32;
    for b in s.as_bytes() {
        h ^= u32::from(*b);
        h = h.wrapping_mul(16_777_619);
    }
    h
}
