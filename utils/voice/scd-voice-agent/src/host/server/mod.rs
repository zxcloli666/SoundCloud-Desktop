mod answer;
#[cfg(not(target_os = "android"))]
mod listen;
#[cfg(target_os = "android")]
#[path = "listen_android.rs"]
mod listen;
#[cfg(not(target_os = "android"))]
mod opus;
#[cfg(target_os = "android")]
#[path = "opus_android.rs"]
mod opus;

pub use listen::ApiListenServer;

use std::future::Future;
use std::time::Duration;

use sc_api::{Api, Call};
use serde_json::{Value, json};
use tokio::runtime::Handle;
use voice_engine::{Ask, Said, Server};

use self::answer::{Made, NETWORK};

const PATH: &str = "/voice/speak";
const OGG: &str = "audio/ogg";
const TOTAL: Duration = Duration::from_secs(100);
const POSTED: Duration = Duration::from_secs(20);
const POLLED: Duration = Duration::from_secs(30);
const RETRY: Duration = Duration::from_secs(1);
const WATCH: Duration = Duration::from_millis(100);
const TIMEOUT: &str = "timeout";
const CANCELLED: &str = "cancelled";

pub struct ApiServer {
    pub api: Api,
    pub rt: Handle,
}

impl Server for ApiServer {
    fn say(&self, ask: &Ask, wanted: &dyn Fn() -> bool) -> Result<Said, String> {
        let body = json!({ "voice": ask.voice, "text": ask.text, "keep": ask.kept });
        let said = speak(&self.api, &body);
        self.rt.block_on(within(said, TOTAL, wanted))
    }
}

async fn within(
    said: impl Future<Output = Result<Said, String>>,
    total: Duration,
    wanted: &dyn Fn() -> bool,
) -> Result<Said, String> {
    tokio::select! {
        said = tokio::time::timeout(total, said) => said.unwrap_or_else(|_| Err(TIMEOUT.into())),
        () = dropped(wanted) => Err(CANCELLED.into()),
    }
}

async fn speak(api: &Api, body: &Value) -> Result<Said, String> {
    let post = Call::post(PATH)
        .header("accept", OGG)
        .json(body)
        .timeout(POSTED);
    let reply = api
        .bytes(post)
        .await
        .map_err(|error| answer::failed(&error))?;
    let ticket = match answer::posted(&reply)? {
        Made::Clip(said) => return Ok(said),
        Made::Ticket(ticket) => ticket,
    };
    loop {
        if let Some(said) = checked(api, &ticket).await? {
            return Ok(said);
        }
    }
}

async fn checked(api: &Api, ticket: &str) -> Result<Option<Said>, String> {
    let poll = || {
        Call::get(format!("{PATH}/{ticket}"))
            .header("accept", OGG)
            .timeout(POLLED)
    };
    let mut asked = api.bytes(poll()).await;
    if asked
        .as_ref()
        .is_err_and(|error| answer::failed(error) == NETWORK)
    {
        tokio::time::sleep(RETRY).await;
        asked = api.bytes(poll()).await;
    }
    answer::polled(&asked.map_err(|error| answer::failed(&error))?)
}

async fn dropped(wanted: &dyn Fn() -> bool) {
    while wanted() {
        tokio::time::sleep(WATCH).await;
    }
}
