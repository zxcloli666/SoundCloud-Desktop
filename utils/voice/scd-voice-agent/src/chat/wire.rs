use std::sync::Arc;

use sc_api::Api;
use tokio::sync::mpsc;
use voice_chat::{
    BodyInput, CallResult, ChatBody, ChatEvent, ChatMessage, ListenerInput, RelationInput,
    ToolSpec, build_body,
};
use voice_engine::{Chat, EntityEvent};

use super::context::{Brief, ContextInput, build_context, local_clock};
use super::session::ChatSink;
use super::stream::{CancelledRing, Patience, Refused, exchange, spoken};
use super::turn::ChatRequest;
use crate::exec::View;
use crate::types::{VoiceAddress, VoiceConfig, VoiceLanguage, VoiceRelationRole};
use crate::voices::VoiceGender;

fn lang_str(language: VoiceLanguage) -> String {
    match language {
        VoiceLanguage::Ru => "ru".into(),
        VoiceLanguage::En => "en".into(),
    }
}

fn gender_str(gender: VoiceGender) -> String {
    match gender {
        VoiceGender::Female => "female".into(),
        VoiceGender::Male => "male".into(),
    }
}

fn address_str(address: VoiceAddress) -> String {
    match address {
        VoiceAddress::Informal => "informal".into(),
        VoiceAddress::Formal => "formal".into(),
    }
}

fn role_str(role: VoiceRelationRole) -> String {
    match role {
        VoiceRelationRole::Friend => "friend".into(),
        VoiceRelationRole::Assistant => "assistant".into(),
        VoiceRelationRole::Butler => "butler".into(),
        VoiceRelationRole::Mentor => "mentor".into(),
        VoiceRelationRole::Own => "own".into(),
    }
}

pub struct WireInput<'a> {
    pub text: &'a str,
    pub config: VoiceConfig,
    pub view: View,
    pub notes: Vec<String>,
    pub tools: Vec<ToolSpec>,
    pub history: Vec<ChatMessage>,
    pub candidates: &'a [EntityEvent],
    pub results: &'a [CallResult],
    pub now: i64,
    pub quiet: bool,
    pub talking: bool,
}

pub fn make_body(input: WireInput<'_>) -> ChatBody {
    let (time, weekday) = local_clock(input.now);
    let context = build_context(ContextInput {
        track: input.view.track.as_ref().map(|track| Brief {
            title: track.title.clone(),
            artist: track.artist.clone(),
        }),
        liked: input.view.liked,
        disliked: input.view.disliked,
        superliked: input.view.superliked,
        position: input.view.position,
        duration: input
            .view
            .track
            .as_ref()
            .map_or(0.0, |track| track.duration),
        playing: input.view.playing,
        volume: input.view.volume,
        shuffle: input.view.shuffle,
        repeat: input.view.repeat,
        next: input
            .view
            .up_next
            .iter()
            .map(|track| Brief {
                title: track.title.clone(),
                artist: track.artist.clone(),
            })
            .collect(),
        candidates: input.candidates.to_vec(),
        page: input.view.page,
        time,
        weekday,
        app_language: input.view.app_language,
        sleep: input.view.sleep,
        effect: input.view.effect,
        room: input.view.room,
        now_ms: input.now,
        talking: input.talking,
    });
    build_body(BodyInput {
        text: input.text.to_owned(),
        persona: input.config.speak.voice,
        language: lang_str(input.config.language),
        context,
        history: input.history,
        notes: input.notes,
        tools: input.tools,
        results: input.results.to_vec(),
        quiet: input.quiet,
        listener: ListenerInput {
            gender: input.config.listener.gender.map(gender_str),
            name: input.config.listener.name,
            address: input.config.listener.address.map(address_str),
        },
        relation: RelationInput {
            role: input.config.relation.role.map(role_str),
            own: input.config.relation.own,
        },
    })
}

pub async fn send_wire(
    api: Api,
    sink: Arc<dyn ChatSink>,
    rounds: Arc<CancelledRing>,
    patience: Patience,
    request: ChatRequest,
    tx: mpsc::UnboundedSender<ChatEvent>,
) -> Result<(), Refused> {
    let Some((serial, token)) = rounds.begin(&request.id) else {
        let _ = tx.send(ChatEvent::Cancelled);
        return Ok(());
    };
    sink.send_chat(
        request.id.clone(),
        Chat::Open {
            speak: request.speak,
        },
    );
    let id = request.id.clone();
    let result = exchange(&api, &request.body, patience, token, |event| {
        if let Some(step) = spoken(&event) {
            sink.send_chat(id.clone(), step);
        }
        let _ = tx.send(event);
    })
    .await;
    rounds.end(&request.id, serial);
    result
}
