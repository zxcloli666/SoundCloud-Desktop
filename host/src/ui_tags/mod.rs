pub mod types;

use std::collections::{BTreeMap, HashMap};

use sc_api::{Api, Call};
use sc_app::{App, Builder, Slice};
use sc_rpc::RpcError;
use serde::Serialize;
use tokio::task::AbortHandle;

pub use types::{
    TagGradientPreset, TagRole, TagsFetchArgs, TagsSetMeArgs, UI_USER_TAGS_KEY, UserTagView,
    UserTagsView, default_presets,
};

#[derive(Clone)]
pub struct TagsSlices {
    pub tags: Slice<UserTagsView>,
}

pub fn register(builder: &mut Builder) -> TagsSlices {
    let tags = builder.slice(
        UI_USER_TAGS_KEY,
        UserTagsView {
            tags: BTreeMap::new(),
            presets: default_presets(),
            saving: false,
            error: None,
        },
    );
    let slices = TagsSlices { tags };
    builder.provide(slices.clone());
    builder.method("ui.tags_fetch", fetch_tags);
    builder.method("ui.tags_set_me", set_me_tag);
    builder.method("ui.tags_clear_me", clear_me_tag);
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

#[derive(Serialize)]
struct SetMeBody<'a> {
    label: &'a str,
    gradient: &'a str,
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
            presets: default_presets(),
            saving: false,
            error: None,
        })
}

async fn set_me_tag(app: App, args: TagsSetMeArgs) -> Result<bool, RpcError> {
    let api = app.state::<Api>();
    let slices = app.state::<TagsSlices>();
    let mut state = read_tags_view(app.store());
    state.saving = true;
    state.error = None;
    slices.tags.set(state.clone());

    let body = SetMeBody {
        label: args.label.trim(),
        gradient: args.gradient.trim(),
    };
    match api
        .call::<UserTagView>(Call::put("/me/tag").json(&body).quiet())
        .await
    {
        Ok(tag) => {
            state.saving = false;
            state.error = None;
            state.tags.insert(normalize_user_id(&tag.user_urn), tag);
            slices.tags.set(state);
            Ok(true)
        }
        Err(err) => {
            state.saving = false;
            state.error = Some(err.to_string());
            slices.tags.set(state);
            Ok(false)
        }
    }
}

async fn clear_me_tag(app: App, _: ()) -> Result<bool, RpcError> {
    let api = app.state::<Api>();
    let slices = app.state::<TagsSlices>();
    let ok = api
        .call::<serde_json::Value>(Call::delete("/me/tag").quiet())
        .await
        .is_ok();
    if ok {
        let mut state = read_tags_view(app.store());
        if let Some(auth) = app.store().get(sc_auth::SLICE_KEY)
            && let Some(urn) = auth.value.get("userUrn").and_then(|v| v.as_str())
        {
            let id = normalize_user_id(urn);
            if let Some(existing) = state.tags.get_mut(&id) {
                existing.custom_label = None;
                existing.gradient = None;
                if existing.role.is_none() {
                    state.tags.remove(&id);
                }
            }
        }
        slices.tags.set(state);
    }
    Ok(ok)
}
