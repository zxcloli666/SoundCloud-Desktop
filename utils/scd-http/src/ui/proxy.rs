use std::io;

use axum::body::Body;
use axum::extract::Request;
use axum::http::header::{HOST, UPGRADE};
use axum::http::uri::{Authority, Scheme};
use axum::http::{StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use hyper::upgrade;
use hyper_util::client::legacy::Client;
use hyper_util::client::legacy::connect::HttpConnector;
use hyper_util::rt::{TokioExecutor, TokioIo};
use tokio::io::copy_bidirectional;

pub struct DevServer {
    authority: Authority,
    client: Client<HttpConnector, Body>,
}

impl DevServer {
    pub fn new(url: &str) -> io::Result<Self> {
        let bad =
            |why: &str| io::Error::new(io::ErrorKind::InvalidInput, format!("dev ui {url}: {why}"));
        let uri: Uri = url.parse().map_err(|_| bad("not a url"))?;
        if uri.scheme() != Some(&Scheme::HTTP) {
            return Err(bad("only http is supported"));
        }
        let authority = uri.authority().ok_or_else(|| bad("no host"))?.clone();
        let client = Client::builder(TokioExecutor::new()).build_http();
        Ok(Self { authority, client })
    }

    pub async fn forward(&self, mut request: Request) -> Response {
        let client_side = request
            .headers()
            .contains_key(UPGRADE)
            .then(|| upgrade::on(&mut request));
        let Some(uri) = self.upstream_uri(request.uri()) else {
            return StatusCode::BAD_REQUEST.into_response();
        };
        *request.uri_mut() = uri;
        request.headers_mut().insert(
            HOST,
            self.authority
                .as_str()
                .parse()
                .expect("authority is a header value"),
        );
        let mut response = match self.client.request(request).await {
            Ok(response) => response,
            Err(_) => return StatusCode::BAD_GATEWAY.into_response(),
        };
        if response.status() == StatusCode::SWITCHING_PROTOCOLS
            && let Some(client_side) = client_side
        {
            let upstream = upgrade::on(&mut response);
            tokio::spawn(async move {
                if let (Ok(client_side), Ok(upstream)) = (client_side.await, upstream.await) {
                    let _ = copy_bidirectional(
                        &mut TokioIo::new(client_side),
                        &mut TokioIo::new(upstream),
                    )
                    .await;
                }
            });
        }
        response.map(Body::new)
    }

    fn upstream_uri(&self, uri: &Uri) -> Option<Uri> {
        let path = uri.path_and_query()?.clone();
        Uri::builder()
            .scheme(Scheme::HTTP)
            .authority(self.authority.clone())
            .path_and_query(path)
            .build()
            .ok()
    }
}
