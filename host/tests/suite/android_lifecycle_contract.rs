use std::fs;
use std::path::PathBuf;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("host manifest lives under the repository root")
        .to_path_buf()
}

fn read(relative: &str) -> String {
    let path = repo_root().join(relative);
    fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()))
        .replace("\r\n", "\n")
}

#[test]
fn playback_service_meets_foreground_contract_on_dismiss_and_revive() {
    let service =
        read("android/app/src/main/java/com/soundcloud/desktop/android/MediaPlaybackService.kt");
    let playback =
        read("android/app/src/main/java/com/soundcloud/desktop/android/MediaPlayback.kt");

    assert!(!service.contains("private var destroyed"));
    assert!(service.contains("deactivate()"));
    assert!(service.contains("MediaPlayback.serviceDestroyed(this)"));
    assert!(
        service
            .matches("promoteForeground(emptyNotification())")
            .count()
            >= 2
    );
    assert!(service.contains("ACTION_DISMISS ->"));
    assert!(service.contains("stopForeground(STOP_FOREGROUND_REMOVE)"));
    assert!(playback.contains("WeakReference<MediaPlaybackService>"));
    assert!(!playback.contains("permissionAsked"));
    assert!(!playback.contains("requestPermissions("));
}

#[test]
fn playback_service_ducks_and_restores_instead_of_pausing_on_focus_loss() {
    let service =
        read("android/app/src/main/java/com/soundcloud/desktop/android/MediaPlaybackService.kt");
    let media = read("shell/android/src/media.rs");
    let playback_rs = read("host/src/playback.rs");

    assert!(service.contains(".setWillPauseWhenDucked(false)"));
    assert!(service.contains("private fun duck()"));
    assert!(service.contains("private fun clearDuck()"));
    assert!(service.contains("HostBridge.mediaEvent(\"duck\")"));
    assert!(service.contains("HostBridge.mediaEvent(\"unduck\")"));
    assert!(!service.contains("resumeOnFocusGain"));
    assert!(!service.contains("keepFocusWhilePaused"));
    let transient_at = service
        .find("AudioManager.AUDIOFOCUS_LOSS_TRANSIENT,")
        .unwrap();
    let gain_at = service.find("AudioManager.AUDIOFOCUS_GAIN ->").unwrap();
    let transient = &service[transient_at..gain_at];
    assert!(transient.contains("duck()"));
    assert!(!transient.contains("HostBridge.mediaEvent(\"pause\")"));

    assert!(media.contains("\"duck\" =>"));
    assert!(media.contains("set_focus_duck(true)"));
    assert!(media.contains("\"unduck\" =>"));
    assert!(media.contains("set_focus_duck(false)"));
    assert!(playback_rs.contains("fn pin_mobile_volume"));
    assert!(playback_rs.contains("const MOBILE_VOLUME: f64 = 100.0"));
}

#[test]
fn host_controller_serializes_jni_and_marks_ready_after_initial_state() {
    let controller =
        read("android/app/src/main/java/com/soundcloud/desktop/android/HostController.kt");

    assert!(controller.contains("worker.execute { HostBridge.setActive(visible, focused) }"));
    assert!(controller.contains("worker.execute { HostBridge.openUrl(url) }"));
    assert!(controller.contains("worker.execute { HostBridge.notificationClick(id) }"));
    assert!(controller.contains("worker.execute { HostBridge.stop() }"));
    assert!(controller.contains("HostBridge.setActive(visible, focused)"));
    assert!(controller.contains("HostBridge.openUrl(link)"));
    assert!(controller.contains("appliedVisible"));
    assert!(controller.contains("ready = true"));
}

#[test]
fn notification_permission_has_one_coordinator_and_no_stopped_activity_request() {
    let coordinator =
        read("android/app/src/main/java/com/soundcloud/desktop/android/NotificationPermission.kt");
    let main = read("android/app/src/main/java/com/soundcloud/desktop/android/MainActivity.kt");
    let downloads =
        read("android/app/src/main/java/com/soundcloud/desktop/android/DownloadNotifications.kt");
    let playback =
        read("android/app/src/main/java/com/soundcloud/desktop/android/MediaPlayback.kt");

    assert!(coordinator.contains("currentResumedActivity()"));
    assert!(coordinator.contains("isFinishing || activity.isDestroyed"));
    assert!(coordinator.contains("requestInFlight"));
    assert!(coordinator.contains("onRequestPermissionsResult"));
    assert!(coordinator.contains("Manifest.permission.POST_NOTIFICATIONS"));
    for source in [&main, &downloads, &playback] {
        assert!(!source.contains("permissionAsked"));
        assert!(!source.contains("requestPermissions("));
    }
    assert!(main.contains("NotificationPermission.request(application)"));
    assert!(main.contains("NotificationPermission.onRequestPermissionsResult("));
}

#[test]
fn pay_and_main_activity_harden_window_and_intent_lifecycle() {
    let pay = read("android/app/src/main/java/com/soundcloud/desktop/android/PayActivity.kt");
    let pay_rs = read("shell/android/src/pay.rs");
    let main = read("android/app/src/main/java/com/soundcloud/desktop/android/MainActivity.kt");
    let manifest = read("android/app/src/main/AndroidManifest.xml");

    assert!(pay.contains("HostBridge.payClosed(id)"));
    assert!(pay.contains("Log.e(TAG, \"page error: ${error.errorCode} ${error.description}\")\n                fail()"));
    assert!(pay_rs.contains("Some(PayEvent::Done) => {"));
    assert_eq!(pay_rs.matches(".pay_close(id)").count(), 2);
    assert!(pay_rs.contains("sequence"));
    assert!(pay_rs.contains("gate.lock().await"));
    assert!(main.contains("isTrustedNotificationIntent(intent)"));
    assert!(main.contains("intent.action != ChatNotifications.ACTION_OPEN_NOTIFICATION"));
    assert!(main.contains("request.isForMainFrame"));
    assert!(main.contains("host == \"127.0.0.1\" || host == \"localhost\""));
    assert!(main.contains("(scheme == \"http\" || scheme == \"https\") && loopback"));
    assert!(!manifest.contains("READ_MEDIA_AUDIO"));
    assert!(!manifest.contains("READ_EXTERNAL_STORAGE"));
    assert!(manifest.contains("FOREGROUND_SERVICE_MEDIA_PLAYBACK"));
    assert!(manifest.contains("FOREGROUND_SERVICE_DATA_SYNC"));
}
