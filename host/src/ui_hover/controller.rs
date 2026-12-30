use std::sync::{Arc, Mutex, PoisonError};
use tokio::task::AbortHandle;

#[derive(Default)]
pub(super) struct HoverController {
    state: Mutex<HoverState>,
    pub(super) dispatch: tokio::sync::Mutex<()>,
    pub(super) stop: tokio::sync::Notify,
}

#[derive(Default)]
struct HoverState {
    task: Option<AbortHandle>,
    active: bool,
    pending_stop: Option<bool>,
}

pub(crate) struct HoverTask {
    controller: Arc<HoverController>,
    handle: AbortHandle,
}

impl HoverTask {
    pub(crate) fn cancel(self) {
        let mut state = self.controller.lock();
        if state
            .task
            .as_ref()
            .is_some_and(|task| task.id() == self.handle.id())
        {
            self.handle.abort();
            state.task = None;
            if state.active {
                state.pending_stop.get_or_insert(false);
                self.controller.stop.notify_one();
            }
        }
    }

    #[cfg(test)]
    pub(crate) fn pending(handle: AbortHandle) -> Self {
        Arc::new(HoverController::default()).replace(handle)
    }
}

impl HoverController {
    fn lock(&self) -> std::sync::MutexGuard<'_, HoverState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn take_stop(&self) -> Option<bool> {
        let mut state = self.lock();
        let stop = state.pending_stop.take();
        if stop.is_some() {
            state.active = false;
        }
        stop
    }

    pub(super) fn clear(&self, hard: bool) {
        let mut state = self.lock();
        state.pending_stop = Some(hard || state.pending_stop == Some(true));
        if let Some(task) = state.task.take() {
            task.abort();
        }
    }

    pub(super) fn begin_preview(&self) -> bool {
        let mut state = self.lock();
        if state
            .task
            .as_ref()
            .is_none_or(|task| task.id() != tokio::task::id())
        {
            return false;
        }
        state.active = true;
        state.pending_stop = None;
        true
    }

    pub(super) fn replace(self: &Arc<Self>, handle: AbortHandle) -> HoverTask {
        if let Some(prev) = self.lock().task.replace(handle.clone()) {
            prev.abort();
        }
        HoverTask {
            controller: self.clone(),
            handle,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn cancelling_during_debounce_does_not_dispatch_stop() {
        let controller = Arc::new(HoverController::default());
        let pending = tokio::spawn(std::future::pending::<()>());
        let task = controller.replace(pending.abort_handle());
        task.cancel();
        assert!(pending.await.unwrap_err().is_cancelled());
        assert_eq!(controller.take_stop(), None);
    }

    #[tokio::test]
    async fn leaving_after_dispatch_only_stops_the_owned_preview() {
        let controller = Arc::new(HoverController::default());
        let started = Arc::new(tokio::sync::Notify::new());
        let owner = controller.clone();
        let ready = started.clone();
        let finished = tokio::spawn(async move {
            ready.notified().await;
            assert!(owner.begin_preview());
        });
        let task = controller.replace(finished.abort_handle());
        started.notify_one();
        finished.await.unwrap();
        task.cancel();
        assert_eq!(controller.take_stop(), Some(false));

        let old = controller.replace(tokio::spawn(async {}).abort_handle());
        let next = tokio::spawn(std::future::pending::<()>());
        let latest = controller.replace(next.abort_handle());
        old.cancel();
        assert_eq!(controller.take_stop(), None);
        latest.cancel();
        assert!(next.await.unwrap_err().is_cancelled());
        assert_eq!(controller.take_stop(), None);
    }

    #[tokio::test]
    async fn cancelling_replacement_during_debounce_stops_active_preview() {
        let controller = Arc::new(HoverController::default());
        let gate = Arc::new(tokio::sync::Notify::new());
        let owner = controller.clone();
        let ready = gate.clone();
        let first = tokio::spawn(async move {
            ready.notified().await;
            assert!(owner.begin_preview());
        });
        let _first_task = controller.replace(first.abort_handle());
        gate.notify_one();
        first.await.unwrap();

        let second = tokio::spawn(std::future::pending::<()>());
        let second_task = controller.replace(second.abort_handle());
        second_task.cancel();
        assert!(second.await.unwrap_err().is_cancelled());
        assert_eq!(controller.take_stop(), Some(false));
    }

    #[tokio::test]
    async fn leaving_interrupts_an_active_dispatch_before_the_next_hover() {
        let controller = Arc::new(HoverController::default());
        let started = Arc::new(tokio::sync::Notify::new());
        let owner = controller.clone();
        let ready = started.clone();
        let active = tokio::spawn(async move {
            let _guard = owner.dispatch.lock().await;
            ready.notify_one();
            std::future::pending::<()>().await;
        });
        controller.replace(active.abort_handle());
        started.notified().await;
        controller.clear(true);
        let next = tokio::spawn(std::future::pending::<()>());
        let newer = controller.replace(next.abort_handle());
        let _guard = tokio::time::timeout(
            std::time::Duration::from_secs(2),
            controller.dispatch.lock(),
        )
        .await
        .unwrap();
        assert!(active.await.unwrap_err().is_cancelled());
        assert_eq!(controller.take_stop(), Some(true));
        assert!(!next.is_finished());
        newer.cancel();
        assert!(next.await.unwrap_err().is_cancelled());
    }
}
