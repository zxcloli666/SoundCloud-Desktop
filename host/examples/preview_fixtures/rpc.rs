use reqwest::{Client, StatusCode};
use serde_json::{Value, json};

pub struct Rpc {
    client: Client,
    base: String,
    cookie: String,
}

impl Rpc {
    pub async fn connect(base: &str, token: &str) -> Self {
        let client = Client::new();
        let res = client
            .post(format!("{base}/auth"))
            .json(&json!({ "token": token }))
            .send()
            .await
            .expect("auth request");
        assert_eq!(res.status(), StatusCode::NO_CONTENT);
        let cookie = res.headers()["set-cookie"]
            .to_str()
            .expect("cookie header")
            .split(';')
            .next()
            .expect("cookie value")
            .to_owned();
        Self {
            client,
            base: base.to_owned(),
            cookie,
        }
    }

    pub async fn call(&self, method: &str, args: Value) -> Value {
        let res = self
            .client
            .post(format!("{}/rpc/{method}", self.base))
            .header("cookie", &self.cookie)
            .json(&args)
            .send()
            .await
            .expect("rpc request");
        if !res.status().is_success() {
            let status = res.status();
            let body = res.text().await.unwrap_or_default();
            eprintln!("preview seed {method}: {status} {body}");
            return Value::Null;
        }
        res.json().await.unwrap_or(Value::Null)
    }
}
