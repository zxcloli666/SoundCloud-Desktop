use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use axum::http::HeaderMap;
use serde::Deserialize;

use crate::auth;
use crate::state::Shared;
use crate::ui::boot_routes::collect_keys;

#[derive(Deserialize)]
struct ManifestChunk {
    file: String,
    #[serde(default)]
    css: Vec<String>,
    #[serde(default)]
    imports: Vec<String>,
}

pub fn enhance_html(
    shared: &Shared,
    headers: &HeaderMap,
    request_path: &str,
    html_file: &str,
    raw_html: &str,
    manifest_bytes: Option<&[u8]>,
) -> (String, Option<String>, bool) {
    let Some((scope, set_cookie)) = auth::authenticate_html(shared, headers) else {
        return (raw_html.to_owned(), None, false);
    };

    let is_main = html_file == "index.html";
    let route = resolve_route(shared, request_path);
    let keys = collect_keys(is_main, &route);
    let snapshot = shared.app.feed(scope).subscribe(keys);
    let boot_json = serde_json::to_string(&snapshot)
        .map(|s| escape_script_json(&s))
        .unwrap_or_default();

    let mut head_inject = String::new();
    if let Some(bytes) = manifest_bytes {
        let lang = current_lang(shared);
        let logged_out = is_logged_out(shared);
        append_preloads(&mut head_inject, bytes, is_main, &route, &lang, logged_out);
    }
    if !boot_json.is_empty() {
        head_inject.push_str("<script id=\"scd-boot\" type=\"application/json\">");
        head_inject.push_str(&boot_json);
        head_inject.push_str("</script>");
    }

    let mut html = if is_main {
        if let Some(bg) = current_bg_hex(shared) {
            raw_html.replacen("<html ", &format!("<html style=\"background:{bg}\" "), 1)
        } else {
            raw_html.to_owned()
        }
    } else {
        raw_html.to_owned()
    };

    if !head_inject.is_empty()
        && let Some(pos) = html.find("</head>")
    {
        html.insert_str(pos, &head_inject);
    }
    (html, set_cookie, true)
}

fn resolve_route(shared: &Shared, request_path: &str) -> String {
    let clean = request_path.trim().trim_end_matches('/');
    if !clean.is_empty() && clean != "/" && clean != "/index.html" {
        return clean.to_owned();
    }
    if let Some(saved) = shared
        .app
        .store()
        .get("ui.route")
        .and_then(|s| s.value.get("pathname")?.as_str().map(str::to_owned))
    {
        let trimmed = saved.trim().trim_end_matches('/');
        if !trimmed.is_empty() && trimmed != "/" {
            return trimmed.to_owned();
        }
    }
    let startup = shared
        .app
        .store()
        .get("settings.desktop")
        .and_then(|s| s.value.get("startupPage")?.as_str().map(str::to_owned));
    match startup.as_deref() {
        Some("search") => "/search".to_owned(),
        Some("library") => "/library".to_owned(),
        Some("settings") => "/settings".to_owned(),
        _ => "/home".to_owned(),
    }
}

fn current_lang(shared: &Shared) -> String {
    shared
        .app
        .store()
        .get("settings.core")
        .and_then(|s| s.value.get("language")?.as_str().map(str::to_owned))
        .filter(|lang| {
            matches!(
                lang.as_str(),
                "en" | "ru" | "tr" | "ko" | "pt" | "es" | "fr"
            )
        })
        .unwrap_or_else(|| "en".to_owned())
}

fn is_logged_out(shared: &Shared) -> bool {
    let logged_in = shared
        .app
        .store()
        .get("auth.session")
        .and_then(|s| s.value.get("loggedIn")?.as_bool());
    let bypass = shared
        .app
        .store()
        .get("api.hosts")
        .and_then(|s| s.value.get("offlineBypass")?.as_bool())
        .unwrap_or(false);
    matches!(logged_in, Some(false)) && !bypass
}

fn current_bg_hex(shared: &Shared) -> Option<String> {
    let raw = shared
        .app
        .store()
        .get("themes.look")
        .and_then(|s| s.value.get("bg")?.as_str().map(str::to_owned))?;
    let hex = raw.trim();
    if hex.len() == 7
        && hex.starts_with('#')
        && hex.as_bytes()[1..].iter().all(u8::is_ascii_hexdigit)
    {
        Some(hex.to_owned())
    } else {
        None
    }
}

fn parse_manifest(bytes: &[u8]) -> &'static HashMap<String, ManifestChunk> {
    static CACHE: OnceLock<HashMap<String, ManifestChunk>> = OnceLock::new();
    CACHE.get_or_init(|| serde_json::from_slice(bytes).unwrap_or_default())
}

