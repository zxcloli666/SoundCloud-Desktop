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
        v["albumsCount"] == 3400
            && v["canPlayWave"] == true
            && v["nodes"]
                .as_array()
                .is_some_and(|n| n.len() >= 8 && n.iter().any(|x| x["inTaste"] == true))
    })
    .await;
    assert_eq!(atlas["artistsCount"], 1200);
    let nodes = atlas["nodes"].as_array().unwrap();
    let amb = nodes.iter().find(|n| n["key"] == "ambient").unwrap();
    let house = nodes.iter().find(|n| n["key"] == "house").unwrap();
    let tech = nodes.iter().find(|n| n["key"] == "techno").unwrap();
    assert_eq!(amb["inTaste"], true);
    assert_eq!(tech["inTaste"], false);
    assert!(amb["y"].as_f64().unwrap() < tech["y"].as_f64().unwrap());
    assert!(amb["x"].as_f64().unwrap() < tech["x"].as_f64().unwrap());
    assert!(amb["sizePx"].as_u64().unwrap() >= 52);
    assert!(amb["sizePx"].as_u64().unwrap() > house["sizePx"].as_u64().unwrap());
    assert!(house["sizePx"].as_u64().unwrap() > tech["sizePx"].as_u64().unwrap());
    assert_eq!(tech["sizePx"].as_u64().unwrap(), 22);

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
    assert_eq!(narrow["activeGenre"], atlas["activeGenre"]);
    fixture
        .rpc(
            &cookie,
            "ui.discover_set_atlas_box",
            json!({ "width": 556, "height": 268 }),
        )
        .await;

    let terr = wait_slice(&fixture, "territory", UI_DISCOVER_TERRITORY_KEY, |v| {
        v["genreKey"] == "ambient" && v["items"].as_array().is_some_and(|a| a.len() == 4)
    })
    .await;
    assert_eq!(terr["inTaste"], true);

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
        v["genreKey"] == "techno" && v["items"].as_array().is_some_and(|a| !a.is_empty())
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
    assert_eq!(stations["activeTab"], "freshDrops");

    fixture
        .rpc(
            &cookie,
            "ui.discover_set_station_tab",
            json!({ "tab": "spotlight" }),
        )
        .await;
    let spot = wait_slice(&fixture, "spotlight", UI_DISCOVER_STATIONS_KEY, |v| {
        v["activeTab"] == "spotlight" && v["spotlight"].as_array().is_some_and(|a| a.len() == 2)
    })
    .await;
    assert_eq!(spot["spotlight"][1]["artist"]["star"], true);
    assert!(spot["spotlight"][1]["artist"]["auraOrbs"].is_array());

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
        v["albumMode"] == "feed"
            && v["feed"]["today"]["items"]
                .as_array()
                .is_some_and(|a| !a.is_empty())
    })
    .await;
    assert_eq!(album_feed["feed"]["personalized"], true);
    assert_eq!(album_feed["feed"]["today"]["items"][0]["id"], "al-1");
    assert_eq!(
        album_feed["feed"]["today"]["items"][0]["releaseDate"],
        "2026-12-14"
    );
    assert_eq!(album_feed["feed"]["week"]["items"][0]["id"], "al-2");
    assert_eq!(album_feed["feed"]["forYou"]["items"][0]["id"], "al-3");

    fixture
        .rpc(
            &cookie,
            "ui.discover_set_album_mode",
            json!({ "mode": "catalog" }),
        )
        .await;
    let album_cat = wait_slice(&fixture, "album catalog", UI_DISCOVER_CATALOG_KEY, |v| {
        v["albumMode"] == "catalog" && v["yearBuckets"].as_array().is_some_and(|a| !a.is_empty())
    })
    .await;
    assert_eq!(album_cat["yearBuckets"][0]["year"], 2026);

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
        v["albumMode"] == "feed" && v["query"] == ""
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
        v["artistSort"] == "taste" && v["artists"].as_array().is_some_and(|a| !a.is_empty())
    })
    .await;
    assert_eq!(catalog["artists"][0]["name"], "Vespera");

    let charts = wait_slice(&fixture, "charts", UI_DISCOVER_CHARTS_KEY, |v| {
        v["items"].as_array().is_some_and(|a| a.len() == 2)
    })
    .await;
    assert_eq!(charts["computedAt"], "2026-12-21T00:00:00Z");
    assert_eq!(charts["items"][0]["rank"], 1);
    assert_eq!(charts["items"][0]["prevRank"], 3);
    assert_eq!(charts["items"][0]["rankDelta"], 2);
    assert_eq!(charts["items"][0]["isNew"], false);
    assert_eq!(charts["items"][0]["uniqueListeners"], 142);
    assert_eq!(charts["items"][0]["cappedPlays"], 510);
    assert_eq!(charts["items"][1]["rank"], 2);
    assert_eq!(charts["items"][1]["prevRank"], Value::Null);
    assert_eq!(charts["items"][1]["isNew"], true);
    assert_eq!(charts["items"][1]["uniqueListeners"], 87);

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
