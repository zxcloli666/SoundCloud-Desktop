use crate::common;

use std::fs;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use common::eventually;
use sc_api::testing::{Reply, Server, endpoints};
use sc_app::WindowState;
use sc_notify::Notifier;
use scd_host::{UI_LIBRARY_BADGE_KEY, UI_ROUTE_KEY, UI_TOASTS_KEY};
use scd_notify::{NotifyConfig, NotifyDriver, PreparedAlert};
use serde_json::{Value, json};
use tokio::sync::watch;

#[derive(Clone)]
struct Shown(Arc<watch::Sender<Vec<PreparedAlert>>>);

impl NotifyDriver for Shown {
    fn show(&self, alert: &PreparedAlert) {
        self.0.send_modify(|shown| shown.push(alert.clone()));
    }
}

fn track(id: u64, title: &str, artist: &str, created_at: &str) -> Value {
    json!({
        "id": id,
        "urn": format!("soundcloud:tracks:{id}"),
        "title": title,
        "genre": "Synthwave",
        "duration": 200_000,
        "playback_count": 1000 + id,
        "likes_count": 50 + id,
        "created_at": created_at,
        "artwork_url": format!("https://i1.sndcdn.com/artworks-{id}-large.jpg"),
        "user": {
            "id": id + 100,
            "urn": format!("soundcloud:users:{}", id + 100),
            "username": artist,
        }
    })
}

fn recent_iso(days_ago: u64) -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(1_796_000_000)
        .saturating_sub(days_ago * 86_400);
    let days = secs / 86_400;
    let rem = secs % 86_400;
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    format!(
        "{:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        y + i64::from(m <= 2),
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60
    )
}

async fn wait_slice(
    fixture: &common::Fixture,
    label: &str,
    key: &'static str,
    pred: impl Fn(&Value) -> bool + Copy,
) -> Value {
    eventually(label, || {
        let store = fixture.host.app().store().clone();
        async move { store.get(key).is_some_and(|v| pred(&v.value)) }
    })
    .await;
    (*fixture.host.app().store().get(key).unwrap().value).clone()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn library_badge_and_release_toasts_track_unheard_and_navigation() {
    let now = recent_iso(1);
    let releases = Arc::new(Mutex::new(vec![
        track(301, "Fresh One", "Lorn", &now),
        track(302, "Fresh Two", "Burial", &now),
        track(303, "Heard One", "HOME", &now),
    ]));
    let api_rel = Arc::clone(&releases);
    let api = Server::start(move |hit| {
        let path = hit.path.split('?').next().unwrap_or(&hit.path);
        let body = match (hit.method.as_str(), path) {
            ("GET", "/me") => return Reply::json(200, common::USER),
            ("GET", "/me/subscription") => json!({ "premium": true }),
            ("GET", "/me/followings/tracks") => {
                json!({ "collection": api_rel.lock().unwrap().clone(), "has_more": false })
            }
            ("GET", "/history") => {
                json!({ "collection": [{ "trackUrn": "soundcloud:tracks:303" }] })
            }
            _ => json!({}),
        };
        Reply::json(200, &body.to_string())
    })
    .await;
    let shown = Shown(Arc::new(watch::Sender::new(Vec::new())));
    let driver = shown.clone();
    let closed = Server::closed().await;
    let api_base = api.base.clone();
    let fixture = common::start_custom(
        |dir| {
            common::legacy_files(dir);
            let seen = json!({
                "state": {
                    "owner": "soundcloud:users:7",
                    "urns": [
                        "soundcloud:tracks:301",
                        "soundcloud:tracks:302",
                        "soundcloud:tracks:303"
                    ],
                },
                "version": 0,
            });
            fs::write(dir.join("sc-releases-seen.json"), seen.to_string()).unwrap();
        },
        move |setup| {
            setup.api = endpoints(&api_base, &api_base, &closed);
            setup.bases = common::bases(&api_base);
            setup.notify = NotifyConfig::custom(Box::new(driver));
            setup.library_timing.release_first = Duration::from_millis(60);
            setup.library_timing.release_every = Duration::from_millis(80);
        },
    )
    .await;
    fixture.host.app().window().set(WindowState {
        visible: true,
        focused: true,
        fullscreen: false,
    });
    let cookie = fixture.login().await;
    let initial = fixture
        .rpc(&cookie, "ui.set_route", json!({ "pathname": "/home" }))
        .await;
    assert_eq!(initial["pathname"], "/home");
    assert_eq!(initial["nav"], 0);
    wait_slice(&fixture, "initial badge 2", UI_LIBRARY_BADGE_KEY, |v| {
        v["count"] == 2 && v["label"] == "2"
    })
    .await;

    let fresh_now = recent_iso(0);
    releases
        .lock()
        .unwrap()
        .insert(0, track(304, "Brand New", "Kavinsky", &fresh_now));
    wait_slice(
        &fixture,
        "badge incremented to 3",
        UI_LIBRARY_BADGE_KEY,
        |v| v["count"] == 3 && v["label"] == "3",
    )
    .await;
    wait_slice(&fixture, "focused release toast", UI_TOASTS_KEY, |v| {
        v.as_array().is_some_and(|a| {
            a.iter().any(|t| {
                t["key"] == "notice.library.releasesReady"
                    && t["action_route"] == "/library"
                    && t["action_key"] == "releases_open"
            })
        })
    })
    .await;

    fixture.host.app().window().set(WindowState {
        visible: true,
        focused: false,
        fullscreen: false,
    });
    let unfocused_now = recent_iso(0);
    releases
        .lock()
        .unwrap()
        .insert(0, track(305, "While Away", "Lorn", &unfocused_now));
    wait_slice(
        &fixture,
        "badge incremented to 4",
        UI_LIBRARY_BADGE_KEY,
        |v| v["count"] == 4 && v["label"] == "4",
    )
    .await;
    fixture.host.app().window().set(WindowState {
        visible: true,
        focused: true,
        fullscreen: false,
    });
    wait_slice(&fixture, "focus releasesReady toast", UI_TOASTS_KEY, |v| {
        v.as_array().is_some_and(|a| {
            a.iter().any(|t| {
                t["key"] == "notice.library.releasesReady"
                    && t["text"].as_str().is_some_and(|s| s.contains("Lorn"))
                    && t["action_route"] == "/library"
                    && t["action_key"] == "releases_open"
            })
        })
    })
    .await;

    fixture.host.app().window().set(WindowState {
        visible: true,
        focused: false,
        fullscreen: false,
    });
    let click_now = recent_iso(0);
    releases
        .lock()
        .unwrap()
        .insert(0, track(306, "Click Me", "Burial", &click_now));
    let mut alerts_rx = shown.0.subscribe();
    let release_alert = tokio::time::timeout(
        Duration::from_secs(10),
        alerts_rx.wait_for(|a| {
            a.iter()
                .any(|x| x.id.starts_with("releases:") && x.body.contains("Burial"))
        }),
    )
    .await
    .expect("release alert shown")
    .unwrap()
    .iter()
    .find(|x| x.id.starts_with("releases:") && x.body.contains("Burial"))
    .unwrap()
    .clone();
    fixture.host.notify().clicked(&release_alert.id);
    let route = wait_slice(
        &fixture,
        "releases_open moved ui.route",
        UI_ROUTE_KEY,
        |v| v["pathname"] == "/library" && v["nav"] == 1,
    )
    .await;
    assert_eq!(route["page"], "library");
    assert!(route["settings_section"].is_null());
}
