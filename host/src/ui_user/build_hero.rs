use sc_app::Store;
use sc_library::{
    Aura, BLOCKED_KEY, BlockKind, BlockedArtist, ListKey, USER_EXTRA_FAMILY, USER_FAMILY,
    aura_presets, resolve_aura,
};
use sc_model::{UserProfile, WebProfile};
use sc_pay::tier_of_since;
use scd_settings::DesktopSettings;
use serde::Deserialize;
use serde_json::Value;

use super::types::{UserErrorKind, UserFollowView, UserHeroView, UserWebProfileItem};
use crate::ui_collection::helpers::non_empty;
use crate::ui_library::layout::{AuthSnap, ListSnap, read_list, read_slice};
use crate::ui_track::rich_text::{now_unix_secs, parse_rich_text};

const DEFAULT_CUSTOM_HEX: &str = "#a855f7";

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct PaySubSnap {
    premium: bool,
    star_since: Option<i64>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct ViewerAuraSnap {
    orbs: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct UserExtraSnap {
    pub web_profiles: Option<Vec<WebProfile>>,
    pub premium: Option<bool>,
    pub star_since: Option<i64>,
}

pub fn read_user_profile(store: &Store, urn: &str) -> Option<UserProfile> {
    let slice = store.get(&format!("{USER_FAMILY}{urn}"))?;
    serde_json::from_value((*slice.value).clone()).ok()
}

pub fn read_user_extra(store: &Store, urn: &str) -> UserExtraSnap {
    store
        .get(&format!("{USER_EXTRA_FAMILY}{urn}"))
        .and_then(|s| serde_json::from_value((*s.value).clone()).ok())
        .unwrap_or_default()
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct AuraSnap {
    aura_id: Option<String>,
    custom_hex: Option<String>,
}

fn read_user_aura(store: &Store, urn: &str) -> Option<Aura> {
    let list = read_list(
        store,
        &ListKey::UserAura {
            urn: urn.to_owned(),
        },
    );
    let page = list.page.as_ref()?;
    if page.get("page").and_then(Value::as_str) != Some("aura") {
        return None;
    }
    let snap: AuraSnap = serde_json::from_value(page.get("aura")?.clone()).ok()?;
    Some(Aura {
        aura_id: snap.aura_id,
        custom_hex: snap.custom_hex,
    })
}

pub fn liked_tracks_count(user: &UserProfile) -> Option<u32> {
    user.user.public_favorites_count.or(user.user.likes_count)
}

pub fn error_kind_of(list: &ListSnap) -> Option<UserErrorKind> {
    let err = list.error.as_ref()?;
    match err.get("status").and_then(Value::as_u64) {
        Some(404) => Some(UserErrorKind::NotFound),
        Some(403) => Some(UserErrorKind::Private),
        Some(401) => Some(UserErrorKind::SignedOut),
        _ => Some(UserErrorKind::Failed),
    }
}

pub fn build_follow(store: &Store, urn: &str, busy: bool) -> UserFollowView {
    let following = store
        .get(&format!("reaction:{urn}"))
        .and_then(|s| s.value.get("followed").and_then(Value::as_bool))
        .unwrap_or(false);
    let followers_count = read_user_profile(store, urn).and_then(|u| u.user.followers_count);
    UserFollowView {
        urn: urn.to_owned(),
        following,
        busy,
        followers_count,
    }
}

pub fn build_hero(store: &Store, urn: &str, user_list: &ListSnap) -> UserHeroView {
    let auth = read_slice::<AuthSnap>(store, sc_auth::SLICE_KEY);
    let logged_in = auth.logged_in;
    let me_urn = auth.user.as_ref().map(|u| u.urn.as_str());

    let Some(profile) = read_user_profile(store, urn) else {
        let error_kind = error_kind_of(user_list);
        return UserHeroView {
            urn: urn.to_owned(),
            loaded: false,
            loading: user_list.loading || user_list.error.is_none(),
            fetching: user_list.fetching,
            error: user_list.error_message(),
            error_kind,
            logged_in,
            ..Default::default()
        };
    };

    let is_own_profile = me_urn == Some(profile.user.urn.as_str());
    let extra = read_user_extra(store, urn);
    let own_sub = read_slice::<PaySubSnap>(store, sc_pay::SUBSCRIPTION_KEY);
    let has_star = if is_own_profile {
        own_sub.premium
    } else {
        extra.premium.unwrap_or(false)
    };
    let since = if is_own_profile {
        own_sub.star_since
    } else {
        extra.star_since
    };
    let star_tier = if has_star {
        tier_of_since(since, now_unix_secs())
    } else {
        0
    };

    let saved_aura = read_user_aura(store, urn);
    let aura = has_star.then(|| {
        resolve_aura(
            saved_aura.as_ref().and_then(|a| a.aura_id.as_deref()),
            saved_aura.as_ref().and_then(|a| a.custom_hex.as_deref()),
        )
    });
    let custom_hex = saved_aura
        .as_ref()
        .and_then(|a| a.custom_hex.clone())
        .filter(|h| !h.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_CUSTOM_HEX.to_owned());
    let glow = if let Some(ref palette) = aura {
        palette.orbs.to_vec()
    } else {
        read_slice::<ViewerAuraSnap>(store, sc_pay::VIEWER_AURA_KEY).orbs
    };

    let desktop = read_slice::<DesktopSettings>(store, scd_settings::SLICE_KEY);
    let is_pinned = desktop
        .pinned_artists
        .iter()
        .any(|item| item.id == profile.user.urn);

    let blocked = read_slice::<Vec<BlockedArtist>>(store, BLOCKED_KEY);
    let is_blocked = blocked
        .iter()
        .any(|entry| entry.kind == BlockKind::User && entry.id == profile.user.urn);

    let description = non_empty(profile.user.description.as_deref());
    let description_parts = description
        .as_deref()
        .map(|text| parse_rich_text(text, 0.0))
        .unwrap_or_default();

    let location = [
        non_empty(profile.user.city.as_deref()),
        non_empty(profile.user.country_code.as_deref()),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>();
    let location = (!location.is_empty()).then(|| location.join(", "));

    let plan = non_empty(profile.plan.as_deref()).filter(|p| !p.eq_ignore_ascii_case("Free"));
    let full_name = non_empty(profile.full_name.as_deref()).filter(|f| f != &profile.user.username);

    let web_profiles = extra
        .web_profiles
        .unwrap_or_default()
        .into_iter()
        .filter(|w| !w.url.trim().is_empty())
        .map(|w| UserWebProfileItem {
            id: w.id.to_string(),
            service: w.service,
            title: if w.title.trim().is_empty() {
                w.url.clone()
            } else {
                w.title
            },
            url: w.url,
        })
        .collect();

    let presets = if is_own_profile && has_star {
        aura_presets()
    } else {
        Vec::new()
    };

    UserHeroView {
        urn: profile.user.urn.clone(),
        loaded: true,
        loading: false,
        fetching: false,
        error: None,
        error_kind: None,
        username: profile.user.username.clone(),
        full_name,
        description,
        description_parts,
        avatar_raw: non_empty(profile.user.avatar_url.as_deref()),
        banner_raw: non_empty(profile.user.banner_url.as_deref()),
        permalink_url: non_empty(profile.user.permalink_url.as_deref()),
        verified: profile.user.verified.unwrap_or(false),
        plan,
        created_at: non_empty(profile.created_at.as_deref()),
        location,
        is_own_profile,
        logged_in,
        has_star,
        star_tier,
        aura,
        glow,
        custom_hex,
        aura_presets: presets,
        is_pinned,
        is_blocked,
        followings_count: profile.user.followings_count,
        track_count: profile.user.track_count,
        likes_count: liked_tracks_count(&profile),
        web_profiles,
    }
}
