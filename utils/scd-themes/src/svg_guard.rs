use std::collections::BTreeSet;
use std::sync::OnceLock;

use regex::Regex;

pub use crate::svg_scan::{
    decode_base64_loose, first_control, percent_decode_bytes, raster_problem,
};
use crate::svg_scan::{
    excerpt, scan_svg_entities, scan_svg_raster_data_uris, starts_with_ignore_ascii,
};

const SVG_NAMESPACES: [&str; 2] = ["http://www.w3.org/2000/svg", "http://www.w3.org/1999/xlink"];

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SvgReport {
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

struct SvgPatterns {
    comment: Regex,
    cdata: Regex,
    tag: Regex,
    element: Regex,
    declaration: Regex,
    handler: Regex,
    banned_attr: Regex,
    namespace: Regex,
    link: Regex,
    animated_link: Regex,
    import: Regex,
    url: Regex,
    function: Regex,
    encoding: Regex,
    nested: Regex,
    text: Regex,
}

fn patterns() -> &'static SvgPatterns {
    static PATTERNS: OnceLock<SvgPatterns> = OnceLock::new();
    PATTERNS.get_or_init(|| {
        let prefix = r#"(?:[^\s<>/="'&]*:)?"#;
        SvgPatterns {
            comment: Regex::new(r"(?s)<!--.*?(?:-->|$)").unwrap(),
            cdata: Regex::new(r"(?i)<!\[CDATA\[|\]\]>").unwrap(),
            tag: Regex::new(r"<[^<>]*>").unwrap(),
            element: Regex::new(&format!(
                r"(?i)<\s*{prefix}(script|foreignobject|iframe|object|embed|handler|listener)\b"
            ))
            .unwrap(),
            declaration: Regex::new(r"(?i)<!doctype|<!entity|<\?xml-stylesheet").unwrap(),
            handler: Regex::new(&format!(r#"(?i)[\s"'/]({prefix}on[a-z]+)\s*="#)).unwrap(),
            banned_attr: Regex::new(&format!(
                r#"(?i)[\s"'/]({prefix}(?:srcset|poster|base|http-equiv))\s*="#
            ))
            .unwrap(),
            namespace: Regex::new(
                r#"(?i)[\s"'/](xmlns(?::[^\s<>/="'&]*)?)\s*=\s*["']?([^"'\s<>]*)"#,
            )
            .unwrap(),
            link: Regex::new(&format!(
                r#"(?i)(?:^|[\s"'/])({prefix}(?:href|src))\s*=\s*["']?"#
            ))
            .unwrap(),
            animated_link: Regex::new(&format!(
                r#"(?i)attributename\s*=\s*["']?\s*{prefix}(?:href|src)\b"#
            ))
            .unwrap(),
            import: Regex::new(r"(?i)@import").unwrap(),
            url: Regex::new(r#"(?i)url\(\s*["']?"#).unwrap(),
            function: Regex::new(r"(?i)\b(image-set|image|src|element|paint|cross-fade)\s*\(")
                .unwrap(),
            encoding: Regex::new(r#"(?i)\bencoding\s*=\s*["']?([\w.:-]*)"#).unwrap(),
            nested: Regex::new(r"(?i)data:image/svg").unwrap(),
            text: Regex::new(&format!(r"(?i)<\s*{prefix}text\b")).unwrap(),
        }
    })
}

pub fn inspect_svg(text: &str) -> SvgReport {
    let p = patterns();
    let mut errors = BTreeSet::new();
    let mut warnings = BTreeSet::new();

    let no_comments = p.comment.replace_all(text, "");
    let no_cdata = p.cdata.replace_all(&no_comments, "");
    let flat = p.tag.replace_all(&no_cdata, "");

    if first_control(text).is_some() {
        errors.insert("control character".to_owned());
    }
    for cap in p.element.captures_iter(text) {
        errors.insert(format!("<{}> is not allowed", &cap[1]));
    }
    for hit in p.declaration.find_iter(text) {
        errors.insert(format!("{} is not allowed", hit.as_str()));
    }
    scan_svg_entities(text, &mut errors);
    if text.contains('\\') {
        errors.insert("backslash".to_owned());
    }
    for cap in p.handler.captures_iter(text) {
        errors.insert(format!("{} handler", &cap[1]));
    }
    for cap in p.banned_attr.captures_iter(text) {
        errors.insert(format!("{} is not allowed", &cap[1]));
    }
    for cap in p.namespace.captures_iter(text) {
        if !SVG_NAMESPACES.contains(&&cap[2]) {
            errors.insert(format!("namespace {}", excerpt(&cap[2], 0)));
        }
    }
    for cap in p.link.captures_iter(text) {
        let full = cap.get(0).unwrap();
        let target = excerpt(text, full.end());
        if !is_safe_svg_target(&target) {
            errors.insert(format!("external link {} {target}", &cap[1]));
        }
    }
    for hit in p.animated_link.find_iter(text) {
        errors.insert(format!("animated link {}", hit.as_str()));
    }
    for cap in p.encoding.captures_iter(text) {
        if !cap[1].eq_ignore_ascii_case("utf-8") {
            errors.insert(format!("encoding {}", &cap[1]));
        }
    }
    if p.nested.is_match(text) {
        errors.insert("nested svg".to_owned());
    }
    scan_svg_raster_data_uris(text, &mut errors);

    for source in [text, flat.as_ref()] {
        if p.import.is_match(source) {
            errors.insert("@import".to_owned());
        }
        for hit in p.url.find_iter(source) {
            let target = excerpt(source, hit.end());
            if !is_safe_svg_target(&target) {
                errors.insert(format!("external link url {target}"));
            }
        }
        for cap in p.function.captures_iter(source) {
            errors.insert(format!("{}() is not allowed", &cap[1]));
        }
    }
    if p.text.is_match(text) {
        warnings.insert("text element".to_owned());
    }

    SvgReport {
        errors: errors.into_iter().collect(),
        warnings: warnings.into_iter().collect(),
    }
}

fn is_safe_svg_target(target: &str) -> bool {
    target.starts_with('#') || starts_with_ignore_ascii(target, "data:image/")
}
