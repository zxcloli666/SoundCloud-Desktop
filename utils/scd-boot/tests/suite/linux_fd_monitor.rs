use std::fs::File;
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use scd_boot::linux::{read_fd_snapshot, start_fd_monitor};
use tokio::sync::Notify;
use tracing::span::{Attributes, Id, Record};
use tracing::{Event, Level, Metadata, Subscriber};

const CHILD_ENV: &str = "SCD_FD_MONITOR_CHILD";
const DEADLINE: Duration = Duration::from_secs(10);

#[test]
fn fd_monitor_logs_startup_warn_70pct_and_critical_85pct_pressure_buckets() {
    if std::env::var_os(CHILD_ENV).is_some() {
        run_child_monitor_checks();
        return;
    }
    let exe = std::env::current_exe().unwrap();
    let output = Command::new(exe)
        .args([
            "--exact",
            "linux_fd_monitor::fd_monitor_logs_startup_warn_70pct_and_critical_85pct_pressure_buckets",
            "--nocapture",
        ])
        .env(CHILD_ENV, "1")
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success() && stdout.contains("1 passed"),
        "fd monitor child failed:\nstdout: {stdout}\nstderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn run_child_monitor_checks() {
    let baseline = read_fd_snapshot().unwrap();
    let soft_target = (baseline.open as u64 + 40).min(baseline.hard_limit);
    let next_limit = libc::rlimit {
        rlim_cur: soft_target as libc::rlim_t,
        rlim_max: baseline.hard_limit as libc::rlim_t,
    };
    let rc = unsafe { libc::setrlimit(libc::RLIMIT_NOFILE, &next_limit) };
    assert_eq!(rc, 0, "setrlimit in child process failed");

    let events = Arc::new(Mutex::new(Vec::<(Level, String)>::new()));
    let wake = Arc::new(Notify::new());
    let _sub = tracing::subscriber::set_default(LogCapture {
        events: Arc::clone(&events),
        wake: Arc::clone(&wake),
    });

    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();

    rt.block_on(async move {
        let handle = tokio::runtime::Handle::current();

        let mon_normal = start_fd_monitor(&handle).expect("fd monitor must start on Linux");
        wait_log(&events, &wake, |level, msg| {
            *level == Level::INFO && msg.contains("[FD] Monitor started")
        })
        .await;
        mon_normal.abort();

        let mut held = Vec::new();
        let warn_goal = ((soft_target * 75) / 100) as usize;
        while read_fd_snapshot().unwrap().open < warn_goal {
            held.push(File::open("/dev/null").unwrap());
        }
        events.lock().unwrap().clear();
        let mon_warn = start_fd_monitor(&handle).unwrap();
        wait_log(&events, &wake, |level, msg| {
            *level == Level::WARN && msg.contains("[FD] High descriptor pressure")
        })
        .await;
        mon_warn.abort();

        let crit_goal = ((soft_target * 90) / 100).max(soft_target.saturating_sub(3)) as usize;
        while read_fd_snapshot().unwrap().open < crit_goal {
            held.push(File::open("/dev/null").unwrap());
        }
        events.lock().unwrap().clear();
        let mon_crit = start_fd_monitor(&handle).unwrap();
        wait_log(&events, &wake, |level, msg| {
            *level == Level::ERROR && msg.contains("[FD] Critical descriptor pressure")
        })
        .await;
        mon_crit.abort();
        drop(held);
    });
}

async fn wait_log(
    events: &Arc<Mutex<Vec<(Level, String)>>>,
    wake: &Arc<Notify>,
    pred: impl Fn(&Level, &str) -> bool,
) {
    let start = Instant::now();
    loop {
        let notified = wake.notified();
        tokio::pin!(notified);
        notified.as_mut().enable();
        if events.lock().unwrap().iter().any(|(l, m)| pred(l, m)) {
            return;
        }
        let remaining = DEADLINE
            .checked_sub(start.elapsed())
            .expect("timed out waiting for FD monitor log");
        tokio::time::timeout(remaining, notified)
            .await
            .expect("timed out waiting for FD monitor log");
    }
}

struct LogCapture {
    events: Arc<Mutex<Vec<(Level, String)>>>,
    wake: Arc<Notify>,
}

struct MsgVisitor(String);

impl tracing::field::Visit for MsgVisitor {
    fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn std::fmt::Debug) {
        use std::fmt::Write;
        let _ = write!(self.0, "{}={value:?} ", field.name());
    }
}

impl Subscriber for LogCapture {
    fn enabled(&self, _metadata: &Metadata<'_>) -> bool {
        true
    }
    fn new_span(&self, _span: &Attributes<'_>) -> Id {
        Id::from_u64(1)
    }
    fn record(&self, _span: &Id, _values: &Record<'_>) {}
    fn record_follows_from(&self, _span: &Id, _follows: &Id) {}
    fn event(&self, event: &Event<'_>) {
        let mut visitor = MsgVisitor(String::new());
        event.record(&mut visitor);
        self.events
            .lock()
            .unwrap()
            .push((*event.metadata().level(), visitor.0));
        self.wake.notify_waiters();
    }
    fn enter(&self, _span: &Id) {}
    fn exit(&self, _span: &Id) {}
}
