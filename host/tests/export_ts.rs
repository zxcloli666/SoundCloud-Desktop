mod common;

#[tokio::test]
async fn export_typescript() {
    let fixture = common::start().await;
    let ts = fixture.host.app().typescript();
    assert!(
        ts.contains("\"app.info\": { args: null, out: AppInfo };"),
        "{ts}"
    );
    let methods = [
        "settings.patch",
        "settings.desktop_patch",
        "netcheck.last",
        "api.probe",
        "auth.status",
        "scrobble.status",
    ];
    let slices = [
        sc_settings::SLICE_KEY,
        scd_settings::SLICE_KEY,
        sc_netcheck::SLICE_KEY,
        sc_api::HOSTS_KEY,
        sc_auth::SLICE_KEY,
        sc_scrobble::STATE_KEY,
        sc_scrobble::LIVE_KEY,
    ];
    for key in methods.into_iter().chain(slices) {
        assert!(ts.contains(&format!("\"{key}\": ")), "{key} missing");
    }
    if let Ok(dir) = std::env::var("SC_TS_OUT") {
        let path = fixture.host.app().write_typescript(dir.as_ref()).unwrap();
        println!("wrote {}", path.display());
    }
}
