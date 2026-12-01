use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};

use crate::css_guard::{GuardCode, inspect_theme_css};
use crate::css_rewrite::strip_remote_css;

pub(crate) const ASSETS: [&str; 2] = ["a.webp", "f.woff2"];
pub(crate) const PNG_1X1: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==";

pub(crate) fn svg_uri(svg: &str) -> String {
    format!(
        "data:image/svg+xml,{}",
        utf8_percent_encode(svg, NON_ALPHANUMERIC)
    )
}

pub(crate) fn svg_base64(svg: &str) -> String {
    format!(
        "data:image/svg+xml;base64,{}",
        BASE64.encode(svg.as_bytes())
    )
}

pub(crate) fn codes(css: &str) -> Vec<GuardCode> {
    inspect_theme_css(css, &ASSETS)
        .errors
        .into_iter()
        .map(|e| e.code)
        .collect()
}

#[test]
fn bad_css_cases_inspect_and_strip() {
    let svg_in_url = format!(
        "a{{background:url(\"{}\")}}",
        svg_uri("<svg><image href=\"https://x.test/a.png\"/></svg>")
    );
    let cases: Vec<(&str, GuardCode, bool)> = vec![
        (
            r"a{background:\75 rl(https://x.test/a.png)}",
            GuardCode::Url,
            false,
        ),
        (
            r#"a{background:u\72 l("https://x.test/a.png")}"#,
            GuardCode::Url,
            false,
        ),
        (
            r#"@\69mport "https://x.test/a.css";"#,
            GuardCode::AtRule,
            false,
        ),
        (
            r#"a{background:url("https\3a //x.test/a.png")}"#,
            GuardCode::Url,
            false,
        ),
        (
            r#"a{background:url("\2f\2f x.test/a.png")}"#,
            GuardCode::Url,
            false,
        ),
        ("a{background:url(//x.test/a.png)}", GuardCode::Url, false),
        (
            "a{background:URL(HTTPS://x.test/a.png)}",
            GuardCode::Url,
            false,
        ),
        (
            r#"a{background:url("/\9/x.test/a.png")}"#,
            GuardCode::Url,
            false,
        ),
        (
            r#"a{background:url("/\a/x.test/a.png")}"#,
            GuardCode::Url,
            false,
        ),
        (
            r#"a{background:url("\1//x.test/a.png")}"#,
            GuardCode::Url,
            false,
        ),
        (
            "a{background:url(\"/\t/x.test/a.png\")}",
            GuardCode::Url,
            false,
        ),
        (
            r#"a{background:url("/\\x.test/a.png")}"#,
            GuardCode::Url,
            false,
        ),
        (
            "a{background:url(\" //x.test/a.png\")}",
            GuardCode::Url,
            false,
        ),
        (
            "a{background:image-set(\"https://x.test/a.png\" 1x)}",
            GuardCode::ImageSet,
            false,
        ),
        (
            "a{--u:\"https://x.test/a.png\";background:image-set(var(--u) 1x)}",
            GuardCode::ImageSet,
            false,
        ),
        (
            "a{background:image-set(url(assets/a.webp) type(\"https://x.test\") 1x)}",
            GuardCode::ImageSet,
            false,
        ),
        ("a{background:src(var(--u))}", GuardCode::Function, false),
        ("a{background:url(assets/../a.png)}", GuardCode::Url, true),
        (
            "a{background:url(\"assets/missing.webp\")}",
            GuardCode::AssetMissing,
            true,
        ),
        (
            "a{background:url(data:text/html,hi)}",
            GuardCode::DataUri,
            true,
        ),
        (&svg_in_url, GuardCode::DataUri, true),
        (
            "@font-face{font-family:f;src:url(https://x.test/f.woff2)}",
            GuardCode::Url,
            false,
        ),
        ("a{-webkit-app-region:drag}", GuardCode::Property, true),
        ("a{content:attr(data-x type(<url>))}", GuardCode::Attr, true),
        ("a{content:\"line\n\"}", GuardCode::Parse, true),
        ("a{color:red}/* open", GuardCode::Parse, true),
        ("a{color:red", GuardCode::Unbalanced, true),
    ];

    for (css, code, kept) in cases {
        let got = codes(css);
        assert!(
            got.contains(&code),
            "expected {code:?} for {css:?}, got {got:?}"
        );
        let out = strip_remote_css(css);
        if kept {
            assert_eq!(out.blocked, 0, "expected kept for {css:?}");
            assert_eq!(out.css, css);
        } else {
            assert!(
                out.blocked >= 1,
                "expected blocked for {css:?}, got {}",
                out.css
            );
        }
    }
}

#[test]
fn good_css_passes() {
    let good = [
        "a{background:image-set(url(assets/a.webp) type(\"image/webp\") 1x)}",
        r#".hover\:bg-white\/10:hover{content:"\2022"}"#,
        "@font-face{font-family:f;src:url(assets/f.woff2) format(\"woff2\")}",
        "a{filter:url(#glow)}",
    ];
    for css in good {
        let report = inspect_theme_css(css, &ASSETS);
        assert!(report.errors.is_empty(), "{css}: {:?}", report.errors);
        assert!(report.warnings.is_empty(), "{css}: {:?}", report.warnings);
    }
}

