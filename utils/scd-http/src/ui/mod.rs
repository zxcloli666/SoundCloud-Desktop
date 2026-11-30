mod embedded;
mod proxy;

use std::io;

use axum::extract::{Request, State};
use axum::response::Response;

use crate::state::Shared;
use proxy::DevServer;

pub enum Ui {
    Embedded,
    Dev(DevServer),
}

impl Ui {
    pub fn dev(url: &str) -> io::Result<Self> {
        DevServer::new(url).map(Self::Dev)
    }

    pub fn is_dev(&self) -> bool {
        matches!(self, Self::Dev(_))
    }
}

pub async fn serve(State(shared): State<Shared>, request: Request) -> Response {
    match &shared.ui {
        Ui::Embedded => embedded::serve(&request),
        Ui::Dev(server) => server.forward(request).await,
    }
}
