use std::path::PathBuf;
use std::time::Duration;

use scd_surface::tao::event_loop::EventLoopProxy;
use scd_surface::{PresentStats, SurfaceEvent, SurfaceInput, WindowMode};

pub struct CliArgs {
    pub mode: WindowMode,
    pub click_through: bool,
    pub animate: bool,
    pub vibrancy: bool,
    pub compatibility: bool,
    pub max_fps: Option<f32>,
    pub position: Option<(f64, f64)>,
    pub dump_path: PathBuf,
    pub dump_and_exit: bool,
    pub exit_after: Option<Duration>,
}

pub fn parse_args() -> CliArgs {
    let mut args = CliArgs {
        mode: WindowMode::Normal,
        click_through: false,
        animate: false,
        vibrancy: false,
        compatibility: false,
        max_fps: None,
        position: None,
        dump_path: std::env::temp_dir().join("scd-native-paint-demo.png"),
        dump_and_exit: false,
        exit_after: None,
    };
    let mut it = std::env::args().skip(1);
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--mode" => {
                if let Some(m) = it.next() {
                    args.mode = if m == "overlay" {
                        WindowMode::OverlayNoFocus
                    } else {
                        WindowMode::Normal
                    };
                }
            }
            "--click-through" => args.click_through = true,
            "--animate" => args.animate = true,
            "--vibrancy" => args.vibrancy = true,
            "--compatibility" => args.compatibility = true,
            "--max-fps" => {
                if let Some(v) = it.next()
                    && let Ok(fps) = v.parse::<f32>()
                {
                    args.max_fps = Some(fps);
                }
            }
            "--dump" => {
                if let Some(p) = it.next() {
                    args.dump_path = PathBuf::from(p);
                }
            }
            "--dump-and-exit" => args.dump_and_exit = true,
            "--position" => {
                if let Some(val) = it.next()
                    && let Some((xs, ys)) = val.split_once(',')
                    && let (Ok(x), Ok(y)) = (xs.parse::<f64>(), ys.parse::<f64>())
                {
                    args.position = Some((x, y));
                }
            }
            "--exit-after" => {
                if let Some(s) = it.next()
                    && let Ok(secs) = s.parse::<f64>()
                {
                    args.exit_after = Some(Duration::from_secs_f64(secs.max(0.1)));
                }
            }
            _ => {}
        }
    }
    args
}

pub fn spawn_exit_timer(dur: Duration, proxy: EventLoopProxy<SurfaceEvent>) {
    let _ = std::thread::Builder::new()
        .name("scd-demo-exit".into())
        .spawn(move || {
            std::thread::sleep(dur);
            let _ = proxy.send_event(SurfaceEvent::Input(SurfaceInput::CloseRequested));
        });
}

pub fn print_stats(
    elapsed_s: f64,
    total: u64,
    post_init: u64,
    clicks: u64,
    frame_times_ms: &[f64],
    present: PresentStats,
    wl_callbacks: u64,
) {
    let mut sorted = frame_times_ms.to_vec();
    sorted.sort_by(|a, b| a.total_cmp(b));
    let p50 = sorted.get(sorted.len() / 2).copied().unwrap_or(0.0);
    let p95 = sorted
        .get((sorted.len() * 95) / 100)
        .copied()
        .unwrap_or(0.0);
    let avg_bytes = present.total_bytes.checked_div(present.frames).unwrap_or(0);
    println!(
        "DEMO_STATS elapsed_s={elapsed_s:.2} total_renders={total} post_init_renders={post_init} clicks={clicks} frames={} p50_ms={p50:.3} p95_ms={p95:.3} last_bytes={} avg_bytes={} wl_callbacks={wl_callbacks}",
        sorted.len(),
        present.last_bytes,
        avg_bytes,
    );
}