#[test]
fn nested_css_media_keyframes_and_font_face_pass() {
    let css = format!(
        "
@media (min-width: 900px) {{
  [data-ui=\"sidebar\"] {{
    background: url( assets/a.webp ) center / cover;
    & .item:hover {{ color: var(--color-accent); }}
  }}
}}
@supports (backdrop-filter: blur(1px)) {{ [data-ui=\"player\"] {{ backdrop-filter: blur(20px); }} }}
@keyframes drift {{ from {{ transform: translateY(0); }} to {{ transform: translateY(-4px); }} }}
@-webkit-keyframes drift {{ 50% {{ opacity: .5 }} }}
@layer theme {{ :root {{ --x: 1 }} }}
@font-face {{
  font-family: \"Theme Sans\";
  src: url(\"assets/f.woff2\") format(\"woff2\"), local(Arial);
  unicode-range: U+0000-00FF, U+0131;
}}
html[data-perf=\"light\"] [data-ui=\"app\"] {{ animation: none; }}
a {{ background: url( \"assets/a.webp\" ), url(assets/a.webp), url(\"#glow\"); }}
b {{ background-image: url(\"data:image/png;base64,{PNG_1X1}\"); }}
"
    );
    let report = inspect_theme_css(&css, &ASSETS);
    assert!(report.errors.is_empty(), "{:?}", report.errors);
    assert_eq!(report.assets, vec!["a.webp", "f.woff2"]);
}

#[test]
fn reports_line_and_column_and_every_error_code() {
    let css = "a { color: red; }\n\n  b {\n    background: url(https://x.test/a.png);\n    behavior: url(x.htc);\n  }\n";
    let report = inspect_theme_css(css, &[]);
    let tuples: Vec<_> = report
        .errors
        .iter()
        .map(|e| (e.code, e.line, e.column))
        .collect();
    assert_eq!(
        tuples,
        vec![
            (GuardCode::Url, 4, 17),
            (GuardCode::Property, 5, 5),
            (GuardCode::Url, 5, 15),
        ]
    );

    assert!(codes("a{color:red}\u{0001}").contains(&GuardCode::Control));
    assert!(codes("@import url(assets/a.webp);").contains(&GuardCode::AtRule));
    assert!(codes("@namespace svg \"x\";").contains(&GuardCode::AtRule));
    assert!(codes("a{b:c)}").contains(&GuardCode::Unbalanced));
    assert!(codes("a{b:(c]}").contains(&GuardCode::Unbalanced));
    assert!(codes("a{b:image(x)}").contains(&GuardCode::Function));
    assert!(codes("a{b:-moz-element(#x)}").contains(&GuardCode::Function));
    assert!(codes("a{b:expression(1)}").contains(&GuardCode::Function));
    assert!(codes("a{b:cross-fade(url(assets/a.webp), env(x))}").contains(&GuardCode::ImageSet));
    assert!(codes("a{b:-webkit-image-set(attr(x) 1x)}").contains(&GuardCode::ImageSet));
    assert!(codes("a{b:image-set(foo(type(\"image/png\")) 1x)}").contains(&GuardCode::ImageSet));
    assert!(codes("a{b:attr(x px)}").contains(&GuardCode::Attr));
    assert!(codes("a{b:attr(x, \"y\")}").is_empty());
    assert!(codes("a{BEHAVIOR : url(#x)}").contains(&GuardCode::Property));
    assert!(codes(r"a{-webkit-app-\72 egion/**/:drag}").contains(&GuardCode::Property));
    assert!(codes("a{b:url(\"a\" \"b\")}").contains(&GuardCode::Url));
    assert!(codes("a{b:url(x y)}").contains(&GuardCode::Parse));
    assert!(codes("a{b:url(x\"y)}").contains(&GuardCode::Parse));
    assert!(codes("a{b:c}\\").contains(&GuardCode::Parse));
    assert!(codes("a{b:c}\\\n").contains(&GuardCode::Parse));
    assert!(codes("a{b:url(data:image/png;base64,AAAA").contains(&GuardCode::Parse));
    assert!(
        codes(&format!(
            "a{{b:url(data:image/png;base64,{})}}",
            "A".repeat(70_000)
        ))
        .contains(&GuardCode::DataUri)
    );
    assert!(codes("a{b:url(\"data:image/svg+xml;base64,%%%\")}").contains(&GuardCode::DataUri));
    assert!(
        codes(&format!(
            "a{{b:url({})}}/*{}*/",
            "x".repeat(10),
            "x".repeat(300_000)
        ))
        .contains(&GuardCode::Size)
    );
    assert!(codes("a{b:url(#)}").contains(&GuardCode::Url));
    assert!(codes("a{b:url(ASSETS/a.webp)}").contains(&GuardCode::Url));
}
