use std::collections::HashMap;

use super::atlas_layout::{
    DEFAULT_BOX_H, DEFAULT_BOX_W, MAX_ORB_PX, MIN_ORB_PX, Rect, TIERS, axis_rects, est_label_width,
    node_rects,
};
use super::build_atlas::layout_nodes_in_box;
use super::types::DiscoverAtlasNode;

const NARROW_W: f32 = 316.0;
const NARROW_H: f32 = 268.0;

fn verify_no_overlaps(
    nodes: &[DiscoverAtlasNode],
    box_w: f32,
    box_h: f32,
    compact: bool,
) -> Result<(), String> {
    let tier = TIERS[usize::from(compact)];
    let axes = axis_rects(box_w, box_h);
    let rects: Vec<(Rect, Rect)> = nodes
        .iter()
        .map(|n| {
            let cx = n.x / 100.0 * box_w;
            let cy = n.y / 100.0 * box_h;
            let lw = est_label_width(&n.label, n.share_pct, tier.font_scale);
            node_rects(cx, cy, n.size_px, lw, tier)
        })
        .collect();
    for (i, (ring, lbl)) in rects.iter().enumerate() {
        if !ring.inside(box_w, box_h, 0.0) || !lbl.inside(box_w, box_h, 0.0) {
            return Err(format!("node {} out of bounds", nodes[i].key));
        }
        if ring.overlaps(*lbl, 0.0) {
            return Err(format!("node {} own ring overlaps label", nodes[i].key));
        }
        for (ai, ax) in axes.iter().enumerate() {
            if ring.overlaps(*ax, 0.0) || lbl.overlaps(*ax, 0.0) {
                return Err(format!("node {} overlaps axis {ai}", nodes[i].key));
            }
        }
        for (j, (or, ol)) in rects.iter().enumerate().skip(i + 1) {
            if ring.overlaps(*or, 0.0)
                || ring.overlaps(*ol, 0.0)
                || lbl.overlaps(*or, 0.0)
                || lbl.overlaps(*ol, 0.0)
            {
                return Err(format!("{} overlaps {}", nodes[i].key, nodes[j].key));
            }
        }
    }
    Ok(())
}

fn fixture_taste() -> Vec<(String, f64, String)> {
    vec![
        ("Synthwave".into(), 0.23, "#e0c850".into()),
        ("Electronic".into(), 0.23, "#5ec4d4".into()),
        ("Ambient".into(), 0.15, "#5eead4".into()),
        ("House".into(), 0.15, "#ff7a59".into()),
        ("Downtempo".into(), 0.08, "#86efac".into()),
        ("Indie".into(), 0.08, "#a3e635".into()),
    ]
}

fn fixture_tags() -> HashMap<String, u64> {
    let mut tags = HashMap::new();
    for (k, v) in [
        ("lofi", 900),
        ("rnb", 800),
        ("trap", 700),
        ("phonk", 600),
        ("techno", 500),
        ("jazz", 400),
    ] {
        tags.insert(k.to_owned(), v);
    }
    tags
}

#[test]
fn atlas_bubble_sizes_follow_share_pct_with_catalog_at_minimum() {
    let taste = vec![
        ("house".into(), 0.34, "#ff7a59".into()),
        ("ambient".into(), 0.22, "#5eead4".into()),
        ("indie".into(), 0.14, "#a3e635".into()),
        ("downtempo".into(), 0.08, "#86efac".into()),
    ];
    let (nodes, compact) =
        layout_nodes_in_box(&taste, &fixture_tags(), DEFAULT_BOX_W, DEFAULT_BOX_H, 10);
    assert!(!compact);
    let find = |k: &str| nodes.iter().find(|n| n.key == k).unwrap();
    assert_eq!(find("house").size_px, MAX_ORB_PX);
    assert!(find("house").size_px as f32 / MIN_ORB_PX as f32 >= 2.3);
    assert!(find("house").size_px > find("ambient").size_px);
    assert!(find("ambient").size_px > find("indie").size_px);
    assert!(find("indie").size_px > find("downtempo").size_px);
    for node in nodes.iter().filter(|n| n.share_pct.is_none()) {
        assert_eq!(node.size_px, MIN_ORB_PX);
    }
}

