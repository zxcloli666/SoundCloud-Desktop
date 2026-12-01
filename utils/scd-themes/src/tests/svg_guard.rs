use std::time::Instant;

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};

use crate::css_guard::{GuardCode, inspect_theme_css};
use crate::css_rewrite::{StripResult, strip_remote_css};
use crate::svg_guard::inspect_svg;
use crate::tests::css_guard::{PNG_1X1, codes, svg_base64, svg_uri};

#[test]
fn bad_svg_cases_rejected_direct_and_in_css() {
    let nested = format!(
        "<svg><image href=\"{}\"/></svg>",
        svg_base64("<svg><script>1</script></svg>")
    );
    let cases = [
        "<svg><x:script>1</x:script></svg>",
        "<svg><svg:foreignObject/></svg>",
        "<svg><a><set attributeName=\"href\" to=\"https://x.test\"/></a></svg>",
        "<svg><animate attributeName=\"xlink:href\" values=\"https://x.test\"/></svg>",
        r"<svg><style>a{fill:u\72 l(https://x.test)}</style></svg>",
        r#"<svg><rect style="fill:u\72 l(https://x.test)"/></svg>"#,
        "<svg><rect style=\"fill:&#117;rl(https://x.test)\"/></svg>",
        "<svg><image xlink:href=\"https://x.test/a.png\"/></svg>",
        "<svg><a:image b:href=\"https://x.test/a.png\"/></svg>",
        "<?xml-stylesheet href=\"https://x.test/a.css\"?><svg/>",
        "<svg onload=\"1\"/>",
        "<svg><style>a{fill:u<!---->rl(https://x.test)}</style></svg>",
        "<svg><style>a{fill:u<x/>rl(https://x.test)}</style></svg>",
        "<svg><style>@im<![CDATA[]]>port \"https://x.test/a.css\";</style></svg>",
        "<?xml version=\"1.0\" encoding=\"UTF-16\"?><svg/>",
        "<svg>\0<\0s\0c\0r\0i\0p\0t\0></svg>",
        &nested,
        "<svg><漢:script xmlns:漢=\"http://www.w3.org/2000/svg\">1</漢:script></svg>",
        "<svg xmlns:漢=\"http://www.w3.org/1999/xlink\"><image 漢:href=\"https://x.test/a.png\"/></svg>",
        "<svg><set attributeName=\"漢:href\" to=\"https://x.test/a.png\"/></svg>",
        "<svg><h:img xmlns:h=\"http://www.w3.org/1999/xhtml\" srcset=\"https://x.test/a.png\"/></svg>",
        "<svg><video poster=\"https://x.test/a.png\"/></svg>",
        "<svg><meta http-equiv=\"refresh\" content=\"0;url=https://x.test\"/></svg>",
        "<svg xml:base=\"https://x.test/\"><use href=\"#a\"/></svg>",
        "<svg xmlns=\"http://www.w3.org/1999/xhtml\"/>",
        "<svg><a:b:script>1</a:b:script></svg>",
    ];

    for svg in cases {
        assert!(!inspect_svg(svg).errors.is_empty(), "svg passed: {svg:?}");
        for uri in [svg_uri(svg), svg_base64(svg)] {
            let css = format!("a{{background:url(\"{uri}\")}}");
            assert!(
                codes(&css).contains(&GuardCode::DataUri),
                "svg uri passed: {svg:?}"
            );
            assert_eq!(
                strip_remote_css(&css),
                StripResult {
                    css: css.clone(),
                    blocked: 0
                }
            );
        }
    }
}

#[test]
fn svg_with_text_only_warns_and_plain_svg_passes() {
    let svg = "<svg><text>hi</text></svg>";
    let report = inspect_svg(svg);
    assert!(report.errors.is_empty());
    assert_eq!(report.warnings.len(), 1);
    let css = format!("a{{background:url(\"{}\")}}", svg_uri(svg));
    let css_report = inspect_theme_css(&css, &[]);
    assert!(css_report.errors.is_empty());
    assert_eq!(
        css_report
            .warnings
            .iter()
            .map(|w| w.code)
            .collect::<Vec<_>>(),
        vec![GuardCode::SvgText]
    );

    let plain = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" viewBox=\"0 0 8 8\"><defs><linearGradient id=\"g\"><stop offset=\"0\" stop-color=\"#fff\"/></linearGradient></defs><circle cx=\"4\" cy=\"4\" r=\"1\" fill=\"url(#g)\"/><use xlink:href=\"#g\"/><image href=\"data:image/png;base64,{PNG_1X1}\"/></svg>"
    );
    let plain_report = inspect_svg(&plain);
    assert!(plain_report.errors.is_empty());
    assert!(plain_report.warnings.is_empty());
}

