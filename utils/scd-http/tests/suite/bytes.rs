use crate::common;

use common::app::UPLOAD_LIMIT;
use reqwest::StatusCode;
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

const MIB: usize = 1024 * 1024;

#[tokio::test]
async fn a_bytes_method_takes_a_body_at_its_limit_with_its_named_headers() {
    let fixture = common::fixture().await;
    let cookie = fixture.login().await;
    let headers = [("x-test-name", "song.flac"), ("x-other", "dropped")];
    let response = fixture
        .bytes(&cookie, "test.upload", vec![7u8; UPLOAD_LIMIT], &headers)
        .await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.json::<Value>().await.unwrap(),
        json!({ "len": UPLOAD_LIMIT, "name": "song.flac", "headers": ["x-test-name"] })
    );
}

#[tokio::test]
async fn a_body_over_the_limit_is_413() {
    let fixture = common::fixture().await;
    let cookie = fixture.login().await;
    let response = fixture
        .bytes(&cookie, "test.upload", vec![7u8; 49 * MIB], &[])
        .await;
    assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
    let error: Value = response.json().await.unwrap();
    assert_eq!(error["code"], "too_large");
}

#[tokio::test]
async fn a_chunked_body_is_refused_at_the_limit_before_it_ends() {
    let fixture = common::fixture().await;
    let cookie = fixture.login().await;
    let stream = TcpStream::connect(("127.0.0.1", fixture.port()))
        .await
        .unwrap();
    let (mut reader, mut writer) = stream.into_split();
    let head = format!(
        "POST /rpc/test.upload HTTP/1.1\r\nhost: 127.0.0.1:{}\r\ncookie: {cookie}\r\n\
         content-type: application/octet-stream\r\ntransfer-encoding: chunked\r\n\r\n",
        fixture.port()
    );
    let sending = tokio::spawn(async move {
        let chunk = vec![1u8; MIB];
        writer.write_all(head.as_bytes()).await?;
        for _ in 0..49 {
            writer.write_all(format!("{MIB:x}\r\n").as_bytes()).await?;
            writer.write_all(&chunk).await?;
            writer.write_all(b"\r\n").await?;
        }
        Ok::<_, std::io::Error>(writer)
    });
    let mut answer = Vec::new();
    while !answer.windows(4).any(|end| end == b"\r\n\r\n") {
        let mut buf = [0u8; 1024];
        let read = reader.read(&mut buf).await.unwrap();
        assert!(read > 0, "the server closed without an answer");
        answer.extend_from_slice(&buf[..read]);
    }
    let answer = String::from_utf8_lossy(&answer);
    assert!(answer.starts_with("HTTP/1.1 413"), "{answer}");
    sending.abort();
}

#[tokio::test]
async fn a_json_method_still_refuses_a_large_body() {
    let fixture = common::fixture().await;
    let cookie = fixture.login().await;
    let big = json!({ "fullscreen": "x".repeat(3 * MIB) });
    let response = fixture.rpc(&cookie, "window.set_fullscreen", big).await;
    assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(response.json::<Value>().await.unwrap()["code"], "too_large");
}

#[tokio::test]
async fn octet_stream_reaches_only_bytes_methods() {
    let fixture = common::fixture().await;
    let cookie = fixture.login().await;
    let bytes_to_json = fixture.bytes(&cookie, "app.info", vec![1u8; 4], &[]).await;
    assert_eq!(bytes_to_json.status(), StatusCode::UNSUPPORTED_MEDIA_TYPE);
    let json_to_bytes = fixture.rpc(&cookie, "test.upload", json!({})).await;
    assert_eq!(json_to_bytes.status(), StatusCode::UNSUPPORTED_MEDIA_TYPE);
    assert_eq!(
        json_to_bytes.json::<Value>().await.unwrap()["code"],
        "bad_content_type"
    );
}
