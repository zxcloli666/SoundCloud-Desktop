use crate::common;
use crate::ui_discover_support;

use common::eventually;
use sc_api::testing::{Server, endpoints};
use scd_host::{
    UI_DISCOVER_ATLAS_KEY, UI_DISCOVER_CATALOG_KEY, UI_DISCOVER_CHARTS_KEY,
    UI_DISCOVER_FEATURED_KEY, UI_DISCOVER_STATIONS_KEY, UI_DISCOVER_TERRITORY_KEY,
};
use serde_json::{Value, json};
use ui_discover_support::discover_answer;

async fn wait_slice(
    fixture: &common::Fixture,
    label: &str,
    key: &'static str,
    pred: impl Fn(&Value) -> bool + Copy,
) -> Value {
    eventually(label, || {
        let store = fixture.host.app().store().clone();
        async move { store.get(key).is_some_and(|v| pred(&v.value)) }
    })
    .await;
    (*fixture.host.app().store().get(key).unwrap().value).clone()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn discover_sound_atlas_stations_spotlight_and_play_rules() {
    let api = Server::start(discover_answer).await;
    let closed = Server::closed().await;
    let api_base = api.base.clone();
    let fixture = common::start_custom(common::legacy_files, move |setup| {
        setup.api = endpoints(&api_base, &api_base, &closed);
        setup.bases = common::bases(&api_base);
    })
    .await;
    let cookie = fixture.login().await;

    wait_slice(&fixture, "auth", sc_auth::SLICE_KEY, |v| {
        v["validated"] == true
    })
    .await;
    fixture
        .rpc(&cookie, "ui.discover_mount", json!({ "mounted": true }))
        .await;

    let atlas = wait_slice(&fixture, "atlas", UI_DISCOVER_ATLAS_KEY, |v| {
        v["albums_count"] == 3400
            && v["can_play_wave"] == true
            && v["nodes"]
                .as_array()
                .is_some_and(|n| n.len() >= 8 && n.iter().any(|x| x["in_taste"] == true))
    })
    .await;
    assert_eq!(atlas["artists_count"], 1200);
    let nodes = atlas["nodes"].as_array().unwrap();
    let amb = nodes.iter().find(|n| n["key"] == "ambient").unwrap();
    let house = nodes.iter().find(|n| n["key"] == "house").unwrap();
    let tech = nodes.iter().find(|n| n["key"] == "techno").unwrap();
    assert_eq!(amb["in_taste"], true);
    assert_eq!(tech["in_taste"], false);
    assert!(amb["y"].as_f64().unwrap() < tech["y"].as_f64().unwrap());
    assert!(amb["x"].as_f64().unwrap() < tech["x"].as_f64().unwrap());
    assert!(amb["size_px"].as_u64().unwrap() >= 52);
    assert!(amb["size_px"].as_u64().unwrap() > house["size_px"].as_u64().unwrap());
    assert!(house["size_px"].as_u64().unwrap() > tech["size_px"].as_u64().unwrap());
    assert_eq!(tech["size_px"].as_u64().unwrap(), 22);

    fixture
        .rpc(
            &cookie,
            "ui.discover_set_atlas_box",
            json!({ "width": 316, "height": 268 }),
        )
        .await;
    let narrow = wait_slice(&fixture, "narrow atlas", UI_DISCOVER_ATLAS_KEY, |v| {
        v["nodes"] != atlas["nodes"]
    })
    .await;
    assert_eq!(narrow["nodes"].as_array().unwrap().len(), nodes.len());
    assert_eq!(narrow["active_genre"], atlas["active_genre"]);
    fixture
        .rpc(
            &cookie,
            "ui.discover_set_atlas_box",
            json!({ "width": 556, "height": 268 }),
        )
        .await;

    let terr = wait_slice(&fixture, "territory", UI_DISCOVER_TERRITORY_KEY, |v| {
        v["genre_key"] == "ambient" && v["items"].as_array().is_some_and(|a| a.len() == 4)
    })
    .await;
    assert_eq!(terr["in_taste"], true);

    let atlas_ver_before_play = fixture
        .host
        .app()
        .store()
        .get(UI_DISCOVER_ATLAS_KEY)
        .unwrap()
        .version;

    assert_eq!(
        fixture
            .rpc(&cookie, "ui.discover_play_territory", json!({}))
            .await,
        true
    );
    let q_amb = (*fixture
        .host
        .app()
        .store()
        .get("player.queue")
        .unwrap()
        .value)
        .clone();
    assert_eq!(
        q_amb["tracks"],
        json!([
            "soundcloud:tracks:301",
            "soundcloud:tracks:302",
            "soundcloud:tracks:303",
            "soundcloud:tracks:304",
            "soundcloud:tracks:305"
        ])
    );
    assert_eq!(
        fixture
            .host
            .app()
            .store()
            .get(UI_DISCOVER_ATLAS_KEY)
            .unwrap()
            .version,
        atlas_ver_before_play
    );

    fixture
        .rpc(
            &cookie,
            "ui.discover_select_genre",
            json!({ "genre": "techno" }),
        )
        .await;
    wait_slice(&fixture, "vibe territory", UI_DISCOVER_TERRITORY_KEY, |v| {
        v["genre_key"] == "techno" && v["items"].as_array().is_some_and(|a| !a.is_empty())
    })
    .await;
    assert_eq!(
        fixture
            .rpc(
                &cookie,
                "ui.discover_play_territory",
                json!({ "urn": "soundcloud:tracks:603" })
            )
            .await,
        true
    );
    let q_vibe = (*fixture
        .host
        .app()
        .store()
        .get("player.queue")
        .unwrap()
        .value)
        .clone();
    assert_eq!(
        q_vibe["tracks"],
        json!([
            "soundcloud:tracks:601",
            "soundcloud:tracks:602",
            "soundcloud:tracks:603"
        ])
    );

    let featured = wait_slice(&fixture, "featured", UI_DISCOVER_FEATURED_KEY, |v| {
        v["item"]["urn"] == "soundcloud:tracks:101"
    })
    .await;
    assert_eq!(featured["item"]["kind"], "track");

    let stations = wait_slice(&fixture, "stations", UI_DISCOVER_STATIONS_KEY, |v| {
        v["tracks"].as_array().is_some_and(|a| a.len() == 2)
    })
    .await;
    assert_eq!(stations["active_tab"], "fresh_drops");

    fixture
        .rpc(
            &cookie,
            "ui.discover_set_station_tab",
            json!({ "tab": "spotlight" }),
        )
        .await;
    let spot = wait_slice(&fixture, "spotlight", UI_DISCOVER_STATIONS_KEY, |v| {
        v["active_tab"] == "spotlight" && v["spotlight"].as_array().is_some_and(|a| a.len() == 2)
    })
    .await;
    assert_eq!(spot["spotlight"][1]["artist"]["star"], true);
    assert!(spot["spotlight"][1]["artist"]["aura_orbs"].is_array());

    assert_eq!(
        fixture
            .rpc(
                &cookie,
                "ui.discover_play_station_item",
                json!({ "tab": "spotlight", "id": "al-1" })
            )
            .await,
        true
    );
    let q_alb = (*fixture
        .host
        .app()
        .store()
        .get("player.queue")
        .unwrap()
        .value)
        .clone();
    assert_eq!(
        q_alb["tracks"],
        json!([
            "soundcloud:tracks:701",
            "soundcloud:tracks:702",
            "soundcloud:tracks:703"
        ])
    );

    assert_eq!(
        fixture
            .rpc(
                &cookie,
                "ui.discover_play_station_item",
                json!({ "tab": "spotlight", "id": "ar-2" })
            )
            .await,
        true
    );
    let q_ar = (*fixture
        .host
        .app()
        .store()
        .get("player.queue")
        .unwrap()
        .value)
        .clone();
    assert_eq!(
        q_ar["tracks"],
        json!(["soundcloud:tracks:801", "soundcloud:tracks:802"])
    );

    assert_eq!(
        fixture
            .rpc(&cookie, "ui.discover_play_wave", json!(null))
            .await,
        true
    );
    let q_wave = (*fixture
        .host
        .app()
        .store()
        .get("player.queue")
        .unwrap()
        .value)
        .clone();
    assert_eq!(q_wave["context"]["kind"], "wave");

    let album_feed = wait_slice(&fixture, "album feed", UI_DISCOVER_CATALOG_KEY, |v| {
        v["album_mode"] == "feed"
            && v["feed"]["today"]["items"]
                .as_array()
                .is_some_and(|a| !a.is_empty())
    })
    .await;
    assert_eq!(album_feed["feed"]["personalized"], true);
    assert_eq!(album_feed["feed"]["today"]["items"][0]["id"], "al-1");
    assert_eq!(
        album_feed["feed"]["today"]["items"][0]["release_date"],
        "2026-12-14"
    );
    assert_eq!(album_feed["feed"]["week"]["items"][0]["id"], "al-2");
    assert_eq!(album_feed["feed"]["for_you"]["items"][0]["id"], "al-3");

    fixture
        .rpc(
            &cookie,
            "ui.discover_set_album_mode",
            json!({ "mode": "catalog" }),
        )
        .await;
    let album_cat = wait_slice(&fixture, "album catalog", UI_DISCOVER_CATALOG_KEY, |v| {
        v["album_mode"] == "catalog" && v["albums"].as_array().is_some_and(|a| !a.is_empty())
    })
    .await;
    assert_eq!(album_cat["albums"][0]["id"], "al-1");
    assert_eq!(album_cat["albums"][0]["release_year"], 2026);

    fixture
        .rpc(
            &cookie,
            "ui.discover_set_query",
            json!({ "query": "afterlight" }),
        )
        .await;
    fixture
        .rpc(
            &cookie,
            "ui.discover_set_album_mode",
            json!({ "mode": "feed" }),
        )
        .await;
    let back_to_feed = wait_slice(&fixture, "back to feed", UI_DISCOVER_CATALOG_KEY, |v| {
        v["album_mode"] == "feed" && v["query"] == ""
    })
    .await;
    assert_eq!(back_to_feed["feed"]["today"]["items"][0]["id"], "al-1");

    fixture
        .rpc(&cookie, "ui.discover_set_tab", json!({ "tab": "artists" }))
        .await;
    fixture
        .rpc(
            &cookie,
            "ui.discover_set_artist_sort",
            json!({ "sort": "taste" }),
        )
        .await;
    let catalog = wait_slice(&fixture, "artists", UI_DISCOVER_CATALOG_KEY, |v| {
        v["artist_sort"] == "taste" && v["artists"].as_array().is_some_and(|a| !a.is_empty())
    })
    .await;
    assert_eq!(catalog["artists"][0]["name"], "Vespera");

    let charts = wait_slice(&fixture, "charts", UI_DISCOVER_CHARTS_KEY, |v| {
        v["items"].as_array().is_some_and(|a| a.len() == 2)
    })
    .await;
    assert_eq!(charts["computed_at"], "2026-12-21T00:00:00Z");
    assert_eq!(charts["items"][0]["rank"], 1);
    assert_eq!(charts["items"][0]["prev_rank"], 3);
    assert_eq!(charts["items"][0]["rank_delta"], 2);
    assert_eq!(charts["items"][0]["is_new"], false);
    assert_eq!(charts["items"][0]["unique_listeners"], 142);
    assert_eq!(charts["items"][0]["capped_plays"], 510);
    assert_eq!(charts["items"][1]["rank"], 2);
    assert_eq!(charts["items"][1]["prev_rank"], Value::Null);
    assert_eq!(charts["items"][1]["is_new"], true);
    assert_eq!(charts["items"][1]["unique_listeners"], 87);

    let surprise = fixture
        .rpc(&cookie, "ui.discover_surprise", json!(null))
        .await;
    assert_eq!(surprise, "/artist/ar-2");

    fixture
        .rpc(&cookie, "ui.discover_mount", json!({ "mounted": false }))
        .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn discover_hidden_skips_slices_and_rebuilds_once_on_show() {
    ui_discover_support::assert_discover_hidden_gating().await;
}
