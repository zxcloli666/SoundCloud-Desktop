use std::collections::HashMap;
use std::ptr::NonNull;
use std::sync::{Arc, Mutex, PoisonError};

use block2::{DynBlock, RcBlock};
use objc2::rc::Retained;
use objc2::runtime::{Bool, ProtocolObject};
use objc2::{AllocAnyThread, DefinedClass, define_class, msg_send};
use objc2_foundation::{NSBundle, NSError, NSObject, NSObjectProtocol, NSString};
use objc2_user_notifications::{
    UNAuthorizationOptions, UNAuthorizationStatus, UNMutableNotificationContent, UNNotification,
    UNNotificationDefaultActionIdentifier, UNNotificationPresentationOptions,
    UNNotificationRequest, UNNotificationResponse, UNNotificationSettings,
    UNUserNotificationCenter, UNUserNotificationCenterDelegate,
};

use crate::driver::{ClickCallback, NotifyDriver, NotifyStatus, PreparedAlert};
use crate::macos_banner;
use crate::platform::MainThread;

const MAX_TRACKED_IDS: usize = 256;

struct DelegateIvars {
    on_click: ClickCallback,
    ids: Arc<Mutex<HashMap<String, String>>>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[name = "ScdNotifyDelegate"]
    #[ivars = DelegateIvars]
    struct NotifyDelegate;

    unsafe impl NSObjectProtocol for NotifyDelegate {}

    unsafe impl UNUserNotificationCenterDelegate for NotifyDelegate {
        #[unsafe(method(userNotificationCenter:willPresentNotification:withCompletionHandler:))]
        fn will_present(
            &self,
            _center: &UNUserNotificationCenter,
            _notification: &UNNotification,
            completion_handler: &DynBlock<dyn Fn(UNNotificationPresentationOptions)>,
        ) {
            completion_handler
                .call((UNNotificationPresentationOptions::Banner
                    | UNNotificationPresentationOptions::List,));
        }

        #[unsafe(method(userNotificationCenter:didReceiveNotificationResponse:withCompletionHandler:))]
        fn did_receive(
            &self,
            _center: &UNUserNotificationCenter,
            response: &UNNotificationResponse,
            completion_handler: &DynBlock<dyn Fn()>,
        ) {
            let action = response.actionIdentifier();
            let default_action = unsafe { UNNotificationDefaultActionIdentifier };
            if *action == *default_action {
                let request_id = response.notification().request().identifier().to_string();
                let alert_id = self
                    .ivars()
                    .ids
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .get(&request_id)
                    .cloned()
                    .unwrap_or(request_id);
                (self.ivars().on_click)(&alert_id);
            }
            completion_handler.call(());
        }
    }
);

impl NotifyDelegate {
    fn new(on_click: ClickCallback, ids: Arc<Mutex<HashMap<String, String>>>) -> Retained<Self> {
        let this = Self::alloc().set_ivars(DelegateIvars { on_click, ids });
        unsafe { msg_send![super(this), init] }
    }
}

struct SendDelegate(Retained<NotifyDelegate>);

unsafe impl Send for SendDelegate {}
unsafe impl Sync for SendDelegate {}

#[derive(Clone)]
struct FallbackCtx {
    on_click: ClickCallback,
    main_thread: Option<MainThread>,
}

impl FallbackCtx {
    fn show(&self, alert: PreparedAlert) {
        let on_click = Arc::clone(&self.on_click);
        let main_thread = self.main_thread.clone();
        let sound = alert.sound;
        if let Some(dispatch) = &self.main_thread {
            dispatch(Box::new(move || {
                macos_banner::show(&alert, on_click, main_thread);
                crate::audio::play(sound);
            }));
        } else {
            macos_banner::show(&alert, on_click, None);
            crate::audio::play(sound);
        }
    }
}

struct MacDriver {
    status: Arc<Mutex<NotifyStatus>>,
    ids: Arc<Mutex<HashMap<String, String>>>,
    delegate: Mutex<Option<SendDelegate>>,
    center_enabled: bool,
    fallback: FallbackCtx,
}

