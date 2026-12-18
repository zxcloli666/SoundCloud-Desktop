pub mod types;

use std::collections::{BTreeMap, HashMap};

use sc_api::{Api, Call};
use sc_app::{App, Builder, Slice};
use sc_rpc::RpcError;
use serde::Serialize;
use tokio::task::AbortHandle;

pub use types::{TagRole, TagsFetchArgs, UI_USER_TAGS_KEY, UserTagView, UserTagsView};

#[derive(Clone)]
pub struct TagsSlices {
    pub tags: Slice<UserTagsView>,
}

pub fn register(builder: &mut Builder) -> TagsSlices {
    let tags = builder.slice(
        UI_USER_TAGS_KEY,
        UserTagsView {
            tags: BTreeMap::new(),
        },
    );
    let slices = TagsSlices { tags };
    builder.provide(slices.clone());
    builder.method("ui.tags_fetch", fetch_tags);
    slices
}

pub fn bind(_app: &App, _slices: TagsSlices) -> AbortHandle {
    tokio::spawn(async {}).abort_handle()
}

pub(crate) fn normalize_user_id(urn: &str) -> String {
    urn.rsplit(':').next().unwrap_or(urn).trim().to_string()
}

#[derive(Serialize)]
struct BatchBody<'a> {
    urns: &'a [String],
}

async fn fetch_tags(app: App, args: TagsFetchArgs) -> Result<bool, RpcError> {
    let api = app.state::<Api>();
    let slices = app.state::<TagsSlices>();
    let current = read_tags_view(app.store());
    let missing: Vec<String> = args
        .urns
        .iter()
        .map(|u| normalize_user_id(u))
        .filter(|id| !id.is_empty() && !current.tags.contains_key(id))
        .take(100)
        .collect();
    if missing.is_empty() {
        return Ok(true);
    }

    let body = BatchBody { urns: &missing };
    let Ok(fetched) = api
        .call::<HashMap<String, UserTagView>>(Call::post("/users/tags").json(&body).quiet())
        .await
    else {
        return Ok(false);
    };

    let mut next = read_tags_view(app.store());
    for (urn, tag) in fetched {
        next.tags.insert(normalize_user_id(&urn), tag);
    }
    slices.tags.set(next);
    Ok(true)
}

fn read_tags_view(store: &sc_app::Store) -> UserTagsView {
    store
        .get(UI_USER_TAGS_KEY)
        .and_then(|msg| serde_json::from_value((*msg.value).clone()).ok())
        .unwrap_or_else(|| UserTagsView {
            tags: BTreeMap::new(),
        })
}
