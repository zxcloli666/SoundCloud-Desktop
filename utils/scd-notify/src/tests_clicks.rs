use std::sync::{Arc, Mutex};

use sc_notify::Notifier;

use crate::driver::{NotifyDriver, PreparedAlert};
use crate::{NotifyConfig, NotifyHandle};

struct NullDriver;

impl NotifyDriver for NullDriver {
    fn show(&self, _: &PreparedAlert) {}
}

#[tokio::test]
async fn multiple_click_handlers_all_receive_clicks() {
    let handle = NotifyHandle::new(
        NotifyConfig::custom(Box::new(NullDriver)),
        tokio::runtime::Handle::current(),
    );
    let first = Arc::new(Mutex::new(Vec::<String>::new()));
    let second = Arc::new(Mutex::new(Vec::<String>::new()));
    let f = Arc::clone(&first);
    let s = Arc::clone(&second);
    handle.on_click(Arc::new(move |id| f.lock().unwrap().push(id.to_owned())));
    handle.on_click(Arc::new(move |id| s.lock().unwrap().push(id.to_owned())));

    handle.clicked("releases:1");
    handle.clicked("chat:7");

    assert_eq!(
        first.lock().unwrap().as_slice(),
        &["releases:1".to_owned(), "chat:7".to_owned()]
    );
    assert_eq!(
        second.lock().unwrap().as_slice(),
        &["releases:1".to_owned(), "chat:7".to_owned()]
    );
}

#[tokio::test]
async fn click_handler_can_register_another_handler_without_deadlock() {
    let handle = NotifyHandle::new(
        NotifyConfig::custom(Box::new(NullDriver)),
        tokio::runtime::Handle::current(),
    );
    let added = Arc::new(Mutex::new(Vec::<String>::new()));
    let handle_clone = handle.clone();
    let added_clone = Arc::clone(&added);
    handle.on_click(Arc::new(move |_| {
        let sink = Arc::clone(&added_clone);
        handle_clone.on_click(Arc::new(move |id| {
            sink.lock().unwrap().push(id.to_owned());
        }));
    }));

    handle.clicked("first");
    assert!(added.lock().unwrap().is_empty());

    handle.clicked("second");
    assert_eq!(added.lock().unwrap().as_slice(), &["second".to_owned()]);
}
