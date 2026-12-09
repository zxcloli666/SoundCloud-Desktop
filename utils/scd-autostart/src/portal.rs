use std::collections::HashMap;
use std::path::Path;
use std::time::Duration;

use futures_util::StreamExt;
use zbus::zvariant::{OwnedValue, Value};
use zbus::{Connection, Proxy};

use crate::LOGIN_ARG;

const DESTINATION: &str = "org.freedesktop.portal.Desktop";
const OBJECT_PATH: &str = "/org/freedesktop/portal/desktop";
const BACKGROUND: &str = "org.freedesktop.portal.Background";
const REQUEST: &str = "org.freedesktop.portal.Request";
const DEFAULT_REASON: &str = "Start SoundCloud Desktop when you sign in";
const RESPONSE_TIMEOUT: Duration = Duration::from_secs(120);

pub fn is_sandboxed() -> bool {
    Path::new("/.flatpak-info").exists()
}

pub async fn request_autostart(command: &str, enabled: bool, reason: &str) -> Result<bool, String> {
    tokio::time::timeout(
        RESPONSE_TIMEOUT,
        request_background(command, enabled, reason),
    )
    .await
    .map_err(|_| "background portal did not answer".to_owned())?
}

async fn request_background(command: &str, enabled: bool, reason: &str) -> Result<bool, String> {
    let connection = Connection::session().await.map_err(|e| e.to_string())?;
    let sender = connection
        .unique_name()
        .ok_or("session bus gave no unique name")?
        .trim_start_matches(':')
        .replace('.', "_");
    let token = format!("scd_{}", uuid::Uuid::new_v4().simple());
    let request_path = format!("{OBJECT_PATH}/request/{sender}/{token}");
    let request = Proxy::new(&connection, DESTINATION, request_path, REQUEST)
        .await
        .map_err(|e| e.to_string())?;
    let mut responses = request
        .receive_signal("Response")
        .await
        .map_err(|e| e.to_string())?;

    let reason = if reason.trim().is_empty() {
        DEFAULT_REASON
    } else {
        reason
    };
    let options = HashMap::from([
        ("handle_token", Value::from(token.as_str())),
        ("reason", Value::from(reason)),
        ("autostart", Value::from(enabled)),
        ("commandline", Value::from(vec![command, LOGIN_ARG])),
        ("dbus-activatable", Value::from(false)),
    ]);
    connection
        .call_method(
            Some(DESTINATION),
            OBJECT_PATH,
            Some(BACKGROUND),
            "RequestBackground",
            &("", options),
        )
        .await
        .map_err(|e| e.to_string())?;

    let response = responses
        .next()
        .await
        .ok_or("background portal closed the request")?;
    let (code, results): (u32, HashMap<String, OwnedValue>) =
        response.body().deserialize().map_err(|e| e.to_string())?;
    if code == 1 && enabled {
        return Ok(false);
    }
    if code != 0 {
        return Err("background permission was denied".to_owned());
    }
    Ok(results
        .get("autostart")
        .and_then(|value| bool::try_from(value).ok())
        .unwrap_or(false))
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::io::{BufRead, BufReader};
    use std::process::{Child, Command, Stdio};
    use std::sync::{Arc, Mutex};

    use zbus::zvariant::{OwnedObjectPath, OwnedValue, Value};
    use zbus::{Connection, interface};

    use super::*;

    #[tokio::test]
    #[ignore = "real OS session, CI step Real OS session"]
    async fn background_portal_request_round_trips_grant_cancel_disable_and_deny() {
        let _bus = PrivateBus::start();
        let seen = Arc::new(Mutex::new(Vec::<RecordedRequest>::new()));
        let outcomes = Arc::new(Mutex::new(std::collections::VecDeque::from([
            (0u32, true),
            (1u32, false),
            (0u32, false),
            (2u32, false),
        ])));
        let _service = zbus::connection::Builder::session()
            .unwrap()
            .name(DESTINATION)
            .unwrap()
            .serve_at(
                OBJECT_PATH,
                FakeBackgroundPortal {
                    seen: Arc::clone(&seen),
                    outcomes: Arc::clone(&outcomes),
                },
            )
            .unwrap()
            .build()
            .await
            .unwrap();

        let granted = request_autostart("soundcloud-desktop", true, "Launch at login")
            .await
            .unwrap();
        assert!(granted);

        let canceled = request_autostart("soundcloud-desktop", true, "")
            .await
            .unwrap();
        assert!(!canceled);

        let disabled = request_autostart("soundcloud-desktop", false, "Turn off")
            .await
            .unwrap();
        assert!(!disabled);

        let denied = request_autostart("soundcloud-desktop", true, "Denied").await;
        assert!(denied.is_err());

        let recorded = seen.lock().unwrap();
        assert_eq!(recorded.len(), 4);
        assert!(recorded[0].autostart);
        assert_eq!(recorded[0].reason, "Launch at login");
        assert_eq!(
            recorded[0].commandline,
            vec!["soundcloud-desktop".to_owned(), LOGIN_ARG.to_owned()]
        );
        assert!(!recorded[0].dbus_activatable);
        assert_eq!(recorded[1].reason, DEFAULT_REASON);
        assert!(!recorded[2].autostart);
    }

    struct RecordedRequest {
        reason: String,
        autostart: bool,
        commandline: Vec<String>,
        dbus_activatable: bool,
    }

    struct FakeBackgroundPortal {
        seen: Arc<Mutex<Vec<RecordedRequest>>>,
        outcomes: Arc<Mutex<std::collections::VecDeque<(u32, bool)>>>,
    }

    #[interface(name = "org.freedesktop.portal.Background")]
    impl FakeBackgroundPortal {
        async fn request_background(
            &self,
            #[zbus(header)] header: zbus::message::Header<'_>,
            #[zbus(connection)] conn: &Connection,
            _parent_window: String,
            options: HashMap<String, OwnedValue>,
        ) -> zbus::fdo::Result<OwnedObjectPath> {
            let token = String::try_from(options.get("handle_token").unwrap().try_clone().unwrap())
                .unwrap();
            let reason =
                String::try_from(options.get("reason").unwrap().try_clone().unwrap()).unwrap();
            let autostart = bool::try_from(options.get("autostart").unwrap()).unwrap();
            let commandline =
                Vec::<String>::try_from(options.get("commandline").unwrap().try_clone().unwrap())
                    .unwrap();
            let dbus_activatable =
                bool::try_from(options.get("dbus-activatable").unwrap()).unwrap();
            self.seen.lock().unwrap().push(RecordedRequest {
                reason,
                autostart,
                commandline,
                dbus_activatable,
            });
            let sender_name = header.sender().unwrap().to_owned();
            let sender_part = sender_name
                .as_str()
                .trim_start_matches(':')
                .replace('.', "_");
            let req_path = format!("{OBJECT_PATH}/request/{sender_part}/{token}");
            let (code, granted) = self.outcomes.lock().unwrap().pop_front().unwrap();
            let conn = conn.clone();
            let path_for_signal = req_path.clone();
            tokio::spawn(async move {
                let mut results: HashMap<&str, Value<'_>> = HashMap::new();
                if code == 0 {
                    results.insert("autostart", Value::from(granted));
                    results.insert("background", Value::from(granted));
                }
                let _ = conn
                    .emit_signal(
                        Some(sender_name.as_str()),
                        path_for_signal.as_str(),
                        REQUEST,
                        "Response",
                        &(code, results),
                    )
                    .await;
            });
            Ok(OwnedObjectPath::try_from(req_path).unwrap())
        }
    }

    struct PrivateBus {
        child: Child,
    }

    impl PrivateBus {
        fn start() -> Self {
            let mut child = Command::new("dbus-daemon")
                .args(["--session", "--nofork", "--nopidfile", "--print-address=1"])
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
                .expect("dbus-daemon must start");
            let stdout = child.stdout.take().unwrap();
            let mut address = String::new();
            BufReader::new(stdout).read_line(&mut address).unwrap();
            let address = address.trim().to_owned();
            assert!(!address.is_empty(), "dbus-daemon printed empty address");
            unsafe {
                std::env::set_var("DBUS_SESSION_BUS_ADDRESS", &address);
            }
            Self { child }
        }
    }

    impl Drop for PrivateBus {
        fn drop(&mut self) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}
