use std::sync::Arc;
#[cfg(target_os = "android")]
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use chrono::Local;
use sc_api::Api;
use sc_app::Builder;
use sc_auth::Auth;
use sc_net::Net;
#[cfg(target_os = "android")]
use sc_net::{FetchRequest, Head};
use sc_notify::Notifier;
use sc_pay::{DEFAULT_PAY_BASE, Pay, PayConfig, PayWindow};
use tokio::task::AbortHandle;

const TZ_CHECK: Duration = Duration::from_secs(60);
#[cfg(target_os = "android")]
const PROXY_TIMEOUT_MS: u64 = 28_000;
#[cfg(target_os = "android")]
const PROXY_HOP_TIMEOUT_MS: u64 = 10_000;
#[cfg(target_os = "android")]
const PROXY_IDLE_TIMEOUT: Duration = Duration::from_secs(15);
#[cfg(target_os = "android")]
const PROXY_CONNECTION_TIMEOUT: Duration = Duration::from_secs(60);
#[cfg(target_os = "android")]
static PROXY_REQUESTS: AtomicU32 = AtomicU32::new(0x2000_0000);

#[cfg(not(target_os = "android"))]
type DirectProxy = ();

pub struct PaySetup {
    pub base: String,
    pub keys: String,
    pub window: Option<Arc<dyn PayWindow>>,
}

impl Default for PaySetup {
    fn default() -> Self {
        Self {
            base: DEFAULT_PAY_BASE.to_owned(),
            keys: String::new(),
            window: None,
        }
    }
}

pub struct Wiring {
    pub setup: PaySetup,
    pub device_id: String,
    pub net: Net,
    pub auth: Auth,
    pub api: Api,
    pub notifier: Arc<dyn Notifier>,
}

pub fn register(app: &mut Builder, wiring: Wiring) -> AbortHandle {
    let (base, proxy) = pay_base(&wiring.net, wiring.setup.base);
    let config = PayConfig {
        base,
        app_version: app.config().version.clone(),
        device_id: Some(wiring.device_id),
        source_pay: Some("desktop".to_owned()),
        bundle_keys: wiring.setup.keys,
        tz_offset: tz_offset(),
        pay_window: wiring.setup.window,
        notifier: Some(wiring.notifier),
        ..PayConfig::default()
    };
    let pay = sc_pay::register(app, &wiring.net, &wiring.auth, &wiring.api, config);
    pay.set_recap_window(None);
    bind_pay_tasks(app, pay, proxy)
}

fn pay_base(net: &Net, base: String) -> (String, Option<DirectProxy>) {
    #[cfg(target_os = "android")]
    {
        match start_direct_proxy(net.clone(), &base) {
            Ok((proxy_base, proxy)) => {
                tracing::info!(%proxy_base, upstream = %base, "pay API direct proxy started");
                (proxy_base, Some(proxy))
            }
            Err(error) => {
                tracing::warn!(%error, "pay API direct proxy failed");
                (base, None)
            }
        }
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = net;
        (base, None)
    }
}

#[cfg(target_os = "android")]
struct DirectProxy {
    listener: tokio::net::TcpListener,
    net: Net,
    upstream: Arc<String>,
}

#[cfg(target_os = "android")]
impl DirectProxy {
    async fn run(self) {
        let mut connections = tokio::task::JoinSet::new();
        loop {
            tokio::select! {
                biased;
                Some(_) = connections.join_next(), if !connections.is_empty() => {}
                result = self.listener.accept() => match result {
                    Ok((stream, _)) => {
                        let net = self.net.clone();
                        let upstream = Arc::clone(&self.upstream);
                        connections.spawn(async move {
                            match tokio::time::timeout(
                                PROXY_CONNECTION_TIMEOUT,
                                proxy_request(stream, net, upstream),
                            )
                            .await
                            {
                                Ok(Ok(())) => {}
                                Ok(Err(error)) => {
                                    tracing::debug!(%error, "pay proxy request failed");
                                }
                                Err(_) => {
                                    tracing::debug!("pay proxy connection timed out");
                                }
                            }
                        });
                    }
                    Err(error) => {
                        tracing::warn!(%error, "pay proxy accept failed");
                        tokio::time::sleep(Duration::from_millis(50)).await;
                    }
                }
            }
        }
    }
}

#[cfg(target_os = "android")]
fn start_direct_proxy(net: Net, upstream: &str) -> Result<(String, DirectProxy), String> {
    let listener = std::net::TcpListener::bind(("127.0.0.1", 0))
        .map_err(|error| format!("bind pay proxy: {error}"))?;
    listener
        .set_nonblocking(true)
        .map_err(|error| format!("configure pay proxy: {error}"))?;
    let addr = listener
        .local_addr()
        .map_err(|error| format!("pay proxy address: {error}"))?;
    let listener = tokio::net::TcpListener::from_std(listener)
        .map_err(|error| format!("register pay proxy: {error}"))?;
    let upstream = Arc::new(upstream.trim_end_matches('/').to_owned());
    Ok((
        format!("http://{addr}"),
        DirectProxy {
            listener,
            net,
            upstream,
        },
    ))
}

