use std::sync::Arc;

use sc_chat::api::{BindSigner, CallOptions, Exchange, Identity, Signer};
use sc_chat::channel::{InnerAnswer, InnerCall, OckPin};
use sc_chat::crypto::DeviceKeys;
use sc_chat::sc_chat_wire::ock::OckSecret;
use sc_chat::sc_chat_wire::prost::Message;
use sc_chat::sc_chat_wire::proto::{Header, Inner, InnerResponse};
use sc_chat::sc_chat_wire::random_bytes;
use sc_chat::sc_chat_wire::seal::open_request;
use sc_chat::testkit::Server;
use sc_chat::{ChatResult, Tier};
use uuid::Uuid;

use crate::support::feed::Feed;
use crate::support::http::{self, Answer, Hit};

pub struct Origin {
    pub base: String,
    pub feed: Arc<Feed>,
    sealer: Arc<Sealer>,
}

struct Sealer {
    secret: OckSecret,
    keys: Arc<DeviceKeys>,
    server: Arc<Server>,
    feed: Arc<Feed>,
}

impl Origin {
    pub async fn start(server: Arc<Server>) -> Self {
        let seed = random_bytes::<32>().unwrap();
        let feed = Arc::new(Feed::default());
        let sealer = Arc::new(Sealer {
            secret: OckSecret::from_bytes(&seed).unwrap(),
            keys: Arc::new(DeviceKeys::generate().unwrap()),
            server,
            feed: feed.clone(),
        });
        let serving = sealer.clone();
        let base = http::serve(move |hit| {
            let sealer = serving.clone();
            async move { sealer.answer(hit).await }
        })
        .await;
        Self { base, feed, sealer }
    }

    pub fn pin(&self) -> OckPin {
        (1, self.sealer.secret.public())
    }
}

impl Sealer {
    async fn answer(&self, hit: Hit) -> Answer {
        let Ok(opened) = open_request(&hit.body, &self.secret) else {
            return Answer::status(400);
        };
        let inner = Inner::decode(opened.inner.as_slice()).unwrap();
        let answered = match self.feed.takes(&inner.method, &inner.path) {
            true => Ok(InnerAnswer {
                status: 200,
                headers: Vec::new(),
                body: self.feed.answer(&inner.body).await,
            }),
            false => self.forward(inner).await,
        };
        let Ok(answer) = answered else {
            return Answer::status(502);
        };
        let mut headers: Vec<Header> = answer
            .headers
            .into_iter()
            .map(|(name, value)| Header { name, value })
            .collect();
        headers.push(Header {
            name: "content-type".to_owned(),
            value: "application/json".to_owned(),
        });
        let response = InnerResponse {
            status: u32::from(answer.status),
            headers,
            body: answer.body,
        };
        let sealed = opened
            .response_key
            .seal(
                &opened.enc,
                random_bytes().unwrap(),
                &response.encode_to_vec(),
            )
            .unwrap();
        Answer::bytes(sealed)
    }

    async fn forward(&self, inner: Inner) -> ChatResult<InnerAnswer> {
        let signer = self.signer(&inner);
        let call = InnerCall {
            method: inner.method,
            path: inner.path,
            query: inner.query,
            body: inner.body,
        };
        Exchange::exchange(
            self.server.as_ref(),
            &call,
            &signer,
            Tier::Direct,
            &CallOptions::default(),
        )
        .await
    }

    fn signer(&self, inner: &Inner) -> Signer {
        match inner.bind {
            Some(_) => Signer::Bind(BindSigner {
                device_id: Uuid::nil(),
                keys: self.keys.clone(),
                target_session: None,
            }),
            None => Signer::Device(Identity {
                session_id: inner.session_id.clone().unwrap_or_default(),
                device_id: Uuid::nil(),
                keys: self.keys.clone(),
            }),
        }
    }
}
