use sc_app::App;
use sc_library::RELEASES_OPEN_EVENT;
use sc_news::{NAVIGATE_EVENT, NewsNavigate, NewsPage, NewsSettingsPlace};
use tokio::sync::broadcast::error::RecvError;
use tokio::task::AbortHandle;

use super::VoiceUiController;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct HostNavTarget {
    pub pathname: String,
    pub settings_section: Option<String>,
}

pub(crate) fn tray_route_pathname(route: &str) -> String {
    let clean = route.trim().trim_start_matches('/');
    match clean {
        "" | "home" => "/home".to_owned(),
        "settings" => "/settings".to_owned(),
        "offline" | "downloads" => "/offline".to_owned(),
        "star" => "/star".to_owned(),
        "library" => "/library".to_owned(),
        "chats" | "rooms" => "/chats".to_owned(),
        other => format!("/{other}"),
    }
}

pub(crate) fn encode_uri_component(input: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::with_capacity(input.len());
    for byte in input.bytes() {
        let keep = byte.is_ascii_alphanumeric()
            || matches!(
                byte,
                b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')'
            );
        if keep {
            out.push(byte as char);
        } else {
            out.push('%');
            out.push(HEX[(byte >> 4) as usize] as char);
            out.push(HEX[(byte & 0x0F) as usize] as char);
        }
    }
    out
}

fn settings_place_id(place: NewsSettingsPlace) -> &'static str {
    match place {
        NewsSettingsPlace::General => "general",
        NewsSettingsPlace::Appearance => "appearance",
        NewsSettingsPlace::Audio => "audio",
        NewsSettingsPlace::Voice => "voice",
        NewsSettingsPlace::Chats => "chats",
        NewsSettingsPlace::Account => "account",
        NewsSettingsPlace::Advanced => "advanced",
        NewsSettingsPlace::Network => "network",
        NewsSettingsPlace::Integrations => "integrations",
        NewsSettingsPlace::Storage => "storage",
        NewsSettingsPlace::Video => "video",
        NewsSettingsPlace::Css => "css",
        NewsSettingsPlace::About => "about",
    }
}

fn page_pathname(page: NewsPage, id: Option<&str>) -> String {
    let id = id.filter(|raw| !raw.is_empty());
    match (page, id) {
        (NewsPage::LibrarySection, Some(section)) => {
            format!("/library/{}", encode_uri_component(section))
        }
        (NewsPage::LibrarySection, None) => "/library".to_owned(),
        (NewsPage::Track, Some(urn)) => format!("/track/{}", encode_uri_component(urn)),
        (NewsPage::Playlist, Some(urn)) => format!("/playlist/{}", encode_uri_component(urn)),
        (NewsPage::User, Some(urn)) => format!("/user/{}", encode_uri_component(urn)),
        (NewsPage::Artist, Some(artist_id)) => {
            format!("/artist/{}", encode_uri_component(artist_id))
        }
        (NewsPage::Album, Some(album_id)) => format!("/album/{}", encode_uri_component(album_id)),
        (NewsPage::Home, _) => "/home".to_owned(),
        (NewsPage::Moments, _) => "/moments".to_owned(),
        (NewsPage::Search, _) => "/search".to_owned(),
        (NewsPage::Library, _) => "/library".to_owned(),
        (NewsPage::Offline, _) => "/offline".to_owned(),
        (NewsPage::Discover, _) => "/discover".to_owned(),
        (NewsPage::Recap, _) => "/recap".to_owned(),
        (NewsPage::Chats, _) => "/chats".to_owned(),
        (NewsPage::Settings, _) => "/settings".to_owned(),
        (NewsPage::Track, None) => "/track".to_owned(),
        (NewsPage::Playlist, None) => "/playlist".to_owned(),
        (NewsPage::User, None) => "/user".to_owned(),
        (NewsPage::Artist, None) => "/artist".to_owned(),
        (NewsPage::Album, None) => "/album".to_owned(),
    }
}

pub(crate) fn news_navigate_target(nav: &NewsNavigate) -> Option<HostNavTarget> {
    match nav {
        NewsNavigate::Room | NewsNavigate::RoomsOpen => None,
        NewsNavigate::Star => Some(HostNavTarget {
            pathname: "/star".to_owned(),
            settings_section: None,
        }),
        NewsNavigate::Setting { category, focus: _ } => Some(HostNavTarget {
            pathname: "/settings".to_owned(),
            settings_section: Some(settings_place_id(*category).to_owned()),
        }),
        NewsNavigate::Theme { theme_id: _ } => Some(HostNavTarget {
            pathname: "/settings".to_owned(),
            settings_section: Some("appearance".to_owned()),
        }),
        NewsNavigate::Chat { conv_id } => Some(HostNavTarget {
            pathname: format!("/chats/{}", encode_uri_component(conv_id)),
            settings_section: None,
        }),
        NewsNavigate::NewsChat => Some(HostNavTarget {
            pathname: "/chats/news".to_owned(),
            settings_section: None,
        }),
        NewsNavigate::Page { page, id } => Some(HostNavTarget {
            pathname: page_pathname(*page, id.as_deref()),
            settings_section: None,
        }),
    }
}