#[cfg(target_os = "android")]
fn proxy_candidates(net: &Net, url: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut push = |candidate: String| {
        if !out.contains(&candidate) {
            out.push(candidate);
        }
    };
    // The direct origin works on most networks and keeps the proxy fast.
    push(url.to_owned());
    let edge = net.edge();
    // If the origin is slow or blocked, route the same request through the
    // pro carry endpoints, then through the relays planned by sc-net.
    for host in edge.pro_hosts() {
        let route = sc_net::edge::pro_route(&format!("https://{host}"));
        push(sc_net::edge::through_pro(&route, url));
    }
    for hop in edge.plan(url) {
        push(hop.url);
    }
    out
}

#[cfg(target_os = "android")]
async fn read_proxy_chunk(
    stream: &mut tokio::net::TcpStream,
    buf: &mut [u8],
) -> Result<usize, String> {
    use tokio::io::AsyncReadExt;

    match tokio::time::timeout(PROXY_IDLE_TIMEOUT, stream.read(buf)).await {
        Ok(Ok(read)) => Ok(read),
        Ok(Err(error)) => Err(format!("read pay proxy request: {error}")),
        Err(_) => Err("pay proxy read timed out".to_owned()),
    }
}

#[cfg(target_os = "android")]
async fn proxy_request(
    mut stream: tokio::net::TcpStream,
    net: Net,
    upstream: Arc<String>,
) -> Result<(), String> {
    use tokio::io::AsyncWriteExt;

    let mut raw = Vec::with_capacity(4096);
    let mut chunk = [0u8; 4096];
    let header_end = loop {
        if let Some(pos) = raw.windows(4).position(|window| window == b"\r\n\r\n") {
            break pos;
        }
        if raw.len() > 64 * 1024 {
            return Err("pay proxy headers too large".to_owned());
        }
        let read = read_proxy_chunk(&mut stream, &mut chunk).await?;
        if read == 0 {
            return Err("pay proxy closed before headers".to_owned());
        }
        raw.extend_from_slice(&chunk[..read]);
    };
    let header = String::from_utf8_lossy(&raw[..header_end]);
    let mut lines = header.split("\r\n");
    let request_line = lines
        .next()
        .ok_or_else(|| "missing request line".to_owned())?;
    let mut words = request_line.split_whitespace();
    let method = words.next().unwrap_or("GET").to_ascii_uppercase();
    let target = words.next().unwrap_or("/");
    if !matches!(method.as_str(), "GET" | "POST" | "PATCH") {
        return Err("pay proxy method rejected".to_owned());
    }
    let target_lower = target.to_ascii_lowercase();
    if !target.starts_with("/api/")
        || target.contains("//")
        || target_lower.contains("%2e%2e")
        || target_lower.contains("..")
        || target
            .bytes()
            .any(|byte| byte <= 0x20 || byte == 0x7f || byte == b'\\')
    {
        return Err("invalid pay proxy target".to_owned());
    }
    let mut headers = Vec::new();
    let mut host_header: Option<String> = None;
    let mut content_length = 0usize;
    for line in lines {
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        let name = name.trim();
        let value = value.trim();
        let lower = name.to_ascii_lowercase();
        match lower.as_str() {
            "content-length" => {
                content_length = value
                    .parse()
                    .map_err(|_| "invalid pay proxy content-length".to_owned())?;
                if content_length > 1024 * 1024 {
                    return Err("pay proxy body too large".to_owned());
                }
            }
            "host" => {
                if host_header.is_some() {
                    return Err("duplicate pay proxy host".to_owned());
                }
                host_header = Some(value.to_owned());
            }
            "origin" | "referer" => {
                return Err("pay proxy cross-origin request rejected".to_owned());
            }
            "transfer-encoding" => {
                return Err("pay proxy transfer-encoding rejected".to_owned());
            }
            "connection" | "accept-encoding" | "content-type" | "accept" | "x-app-version"
            | "x-pay-caps" | "x-pay-source" | "x-session-id" => {
                if lower != "connection" && lower != "accept-encoding" {
                    headers.push((name.to_owned(), value.to_owned()));
                }
            }
            _ => {}
        }
    }
    let host = host_header.ok_or_else(|| "missing pay proxy host".to_owned())?;
    let host_lower = host.to_ascii_lowercase();
    let hostname = if let Some(rest) = host_lower.strip_prefix('[') {
        rest.split(']').next().unwrap_or("")
    } else {
        host_lower.split(':').next().unwrap_or("")
    };
    if !matches!(hostname, "127.0.0.1" | "localhost" | "::1") {
        return Err("pay proxy host rejected".to_owned());
    }
    let mut body = raw[header_end + 4..].to_vec();
    while body.len() < content_length {
        let read = read_proxy_chunk(&mut stream, &mut chunk).await?;
        if read == 0 {
            return Err("pay proxy body truncated".to_owned());
        }
        body.extend_from_slice(&chunk[..read]);
    }
    body.truncate(content_length);
    let url = format!("{upstream}{target}");
    let candidates = proxy_candidates(&net, &url);
    let total = candidates.len();
    let deadline = tokio::time::Instant::now() + Duration::from_millis(PROXY_TIMEOUT_MS);
    let mut answer = None;
    for (at, candidate) in candidates.into_iter().enumerate() {
        let now = tokio::time::Instant::now();
        if now >= deadline {
            break;
        }
        let left = deadline.saturating_duration_since(now);
        let budget = left.min(Duration::from_millis(PROXY_HOP_TIMEOUT_MS));
        if budget.is_zero() {
            break;
        }
        let id = PROXY_REQUESTS.fetch_add(1, Ordering::Relaxed);
        let response = net
            .fetch_hop(FetchRequest {
                id,
                url: candidate,
                method: method.clone(),
                headers: headers.clone(),
                body: (!body.is_empty()).then(|| body.clone().into()),
                timeout_ms: Some(budget.as_millis().max(1) as u64),
                route: None,
                long_poll: false,
                trace: None,
            })
            .await;
        match response.head {
            Head::Answer {
                status,
                status_text,
                headers,
                ..
            } => {
                let fallback = (500..600).contains(&status) && at + 1 < total;
                answer = Some((status, status_text, headers, response.body));
                if !fallback {
                    break;
                }
            }
            Head::Failed { error } => {
                answer = Some((
                    502,
                    "Bad Gateway".to_owned(),
                    vec![("content-type".to_owned(), "application/json".to_owned())],
                    serde_json::json!({ "message": error.message })
                        .to_string()
                        .into_bytes(),
                ));
            }
        }
    }
    let (status, status_text, headers, body) = answer.unwrap_or_else(|| {
        (
            502,
            "Bad Gateway".to_owned(),
            vec![("content-type".to_owned(), "application/json".to_owned())],
            b"{\"message\":\"pay upstream unavailable\"}".to_vec(),
        )
    });
    let mut out = Vec::with_capacity(256 + body.len());
    out.extend_from_slice(format!("HTTP/1.1 {status} {status_text}\r\n").as_bytes());
    for (name, value) in headers {
        if name.eq_ignore_ascii_case("content-length")
            || name.eq_ignore_ascii_case("content-encoding")
            || name.eq_ignore_ascii_case("connection")
            || name.eq_ignore_ascii_case("transfer-encoding")
        {
            continue;
        }
        out.extend_from_slice(format!("{name}: {value}\r\n").as_bytes());
    }
    out.extend_from_slice(
        format!(
            "content-length: {}\r\nconnection: close\r\n\r\n",
            body.len()
        )
        .as_bytes(),
    );
    out.extend_from_slice(&body);
    if tokio::time::timeout(PROXY_IDLE_TIMEOUT, stream.write_all(&out))
        .await
        .is_err()
    {
        return Err("pay proxy write timed out".to_owned());
    }
    let _ = tokio::time::timeout(PROXY_IDLE_TIMEOUT, stream.shutdown()).await;
    Ok(())
}

