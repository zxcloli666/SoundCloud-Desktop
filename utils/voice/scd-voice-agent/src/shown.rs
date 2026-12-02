use std::sync::{Arc, Mutex, PoisonError};

use sc_app::Slice;
use serde::Serialize;

pub struct Shown<T> {
    slice: Slice<T>,
    lock: Arc<Mutex<()>>,
}

impl<T> Clone for Shown<T> {
    fn clone(&self) -> Self {
        Self {
            slice: self.slice.clone(),
            lock: self.lock.clone(),
        }
    }
}

impl<T: Serialize + Clone + PartialEq> Shown<T> {
    pub fn new(slice: Slice<T>) -> Self {
        Self {
            slice,
            lock: Arc::default(),
        }
    }

    pub fn get(&self) -> T {
        self.slice.get()
    }

    pub fn change(&self, change: impl FnOnce(&mut T)) -> bool {
        let _guard = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        let mut next = self.slice.get();
        change(&mut next);
        if self.slice.read(|current| *current == next) {
            return false;
        }
        self.slice.set(next);
        true
    }

    pub fn put(&self, value: T) -> bool {
        self.change(|current| *current = value)
    }
}
