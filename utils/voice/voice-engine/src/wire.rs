use voice_nlu::Intent;
use voice_resolve::{Decision, Entity, Outcome, Scored};

use crate::event::{CommandEvent, DecisionEvent, EntityEvent, SaidEvent, ScoredEvent, Source};

pub struct Origin {
    pub source: Source,
    pub chatless: bool,
}

impl Origin {
    pub fn chats(&self) -> bool {
        !self.chatless
    }
}

pub fn command(outcome: &Outcome, id: String, origin: &Origin) -> CommandEvent {
    let parsed = &outcome.parsed;
    CommandEvent {
        id,
        source: origin.source,
        heard: parsed.heard.clone(),
        normalized: parsed.normalized.clone(),
        intent: intent(outcome).name(),
        kind_hint: parsed.kind_hint.map(|k| k.name()),
        number: parsed.number,
        decision: outcome.decision.as_ref().map(decision),
        chatless: origin.chatless,
        candidates: outcome.candidates.iter().map(EntityEvent::from).collect(),
        group: None,
        step: None,
        steps: None,
    }
}

pub fn talks(outcome: &Outcome) -> bool {
    let asks = matches!(outcome.decision, Some(Decision::Ask { .. }));
    intent(outcome) == Intent::None && !asks
}

fn intent(outcome: &Outcome) -> Intent {
    let not_found = outcome.intent == Intent::None
        && outcome.parsed.intent == Intent::Play
        && matches!(outcome.decision, Some(Decision::NotFound));
    if not_found {
        Intent::Play
    } else {
        outcome.intent
    }
}

pub fn decision(decision: &Decision) -> DecisionEvent {
    match decision {
        Decision::Act { pick } => DecisionEvent::Act { pick: scored(pick) },
        Decision::Ask { first, second } => DecisionEvent::Ask {
            first: scored(first),
            second: second.as_ref().map(scored),
        },
        Decision::NotFound => DecisionEvent::NotFound,
    }
}

pub fn scored(scored: &Scored) -> ScoredEvent {
    ScoredEvent {
        entity: EntityEvent::from(&scored.entity),
        score: scored.score,
        said: scored.said.as_ref().map(|said| SaidEvent {
            name: said.name.clone(),
            artist: said.artist.clone(),
        }),
    }
}

impl From<&Entity> for EntityEvent {
    fn from(entity: &Entity) -> EntityEvent {
        EntityEvent {
            kind: entity.kind.name(),
            name: entity.name.clone(),
            artist: entity.artist.clone().unwrap_or_default(),
            popularity: entity.popularity,
            id: entity.id.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use voice_nlu::Kind;
    use voice_resolve::Said;

    use super::*;

    fn found(said: Option<Said>) -> Scored {
        Scored {
            entity: Entity {
                kind: Kind::Artist,
                name: "Muse".into(),
                artist: None,
                popularity: 3,
                id: "7".into(),
                aliases: Vec::new(),
                artist_aliases: Vec::new(),
            },
            sim: 1.0,
            qlen: 1,
            score: 0.9,
            fallback: false,
            alias: false,
            said,
        }
    }

    #[test]
    fn a_pick_carries_what_the_listener_said() {
        let said = Said {
            name: Some("мьюз".into()),
            artist: None,
        };
        let event = scored(&found(Some(said)));
        assert_eq!(
            event.said.and_then(|said| said.name).as_deref(),
            Some("мьюз")
        );
        assert_eq!(event.entity.name, "Muse");
        assert!(scored(&found(None)).said.is_none());
    }
}
