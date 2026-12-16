use scd_call::nodes::{self, Reach};

fn pool() -> Vec<(String, f64)> {
    vec![
        ("call-1".to_owned(), 1.0),
        ("call-2".to_owned(), 1.0),
        ("call-3".to_owned(), 1.0),
    ]
}

fn spread(nodes: &[(String, f64)], devices: usize) -> Vec<usize> {
    let mut counts = vec![0usize; nodes.len()];
    for index in 0..devices {
        let chosen = nodes::order(&format!("device-{index}"), nodes);
        let at = nodes
            .iter()
            .position(|(node, _)| *node == chosen[0])
            .unwrap();
        counts[at] += 1;
    }
    counts
}

#[test]
fn pool_is_split_evenly_without_totals() {
    for count in spread(&pool(), 9_000) {
        let drift = (count as f64 - 3_000.0).abs() / 3_000.0;
        assert!(drift < 0.05, "drift {drift}");
    }
}

#[test]
fn same_device_always_lands_on_same_node() {
    assert_eq!(
        nodes::order("device-7", &pool()),
        nodes::order("device-7", &pool())
    );
}

#[test]
fn losing_a_node_moves_only_its_own_clients() {
    let full = pool();
    let reduced: Vec<(String, f64)> = full
        .iter()
        .filter(|(node, _)| node != "call-2")
        .cloned()
        .collect();
    let mut moved = 0;
    for index in 0..3_000 {
        let device = format!("device-{index}");
        let before = nodes::order(&device, &full)[0].clone();
        if before == "call-2" {
            continue;
        }
        if before != nodes::order(&device, &reduced)[0] {
            moved += 1;
        }
    }
    assert_eq!(moved, 0);
}

#[test]
fn every_node_stays_in_order_as_fallback() {
    assert_eq!(nodes::order("device-1", &pool()).len(), 3);
}

#[test]
fn weight_shifts_share_without_naming_clients() {
    let weighted = vec![("call-1".to_owned(), 3.0), ("call-2".to_owned(), 1.0)];
    let counts = spread(&weighted, 8_000);
    assert!(counts[0] > counts[1] * 2, "{counts:?}");
}

#[test]
fn zero_weight_node_is_drained() {
    let drained = vec![("call-1".to_owned(), 1.0), ("call-2".to_owned(), 0.0)];
    assert_eq!(nodes::order("device-1", &drained), ["call-1"]);
}

#[test]
fn only_clear_is_usable() {
    assert!(Reach::Clear.usable());
    assert!(!Reach::Cut.usable());
    assert!(!Reach::Blackhole.usable());
    assert!(!Reach::Tamper.usable());
    assert!(!Reach::Dead.usable());
}
