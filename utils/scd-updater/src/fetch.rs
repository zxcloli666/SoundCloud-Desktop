use std::time::Duration;

use sc_net::wreq::redirect::Policy;
use sc_net::wreq::{Method, Response};
use sc_net::{FetchRequest, Head, Hop, Net, Role};

const SOURCE: &str = "updater";
const READ_TIMEOUT: Duration = Duration::from_secs(30);
const MAX_REDIRECTS: usize = 10;

pub(crate) async fn get(
    net: &Net,
    id: u32,
    url: &str,
    timeout: Duration,
) -> Result<Vec<u8>, String> {
    let request = FetchRequest {
        id,
        url: url.to_owned(),
        method: "GET".to_owned(),
        headers: vec![("accept".to_owned(), "application/json".to_owned())],
        body: None,
        timeout_ms: Some(timeout.as_millis() as u64),
        route: None,
        long_poll: false,
        trace: None,
    };
    let response = net.fetch(request).await;
    match response.head {
        Head::Answer { status, .. } if (200..300).contains(&status) => Ok(response.body),
        Head::Answer { status, .. } => Err(format!("{url} answered {status}")),
        Head::Failed { error } => Err(format!("{url}: {}", error.message)),
    }
}

pub(crate) async fn open(net: &Net, url: &str) -> Result<(Response, Hop), String> {
    let edge = net.edge();
    let mut errors = Vec::new();
    for (index, hop) in edge.plan(url).into_iter().enumerate() {
        let (request, flight) = net.tracer().begin(
            net.media_client(),
            Method::GET,
            &hop,
            Role::of_index(index),
            SOURCE,
        );
        let request = request
            .read_timeout(READ_TIMEOUT)
            .redirect(Policy::limited(MAX_REDIRECTS));
        let response = match net.pro().send(request, true).await {
            Ok(response) => response,
            Err(error) => {
                flight.broke(&error);
                edge.note_hop(&hop, false);
                errors.push(format!("{}: {error}", hop.tier_label()));
                continue;
            }
        };
        let status = response.status();
        flight.answered(status.as_u16(), 0);
        if !edge.hop_ok(&hop, &response) {
            edge.note_hop(&hop, false);
            errors.push(format!("{}: transport answered {status}", hop.tier_label()));
            continue;
        }
        edge.note_hop(&hop, status.as_u16() < 500);
        if status.is_success() {
            return Ok((response, hop));
        }
        errors.push(format!("{}: {status}", hop.tier_label()));
    }
    if errors.is_empty() {
        errors.push("no route".to_owned());
    }
    Err(format!("{url}: {}", errors.join(", ")))
}
