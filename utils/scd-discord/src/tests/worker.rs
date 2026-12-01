use std::time::Duration;

use scd_settings::DiscordRpcMode;
use tokio::sync::watch;
use tokio::task::JoinHandle;

use super::fixtures::{Call, Scripted, input};
use crate::input::Input;
use crate::status::DiscordStatus;
use crate::worker::Worker;

struct Rig {
    driver: Scripted,
    input: watch::Sender<Input>,
    stop: watch::Sender<bool>,
    status: watch::Receiver<DiscordStatus>,
    task: JoinHandle<()>,
}

fn rig(initial: Input) -> Rig {
    let driver = Scripted::default();
    let (input_tx, input_rx) = watch::channel(initial);
    let (stop_tx, stop_rx) = watch::channel(false);
    let (status_tx, status_rx) = watch::channel(DiscordStatus::Idle);
    let worker = Worker::new(Box::new(driver.clone()), input_rx, stop_rx, status_tx);
    Rig {
        driver,
        input: input_tx,
        stop: stop_tx,
        status: status_rx,
        task: tokio::spawn(worker.run()),
    }
}

impl Rig {
    fn change(&self, edit: impl FnOnce(&mut Input)) {
        self.input.send_modify(edit);
    }

    fn status(&self) -> DiscordStatus {
        *self.status.borrow()
    }
}

async fn pass(ms: u64) {
    tokio::time::sleep(Duration::from_millis(ms)).await;
}

fn set_count(rig: &Rig) -> usize {
    rig.driver.shown().len()
}

#[tokio::test(start_paused = true)]
async fn first_activity_connects_and_sets() {
    let rig = rig(input());
    pass(10).await;
    let calls = rig.driver.calls();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0], Call::Connect);
    let Call::Set(shown) = &calls[1] else {
        panic!("{calls:?}");
    };
    assert_eq!(shown.details.as_deref(), Some("AMG CRUSH"));
    assert_eq!(rig.status(), DiscordStatus::Connected);
}

#[tokio::test(start_paused = true)]
async fn idle_player_never_touches_discord() {
    let mut empty = input();
    empty.track = None;
    let rig = rig(empty);
    pass(60_000).await;
    assert!(rig.driver.calls().is_empty());
    assert_eq!(rig.status(), DiscordStatus::Idle);
}

#[tokio::test(start_paused = true)]
async fn rapid_changes_are_sent_once_after_they_settle() {
    let rig = rig(input());
    pass(10).await;
    rig.driver.take();
    for number in 0..5 {
        rig.change(|sample| sample.track.as_mut().unwrap().title = format!("song {number}"));
        pass(100).await;
    }
    assert_eq!(set_count(&rig), 0);
    pass(400).await;
    let shown = rig.driver.shown();
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0].details.as_deref(), Some("song 4"));
}

#[tokio::test(start_paused = true)]
async fn clock_ticks_do_not_resend_but_a_seek_does() {
    let rig = rig(input());
    pass(10).await;
    rig.driver.take();
    for _ in 0..10 {
        rig.change(|sample| {
            sample.pos += 1.0;
            sample.at_ms += 1000;
        });
        pass(1000).await;
    }
    assert_eq!(set_count(&rig), 0);
    rig.change(|sample| sample.pos += 45.0);
    pass(400).await;
    let shown = rig.driver.shown();
    assert_eq!(shown.len(), 1);
    assert!(shown[0].start.unwrap() < input().at_ms / 1000 - 30);
}

#[tokio::test(start_paused = true)]
async fn pause_resume_and_track_change_are_sent() {
    let rig = rig(input());
    pass(10).await;
    rig.driver.take();
    rig.change(|sample| sample.playing = false);
    pass(400).await;
    rig.change(|sample| sample.playing = true);
    pass(400).await;
    let shown = rig.driver.shown();
    assert_eq!(shown.len(), 2);
    assert_eq!(shown[0].state.as_deref(), Some("Paused"));
    assert_eq!(shown[0].start, None);
    assert!(shown[1].start.is_some());
}

#[tokio::test(start_paused = true)]
async fn hide_when_paused_clears_and_resume_shows_again() {
    let mut hiding = input();
    hiding.prefs.hide_paused = true;
    let rig = rig(hiding);
    pass(10).await;
    rig.driver.take();
    rig.change(|sample| sample.playing = false);
    pass(400).await;
    assert_eq!(rig.driver.take(), vec![Call::Clear]);
    rig.change(|sample| sample.playing = true);
    pass(400).await;
    assert_eq!(rig.driver.shown().len(), 1);
}

#[tokio::test(start_paused = true)]
async fn setting_changes_apply_live() {
    let rig = rig(input());
    pass(10).await;
    rig.driver.take();
    rig.change(|sample| sample.prefs.mode = DiscordRpcMode::Artist);
    pass(400).await;
    rig.change(|sample| sample.prefs.button = false);
    pass(400).await;
    let shown = rig.driver.shown();
    assert_eq!(shown.len(), 2);
    assert_eq!(shown[0].details.as_deref(), Some("CODE80"));
    assert!(shown[0].button.is_some());
    assert!(shown[1].button.is_none());
}