#[test]
fn dominant_sixty_percent_genre_has_no_overlaps_at_wide_and_narrow() {
    let taste = vec![
        ("House".into(), 0.60, "#ff7a59".into()),
        ("Ambient".into(), 0.15, "#5eead4".into()),
        ("Indie".into(), 0.10, "#a3e635".into()),
        ("Downtempo".into(), 0.08, "#86efac".into()),
        ("Electronic".into(), 0.07, "#5ec4d4".into()),
    ];
    let tags = fixture_tags();
    let (wide, wc) = layout_nodes_in_box(&taste, &tags, DEFAULT_BOX_W, DEFAULT_BOX_H, 10);
    let (narrow, nc) = layout_nodes_in_box(&taste, &tags, NARROW_W, NARROW_H, 10);
    assert!(!wc);
    verify_no_overlaps(&wide, DEFAULT_BOX_W, DEFAULT_BOX_H, wc)
        .unwrap_or_else(|e| panic!("60% wide: {e}"));
    verify_no_overlaps(&narrow, NARROW_W, NARROW_H, nc)
        .unwrap_or_else(|e| panic!("60% narrow: {e}"));
    let house_w = wide.iter().find(|n| n.key == "house").unwrap().size_px;
    let lofi_w = wide.iter().find(|n| n.key == "lofi").unwrap().size_px;
    let house_n = narrow.iter().find(|n| n.key == "house").unwrap().size_px;
    assert_eq!(house_w, MAX_ORB_PX);
    assert_eq!(lofi_w, MIN_ORB_PX);
    assert!(house_n < house_w);
}

#[test]
fn fixture_genres_have_no_overlaps_at_wide_and_narrow_and_are_deterministic() {
    let taste = fixture_taste();
    let tags = fixture_tags();
    for (w, h) in [(DEFAULT_BOX_W, DEFAULT_BOX_H), (NARROW_W, NARROW_H)] {
        let (a, ca) = layout_nodes_in_box(&taste, &tags, w, h, 10);
        let (b, cb) = layout_nodes_in_box(&taste, &tags, w, h, 10);
        assert_eq!(a, b);
        assert_eq!(ca, cb);
        assert_eq!(a.len(), 10);
        verify_no_overlaps(&a, w, h, ca).unwrap_or_else(|e| panic!("fixture @{w}x{h}: {e}"));
        let amb = a.iter().find(|n| n.key == "ambient").unwrap();
        let house = a.iter().find(|n| n.key == "house").unwrap();
        let synth = a.iter().find(|n| n.key == "synthwave").unwrap();
        let lofi = a.iter().find(|n| n.key == "lofi").unwrap();
        assert!(amb.x < house.x);
        assert!(amb.y < lofi.y);
        assert!(synth.size_px > house.size_px);
        assert!(house.size_px > lofi.size_px);
    }
}

#[test]
fn twenty_genres_have_no_overlaps_at_wide_and_narrow_and_are_deterministic() {
    let mut taste = fixture_taste();
    taste.extend([
        ("Techno".into(), 0.05, "#60a5fa".into()),
        ("Jazz".into(), 0.04, "#fbbf24".into()),
        ("Soul".into(), 0.03, "#f472b6".into()),
        ("Disco".into(), 0.02, "#fb7185".into()),
    ]);
    let mut tags = fixture_tags();
    for (i, name) in [
        "rock", "pop", "metal", "folk", "punk", "dnb", "funk", "blues", "reggae", "grime",
    ]
    .iter()
    .enumerate()
    {
        tags.insert((*name).to_owned(), 350 - (i as u64) * 20);
    }

    for (w, h) in [(DEFAULT_BOX_W, DEFAULT_BOX_H), (NARROW_W, NARROW_H)] {
        let (a, ca) = layout_nodes_in_box(&taste, &tags, w, h, 20);
        let (b, cb) = layout_nodes_in_box(&taste, &tags, w, h, 20);
        assert_eq!(a, b);
        assert_eq!(ca, cb);
        assert_eq!(a.len(), 20);
        verify_no_overlaps(&a, w, h, ca).unwrap_or_else(|e| panic!("20-genre @{w}x{h}: {e}"));
    }
}