fn append_preloads(
    out: &mut String,
    manifest_bytes: &[u8],
    is_main: bool,
    route: &str,
    lang: &str,
    logged_out: bool,
) {
    let manifest = parse_manifest(manifest_bytes);
    let mut seen_keys = HashSet::new();
    seen_keys.insert("index.html".to_owned());
    seen_keys.insert("tray.html".to_owned());
    seen_keys.insert("tray-menu.html".to_owned());
    if let Some(entry) = manifest.get(if is_main { "index.html" } else { "tray.html" }) {
        for imp in &entry.imports {
            seen_keys.insert(imp.clone());
        }
    }

    let mut js_files = Vec::new();
    let mut css_files = Vec::new();
    let mut seen_js = HashSet::new();
    let mut seen_css = HashSet::new();

    let lang_key = format!("src/i18n/lang/{lang}.ts");
    collect_chunk(
        manifest,
        &lang_key,
        &mut seen_keys,
        &mut seen_js,
        &mut seen_css,
        &mut js_files,
        &mut css_files,
    );

    if is_main {
        let route_key = if logged_out {
            find_key_prefix(manifest, "_LoginPage-")
        } else {
            route_manifest_key(manifest, route)
        };
        if let Some(key) = route_key {
            collect_chunk(
                manifest,
                &key,
                &mut seen_keys,
                &mut seen_js,
                &mut seen_css,
                &mut js_files,
                &mut css_files,
            );
        }
    }

    for js in js_files {
        out.push_str("<link rel=\"modulepreload\" crossorigin href=\"/");
        out.push_str(&js);
        out.push_str("\">");
    }
    for css in css_files {
        out.push_str("<link rel=\"stylesheet\" crossorigin href=\"/");
        out.push_str(&css);
        out.push_str("\">");
    }
}

fn collect_chunk(
    manifest: &HashMap<String, ManifestChunk>,
    key: &str,
    seen_keys: &mut HashSet<String>,
    seen_js: &mut HashSet<String>,
    seen_css: &mut HashSet<String>,
    js_files: &mut Vec<String>,
    css_files: &mut Vec<String>,
) {
    if !seen_keys.insert(key.to_owned()) {
        return;
    }
    let Some(chunk) = manifest.get(key) else {
        return;
    };
    if chunk.file.ends_with(".js") && seen_js.insert(chunk.file.clone()) {
        js_files.push(chunk.file.clone());
    }
    for css in &chunk.css {
        if seen_css.insert(css.clone()) {
            css_files.push(css.clone());
        }
    }
    for imp in &chunk.imports {
        collect_chunk(
            manifest, imp, seen_keys, seen_js, seen_css, js_files, css_files,
        );
    }
}

fn route_manifest_key(manifest: &HashMap<String, ManifestChunk>, route: &str) -> Option<String> {
    let trimmed = route.trim_start_matches('/');
    let mut parts = trimmed.split('/');
    let head = parts.next().unwrap_or("");
    let second = parts.next().unwrap_or("");
    let exact = match head {
        "home" => Some("src/home/index.ts"),
        "discover" => Some("src/discover/index.ts"),
        "recap" => Some("src/recap/index.ts"),
        "search" => Some("src/search/index.ts"),
        "library" if !second.is_empty() => Some("src/library/LibraryCollectionPage.tsx"),
        "library" => Some("src/library/LibraryPage.tsx"),
        "offline" => Some("src/offline/OfflinePage.tsx"),
        "playlist" => Some("src/playlist/index.ts"),
        "album" => Some("src/album/index.ts"),
        "track" => Some("src/track/index.ts"),
        "artist" => Some("src/people/ArtistPage.tsx"),
        "user" => Some("src/people/UserPage.tsx"),
        "chats" => Some("src/chat/ChatsPage.tsx"),
        "star" => Some("src/star/StarPage.tsx"),
        _ => None,
    };
    if let Some(key) = exact {
        return manifest.contains_key(key).then(|| key.to_owned());
    }
    match head {
        "settings" => find_key_prefix(manifest, "_settings-"),
        "moments" => find_key_prefix(manifest, "_moments-"),
        _ => None,
    }
}

fn find_key_prefix(manifest: &HashMap<String, ManifestChunk>, prefix: &str) -> Option<String> {
    manifest
        .keys()
        .find(|key| key.starts_with(prefix) && key.ends_with(".js"))
        .cloned()
}

fn escape_script_json(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len() + 16);
    for ch in raw.chars() {
        match ch {
            '<' => out.push_str("\\u003c"),
            '>' => out.push_str("\\u003e"),
            '&' => out.push_str("\\u0026"),
            '\u{2028}' => out.push_str("\\u2028"),
            '\u{2029}' => out.push_str("\\u2029"),
            _ => out.push(ch),
        }
    }
    out
}