pub(crate) fn spawn_news_listener(app: App, controller: VoiceUiController) -> AbortHandle {
    let mut events = app.store().bus().subscribe_events();
    let runtime = app.runtime().clone();
    runtime
        .spawn(async move {
            loop {
                match events.recv().await {
                    Ok(event) if &*event.name == NAVIGATE_EVENT => {
                        if let Ok(nav) =
                            serde_json::from_value::<NewsNavigate>((*event.payload).clone())
                            && let Some(target) = news_navigate_target(&nav)
                        {
                            controller.navigate_from_host(
                                &app,
                                target.pathname,
                                target.settings_section,
                            );
                        }
                    }
                    Ok(event) if &*event.name == RELEASES_OPEN_EVENT => {
                        controller.navigate_from_host(&app, "/library".to_owned(), None);
                    }
                    Ok(_) | Err(RecvError::Lagged(_)) => {}
                    Err(RecvError::Closed) => return,
                }
            }
        })
        .abort_handle()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encode_uri_component_matches_ecmascript() {
        assert_eq!(
            encode_uri_component("soundcloud:tracks:123"),
            "soundcloud%3Atracks%3A123"
        );
        assert_eq!(
            encode_uri_component("a-b_c.d!e~f*g'h(i)"),
            "a-b_c.d!e~f*g'h(i)"
        );
        assert_eq!(
            encode_uri_component("a/b c+d?e#f%g"),
            "a%2Fb%20c%2Bd%3Fe%23f%25g"
        );
        assert_eq!(
            encode_uri_component("привет"),
            "%D0%BF%D1%80%D0%B8%D0%B2%D0%B5%D1%82"
        );
    }

    #[test]
    fn news_navigate_mapping_covers_pages_encoding_settings_and_rooms() {
        assert_eq!(
            news_navigate_target(&NewsNavigate::Page {
                page: NewsPage::Track,
                id: Some("soundcloud:tracks:99".into()),
            }),
            Some(HostNavTarget {
                pathname: "/track/soundcloud%3Atracks%3A99".into(),
                settings_section: None,
            })
        );
        assert_eq!(
            news_navigate_target(&NewsNavigate::Page {
                page: NewsPage::LibrarySection,
                id: Some("likes".into()),
            }),
            Some(HostNavTarget {
                pathname: "/library/likes".into(),
                settings_section: None,
            })
        );
        assert_eq!(
            news_navigate_target(&NewsNavigate::Page {
                page: NewsPage::Artist,
                id: Some("id/with space".into()),
            }),
            Some(HostNavTarget {
                pathname: "/artist/id%2Fwith%20space".into(),
                settings_section: None,
            })
        );
        assert_eq!(
            news_navigate_target(&NewsNavigate::Page {
                page: NewsPage::Home,
                id: None,
            }),
            Some(HostNavTarget {
                pathname: "/home".into(),
                settings_section: None,
            })
        );
        assert_eq!(
            news_navigate_target(&NewsNavigate::Setting {
                category: NewsSettingsPlace::Network,
                focus: Some("proxy".into()),
            }),
            Some(HostNavTarget {
                pathname: "/settings".into(),
                settings_section: Some("network".into()),
            })
        );
        assert_eq!(
            news_navigate_target(&NewsNavigate::Theme {
                theme_id: "midnight".into(),
            }),
            Some(HostNavTarget {
                pathname: "/settings".into(),
                settings_section: Some("appearance".into()),
            })
        );
        assert_eq!(
            news_navigate_target(&NewsNavigate::Star),
            Some(HostNavTarget {
                pathname: "/star".into(),
                settings_section: None,
            })
        );
        assert_eq!(
            news_navigate_target(&NewsNavigate::Chat {
                conv_id: "dm/1:2".into(),
            }),
            Some(HostNavTarget {
                pathname: "/chats/dm%2F1%3A2".into(),
                settings_section: None,
            })
        );
        assert_eq!(
            news_navigate_target(&NewsNavigate::NewsChat),
            Some(HostNavTarget {
                pathname: "/chats/news".into(),
                settings_section: None,
            })
        );
        assert_eq!(news_navigate_target(&NewsNavigate::Room), None);
        assert_eq!(news_navigate_target(&NewsNavigate::RoomsOpen), None);
    }

    #[test]
    fn tray_route_mapping_normalizes_aliases() {
        assert_eq!(tray_route_pathname(""), "/home");
        assert_eq!(tray_route_pathname(" /home "), "/home");
        assert_eq!(tray_route_pathname("downloads"), "/offline");
        assert_eq!(tray_route_pathname("rooms"), "/chats");
        assert_eq!(tray_route_pathname("/library/likes"), "/library/likes");
    }
}
