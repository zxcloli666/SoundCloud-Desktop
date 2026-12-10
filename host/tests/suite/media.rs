use crate::common;

use std::path::Path;

use reqwest::StatusCode;

const KEY: &str = "bb9bdc4c77e430e2d99900a9600cd36c8c3a87dc2a4790952c1236455dbddbd6";
const PAYLOAD: &str = "WyJodHRwczovL2kxLnNuZGNkbi5jb20vYXJ0d29ya3MtaG9zdC10NTAweDUwMC5qcGciLCJodHRwczovL2ltYWdlcy5zY25hdGl2ZS5kZXYiXQ%3D%3D";
const JPEG: &[u8] = &[0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10, 0x4A, 0x46];

fn cached_cover(dir: &Path) {
    let images = dir.join("images").join(&KEY[..2]);
    std::fs::create_dir_all(&images).unwrap();
    std::fs::write(images.join(KEY), JPEG).unwrap();
}

#[tokio::test]
async fn a_cached_cover_is_served_on_the_img_route() {
    let fixture = common::start_with(cached_cover).await;
    let cookie = fixture.login().await;
    let url = format!("{}/m/{}/{PAYLOAD}", fixture.base, sc_net::IMAGE_ROUTE);
    let response = fixture
        .client
        .get(&url)
        .header("cookie", &cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()["content-type"], "image/jpeg");
    assert_eq!(response.headers()["x-content-type-options"], "nosniff");
    assert_eq!(response.bytes().await.unwrap().as_ref(), JPEG);

    let anonymous = fixture.client.get(&url).send().await.unwrap();
    assert_eq!(anonymous.status(), StatusCode::UNAUTHORIZED);
}
