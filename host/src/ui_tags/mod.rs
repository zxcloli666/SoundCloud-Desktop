mod cache;
pub(crate) mod shop;
pub mod shop_types;
pub mod types;

use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use sc_api::{Api, Call};
use sc_app::{App, Builder, Slice};
use sc_rpc::RpcError;
use serde::Serialize;
use tokio::task::AbortHandle;

pub(crate) use cache::{TagsCache, apply_batch, apply_entries, normalize_tag};
pub use shop_types::CustomTagSubmitArgs;
pub use types::{
    MyTagsView, TagRole, TagSetActiveArgs, TagsFetchArgs, UI_USER_TAGS_KEY, UnlockedTagView,
    UserTagView, UserTagsView,
};

#[derive(Clone)]
pub struct TagsSlices {
    pub tags: Slice<UserTagsView>,
    publication: Arc<Mutex<()>>,
    switching: Arc<tokio::sync::Mutex<()>>,
}

pub fn register(builder: &mut Builder) -> TagsSlices {
    let tags = builder.slice(
        UI_USER_TAGS_KEY,
        UserTagsView {
            tags: BTreeMap::new(),
        },
    );
    let slices = TagsSlices {
        tags,
        publication: Arc::default(),
        switching: Arc::default(),
    };
    builder.provide(slices.clone());
    builder.provide(TagsCache::default());
    builder
        .method("ui.tags_fetch", fetch_tags)
        .method("ui.tags_my_list", my_tags_list)
        .method("ui.tags_set_active", set_active_tag);
    if builder
        .state::<crate::capabilities::Capabilities>()
        .is_none_or(|caps| caps.payments)
    {
        shop::register(builder);
    }
    slices
}

pub fn bind(_app: &App, _slices: TagsSlices) -> AbortHandle {
    tokio::spawn(async {}).abort_handle()
}

pub(crate) fn normalize_user_id(urn: &str) -> String {
    urn.rsplit(':').next().unwrap_or(urn).trim().to_string()
}

pub(crate) fn sync_user_tags(
    app: &App,
    entries: Vec<(String, Option<UserTagView>)>,
    started: Option<Instant>,
) {
    if entries.is_empty() {
        return;
    }
    let mut normalized: Vec<(String, Option<UserTagView>)> = entries
        .into_iter()
        .map(|(urn, tag)| (normalize_user_id(&urn), tag))
        .filter(|(id, _)| !id.is_empty())
        .collect();
    if normalized.is_empty() {
        return;
    }
    let slices = app.state::<TagsSlices>();
    let cache = app.state::<TagsCache>();
    let _guard = slices
        .publication
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    if let Some(started) = started {
        let ids = normalized
            .iter()
            .map(|(id, _)| id.clone())
            .collect::<Vec<_>>();
        let skip = cache.fresh_mask(&ids, started);
        normalized.retain(|(id, _)| !skip.contains(id));
    }
    let mut next = slices.tags.get();
    if apply_entries(&mut next.tags, &normalized) {
        slices.tags.set(next);
    }
    cache.mark_fresh(normalized.into_iter().map(|(id, _)| id), Instant::now());
}

#[derive(Serialize)]
struct BatchBody<'a> {
    urns: &'a [String],
}

async fn fetch_tags(app: App, args: TagsFetchArgs) -> Result<bool, RpcError> {
    let api = app.state::<Api>();
    let slices = app.state::<TagsSlices>();
    let cache = app.state::<TagsCache>();
    let session = api.session();
    let started_at = Instant::now();
    let (stale, _in_flight) = cache.begin_fetch(&args.urns, started_at, 100);
    if stale.is_empty() {
        return Ok(true);
    }

    let body = BatchBody { urns: &stale };
    let Ok(fetched) = api
        .call::<HashMap<String, UserTagView>>(Call::post("/users/tags").json(&body).quiet())
        .await
    else {
        return Ok(false);
    };

    let _guard = slices
        .publication
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    if api.session() != session {
        return Ok(false);
    }
    let skip = cache.fresh_mask(&stale, started_at);
    let mut next = slices.tags.get();
    if apply_batch(&mut next.tags, &stale, fetched, &skip) {
        slices.tags.set(next);
    }
    let applied = stale.into_iter().filter(|id| !skip.contains(id));
    cache.mark_fresh(applied, Instant::now());
    Ok(true)
}

async fn my_tags_list(app: App, _: ()) -> Result<MyTagsView, RpcError> {
    let api = app.state::<Api>();
    api.call::<MyTagsView>(Call::get("/me/tags").quiet())
        .await
        .map_err(|e| RpcError::internal(e.to_string()))
}

#[derive(Serialize)]
struct SetActiveBody<'a> {
    tag_id: Option<&'a str>,
}

async fn set_active_tag(app: App, args: TagSetActiveArgs) -> Result<Option<UserTagView>, RpcError> {
    let api = app.state::<Api>();
    let session = api.session();
    let _switch = app.state::<TagsSlices>().switching.lock().await;
    if api.session() != session {
        return Err(RpcError::internal("session_changed"));
    }
    let body = SetActiveBody {
        tag_id: args.tag_id.as_deref(),
    };
    let updated = api
        .call::<Option<UserTagView>>(Call::put("/me/tag/active").json(&body))
        .await
        .map_err(|e| RpcError::internal(e.to_string()))?
        .and_then(normalize_tag);

    if api.session() != session {
        return Err(RpcError::internal("session_changed"));
    }
    if let Some(tag) = &updated {
        sync_user_tags(&app, vec![(tag.user_urn.clone(), Some(tag.clone()))], None);
    } else if let Some(urn) = app.store().get(sc_auth::SLICE_KEY).and_then(|msg| {
        msg.value
            .pointer("/user/urn")
            .and_then(|v| v.as_str())
            .map(str::to_owned)
    }) {
        sync_user_tags(&app, vec![(urn, None)], None);
    }
    Ok(updated)
}
