use crate::common;

use reqwest::StatusCode;
use reqwest::header::{CONTENT_SECURITY_POLICY, HeaderMap};

const SANDBOX: &str = "default-src 'none'; img-src data:; style-src 'unsafe-inline'; sandbox";

fn header<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers.get(name).map(|value| value.to_str().unwrap())
}

#[tokio::test]
async fn a_module_route_answers_with_its_headers_and_a_sandbox() {
    let fixture = common::fixture().await;
    let cookie = fixture.login().await;
    let response = fixture.media(&cookie, "test/bytes", None).await;
    assert_eq!(response.status(), StatusCode::OK);
    let headers = response.headers();
    assert_eq!(header(headers, "content-type"), Some("text/plain"));
    assert_eq!(header(headers, "cache-control"), Some("no-store"));
    assert_eq!(header(headers, "x-content-type-options"), Some("nosniff"));
    assert_eq!(header(headers, "content-security-policy"), Some(SANDBOX));
    let cors = headers
        .keys()
        .filter(|name| name.as_str().starts_with("access-control-"))
        .count();
    assert_eq!(cors, 0);
    assert_eq!(response.text().await.unwrap(), "hello");
}

#[tokio::test]
async fn a_file_route_answers_ranges() {
    let fixture = common::fixture().await;
    let cookie = fixture.login().await;
    let whole = fixture.media(&cookie, "test/clip.mp4", None).await;
    assert_eq!(whole.status(), StatusCode::OK);
    assert_eq!(header(whole.headers(), "content-length"), Some("100"));
    assert_eq!(header(whole.headers(), "accept-ranges"), Some("bytes"));
    assert_eq!(header(whole.headers(), "content-type"), Some("video/mp4"));
    assert_eq!(
        whole.bytes().await.unwrap().to_vec(),
        (0..100).collect::<Vec<u8>>()
    );

    let cases = [
        ("bytes=10-19", "bytes 10-19/100", 10..20),
        ("bytes=90-", "bytes 90-99/100", 90..100),
        ("bytes=-30", "bytes 70-99/100", 70..100),
    ];
    for (range, content_range, slice) in cases {
        let part = fixture.media(&cookie, "test/clip.mp4", Some(range)).await;
        assert_eq!(part.status(), StatusCode::PARTIAL_CONTENT, "{range}");
        assert_eq!(header(part.headers(), "content-range"), Some(content_range));
        let count = slice.len().to_string();
        assert_eq!(
            header(part.headers(), "content-length"),
            Some(count.as_str())
        );
        assert_eq!(
            part.bytes().await.unwrap().to_vec(),
            slice.collect::<Vec<u8>>()
        );
    }

    let several = fixture
        .media(&cookie, "test/clip.mp4", Some("bytes=0-1,5-6"))
        .await;
    assert_eq!(several.status(), StatusCode::OK);
    assert_eq!(several.bytes().await.unwrap().len(), 100);

    let past = fixture
        .media(&cookie, "test/clip.mp4", Some("bytes=200-"))
        .await;
    assert_eq!(past.status(), StatusCode::RANGE_NOT_SATISFIABLE);
    assert_eq!(header(past.headers(), "content-range"), Some("bytes */100"));

    let missing = fixture.media(&cookie, "test/missing.mp4", None).await;
    assert_eq!(missing.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_head_request_gets_the_length_without_the_body() {
    let fixture = common::fixture().await;
    let cookie = fixture.login().await;
    let response = fixture
        .client
        .head(format!("{}/m/test/clip.mp4", fixture.base))
        .header("cookie", &cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(header(response.headers(), "content-length"), Some("100"));
    assert!(response.bytes().await.unwrap().is_empty());
}

#[tokio::test]
async fn a_stream_body_arrives_whole() {
    let fixture = common::fixture().await;
    let cookie = fixture.login().await;
    let response = fixture.media(&cookie, "test/stream", None).await;
    assert_eq!(response.status(), StatusCode::OK);
    let expected = (0..5u8).flat_map(|at| [at; 10]).collect::<Vec<u8>>();
    assert_eq!(response.bytes().await.unwrap().to_vec(), expected);
}

#[tokio::test]
async fn the_path_is_decoded_and_the_cookie_stays_out() {
    let fixture = common::fixture().await;
    let cookie = fixture.login().await;
    let response = fixture
        .media(&cookie, "test/echo/a%2Fb%20c%2B?x=1&y=%2F", None)
        .await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.text().await.unwrap(),
        "echo/a/b c+|x=1&y=%2F|false"
    );
}

#[tokio::test]
async fn a_path_that_climbs_up_is_refused() {
    let fixture = common::fixture().await;
    let cookie = fixture.login().await;
    let response = fixture
        .media(&cookie, "test/a%2F..%2F..%2Fsecret", None)
        .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn an_unknown_route_is_404_and_only_get_is_served() {
    let fixture = common::fixture().await;
    let cookie = fixture.login().await;
    let unknown = fixture.media(&cookie, "nope/thing", None).await;
    assert_eq!(unknown.status(), StatusCode::NOT_FOUND);
    let post = fixture
        .client
        .post(format!("{}/m/test/bytes", fixture.base))
        .header("cookie", &cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(post.status(), StatusCode::METHOD_NOT_ALLOWED);
}

#[tokio::test]
async fn a_module_page_keeps_only_the_sandbox_csp() {
    let fixture = common::fixture().await;
    let cookie = fixture.login().await;
    let response = fixture.media(&cookie, "test/page", None).await;
    assert_eq!(response.status(), StatusCode::OK);
    let policies = response
        .headers()
        .get_all(CONTENT_SECURITY_POLICY)
        .iter()
        .map(|value| value.to_str().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(policies, [SANDBOX]);
}

#[tokio::test]
async fn a_route_without_a_session_is_unauthorized() {
    let fixture = common::fixture().await;
    let name = format!("scd_session_{}", fixture.port());
    for cookie in ["".to_owned(), format!("{name}={}", "a".repeat(64))] {
        let response = fixture.media(&cookie, "test/clip.mp4", None).await;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED, "{cookie}");
        let unknown = fixture.media(&cookie, "nope/thing", None).await;
        assert_eq!(unknown.status(), StatusCode::UNAUTHORIZED, "{cookie}");
    }
}

#[tokio::test]
async fn a_route_behind_a_wrong_host_or_origin_is_forbidden() {
    let fixture = common::fixture().await;
    let cookie = fixture.login().await;
    let url = format!("{}/m/test/clip.mp4", fixture.base);
    let wrong_host = fixture
        .client
        .get(&url)
        .header("cookie", &cookie)
        .header("host", format!("evil.example:{}", fixture.port()))
        .send()
        .await
        .unwrap();
    assert_eq!(wrong_host.status(), StatusCode::FORBIDDEN);
    let wrong_origin = fixture
        .client
        .get(&url)
        .header("cookie", &cookie)
        .header("origin", "https://evil.example")
        .send()
        .await
        .unwrap();
    assert_eq!(wrong_origin.status(), StatusCode::FORBIDDEN);
}
