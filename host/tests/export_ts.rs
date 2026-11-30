mod common;

#[tokio::test]
async fn export_typescript() {
    let host = common::start().await;
    let ts = host.app().typescript();
    assert!(
        ts.contains("\"app.info\": { args: null, out: AppInfo };"),
        "{ts}"
    );
    if let Ok(dir) = std::env::var("SC_TS_OUT") {
        let path = host.app().write_typescript(dir.as_ref()).unwrap();
        println!("wrote {}", path.display());
    }
}
