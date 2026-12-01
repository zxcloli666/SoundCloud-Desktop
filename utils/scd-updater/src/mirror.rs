use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use url::Url;

const MIRROR_PREFIX: &str = "/x-target/";

pub fn origin_of(url: &str) -> Option<String> {
    let parsed = Url::parse(url).ok()?;
    let encoded = parsed.path().strip_prefix(MIRROR_PREFIX)?;
    let decoded = STANDARD.decode(encoded).ok()?;
    let origin = Url::parse(std::str::from_utf8(&decoded).ok()?).ok()?;
    Some(origin.into())
}

pub fn mirrored(base: &str, url: &str) -> String {
    format!(
        "{}{MIRROR_PREFIX}{}",
        base.trim_end_matches('/'),
        STANDARD.encode(url)
    )
}
