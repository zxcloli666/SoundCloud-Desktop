use super::*;

fn req(url: &str, method: &str) -> FetchRequest {
    FetchRequest {
        url: url.to_owned(),
        method: method.to_owned(),
        headers: Vec::new(),
        body: None,
        timeout_ms: None,
    }
}

#[test]
fn allows_any_signed_public_domain_without_hardcoding() {
    let guard = Guard::new(
        &["next-api.example.org".to_owned()],
        &["challenge.vendor-next.net".to_owned()],
        10,
    );
    assert_eq!(
        guard.check_fetch(&req("https://next-api.example.org/v3/likes", "POST")),
        Ok(())
    );
    assert_eq!(
        guard.check_fetch(&req("https://sub.next-api.example.org/v3/likes", "POST")),
        Ok(())
    );
    assert_eq!(
        guard.check_page("https://geo.challenge.vendor-next.net/check"),
        Ok(())
    );
    assert_eq!(
        guard.check_fetch(&req("https://other.example.com/x", "GET")),
        Err(Denied::ForeignHost)
    );
}

#[test]
fn blocks_http_ip_ports_local_and_sensitive_headers() {
    let guard = Guard::new(&["example.org".to_owned()], &[], 10);
    assert_eq!(
        guard.check_fetch(&req("http://example.org/x", "GET")),
        Err(Denied::NotHttps)
    );
    assert_eq!(
        guard.check_fetch(&req("https://127.0.0.1/x", "GET")),
        Err(Denied::IpLiteral)
    );
    assert_eq!(
        guard.check_fetch(&req("https://example.org:8443/x", "GET")),
        Err(Denied::BadUrl)
    );
    assert_eq!(
        guard.check_page("https://service.internal/path"),
        Err(Denied::BadUrl)
    );

    let mut with_cookie = req("https://example.org/x", "POST");
    with_cookie
        .headers
        .push(("Cookie".to_owned(), "a=b".to_owned()));
    assert_eq!(guard.check_fetch(&with_cookie), Err(Denied::BadHeader));

    let cleaned = strip_sensitive_response_headers(vec![
        ("Set-Cookie".to_owned(), "secret=1".to_owned()),
        ("content-type".to_owned(), "application/json".to_owned()),
    ]);
    assert_eq!(
        cleaned,
        vec![("content-type".to_owned(), "application/json".to_owned())]
    );
}
