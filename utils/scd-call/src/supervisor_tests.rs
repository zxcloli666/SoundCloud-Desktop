use std::error::Error;
use std::fmt;
use std::time::Duration;

use sc_net::{Net, NetConfig};
use tempfile::TempDir;

use crate::supervisor::{fmt_chain, next_backoff, sleep_or_pool_ready};

#[derive(Debug)]
struct Leaf;

impl fmt::Display for Leaf {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("root cause")
    }
}

impl Error for Leaf {}

#[derive(Debug)]
struct Outer(Leaf);

impl fmt::Display for Outer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("outer failed")
    }
}

impl Error for Outer {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.0)
    }
}

#[test]
fn fmt_chain_joins_sources_with_pipe() {
    assert_eq!(fmt_chain(&Outer(Leaf)), "outer failed | root cause");
}

#[test]
fn backoff_starts_at_five_doubles_caps_at_300_and_resets_when_connected() {
    let initial = Duration::from_secs(5);
    let max = Duration::from_secs(300);
    let mut backoff = initial;
    let mut waits = Vec::new();
    for _ in 0..8 {
        let (wait, next) = next_backoff(backoff, initial, max, false);
        waits.push(wait.as_secs());
        backoff = next;
    }
    assert_eq!(waits, vec![5, 10, 20, 40, 80, 160, 300, 300]);
    let (wait, next) = next_backoff(backoff, initial, max, true);
    assert_eq!(wait, initial);
    assert_eq!(next, initial);
}

#[tokio::test]
async fn pool_ready_wakes_immediately_from_empty_pool_backoff() {
    let dir = TempDir::new().unwrap();
    let net = Net::new(NetConfig::new(dir.path(), dir.path().join("cache"))).unwrap();
    let mut events = net.subscribe();
    let edge = net.edge().clone();
    let wake = tokio::spawn(async move {
        edge.set_pool(vec!["eu1".to_owned()], vec![("call-1".to_owned(), 1.0)]);
        edge.announce();
    });
    let woke = tokio::time::timeout(
        Duration::from_secs(30),
        sleep_or_pool_ready(&net, &mut events, Duration::from_secs(60), false),
    )
    .await
    .expect("did not wake when call pool appeared");
    wake.await.unwrap();
    assert!(woke);
}
