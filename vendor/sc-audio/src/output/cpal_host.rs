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
                .name("audio-cpal".into())
                .spawn(move || {
                    for job in rx {
                        let _ = catch_unwind(AssertUnwindSafe(job));
                    }
                })
                .expect("spawn audio-cpal");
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

#[cfg(test)]
mod tests {
    use std::thread;

    use super::run;

    #[test]
    fn runs_jobs_from_multiple_threads() {
        let first = thread::spawn(|| run(|| thread::current().id()).unwrap())
            .join()
            .unwrap();
        let second = thread::spawn(|| run(|| thread::current().id()).unwrap())
            .join()
            .unwrap();
        #[cfg(target_os = "windows")]
        assert_eq!(first, second);
        #[cfg(not(target_os = "windows"))]
        assert_ne!(first, second);
    }
}