fn bind_pay_tasks(app: &Builder, pay: Pay, proxy: Option<DirectProxy>) -> AbortHandle {
    let drawing = app.watch_drawing();
    app.runtime()
        .spawn(async move {
            let mut tasks = tokio::task::JoinSet::new();
            tasks.spawn(follow_tz_loop(drawing, pay));
            #[cfg(target_os = "android")]
            if let Some(proxy) = proxy {
                tasks.spawn(proxy.run());
            }
            #[cfg(not(target_os = "android"))]
            let _ = proxy;
            while tasks.join_next().await.is_some() {}
        })
        .abort_handle()
}

async fn follow_tz_loop(mut drawing: tokio::sync::watch::Receiver<bool>, pay: Pay) {
    let mut last = tz_offset();
    pay.set_tz_offset(last);
    loop {
        if !*drawing.borrow() {
            if drawing.changed().await.is_err() {
                return;
            }
            if !*drawing.borrow_and_update() {
                continue;
            }
            let now = tz_offset();
            if now != last {
                tracing::info!(minutes = now, "local utc offset changed");
                last = now;
                pay.set_tz_offset(now);
            }
        }
        let mut ticks = tokio::time::interval(TZ_CHECK);
        ticks.tick().await;
        loop {
            tokio::select! {
                biased;
                changed = drawing.changed() => {
                    if changed.is_err() {
                        return;
                    }
                    if !*drawing.borrow_and_update() {
                        break;
                    }
                }
                _ = ticks.tick() => {
                    let now = tz_offset();
                    if now != last {
                        tracing::info!(minutes = now, "local utc offset changed");
                        last = now;
                        pay.set_tz_offset(now);
                    }
                }
            }
        }
    }
}

pub fn tz_offset() -> i32 {
    -Local::now().offset().local_minus_utc() / 60
}
