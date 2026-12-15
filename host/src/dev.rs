use scd_themes::ThemesConfig;

use crate::setup::Setup;

impl Setup {
    pub fn dev_api(&mut self, base: &str) {
        let trimmed = base.trim_end_matches('/');
        self.api.main = trimmed.to_owned();
        self.api.star = trimmed.to_owned();
        self.api.status = format!("{trimmed}/api/verdict");
        self.api.beacons = vec![sc_api::Beacon {
            url: format!("{trimmed}/generate_204"),
            status: 204,
            body_starts: String::new(),
        }];
        self.bases.api = trimmed.to_owned();
        self.bases.api_star = trimmed.to_owned();
        self.bases.stream = trimmed.to_owned();
        self.bases.stream_star = trimmed.to_owned();
        self.bases.storage = trimmed.to_owned();
        self.bases.storage_star = trimmed.to_owned();
        self.images_upstream = trimmed.to_owned();
        self.pay.base = trimmed.to_owned();
        self.news.raw_base = trimmed.to_owned();
        self.scrobble = sc_scrobble::Endpoints {
            lastfm_api: trimmed.to_owned(),
            lastfm_auth_page: trimmed.to_owned(),
            listenbrainz_api: trimmed.to_owned(),
            listenbrainz_site: trimmed.to_owned(),
        };
        self.themes = ThemesConfig::system()
            .with_raw_base(trimmed.to_owned())
            .with_background_sync(false);
        self.chat.origin = Some(trimmed.to_owned());
        self.health = false;
        self.ffmpeg = false;
    }

    pub fn dev_pay(&mut self, base: &str) {
        self.pay.base = base.trim_end_matches('/').to_owned();
    }

    pub fn dev_pay_keys(&mut self, keys: &str) {
        self.pay.keys = keys.trim().to_owned();
    }

    pub fn dev_mobile_sync_keys(&mut self, keys: &str) {
        self.mobile_sync.keys = keys.trim().to_owned();
    }

    pub fn dev_chat(&mut self, origin: &str) {
        self.chat.origin = Some(origin.trim_end_matches('/').to_owned());
    }

    pub fn apply_dev_env(&mut self) {
        if let Ok(api) = std::env::var("SC_DEV_API")
            && !api.trim().is_empty()
        {
            self.dev_api(api.trim());
        }
        if let Ok(pay) = std::env::var("SC_DEV_PAY")
            && !pay.trim().is_empty()
        {
            self.dev_pay(pay.trim());
        }
        if let Ok(keys) = std::env::var("BOOSTY_BUNDLE_KEYS")
            && !keys.trim().is_empty()
        {
            self.dev_pay_keys(&keys);
        }
        if let Ok(keys) = std::env::var("MOBILE_SYNC_BUNDLE_KEYS")
            && !keys.trim().is_empty()
        {
            self.dev_mobile_sync_keys(&keys);
        }
        if let Ok(chat) = std::env::var("SC_DEV_CHAT")
            && !chat.trim().is_empty()
        {
            self.dev_chat(chat.trim());
        }
        if let Some(enabled) = env_flag("SC_DEV_HEALTH") {
            self.health = enabled;
        }
        if let Some(enabled) = env_flag("SC_DEV_FFMPEG") {
            self.ffmpeg = enabled;
        }
        if let Ok(theme_dir) = std::env::var("SCD_DEV_THEME_DIR")
            && !theme_dir.trim().is_empty()
        {
            self.themes.dev_theme_dir = Some(std::path::PathBuf::from(theme_dir.trim()));
        }
    }
}

fn env_flag(name: &str) -> Option<bool> {
    let raw = std::env::var(name).ok()?;
    match raw.trim().to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" | "on" => Some(true),
        "0" | "false" | "no" | "off" => Some(false),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dev_api_redirects_every_host_to_loopback_and_disables_health_and_ffmpeg() {
        let mut setup = Setup {
            health: true,
            ffmpeg: true,
            ..Setup::in_dir(std::env::temp_dir().join("scd-dev-api-test"))
        };
        setup.dev_api("http://127.0.0.1:43210/");
        assert_eq!(setup.api.main, "http://127.0.0.1:43210");
        assert_eq!(setup.api.star, "http://127.0.0.1:43210");
        assert_eq!(setup.api.status, "http://127.0.0.1:43210/api/verdict");
        assert_eq!(setup.api.beacons.len(), 1);
        assert_eq!(
            setup.api.beacons[0].url,
            "http://127.0.0.1:43210/generate_204"
        );
        assert_eq!(setup.bases.api, "http://127.0.0.1:43210");
        assert_eq!(setup.bases.stream, "http://127.0.0.1:43210");
        assert_eq!(setup.bases.storage, "http://127.0.0.1:43210");
        assert_eq!(setup.images_upstream, "http://127.0.0.1:43210");
        assert_eq!(setup.pay.base, "http://127.0.0.1:43210");
        assert_eq!(setup.news.raw_base, "http://127.0.0.1:43210");
        assert_eq!(setup.scrobble.lastfm_api, "http://127.0.0.1:43210");
        assert_eq!(setup.themes.raw_base, "http://127.0.0.1:43210");
        assert_eq!(setup.chat.origin.as_deref(), Some("http://127.0.0.1:43210"));
        assert!(!setup.health);
        assert!(!setup.ffmpeg);

        setup.dev_pay("http://127.0.0.1:43211/");
        setup.dev_pay_keys(" k1:AAAA ");
        setup.dev_chat("http://127.0.0.1:43212/");
        assert_eq!(setup.pay.base, "http://127.0.0.1:43211");
        assert_eq!(setup.pay.keys, "k1:AAAA");
        assert_eq!(setup.chat.origin.as_deref(), Some("http://127.0.0.1:43212"));
    }
}
