use std::io::ErrorKind;
use std::sync::Arc;

use tokio::sync::watch;

use crate::cover::{CoverCache, Covers};
use crate::file::TextFile;
use crate::input::Input;
use crate::server::{self, Listener, Shared};
use crate::snapshot::Snapshot;
use crate::status::{ObsError, ObsStatus};

pub(crate) struct Runner {
    pub input: watch::Receiver<Input>,
    pub stop: watch::Receiver<bool>,
    pub status: watch::Sender<ObsStatus>,
    pub covers: Arc<dyn Covers>,
}

pub(crate) struct Core {
    snapshots: watch::Sender<Arc<Snapshot>>,
    covers: Arc<CoverCache>,
    file: TextFile,
    server: Option<Listener>,
    asked: Option<u16>,
    error: Option<ObsError>,
    status: watch::Sender<ObsStatus>,
}

impl Runner {
    pub(crate) async fn run(self) {
        let Runner {
            mut input,
            mut stop,
            status,
            covers,
        } = self;
        let mut current = input.borrow_and_update().clone();
        let (mut core, shared) = Core::new(&current, covers, status);
        loop {
            core.apply(&current, &shared).await;
            tokio::select! {
                changed = input.changed() => if changed.is_err() {
                    break;
                },
                _ = stop.wait_for(|stopped| *stopped) => break,
            }
            current = input.borrow_and_update().clone();
        }
        core.close().await;
    }
}

impl Core {
    pub(crate) fn new(
        first: &Input,
        covers: Arc<dyn Covers>,
        status: watch::Sender<ObsStatus>,
    ) -> (Self, Shared) {
        let (snapshots, receiver) = watch::channel(Arc::new(Snapshot::of(first, 0)));
        let covers = Arc::new(CoverCache::new(covers));
        let shared = Shared {
            snapshots: receiver,
            covers: covers.clone(),
        };
        let core = Self {
            snapshots,
            covers,
            file: TextFile::default(),
            server: None,
            asked: None,
            error: None,
            status,
        };
        (core, shared)
    }

    pub(crate) async fn close(&mut self) {
        self.file.leave();
        if let Some(listener) = self.server.take() {
            listener.stop().await;
        }
    }

    pub(crate) async fn apply(&mut self, input: &Input, shared: &Shared) {
        let snapshot = self.publish(input);
        let txt_error = self.file.sync(input.prefs.txt.as_deref(), &snapshot.text());
        let wanted = input.prefs.server.then_some(input.prefs.port);
        self.serve(wanted, shared).await;
        let status = ObsStatus {
            running: self.server.is_some(),
            port: self
                .server
                .as_ref()
                .map_or(input.prefs.port, Listener::port),
            error: self.error,
            txt_error,
            preview: snapshot.preview(),
        };
        self.status.send_if_modified(|current| {
            let changed = *current != status;
            if changed {
                *current = status;
            }
            changed
        });
    }

    fn publish(&self, input: &Input) -> Arc<Snapshot> {
        let before = self.snapshots.borrow().clone();
        let mut next = Snapshot::of(input, before.seq);
        let heard = next.differs_from(&before);
        if heard {
            next.seq += 1;
        }
        let next = Arc::new(next);
        self.snapshots.send_if_modified(|current| {
            *current = next.clone();
            heard
        });
        if heard {
            self.covers.release_unless(next.artwork());
        }
        next
    }

    async fn serve(&mut self, wanted: Option<u16>, shared: &Shared) {
        if wanted == self.asked {
            return;
        }
        self.asked = wanted;
        self.error = None;
        if let Some(listener) = self.server.take() {
            listener.stop().await;
        }
        let Some(port) = wanted else {
            return;
        };
        match server::start(port, shared.clone()).await {
            Ok(listener) => self.server = Some(listener),
            Err(error) => {
                tracing::warn!(port, %error, "obs server did not start");
                self.error = Some(if error.kind() == ErrorKind::AddrInUse {
                    ObsError::InUse
                } else {
                    ObsError::Failed
                });
            }
        }
    }
}