#[tokio::test(start_paused = true)]
async fn lyric_lines_follow_the_input() {
    let mut lyrics = input();
    lyrics.prefs.lyrics = true;
    let rig = rig(lyrics);
    pass(10).await;
    rig.driver.take();
    rig.change(|sample| sample.lyric = Some("first".to_owned()));
    pass(400).await;
    rig.change(|sample| sample.lyric = None);
    pass(4_400).await;
    let shown = rig.driver.shown();
    assert_eq!(shown.len(), 2);
    assert_eq!(shown[0].state.as_deref(), Some("first"));
    assert_eq!(shown[1].state.as_deref(), Some("CODE80"));
}

#[tokio::test(start_paused = true)]
async fn disabling_clears_and_disconnects_and_enabling_connects_again() {
    let rig = rig(input());
    pass(10).await;
    rig.driver.take();
    rig.change(|sample| sample.prefs.enabled = false);
    pass(10).await;
    assert_eq!(rig.driver.take(), vec![Call::Clear, Call::Close]);
    assert_eq!(rig.status(), DiscordStatus::Idle);
    rig.change(|sample| sample.prefs.enabled = true);
    pass(400).await;
    let calls = rig.driver.take();
    assert_eq!(calls[0], Call::Connect);
    assert!(matches!(calls[1], Call::Set(_)));
    assert_eq!(rig.status(), DiscordStatus::Connected);
}

#[tokio::test(start_paused = true)]
async fn offline_discord_is_retried_with_growing_pauses() {
    let rig = rig(input());
    rig.driver.offline(true);
    pass(10).await;
    let connects = || rig.driver.count(&Call::Connect);
    assert_eq!(connects(), 1);
    assert_eq!(rig.status(), DiscordStatus::Unavailable);
    pass(1_900).await;
    assert_eq!(connects(), 1);
    pass(200).await;
    assert_eq!(connects(), 2);
    pass(3_800).await;
    assert_eq!(connects(), 2);
    pass(200).await;
    assert_eq!(connects(), 3);
    pass(600_000).await;
    assert_eq!(connects(), 15);
    assert_eq!(set_count(&rig), 0);
}

#[tokio::test(start_paused = true)]
async fn discord_started_later_gets_the_current_activity() {
    let rig = rig(input());
    rig.driver.offline(true);
    pass(10).await;
    rig.driver.offline(false);
    pass(2_100).await;
    assert_eq!(rig.status(), DiscordStatus::Connected);
    assert_eq!(set_count(&rig), 1);
}

#[tokio::test(start_paused = true)]
async fn lost_connection_reconnects_and_resends() {
    let rig = rig(input());
    pass(10).await;
    rig.driver.take();
    rig.driver.break_link();
    rig.change(|sample| sample.track.as_mut().unwrap().title = "next song".to_owned());
    pass(400).await;
    assert_eq!(rig.driver.take(), vec![Call::Close]);
    assert_eq!(rig.status(), DiscordStatus::Unavailable);
    pass(2_100).await;
    let calls = rig.driver.take();
    assert_eq!(calls[0], Call::Connect);
    let Call::Set(shown) = &calls[1] else {
        panic!("{calls:?}");
    };
    assert_eq!(shown.details.as_deref(), Some("next song"));
    assert_eq!(rig.status(), DiscordStatus::Connected);
}

#[tokio::test(start_paused = true)]
async fn heartbeat_notices_a_dead_connection_while_nothing_changes() {
    let rig = rig(input());
    pass(10).await;
    rig.driver.take();
    rig.driver.break_link();
    pass(16_000).await;
    assert_eq!(rig.status(), DiscordStatus::Unavailable);
    pass(2_100).await;
    assert_eq!(rig.status(), DiscordStatus::Connected);
    assert_eq!(set_count(&rig), 1);
}

#[tokio::test(start_paused = true)]
async fn updates_stay_under_discord_rate_limit() {
    let rig = rig(input());
    pass(10).await;
    for number in 0..12 {
        rig.change(|sample| sample.track.as_mut().unwrap().title = format!("song {number}"));
        pass(400).await;
    }
    assert!(set_count(&rig) <= 5);
    pass(30_000).await;
    let shown = rig.driver.shown();
    assert_eq!(shown.last().unwrap().details.as_deref(), Some("song 11"));
    assert!(shown.len() <= 7);
}

#[tokio::test(start_paused = true)]
async fn shutdown_clears_the_presence_and_stops() {
    let rig = rig(input());
    pass(10).await;
    rig.driver.take();
    rig.stop.send_replace(true);
    let Rig {
        driver,
        status,
        task,
        ..
    } = rig;
    task.await.unwrap();
    assert_eq!(driver.take(), vec![Call::Clear, Call::Close]);
    assert_eq!(*status.borrow(), DiscordStatus::Idle);
}