impl MacDriver {
    fn run_on_main(&self, job: impl FnOnce() + Send + 'static) {
        if let Some(dispatch) = &self.fallback.main_thread {
            dispatch(Box::new(job));
        } else {
            job();
        }
    }
}

impl NotifyDriver for MacDriver {
    fn show(&self, alert: &PreparedAlert) {
        let alert = alert.clone();
        if !self.center_enabled {
            self.fallback.show(alert);
            return;
        }
        let ids = Arc::clone(&self.ids);
        let status = Arc::clone(&self.status);
        let fallback = self.fallback.clone();
        self.run_on_main(move || deliver(alert, ids, status, fallback));
    }

    fn status(&self) -> NotifyStatus {
        self.status
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn shutdown(&self) {
        let existing = self
            .delegate
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        if existing.is_some() {
            self.run_on_main(|| {
                UNUserNotificationCenter::currentNotificationCenter().setDelegate(None);
                macos_banner::clear_all();
            });
        } else {
            self.run_on_main(macos_banner::clear_all);
        }
        self.ids
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clear();
    }
}

impl Drop for MacDriver {
    fn drop(&mut self) {
        self.shutdown();
    }
}

pub(crate) fn create(
    main_thread: Option<MainThread>,
    on_click: ClickCallback,
) -> Box<dyn NotifyDriver> {
    let fallback = FallbackCtx {
        on_click: Arc::clone(&on_click),
        main_thread,
    };
    let ids = Arc::new(Mutex::new(HashMap::new()));
    if !has_app_bundle() {
        return Box::new(MacDriver {
            status: Arc::new(Mutex::new(NotifyStatus::Ready)),
            ids,
            delegate: Mutex::new(None),
            center_enabled: false,
            fallback,
        });
    }
    let status = Arc::new(Mutex::new(NotifyStatus::NotDetermined));
    let delegate = SendDelegate(NotifyDelegate::new(on_click, Arc::clone(&ids)));
    let driver = MacDriver {
        status: Arc::clone(&status),
        ids,
        delegate: Mutex::new(Some(delegate)),
        center_enabled: true,
        fallback,
    };
    let install_delegate = driver
        .delegate
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .as_ref()
        .map(|held| SendDelegate(held.0.clone()));
    if let Some(held) = install_delegate {
        driver.run_on_main(move || install_center(&held, status));
    }
    Box::new(driver)
}

fn has_app_bundle() -> bool {
    let bundle = NSBundle::mainBundle();
    bundle.bundleIdentifier().is_some() && bundle.bundlePath().to_string().ends_with(".app")
}

fn install_center(delegate: &SendDelegate, status: Arc<Mutex<NotifyStatus>>) {
    let center = UNUserNotificationCenter::currentNotificationCenter();
    let proto = ProtocolObject::from_ref(&*delegate.0);
    center.setDelegate(Some(proto));
    let block = RcBlock::new(move |settings: NonNull<UNNotificationSettings>| {
        let auth = unsafe { settings.as_ref() }.authorizationStatus();
        let mapped = map_auth(auth);
        *status.lock().unwrap_or_else(PoisonError::into_inner) = mapped.clone();
        if matches!(mapped, NotifyStatus::NotDetermined) {
            request_initial_auth(Arc::clone(&status));
        }
    });
    center.getNotificationSettingsWithCompletionHandler(&block);
}

fn request_initial_auth(status: Arc<Mutex<NotifyStatus>>) {
    let options = UNAuthorizationOptions::Alert | UNAuthorizationOptions::Sound;
    let block = RcBlock::new(move |granted: Bool, error: *mut NSError| {
        if !error.is_null() {
            let err = unsafe { &*error };
            tracing::warn!(%err, "macOS notification startup authorization failed");
        }
        let next = if granted.as_bool() {
            NotifyStatus::Ready
        } else {
            NotifyStatus::Denied
        };
        *status.lock().unwrap_or_else(PoisonError::into_inner) = next;
    });
    UNUserNotificationCenter::currentNotificationCenter()
        .requestAuthorizationWithOptions_completionHandler(options, &block);
}

fn deliver(
    alert: PreparedAlert,
    ids: Arc<Mutex<HashMap<String, String>>>,
    status: Arc<Mutex<NotifyStatus>>,
    fallback: FallbackCtx,
) {
    let block = RcBlock::new(move |settings: NonNull<UNNotificationSettings>| {
        let auth = unsafe { settings.as_ref() }.authorizationStatus();
        let mapped = map_auth(auth);
        *status.lock().unwrap_or_else(PoisonError::into_inner) = mapped.clone();
        match mapped {
            NotifyStatus::Ready => {
                post_notification(alert.clone(), &ids, &status, fallback.clone())
            }
            NotifyStatus::NotDetermined => ask_then_post(
                alert.clone(),
                Arc::clone(&ids),
                Arc::clone(&status),
                fallback.clone(),
            ),
            _ => fallback.show(alert.clone()),
        }
    });
    UNUserNotificationCenter::currentNotificationCenter()
        .getNotificationSettingsWithCompletionHandler(&block);
}

fn ask_then_post(
    alert: PreparedAlert,
    ids: Arc<Mutex<HashMap<String, String>>>,
    status: Arc<Mutex<NotifyStatus>>,
    fallback: FallbackCtx,
) {
    let options = UNAuthorizationOptions::Alert | UNAuthorizationOptions::Sound;
    let block = RcBlock::new(move |granted: Bool, error: *mut NSError| {
        if !error.is_null() {
            let err = unsafe { &*error };
            tracing::warn!(%err, "macOS notification authorization request failed");
        }
        if granted.as_bool() {
            *status.lock().unwrap_or_else(PoisonError::into_inner) = NotifyStatus::Ready;
            post_notification(alert.clone(), &ids, &status, fallback.clone());
        } else {
            *status.lock().unwrap_or_else(PoisonError::into_inner) = NotifyStatus::Denied;
            fallback.show(alert.clone());
        }
    });
    UNUserNotificationCenter::currentNotificationCenter()
        .requestAuthorizationWithOptions_completionHandler(options, &block);
}

fn post_notification(
    alert: PreparedAlert,
    ids: &Arc<Mutex<HashMap<String, String>>>,
    status: &Arc<Mutex<NotifyStatus>>,
    fallback: FallbackCtx,
) {
    let content = UNMutableNotificationContent::new();
    content.setTitle(&NSString::from_str(&alert.title));
    content.setBody(&NSString::from_str(&alert.body));
    content.setSound(None);
    if let Some(group) = &alert.group {
        content.setThreadIdentifier(&NSString::from_str(group));
    }

    let request_id = alert.group.as_deref().unwrap_or(&alert.id);
    {
        let mut tracked = ids.lock().unwrap_or_else(PoisonError::into_inner);
        if tracked.len() >= MAX_TRACKED_IDS && !tracked.contains_key(request_id) {
            tracked.clear();
        }
        tracked.insert(request_id.to_owned(), alert.id.clone());
    }

    let request = UNNotificationRequest::requestWithIdentifier_content_trigger(
        &NSString::from_str(request_id),
        &content,
        None,
    );
    let completion_status = Arc::clone(status);
    let block = RcBlock::new(move |error: *mut NSError| {
        if !error.is_null() {
            let err = unsafe { &*error };
            tracing::warn!(%err, "macOS notification delivery failed");
            if err.code() == 1 {
                *completion_status
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner) = NotifyStatus::Denied;
            }
            fallback.show(alert.clone());
        } else {
            crate::audio::play(alert.sound);
        }
    });
    UNUserNotificationCenter::currentNotificationCenter()
        .addNotificationRequest_withCompletionHandler(&request, Some(&block));
}

fn map_auth(auth: UNAuthorizationStatus) -> NotifyStatus {
    match auth {
        UNAuthorizationStatus::Authorized
        | UNAuthorizationStatus::Provisional
        | UNAuthorizationStatus::Ephemeral => NotifyStatus::Ready,
        UNAuthorizationStatus::Denied => NotifyStatus::Denied,
        _ => NotifyStatus::NotDetermined,
    }
}
