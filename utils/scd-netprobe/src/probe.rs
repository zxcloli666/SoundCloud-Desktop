use futures_util::future::BoxFuture;
use sc_netcheck::EnvInfo;
use sc_netcheck::probe::{NetProbe, TcpStats};
use tokio::net::TcpStream;

use crate::{env, tcp, vpn};

#[derive(Clone, Copy, Debug, Default)]
pub struct OsNetProbe;

impl OsNetProbe {
    pub fn new() -> Self {
        Self
    }
}

impl NetProbe for OsNetProbe {
    fn detect_env(&self) -> BoxFuture<'static, EnvInfo> {
        Box::pin(async {
            let mut info = env::detect().await;
            info.vpn = vpn::interfaces();
            info
        })
    }

    fn tcp_stats(&self, stream: &TcpStream) -> Option<TcpStats> {
        tcp::read(stream)
    }
}
