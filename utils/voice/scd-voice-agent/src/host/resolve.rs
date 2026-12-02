use serde::{Deserialize, Serialize};
use serde_json::Value;
use voice_nlu::{Kind, Variant};
use voice_resolve::{Entity, Lookup};

const POPULARITY_SCALE: f64 = 18.0;

#[derive(Serialize)]
pub struct Request {
    pub variants: Vec<String>,
    pub kinds: Vec<&'static str>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub known: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub fuller: Vec<String>,
}

#[derive(Deserialize)]
struct Hit {
    id: String,
    kind: String,
    name: String,
    #[serde(default)]
    artist: String,
    #[serde(default)]
    popularity: f64,
    #[serde(default)]
    artist_aliases: Vec<String>,
}

#[derive(Deserialize)]
struct Shown {
    urn: String,
    title: String,
    #[serde(default)]
    user: Option<Uploader>,
    #[serde(default)]
    enrichment: Option<Enrichment>,
    #[serde(default)]
    playback_count: Option<u64>,
    #[serde(default)]
    likes_count: Option<u64>,
}

#[derive(Deserialize)]
struct Uploader {
    #[serde(default)]
    username: String,
}

#[derive(Deserialize)]
struct Enrichment {
    #[serde(default)]
    primary_artist: Option<Named>,
}

#[derive(Deserialize)]
struct Named {
    name: String,
}

pub fn request(variants: &[Variant], kinds: &[Kind]) -> Request {
    let lookup = Lookup {
        variants: variants.to_vec(),
        kinds: kinds.to_vec(),
    };
    Request {
        variants: lookup.texts(),
        kinds: kinds.iter().map(|k| k.name()).collect(),
        known: lookup.known(),
        fuller: lookup.fuller(),
    }
}

pub fn entities(body: &Value) -> Vec<Entity> {
    let results = body.get("results").unwrap_or(body);
    let Some(groups) = results.as_object() else {
        return Vec::new();
    };
    groups
        .values()
        .filter_map(Value::as_array)
        .flatten()
        .filter_map(|hit| serde_json::from_value::<Hit>(hit.clone()).ok())
        .filter_map(entity)
        .collect()
}

pub fn shown(kind: Kind, page: &Value) -> Vec<Entity> {
    let Some(items) = page.get("collection").and_then(Value::as_array) else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(|item| serde_json::from_value::<Shown>(item.clone()).ok())
        .map(|hit| shown_entity(kind, hit))
        .collect()
}

fn shown_entity(kind: Kind, hit: Shown) -> Entity {
    let named = hit
        .enrichment
        .and_then(|e| e.primary_artist)
        .map(|a| a.name);
    let artist = named
        .or(hit.user.map(|u| u.username))
        .filter(|a| !a.trim().is_empty());
    Entity {
        kind,
        name: hit.title,
        artist,
        popularity: hit.playback_count.or(hit.likes_count).unwrap_or(0),
        id: hit.urn,
        aliases: Vec::new(),
        artist_aliases: Vec::new(),
    }
}

pub fn partial(body: &Value) -> bool {
    body.get("partial")
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

pub fn timed_out(refusal: &Value) -> bool {
    refusal.get("code").and_then(Value::as_str) == Some("search_timeout")
}

fn entity(hit: Hit) -> Option<Entity> {
    let kind = Kind::from_name(&hit.kind)?;
    let artist = Some(hit.artist).filter(|a| !a.trim().is_empty());
    Some(Entity {
        kind,
        name: hit.name,
        artist,
        popularity: listeners(hit.popularity),
        id: hit.id,
        aliases: Vec::new(),
        artist_aliases: hit.artist_aliases,
    })
}

fn listeners(popularity: f64) -> u64 {
    if popularity <= 1.0 {
        ((popularity.max(0.0) * POPULARITY_SCALE).exp() - 1.0) as u64
    } else {
        popularity as u64
    }
}
#[cfg(test)]
#[path = "resolve_tests.rs"]
mod tests;
