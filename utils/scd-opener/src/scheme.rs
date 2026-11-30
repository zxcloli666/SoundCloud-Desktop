use url::Url;

use crate::OpenerError;

pub(crate) fn validate_url(raw: &str) -> Result<Url, OpenerError> {
    if raw.is_empty() || raw.trim() != raw || raw.chars().any(char::is_control) {
        return Err(OpenerError::BadUrl("invalid url".to_owned()));
    }
    let url = Url::parse(raw).map_err(|err| OpenerError::BadUrl(err.to_string()))?;
    if is_browser_url(&url) {
        return Ok(url);
    }
    Err(OpenerError::BadUrl(format!(
        "disallowed url scheme: {}",
        url.scheme()
    )))
}

pub(crate) fn is_browser_url(url: &Url) -> bool {
    match url.scheme() {
        "http" | "https" => url.has_host(),
        "mailto" | "tel" => !url.path().is_empty(),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_only_web_and_contact_schemes() {
        for raw in [
            "https://soundcloud.com/discover",
            "http://example.com/path?a=1",
            "HTTPS://Example.com/Test",
            "mailto:support@scnative.dev",
            "tel:+1234567890",
        ] {
            assert!(validate_url(raw).is_ok(), "{raw}");
        }
    }

    #[test]
    fn refuses_os_settings_dangerous_custom_and_malformed_urls() {
        for bad in [
            "",
            "   ",
            "soundcloud.com",
            "x-apple.systempreferences:com.apple.preference.security?Privacy_Microphone",
            "ms-settings:privacy-microphone",
            "file:///etc/passwd",
            "file://localhost/etc/passwd",
            "data:text/html,<script>alert(1)</script>",
            "javascript:alert(1)",
            "blob:https://evil.example/1",
            "sc://auth?code=1&state=2",
            "scproxy://localhost/abc",
            "tauri://localhost/",
            "ftp://example.com/file",
            "custom://anything",
            "mailto:",
            "tel:",
            "http://",
            "https://example.com/\nfoo",
            "https://example.com/\0",
            " https://example.com/",
        ] {
            assert!(validate_url(bad).is_err(), "{bad}");
        }
    }
}
