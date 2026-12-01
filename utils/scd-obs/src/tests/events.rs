use super::client::Events;
use super::fixtures::{Rig, serving};

#[tokio::test]
async fn a_new_client_gets_the_current_state_at_once() {
    let sample = serving();
    let mut rig = Rig::new(&sample);
    let port = rig.apply(&sample).await.port;
    let mut events = Events::open(port, "/events").await;
    let first = events.next().await.unwrap();
    assert_eq!(first["title"], "Midnight City");
    assert_eq!(first["playing"], true);
}

#[tokio::test]
async fn lang_is_taken_from_the_query() {
    let sample = serving();
    let mut rig = Rig::new(&sample);
    let port = rig.apply(&sample).await.port;
    let mut events = Events::open(port, "/events?lang=ko").await;
    assert_eq!(events.next().await.unwrap()["lang"], "ko");
}

#[tokio::test]
async fn events_come_only_from_real_changes() {
    let mut sample = serving();
    let mut rig = Rig::new(&sample);
    let port = rig.apply(&sample).await.port;
    let mut events = Events::open(port, "/events").await;
    let first = events.next().await.unwrap();

    sample.clock.at_ms += 1_000;
    sample.clock.pos_ms += 1_000.0;
    rig.apply(&sample).await;
    sample.clock.at_ms += 1_000;
    sample.clock.pos_ms += 1_000.0;
    rig.apply(&sample).await;

    sample.playing = false;
    sample.clock.running = false;
    rig.apply(&sample).await;
    let paused = events.next().await.unwrap();
    assert_eq!(paused["playing"], false);
    assert_eq!(
        paused["seq"].as_u64(),
        Some(first["seq"].as_u64().unwrap() + 1)
    );

    sample.clock.pos_ms = 100_000.0;
    rig.apply(&sample).await;
    let seeked = events.next().await.unwrap();
    assert_eq!(seeked["positionMs"], 100_000);
    assert_eq!(
        seeked["seq"].as_u64(),
        Some(first["seq"].as_u64().unwrap() + 2)
    );
}

#[tokio::test]
async fn rate_track_and_settings_changes_are_sent() {
    let mut sample = serving();
    let mut rig = Rig::new(&sample);
    let port = rig.apply(&sample).await.port;
    let mut events = Events::open(port, "/events").await;
    events.next().await.unwrap();

    sample.clock.rate = 1.5;
    rig.apply(&sample).await;
    assert_eq!(events.next().await.unwrap()["rate"], 1.5);

    sample.track.as_mut().unwrap().title = "Next".to_owned();
    rig.apply(&sample).await;
    assert_eq!(events.next().await.unwrap()["title"], "Next");

    sample.prefs.theme = scd_settings::ObsTheme::Vinyl;
    sample.prefs.progress = false;
    rig.apply(&sample).await;
    let changed = events.next().await.unwrap();
    assert_eq!(changed["theme"], "vinyl");
    assert_eq!(changed["progress"], false);
}

#[tokio::test]
async fn stopping_the_server_ends_the_stream() {
    let mut sample = serving();
    let mut rig = Rig::new(&sample);
    let port = rig.apply(&sample).await.port;
    let mut events = Events::open(port, "/events").await;
    events.next().await.unwrap();
    sample.prefs.server = false;
    rig.apply(&sample).await;
    assert!(events.next().await.is_none());
}
