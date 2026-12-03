#[cfg(target_os = "windows")]
mod worker {
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::sync::OnceLock;
    use std::sync::mpsc::{Sender, channel};

    type Job = Box<dyn FnOnce() + Send>;

    static WORKER: OnceLock<Sender<Job>> = OnceLock::new();

    fn sender() -> &'static Sender<Job> {
        WORKER.get_or_init(|| {
            let (tx, rx) = channel::<Job>();
            std::thread::Builder::new()
                .name("voice-cpal".into())
                .spawn(move || {
                    for job in rx {
                        let _ = catch_unwind(AssertUnwindSafe(job));
                    }
                })
                .expect("spawn voice-cpal");
            tx
        })
    }

    pub fn run<T: Send + 'static>(job: impl FnOnce() -> T + Send + 'static) -> Option<T> {
        let (tx, rx) = channel();
        sender()
            .send(Box::new(move || {
                let _ = tx.send(job());
            }))
            .ok()?;
        rx.recv().ok()
    }
}

pub fn run<T: Send + 'static>(job: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    #[cfg(target_os = "windows")]
    {
        worker::run(job)
    }
    #[cfg(not(target_os = "windows"))]
    {
        Some(job())
    }
}
