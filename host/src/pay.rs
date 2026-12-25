use std::sync::Arc;
use std::time::Duration;

use chrono::Local;
use sc_api::Api;
use sc_app::Builder;
use sc_auth::Auth;
use sc_net::Net;
use sc_notify::Notifier;
use sc_pay::{DEFAULT_PAY_BASE, Pay, PayConfig, PayWindow};
use tokio::task::AbortHandle;

const TZ_CHECK: Duration = Duration::from_secs(60);

pub struct PaySetup {
    pub base: String,
    pub keys: String,
    pub window: Option<Arc<dyn PayWindow>>,
}

impl Default for PaySetup {
    fn default() -> Self {
        Self {
            base: DEFAULT_PAY_BASE.to_owned(),
            keys: String::new(),
            window: None,
        }
    }
}

pub struct Wiring {
    pub setup: PaySetup,
    pub device_id: String,
    pub net: Net,
    pub auth: Auth,
    pub api: Api,
    pub notifier: Arc<dyn Notifier>,
}

pub fn register(app: &mut Builder, wiring: Wiring) -> AbortHandle {
    let config = PayConfig {
        base: wiring.setup.base,
        app_version: app.config().version.clone(),
        device_id: Some(wiring.device_id),
        source_pay: Some("desktop".to_owned()),
        bundle_keys: wiring.setup.keys,
        tz_offset: tz_offset(),
        pay_window: wiring.setup.window,
        notifier: Some(wiring.notifier),
        ..PayConfig::default()
    };
    let pay = sc_pay::register(app, &wiring.net, &wiring.auth, &wiring.api, config);
    pay.set_recap_window(None);
    follow_tz(app, pay)
}

fn follow_tz(app: &Builder, pay: Pay) -> AbortHandle {
    let mut drawing = app.watch_drawing();
    app.runtime()
        .spawn(async move {
            let mut last = tz_offset();
            pay.set_tz_offset(last);
            loop {
                if !*drawing.borrow() {
                    if drawing.changed().await.is_err() {
                        return;
                    }
                    if !*drawing.borrow_and_update() {
                        continue;
                    }
                    let now = tz_offset();
                    if now != last {
                        tracing::info!(minutes = now, "local utc offset changed");
                        last = now;
                        pay.set_tz_offset(now);
                    }
                }
                let mut ticks = tokio::time::interval(TZ_CHECK);
                ticks.tick().await;
                loop {
                    tokio::select! {
                        biased;
                        changed = drawing.changed() => {
                            if changed.is_err() {
                                return;
                            }
                            if !*drawing.borrow_and_update() {
                                break;
                            }
                        }
                        _ = ticks.tick() => {
                            let now = tz_offset();
                            if now != last {
                                tracing::info!(minutes = now, "local utc offset changed");
                                last = now;
                                pay.set_tz_offset(now);
                            }
                        }
                    }
                }
            }
        })
        .abort_handle()
}

pub fn tz_offset() -> i32 {
    -Local::now().offset().local_minus_utc() / 60
}
