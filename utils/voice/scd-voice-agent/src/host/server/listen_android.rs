use sc_api::Api;
use tokio::runtime::Handle;
use voice_engine::{ListenAsk, ListenEvent, ListenServer};

pub struct ApiListenServer {
    pub api: Api,
    pub rt: Handle,
}

impl ListenServer for ApiListenServer {
    fn open(
        &self,
        _ask: ListenAsk,
        _emit: Box<dyn Fn(ListenEvent) + Send + Sync>,
    ) -> Result<Box<dyn voice_engine::ListenStream>, String> {
        Err("voice listening is not available on Android yet".into())
    }
}
