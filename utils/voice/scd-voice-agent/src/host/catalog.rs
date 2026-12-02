use std::sync::{Arc, PoisonError, RwLock};
use std::time::Duration;

use futures_util::future::join_all;
use sc_api::{Api, ApiError, Call};
use serde_json::Value;
use tokio::runtime::Handle;
use voice_engine::{Candidates, Catalog, Engine, EntityEvent};
use voice_nlu::{Kind, Parsed, Variant};
use voice_resolve::{Boosts, Entity, Library};

use super::resolve;

const TIMEOUT: Duration = Duration::from_secs(4);
const BEST: usize = 8;
const SHOWN: usize = 10;
const SHELVES: [(Kind, &str); 2] = [(Kind::Track, "tracks"), (Kind::Playlist, "playlists")];

#[derive(Clone)]
pub struct ApiCatalog {
    pub api: Api,
    pub rt: Handle,
    pub library: Arc<RwLock<Library>>,
}

impl Catalog for ApiCatalog {
    fn candidates(&self, variants: &[Variant], kinds: &[Kind]) -> Result<Candidates, String> {
        let body = resolve::request(variants, kinds);
        if body.variants.is_empty() {
            return Ok(Candidates::default());
        }
        let mut found = self.rt.block_on(self.post(&body))?;
        let library = self.library.read().unwrap_or_else(PoisonError::into_inner);
        let mine = voice_resolve::Catalog::candidates(&*library, variants, kinds);
        joined(&mut found.entities, mine);
        Ok(found)
    }
}

impl ApiCatalog {
    pub async fn search(
        &self,
        engine: &Engine,
        name: &str,
        kinds: &[String],
        liked: &[String],
    ) -> Result<Vec<EntityEvent>, String> {
        let kinds = parse_kinds(kinds);
        let readings = voice_resolve::named(name);
        let variants: Vec<Variant> = readings.iter().flat_map(|r| r.queries.clone()).collect();
        let looked = looked_up(engine.clone(), variants, kinds.clone());
        let (found, shown) = tokio::join!(looked, self.shelves(name, &kinds));
        let mut found = found?;
        joined(&mut found, shown);
        Ok(rank(&readings, &found, &kinds, liked))
    }

    pub async fn search_direct(
        &self,
        name: &str,
        kinds: &[String],
        liked: &[String],
    ) -> Result<Vec<EntityEvent>, String> {
        let kinds = parse_kinds(kinds);
        let readings = voice_resolve::named(name);
        let variants: Vec<Variant> = readings.iter().flat_map(|r| r.queries.clone()).collect();
        let body = resolve::request(&variants, &kinds);
        let resolved = async {
            if body.variants.is_empty() {
                return Ok(Vec::new());
            }
            self.post(&body).await.map(|found| found.entities)
        };
        let (found, shown) = tokio::join!(resolved, self.shelves(name, &kinds));
        let mut found = found?;
        let mine = {
            let library = self.library.read().unwrap_or_else(PoisonError::into_inner);
            voice_resolve::Catalog::candidates(&*library, &variants, &kinds)
        };
        joined(&mut found, mine);
        joined(&mut found, shown);
        Ok(rank(&readings, &found, &kinds, liked))
    }

    async fn shelves(&self, name: &str, kinds: &[Kind]) -> Vec<Entity> {
        let asked = SHELVES.iter().filter(|(kind, _)| kinds.contains(kind));
        let pages = asked.map(|(kind, shelf)| async move {
            let call = Call::get(format!("/search/db/{shelf}"))
                .query("q", name)
                .query("limit", SHOWN)
                .query("page", 0)
                .timeout(TIMEOUT);
            match self.json(call).await {
                Ok(page) => resolve::shown(*kind, &page),
                Err(error) => {
                    tracing::warn!(shelf, %error, "app search failed");
                    Vec::new()
                }
            }
        });
        join_all(pages).await.into_iter().flatten().collect()
    }

    async fn post(&self, body: &resolve::Request) -> Result<Candidates, String> {
        let call = Call::post("/search/resolve").json(body).timeout(TIMEOUT);
        let value = self.json(call).await?;
        Ok(Candidates {
            entities: resolve::entities(&value),
            partial: resolve::partial(&value),
        })
    }

    async fn json(&self, call: Call) -> Result<Value, String> {
        match self.api.bytes(call).await {
            Ok(reply) => serde_json::from_slice(&reply.body).map_err(|error| error.to_string()),
            Err(error) => Err(refusal(&error)),
        }
    }
}

fn parse_kinds(kinds: &[String]) -> Vec<Kind> {
    let asked: Vec<Kind> = kinds.iter().filter_map(|k| Kind::from_name(k)).collect();
    if asked.is_empty() {
        Kind::ALL.to_vec()
    } else {
        asked
    }
}

fn rank(
    readings: &[Parsed],
    found: &[Entity],
    kinds: &[Kind],
    liked: &[String],
) -> Vec<EntityEvent> {
    let fit = voice_resolve::matches(readings, found, kinds, &Boosts::liked_artists(liked));
    fit.iter()
        .take(BEST)
        .map(|s| EntityEvent::from(&s.entity))
        .collect()
}

fn refusal(error: &ApiError) -> String {
    let body: Value = serde_json::from_str(error.body()).unwrap_or_default();
    if resolve::timed_out(&body) {
        return "search_timeout".to_owned();
    }
    error.to_string()
}

fn joined(found: &mut Vec<Entity>, more: Vec<Entity>) {
    for entity in more {
        if !found
            .iter()
            .any(|f| f.kind == entity.kind && f.id == entity.id)
        {
            found.push(entity);
        }
    }
}

async fn looked_up(
    engine: Engine,
    variants: Vec<Variant>,
    kinds: Vec<Kind>,
) -> Result<Vec<Entity>, String> {
    let asked = move || engine.candidates(&variants, &kinds);
    let (found, looked) = tokio::task::spawn_blocking(asked)
        .await
        .map_err(|error| error.to_string())?;
    tracing::info!(%looked, "voice search");
    found
}
