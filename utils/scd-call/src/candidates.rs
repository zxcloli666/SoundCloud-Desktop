use std::collections::HashSet;
use std::time::Duration;

use futures_util::future::join_all;
use sc_net::wreq::Client;
use sc_net::{Net, edge, sc_fingerprint, system_proxy};

use crate::nodes;

pub(crate) const ORIGIN_ZONE: &str = "scnative.dev";
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
const ENV_ENDPOINT: &str = "CALL_EDGE_ENDPOINT";

pub(crate) fn build_http(net: &Net) -> Result<Client, sc_net::wreq::Error> {
    let builder = sc_fingerprint::builder(net.fingerprint());
    system_proxy::follow(builder, net.dns(), net.system_proxy())
        .connect_timeout(CONNECT_TIMEOUT)
        .build()
}

pub(crate) async fn collect(
    net: &Net,
    device_id: &str,
    override_endpoint: Option<&str>,
    deadline: Duration,
    stall: Duration,
) -> Vec<String> {
    let configured = override_endpoint
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .or_else(env_endpoint);

    let pool = net.edge().call_pool();
    let ordered: Vec<String> = if pool.is_empty() {
        call_client::nodes::discover(ORIGIN_ZONE)
            .await
            .into_iter()
            .map(|host| format!("https://{host}"))
            .collect()
    } else {
        nodes::order(device_id, &pool)
            .into_iter()
            .map(|node| format!("https://{}", edge::call_host(&node)))
            .collect()
    };

    let http = build_http(net).ok();
    rank(http.as_ref(), configured, ordered, deadline, stall).await
}

pub async fn rank(
    http: Option<&Client>,
    configured: Option<String>,
    ordered: Vec<String>,
    deadline: Duration,
    stall: Duration,
) -> Vec<String> {
    let (preferred, fallback) = match http {
        Some(client) => {
            let probes = join_all(
                ordered
                    .iter()
                    .map(|endpoint| nodes::inspect_with(client, endpoint, deadline, stall)),
            )
            .await;
            let mut preferred = Vec::new();
            let mut fallback = Vec::new();
            for (endpoint, probe) in ordered.into_iter().zip(probes) {
                if probe.usable() {
                    tracing::info!(
                        "[Call] node {endpoint} reachable, version {}",
                        probe.version_or_unknown()
                    );
                    preferred.push(endpoint);
                } else {
                    tracing::warn!(
                        "[Call] node {endpoint} path degraded ({}), version {}, trying it last",
                        probe.reach.as_str(),
                        probe.version_or_unknown()
                    );
                    fallback.push(endpoint);
                }
            }
            (preferred, fallback)
        }
        None => (ordered, Vec::new()),
    };

    let mut seen = HashSet::new();
    let mut candidates = Vec::new();
    for endpoint in configured.into_iter().chain(preferred).chain(fallback) {
        if seen.insert(endpoint.clone()) {
            candidates.push(endpoint);
        }
    }
    candidates
}

fn env_endpoint() -> Option<String> {
    std::env::var(ENV_ENDPOINT)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}
