use std::time::Instant;

pub struct PaintTimer {
    shown_at: Option<Instant>,
}

impl PaintTimer {
    pub fn new(started: bool) -> Self {
        Self {
            shown_at: started.then(Instant::now),
        }
    }

    pub fn begin(&mut self) -> Instant {
        let now = Instant::now();
        self.shown_at = Some(now);
        now
    }

    pub fn clear(&mut self) {
        self.shown_at = None;
    }

    pub fn log_recreated(&self, started: Instant, native_ms: f64) {
        tracing::info!(
            native_ms = format_args!("{native_ms:.1}"),
            create_ms = format_args!("{:.1}", started.elapsed().as_secs_f64() * 1000.0),
            "[MainWindow] recreated webview on show"
        );
    }

    pub fn on_page_loaded(&self) {
        if let Some(started) = self.shown_at {
            tracing::info!(
                load_ms = format_args!("{:.1}", started.elapsed().as_secs_f64() * 1000.0),
                "[MainWindow] page loaded"
            );
        }
    }

    pub fn on_first_paint(&mut self) -> Option<f64> {
        let started = self.shown_at.take()?;
        let elapsed_ms = started.elapsed().as_secs_f64() * 1000.0;
        tracing::info!(
            first_paint_ms = format_args!("{elapsed_ms:.1}"),
            "[MainWindow] first paint"
        );
        Some(elapsed_ms)
    }

    pub fn log_snapshot_swap(&self, first_paint_ms: Option<f64>, swap_ms: f64) {
        match first_paint_ms {
            Some(fp) => tracing::info!(
                first_paint_ms = format_args!("{fp:.1}"),
                swap_ms = format_args!("{swap_ms:.2}"),
                "[MainWindow] swapped snapshot to live webview"
            ),
            None => tracing::info!(
                swap_ms = format_args!("{swap_ms:.2}"),
                "[MainWindow] swapped snapshot to live webview"
            ),
        }
    }
}
