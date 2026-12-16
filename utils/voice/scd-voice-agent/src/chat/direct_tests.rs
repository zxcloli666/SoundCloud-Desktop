use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

use super::*;

async fn mock_http(response: String) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        if let Ok((mut stream, _)) = listener.accept().await {
            let mut buf = [0u8; 4096];
            let _ = stream.read(&mut buf).await;
            let _ = stream.write_all(response.as_bytes()).await;
            let _ = stream.shutdown().await;
        }
    });
    format!("http://{addr}/v1")
}

#[test]
fn url_helpers_normalize_openai_and_anthropic() {
    assert_eq!(
        openai_chat_url("http://127.0.0.1:11434/v1/"),
        "http://127.0.0.1:11434/v1/chat/completions"
    );
    assert_eq!(
        openai_chat_url("https://api.openai.com"),
        "https://api.openai.com/v1/chat/completions"
    );
    assert_eq!(
        openai_chat_url("http://127.0.0.1:11434"),
        "http://127.0.0.1:11434/v1/chat/completions"
    );
    assert_eq!(
        openai_chat_url("https://api.openai.com/v1/chat/completions"),
        "https://api.openai.com/v1/chat/completions"
    );
    assert_eq!(
        anthropic_messages_url("https://api.anthropic.com"),
        "https://api.anthropic.com/v1/messages"
    );
    assert_eq!(
        anthropic_messages_url("https://api.anthropic.com/v1/"),
        "https://api.anthropic.com/v1/messages"
    );
    assert_eq!(
        models_url(VoiceEndpointCompat::Openai, "https://api.openai.com"),
        "https://api.openai.com/v1/models"
    );
    assert_eq!(
        models_url(VoiceEndpointCompat::Openai, "https://openrouter.ai/api/v1"),
        "https://openrouter.ai/api/v1/models"
    );
    assert_eq!(
        models_url(VoiceEndpointCompat::Claude, "https://api.anthropic.com"),
        "https://api.anthropic.com/v1/models"
    );
}

#[tokio::test]
async fn list_models_and_test_endpoint_work_against_mock() {
    let models_body = r#"{"data":[{"id":"qwen3.5:4b"},{"id":"llama3"}]}"#;
    let models_resp = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{models_body}",
        models_body.len()
    );
    let base = mock_http(models_resp).await;
    let dir = tempfile::tempdir().unwrap();
    let store = Arc::new(voice_models::Store::at(
        dir.path().to_path_buf(),
        "https://example.invalid",
        Arc::new(NoopFetch),
    ));
    let http = DirectLlm::client();
    let llama = LlamaRunner::new(
        store,
        http.clone(),
        &tokio::runtime::Handle::current(),
        Arc::new(|_| {}),
    );
    let direct = DirectLlm::new(http, llama, Arc::new(MemoryApiKeyVault::default()));
    let listed = direct
        .list_models(VoiceEndpointCompat::Openai, &base, None)
        .await
        .unwrap();
    assert_eq!(listed, vec!["llama3", "qwen3.5:4b"]);

    let test_body = r#"{"choices":[{"message":{"tool_calls":[{"id":"1","type":"function","function":{"name":"ping","arguments":"{}"}}]}}]}"#;
    let test_resp = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{test_body}",
        test_body.len()
    );
    let base2 = mock_http(test_resp).await;
    let tested = direct
        .test_endpoint(
            VoiceEndpointCompat::Openai,
            &base2,
            "qwen3.5:4b",
            Some("sk-test"),
        )
        .await;
    assert!(tested.ok);
    assert!(tested.tools_supported);

    let plain_body = r#"{"choices":[{"message":{"content":"pong"}}]}"#;
    let plain_resp = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{plain_body}",
        plain_body.len()
    );
    let base3 = mock_http(plain_resp).await;
    let plain = direct
        .test_endpoint(VoiceEndpointCompat::Openai, &base3, "qwen3.5:4b", None)
        .await;
    assert!(plain.ok);
    assert!(!plain.tools_supported);
}

struct NoopFetch;

impl voice_models::Fetch for NoopFetch {
    fn get(&self, _: &str, _: u64) -> Result<voice_models::Response, voice_models::FetchError> {
        Err(voice_models::FetchError::Network("noop".into()))
    }
}
