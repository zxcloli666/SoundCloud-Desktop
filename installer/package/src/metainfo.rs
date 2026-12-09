use std::fs;
use std::path::{Path, PathBuf};

use crate::{BUNDLE_ID, repo_root, strip_v_prefix};

pub const SOURCE_METAINFO_REL: &str = "installer/linux/com.soundcloud.desktop.metainfo.xml";
pub const SCREENSHOT_NAMES: &[&str] = &[
    "screenshot-home.png",
    "screenshot-search.png",
    "screenshot-library.png",
    "screenshot-settings.png",
];

pub fn render_metainfo(
    template: &str,
    version: &str,
    tag: Option<&str>,
    app_id: Option<&str>,
    desktop_id: Option<&str>,
) -> Result<String, String> {
    let clean_ver = strip_v_prefix(version);
    let release_tag = tag.unwrap_or(clean_ver);
    let template = template.replace("\r\n", "\n");
    let mut xml = rewrite_screenshot_tag(&template, release_tag);
    if let Some(id) = app_id
        && id != BUNDLE_ID
    {
        let from = format!("<id>{BUNDLE_ID}</id>");
        let to = format!("<id>{id}</id>");
        if !xml.contains(&from) {
            return Err(format!("metainfo template missing {from}"));
        }
        xml = xml.replacen(&from, &to, 1);
    }
    if let Some(desktop) = desktop_id {
        let from = "<launchable type=\"desktop-id\">soundcloud-desktop.desktop</launchable>";
        let to = format!("<launchable type=\"desktop-id\">{desktop}</launchable>");
        if !xml.contains(from) {
            return Err("metainfo template missing launchable desktop-id".to_owned());
        }
        xml = xml.replacen(from, &to, 1);
    }
    ensure_release_entry(&xml, clean_ver)
}

pub fn write_metainfo(
    out_path: &Path,
    version: &str,
    tag: Option<&str>,
    app_id: Option<&str>,
    desktop_id: Option<&str>,
) -> Result<(), String> {
    let template_path = repo_root().join(SOURCE_METAINFO_REL);
    let template = fs::read_to_string(&template_path)
        .map_err(|e| format!("read {}: {e}", template_path.display()))?;
    let rendered = render_metainfo(&template, version, tag, app_id, desktop_id)?;
    if let Some(parent) = out_path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("mkdir {}: {e}", parent.display()))?;
    }
    fs::write(out_path, rendered).map_err(|e| format!("write {}: {e}", out_path.display()))
}

pub fn screenshot_paths() -> Vec<PathBuf> {
    let dir = repo_root()
        .join("installer")
        .join("linux")
        .join("screenshots");
    SCREENSHOT_NAMES.iter().map(|name| dir.join(name)).collect()
}

fn rewrite_screenshot_tag(template: &str, tag: &str) -> String {
    let prefix = "https://github.com/zxcloli666/SoundCloud-Desktop/releases/download/";
    let mut out = String::with_capacity(template.len() + 32);
    let mut rest = template;
    while let Some(pos) = rest.find(prefix) {
        out.push_str(&rest[..pos + prefix.len()]);
        let after = &rest[pos + prefix.len()..];
        if let Some(slash) = after.find('/') {
            let tail = &after[slash + 1..];
            if SCREENSHOT_NAMES.iter().any(|name| tail.starts_with(name)) {
                out.push_str(tag);
                out.push('/');
                rest = tail;
                continue;
            }
        }
        rest = after;
    }
    out.push_str(rest);
    out
}

fn ensure_release_entry(xml: &str, version: &str) -> Result<String, String> {
    let needle = format!("version=\"{version}\"");
    if xml.contains(&needle) {
        return Ok(xml.to_owned());
    }
    let anchor = "<releases>\n";
    if let Some(pos) = xml.find(anchor) {
        let insert_at = pos + anchor.len();
        let date = crate::utc_date_ymd();
        let entry = format!("    <release version=\"{version}\" date=\"{date}\"/>\n");
        let mut out = String::with_capacity(xml.len() + entry.len());
        out.push_str(&xml[..insert_at]);
        out.push_str(&entry);
        out.push_str(&xml[insert_at..]);
        return Ok(out);
    }
    Err("metainfo template missing <releases>".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FLATPAK_APP_ID;

    #[test]
    fn rewrites_flatpak_id_desktop_and_screenshot_urls() {
        let template = fs::read_to_string(repo_root().join(SOURCE_METAINFO_REL)).unwrap();
        let rendered = render_metainfo(
            &template,
            "9.2.0",
            None,
            Some(FLATPAK_APP_ID),
            Some("io.github.zxcloli666.SoundcloudDesktop.desktop"),
        )
        .unwrap();
        assert!(rendered.contains(&format!("<id>{FLATPAK_APP_ID}</id>")));
        assert!(rendered.contains(
            "<launchable type=\"desktop-id\">io.github.zxcloli666.SoundcloudDesktop.desktop</launchable>"
        ));
        for shot in SCREENSHOT_NAMES {
            let expected = format!(
                "https://github.com/zxcloli666/SoundCloud-Desktop/releases/download/9.2.0/{shot}"
            );
            assert!(rendered.contains(&expected), "missing {expected}");
        }
        assert!(rendered.contains("version=\"9.2.0\""));
    }

    #[test]
    fn a_crlf_template_gets_the_release_entry_and_lf_endings() {
        let template = fs::read_to_string(repo_root().join(SOURCE_METAINFO_REL))
            .unwrap()
            .replace("\r\n", "\n")
            .replace('\n', "\r\n");
        let rendered = render_metainfo(&template, "9.2.1", None, None, None).unwrap();
        assert!(rendered.contains("<release version=\"9.2.1\""));
        assert!(!rendered.contains('\r'));
    }

    #[test]
    fn a_template_without_releases_is_refused() {
        let err = render_metainfo("<component></component>", "9.2.1", None, None, None);
        assert_eq!(err.unwrap_err(), "metainfo template missing <releases>");
    }
}