#[test]
fn data_images_must_be_readable_and_not_too_big() {
    let mut png = BASE64.decode(PNG_1X1).unwrap();
    let percent: String = png.iter().map(|b| format!("%{b:02x}")).collect();
    assert!(codes(&format!("a{{b:url(data:image/png;base64,{PNG_1X1})}}")).is_empty());
    assert!(codes(&format!("a{{b:url(\"data:image/png,{percent}\")}}")).is_empty());
    assert!(codes("a{src:url(data:font/woff2;base64,d09GMgAB)}").is_empty());

    png[16..20].copy_from_slice(&5000u32.to_be_bytes());
    let huge_b64 = BASE64.encode(&png);
    let huge = inspect_theme_css(
        &format!("a{{b:url(data:image/png;base64,{huge_b64})}}"),
        &[],
    );
    assert_eq!(huge.errors.len(), 1);
    assert_eq!(huge.errors[0].code, GuardCode::DataUri);
    assert_eq!(huge.errors[0].message, "data: image is 5000x1, too big");

    assert_eq!(
        codes("a{b:url(data:image/png;base64,AAAA)}"),
        vec![GuardCode::DataUri]
    );
    assert_eq!(
        codes("a{b:url(data:image/gif;base64,%%%)}"),
        vec![GuardCode::DataUri]
    );
    assert_eq!(
        codes(&format!(
            "a{{b:url(\"data:image/png,{}\")}}",
            utf8_percent_encode("<svg/>", NON_ALPHANUMERIC)
        )),
        vec![GuardCode::DataUri]
    );

    let svg = |href: &str| {
        format!("<svg xmlns=\"http://www.w3.org/2000/svg\"><image href=\"{href}\"/></svg>")
    };
    assert!(
        inspect_svg(&svg(&format!("data:image/png;base64,{PNG_1X1}")))
            .errors
            .is_empty()
    );
    assert_eq!(
        inspect_svg(&svg(&format!("data:image/png;base64,{huge_b64}"))).errors,
        vec!["embedded image is 5000x1, too big"]
    );
    assert_eq!(
        inspect_svg(&svg("data:image/gif;base64,R0lGODlh")).errors,
        vec!["embedded image cannot be read"]
    );
    let in_css = format!(
        "a{{b:url(\"{}\")}}",
        svg_base64(&svg(&format!("data:image/png;base64,{huge_b64}")))
    );
    assert_eq!(codes(&in_css), vec![GuardCode::DataUri]);
}

#[test]
fn guard_survives_hostile_input_and_svg_errors_have_no_newlines() {
    let deep = format!("a{{b:{}\"x\"", "(".repeat(100_000));
    assert!(codes(&deep).contains(&GuardCode::Unbalanced));
    assert_eq!(strip_remote_css(&deep).blocked, 0);

    let started = Instant::now();
    let hostile_svg = format!(
        "<svg {}{}{}",
        "a".repeat(300_000),
        "<!--".repeat(50_000),
        "<".repeat(50_000)
    );
    let _ = inspect_svg(&hostile_svg);
    let _ = inspect_theme_css(
        &format!("a{{b:url(data:image/png;{}", ";a".repeat(30_000)),
        &[],
    );
    assert_eq!(
        strip_remote_css(&"@import ".repeat(30_000)),
        StripResult {
            css: "/**/".to_owned(),
            blocked: 1
        }
    );
    assert_eq!(
        strip_remote_css(&format!("a{{{}", "@import{".repeat(20_000))).blocked,
        1
    );
    for unit in ["data:image/png;", "data:image/png;x", "data:image/png,"] {
        let _ = inspect_svg(&format!("<svg>{}", unit.repeat(32_000)));
    }
    assert!(started.elapsed().as_secs() < 5);

    let report = inspect_svg("<svg><image href=\"\n::error::x\"/><a b=\"&\n::error::y\"/></svg>");
    assert!(report.errors.len() >= 2);
    for msg in report.errors {
        assert!(!msg.contains('\n') && !msg.contains('\r'), "{msg}");
    }
}
