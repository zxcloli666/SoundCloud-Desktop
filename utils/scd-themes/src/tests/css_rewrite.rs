use crate::css_guard::{GuardCode, inspect_theme_css, normalize_url_value};
use crate::css_rewrite::{
    StripResult, resolve_custom_assets, rewrite_theme_asset_urls, strip_remote_css,
};
use crate::css_tokens::{TokenType, ascii_lower, tokenize};

const BASE: &str = "http://127.0.0.1:4321/css-assets/";

#[test]
fn content_text_warns_and_rewrite_and_strip_work() {
    assert!(
        inspect_theme_css("a::before{content:\"Now playing\"}", &[])
            .warnings
            .is_empty()
    );
    let long = inspect_theme_css(
        "a{color:red}\nb::before{content:\"Your subscription expired, \" \"click here to renew\"}",
        &[],
    );
    assert_eq!(
        long.warnings
            .iter()
            .map(|w| (w.code, w.line, w.column))
            .collect::<Vec<_>>(),
        vec![(GuardCode::ContentText, 2, 11)]
    );

    assert_eq!(
        normalize_url_value("\u{0001} //x\t.te\nst/\r "),
        "//x.test/"
    );
    assert_eq!(normalize_url_value("a b"), "a b");

    let css = "/* keep */ a{background:url(assets/a.webp) , url( \"assets/f.woff2\" ) ,url(#f),url(\"data:image/png;base64,AA\")}\r\nb{x:URL(  assets/a.webp  )}";
    let out =
        rewrite_theme_asset_urls(css, |name| format!("http://127.0.0.1:9/theme-files/{name}"));
    assert_eq!(
        out,
        "/* keep */ a{background:url(\"http://127.0.0.1:9/theme-files/a.webp\") , url(\"http://127.0.0.1:9/theme-files/f.woff2\") ,url(#f),url(\"data:image/png;base64,AA\")}\r\nb{x:url(\"http://127.0.0.1:9/theme-files/a.webp\")}"
    );
    assert_eq!(
        rewrite_theme_asset_urls("a{b:url(\"x\\\"y\")}", |_| "z".to_owned()),
        "a{b:url(\"x\\\"y\")}"
    );
    assert_eq!(
        rewrite_theme_asset_urls("a{b:url(assets/a.webp)}", |_| "a\"b\\c".to_owned()),
        "a{b:url(\"a\\\"b\\\\c\")}"
    );
}

#[test]
fn strip_remote_css_keeps_local_and_removes_remote() {
    let kept = [
        "a{background:url(data:image/png;base64,AAAA)}",
        "b{background:url(\"blob:http://tauri.localhost/1-2\")}",
        "c{background:url(asset://localhost/x.png)}",
        "d{background:url(\"https://asset.localhost/x.png\")}",
        "e{background:url(\"sc-assets/bg.webp\")}",
        "f{background:url(/assets/x.png)}",
        "g{filter:url(#f)}",
        "h{background:url()}",
        "i{background:url(\"\")}",
        "j{background:image-set(\"sc-assets/a.webp\" type(\"image/svg+xml\") 1x)}",
    ]
    .join("\n");
    assert_eq!(
        strip_remote_css(&kept),
        StripResult {
            css: kept,
            blocked: 0
        }
    );

    assert_eq!(
        strip_remote_css("a{}@import \"https://x.test/a.css\";b{}"),
        StripResult {
            css: "a{}/**/b{}".to_owned(),
            blocked: 1
        }
    );
    assert_eq!(
        strip_remote_css("@import url(https://x.test/a.css) supports(display: grid) screen;a{}"),
        StripResult {
            css: "/**/a{}".to_owned(),
            blocked: 1
        }
    );
    assert_eq!(
        strip_remote_css("a{@import \"x\"}b{}"),
        StripResult {
            css: "a{/**/}b{}".to_owned(),
            blocked: 1
        }
    );
    assert_eq!(
        strip_remote_css("u@import \"x\";rl(https://x.test/a.png)"),
        StripResult {
            css: "u/**/rl(https://x.test/a.png)".to_owned(),
            blocked: 1
        }
    );
    assert_eq!(
        strip_remote_css("a{b:url(https://x.test/a.png) url(sc-assets/a.png)}"),
        StripResult {
            css: "a{b:none url(sc-assets/a.png)}".to_owned(),
            blocked: 1
        }
    );
    assert_eq!(
        strip_remote_css("a{b:image-set(url(https://x.test/a.png) 1x, \"sc-assets/b.png\" 2x)}"),
        StripResult {
            css: "a{b:image-set(none 1x, \"sc-assets/b.png\" 2x)}".to_owned(),
            blocked: 1
        }
    );
    assert_eq!(
        strip_remote_css(
            "a{b:cross-fade(image-set(\"https://x.test/a.png\" 1x), url(sc-assets/b.png))}"
        ),
        StripResult {
            css: "a{b:cross-fade(none, url(sc-assets/b.png))}".to_owned(),
            blocked: 1
        }
    );
    assert_eq!(
        strip_remote_css("a{b:image(\"https://x.test/a.png\")}c{d:paint(x)}"),
        StripResult {
            css: "a{b:none}c{d:none}".to_owned(),
            blocked: 2
        }
    );
    assert_eq!(
        strip_remote_css("a{b:url(x\"y)}"),
        StripResult {
            css: "a{b:none}".to_owned(),
            blocked: 1
        }
    );
    assert_eq!(
        strip_remote_css("a{b:url(\"https://x.test/a.png\"").css,
        "a{b:none"
    );
    assert_eq!(
        strip_remote_css("a{b:u+1url(https://x.test/a.png)}").css,
        "a{b:u+1none}"
    );
}

