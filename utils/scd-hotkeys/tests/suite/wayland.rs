use scd_hotkeys::runs_on_wayland;

#[test]
fn wayland_display_or_session_is_wayland_even_under_xwayland() {
    assert!(runs_on_wayland(Some("wayland-0"), None));
    assert!(runs_on_wayland(Some("wayland-1"), Some("x11")));
    assert!(runs_on_wayland(None, Some("Wayland")));
    assert!(runs_on_wayland(Some(""), Some(" wayland ")));
}

#[test]
fn plain_x11_or_empty_env_is_not_wayland() {
    assert!(!runs_on_wayland(None, Some("x11")));
    assert!(!runs_on_wayland(None, None));
    assert!(!runs_on_wayland(Some(""), Some("x11")));
    assert!(!runs_on_wayland(Some("   "), Some("")));
}
