use voice_engine::{CommandEvent, DecisionEvent};

use super::execute::{StepKind, StepResult};
use crate::history::{VoiceHistoryRow, VoiceIntent, VoiceRowReply, VoiceRowResult, VoiceSource};
use crate::island::{VoiceIslandItem, VoiceIslandView, entity};

pub struct Group {
    pub id: String,
    pub items: Vec<VoiceIslandItem>,
    pub undo: bool,
}

impl Group {
    pub fn of(cmd: &CommandEvent, current: Option<Group>) -> Group {
        let id = cmd.group.clone().unwrap_or_else(|| cmd.id.clone());
        match current {
            Some(group) if group.id == id && cmd.step.unwrap_or(1) > 1 => group,
            _ => Group {
                id,
                items: Vec::new(),
                undo: false,
            },
        }
    }

    pub fn add(&mut self, res: &StepResult) {
        if res.kind == StepKind::Done {
            self.items.push(VoiceIslandItem {
                intent: res.intent,
                entity: res.entity.as_ref().map(entity),
                display: res.outcome.display.clone(),
            });
        }
        self.undo = self.undo || res.outcome.undo;
    }
}

pub fn view_of(
    cmd: &CommandEvent,
    res: &StepResult,
    group: &Group,
    now: i64,
) -> Option<VoiceIslandView> {
    if !group.items.is_empty() {
        return Some(VoiceIslandView::Done {
            id: group.id.clone(),
            heard: cmd.heard.clone(),
            items: group.items.clone(),
            undo: group.undo,
            at: now,
        });
    }
    match (&res.kind, &cmd.decision) {
        (StepKind::Ask, Some(DecisionEvent::Ask { first, second })) => {
            Some(VoiceIslandView::Asking {
                id: cmd.id.clone(),
                heard: cmd.heard.clone(),
                first: entity(&first.entity),
                second: second.as_ref().map(|scored| entity(&scored.entity)),
            })
        }
        (StepKind::NotFound, _) => Some(VoiceIslandView::NotFound {
            heard: cmd.heard.clone(),
        }),
        (StepKind::Failed, _) => Some(VoiceIslandView::Failed {
            display: res.outcome.display.clone(),
        }),
        (StepKind::Ignored | StepKind::Cancelled, _) => Some(VoiceIslandView::Hidden),
        _ => None,
    }
}

fn result_of(kind: StepKind) -> VoiceRowResult {
    match kind {
        StepKind::Done => VoiceRowResult::Done,
        StepKind::Ask => VoiceRowResult::Asked,
        StepKind::NotFound => VoiceRowResult::NotFound,
        StepKind::Failed => VoiceRowResult::Failed,
        StepKind::Ignored | StepKind::Cancelled => VoiceRowResult::Ignored,
        StepKind::Chat => VoiceRowResult::Replied,
    }
}

pub fn row_of(
    cmd: &CommandEvent,
    res: &StepResult,
    group: &Group,
    previous: Option<&VoiceHistoryRow>,
    reply: Option<VoiceRowReply>,
    source: VoiceSource,
    now: i64,
) -> Option<VoiceHistoryRow> {
    if res.kind == StepKind::Cancelled {
        return None;
    }
    if res.kind == StepKind::Ignored && source != VoiceSource::Typed {
        return None;
    }
    let label = if !group.items.is_empty() {
        group
            .items
            .iter()
            .map(|item| item.display.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    } else if res.kind == StepKind::Chat {
        String::new()
    } else {
        res.outcome.display.clone()
    };
    let mut intents: Vec<VoiceIntent> = previous.map(|row| row.intents.clone()).unwrap_or_default();
    intents.push(res.intent);
    Some(VoiceHistoryRow {
        id: group.id.clone(),
        at: previous.map_or(now, |row| row.at),
        source,
        heard: cmd.heard.clone(),
        intents,
        label: if label.is_empty() {
            cmd.heard.clone()
        } else {
            label
        },
        result: if group.items.is_empty() {
            result_of(res.kind)
        } else {
            VoiceRowResult::Done
        },
        undoable: group.undo,
        reply: reply.or_else(|| previous.and_then(|row| row.reply.clone())),
    })
}