#[test]
fn custom_css_bypasses_and_asset_rewrites() {
    let pipeline = |css: &str| resolve_custom_assets(&strip_remote_css(css).css, BASE);
    let live_urls = |css: &str| -> Vec<String> {
        let scan = tokenize(css);
        let mut found = Vec::new();
        for (i, token) in scan.tokens.iter().enumerate() {
            if token.kind == TokenType::AtKeyword && ascii_lower(&token.value) == "import" {
                found.push("@import".to_owned());
            }
            if token.kind == TokenType::Url {
                found.push(token.value.clone());
            }
            if token.kind == TokenType::Function && ascii_lower(&token.value) == "url" {
                let next = scan.tokens[i + 1..]
                    .iter()
                    .find(|t| t.kind != TokenType::Whitespace);
                found.push(match next {
                    Some(t) if t.kind == TokenType::String => t.value.clone(),
                    _ => "url(".to_owned(),
                });
            }
        }
        found
    };

    let bypasses = [
        "/* url(sc-assets/a*/) \na{content:\"*/ @import url(https://x.test/i.css); b{background:url(https://x.test/leak)} /*\"}",
        "a{content:\"url(assets/*x)\"}\nb{content:\"*/ c{background:url(https://x.test/leak)} d{content:\\\"x\"}",
        "/* url(\"sc-assets/a*/\") */ a{content:\"*/ b{background:url(https://x.test/leak)} /*\"}",
        "a{content:\"url(sc-assets/*)\"} b{content:\"*/ @import 'https://x.test/i.css'; /*\"}",
        "a{background:url(sc-assets/a\"b)} c{content:\"\\\"; d{background:url(https://x.test/leak)} e{content:\\\"\"}",
        "a{background:url('sc-assets/a\\'b')} c{content:\"'; d{background:url(https://x.test/leak)}\"}",
    ];
    for css in bypasses {
        let out = pipeline(css);
        let bad: Vec<_> = live_urls(&out)
            .into_iter()
            .filter(|v| v == "@import" || !v.starts_with(BASE))
            .collect();
        assert!(bad.is_empty(), "{css} -> {bad:?}");
    }

    let css = "a{background:url(sc-assets/bg.png)} b{background:url( \"assets/x-1.webp\" )} c{content:\"url(sc-assets/no.png)\"} /* url(sc-assets/no.png) */ d{background:URL(SC-ASSETS/up.PNG)}";
    assert_eq!(
        pipeline(css),
        format!(
            "a{{background:url(\"{BASE}bg.png\")}} b{{background:url(\"{BASE}x-1.webp\")}} c{{content:\"url(sc-assets/no.png)\"}} /* url(sc-assets/no.png) */ d{{background:url(\"{BASE}up.PNG\")}}"
        )
    );

    for odd in [
        "a{background:url(sc-assets/..)}",
        "a{background:url(sc-assets/a/b.png)}",
        "a{background:url(sc-assets/.hidden.png)}",
        "a{background:url(\"sc-assets/a%2Fb.png\")}",
        "a{background:url(sc-assets/)}",
    ] {
        assert_eq!(resolve_custom_assets(odd, BASE), odd);
    }
}
