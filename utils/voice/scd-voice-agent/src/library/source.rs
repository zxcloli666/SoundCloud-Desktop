use sc_api::Api;
use sc_app::App;
use sc_library::Library;

use super::ask::{Answer, ask_server};
use super::sync::{Later, Lists, Source};
use crate::types::VoiceLanguage;

pub struct AppSource {
    pub app: App,
    pub api: Api,
}

impl Source for AppSource {
    fn lists(&self) -> Later<'_, Option<Lists>> {
        Box::pin(async move {
            let library = self.app.state::<Library>();
            let liked = match library.all_liked().await {
                Ok(liked) => liked.tracks.to_vec(),
                Err(error) => {
                    tracing::warn!(%error, "voice liked tracks failed");
                    return None;
                }
            };
            let superliked = library.all_superlikes().await.unwrap_or_default();
            let followed = library.all_followings().await.unwrap_or_default();
            Some(Lists {
                liked,
                superliked,
                followed,
            })
        })
    }

    fn ask(&self, language: VoiceLanguage, names: Vec<String>) -> Later<'_, Option<Answer>> {
        Box::pin(async move { ask_server(&self.api, language, &names).await })
    }
}
