use std::sync::{Arc, Mutex, PoisonError};

use sc_app::Slice;
use sc_store::Doc;
use serde::Serialize;

type View<T, S> = Arc<dyn Fn(&T) -> S + Send + Sync>;

pub struct Held<T: Serialize + Send + Sync + 'static, S> {
    doc: Doc<T>,
    slice: Slice<S>,
    view: View<T, S>,
    lock: Arc<Mutex<()>>,
}

impl<T: Serialize + Send + Sync + 'static, S> Clone for Held<T, S> {
    fn clone(&self) -> Self {
        Self {
            doc: self.doc.clone(),
            slice: self.slice.clone(),
            view: self.view.clone(),
            lock: self.lock.clone(),
        }
    }
}

impl<T, S> Held<T, S>
where
    T: Serialize + Clone + PartialEq + Send + Sync + 'static,
    S: Serialize + Clone + PartialEq,
{
    pub fn new(doc: Doc<T>, slice: Slice<S>, view: View<T, S>) -> Self {
        Self {
            doc,
            slice,
            view,
            lock: Arc::default(),
        }
    }

    pub fn get(&self) -> T {
        self.doc.get()
    }

    pub fn doc(&self) -> &Doc<T> {
        &self.doc
    }

    pub fn change<R, E>(&self, change: impl FnOnce(&mut T) -> Result<R, E>) -> Result<R, E> {
        let _guard = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        let current = self.doc.get();
        let mut next = current.clone();
        let out = change(&mut next)?;
        let shown = (self.view)(&next);
        if next != current {
            self.doc.set(next);
        }
        if shown != self.slice.get() {
            self.slice.set(shown);
        }
        Ok(out)
    }
}
