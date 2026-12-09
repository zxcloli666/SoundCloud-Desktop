#![cfg(target_os = "linux")]

use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use sc_audio::{Engine, EngineConfig, Event};
use tempfile::TempDir;

const DEADLINE: Duration = Duration::from_secs(10);

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "real OS session, CI step Real OS session"]
async fn linux_pactl_lists_switches_and_watches_pulseaudio_sinks() {
    let pulse = PrivatePulse::start();

    let engine = Engine::start(EngineConfig::default());
    let mut events = engine.subscribe();

    let devices = engine.output_devices().await.unwrap();
    let names: Vec<&str> = devices.iter().map(|d| d.name.as_str()).collect();
    assert!(names.contains(&"scd_sink_a"), "devices={devices:?}");
    assert!(names.contains(&"scd_sink_b"), "devices={devices:?}");
    assert!(
        devices
            .iter()
            .any(|d| d.name == "scd_sink_a" && d.is_default),
        "scd_sink_a should start as default: {devices:?}"
    );

    let _ = engine
        .set_output_device(Some("scd_sink_b".to_owned()))
        .await;
    assert_eq!(pulse.default_sink(), "scd_sink_b");

    let refreshed = engine.output_devices().await.unwrap();
    assert!(
        refreshed
            .iter()
            .any(|d| d.name == "scd_sink_b" && d.is_default),
        "scd_sink_b should now be default: {refreshed:?}"
    );

    engine.follow_default_output(true);
    pulse.set_default_sink("scd_sink_a");
    let saw_watch_event = tokio::time::timeout(DEADLINE, async {
        loop {
            match events.recv().await {
                Ok(Event::DefaultOutputChanged { name }) if name == "scd_sink_a" => return true,
                Ok(Event::Error { .. }) => return true,
                Ok(_) => {}
                Err(_) => return false,
            }
        }
    })
    .await
    .unwrap_or(false);
    assert!(saw_watch_event, "pactl subscribe watcher did not react");
    assert_eq!(pulse.default_sink(), "scd_sink_a");
}

struct PrivatePulse {
    _dir: TempDir,
    child: Child,
    server: String,
}

impl PrivatePulse {
    fn start() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let runtime = dir.path().join("run");
        let state = dir.path().join("state");
        let config = dir.path().join("cfg");
        std::fs::create_dir_all(&runtime).unwrap();
        std::fs::create_dir_all(&state).unwrap();
        std::fs::create_dir_all(&config).unwrap();

        let socket = dir.path().join("pulse.sock");
        let server = format!("unix:{}", socket.display());
        let child = Command::new("pulseaudio")
            .args([
                "--daemonize=no",
                "--disallow-exit",
                "--exit-idle-time=-1",
                "--use-pid-file=no",
                "--disable-shm=yes",
                "--fail",
                "-n",
                "-L",
                &format!("module-native-protocol-unix socket={}", socket.display()),
                "-L",
                "module-null-sink sink_name=scd_sink_a sink_properties=device.description=SCD_Sink_A",
                "-L",
                "module-null-sink sink_name=scd_sink_b sink_properties=device.description=SCD_Sink_B",
                "-L",
                "module-default-device-restore",
            ])
            .env("PULSE_RUNTIME_PATH", &runtime)
            .env("PULSE_STATE_PATH", &state)
            .env("PULSE_CONFIG_PATH", &config)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("pulseaudio must start");

        wait_for_socket(&socket);
        unsafe {
            std::env::set_var("PULSE_SERVER", &server);
        }
        Self {
            _dir: dir,
            child,
            server,
        }
    }

    fn default_sink(&self) -> String {
        let out = Command::new("pactl")
            .arg("get-default-sink")
            .env("PULSE_SERVER", &self.server)
            .output()
            .expect("pactl get-default-sink");
        assert!(out.status.success());
        String::from_utf8_lossy(&out.stdout).trim().to_owned()
    }

    fn set_default_sink(&self, name: &str) {
        let status = Command::new("pactl")
            .args(["set-default-sink", name])
            .env("PULSE_SERVER", &self.server)
            .status()
            .expect("pactl set-default-sink");
        assert!(status.success());
    }
}

impl Drop for PrivatePulse {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn wait_for_socket(path: &Path) {
    let start = Instant::now();
    while !path.exists() {
        assert!(
            start.elapsed() < DEADLINE,
            "pulseaudio socket {} did not appear",
            path.display()
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}
