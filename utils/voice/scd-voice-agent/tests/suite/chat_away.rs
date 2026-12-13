use crate::common;

use common::chat::{StubChat, command as cmd};
use common::port::fake;
use scd_voice_agent::chat::{TurnEnd, TurnStatus, refusal};
use scd_voice_agent::{
    Context, Stack, StepKind, VoiceAddress, VoiceLanguage, VoiceToolMark, address_of, execute,
};

#[test]
fn chatless_away_lines_help_fallback_and_refusal_rules_hold() {
    let port = fake();
    let ok_chat = StubChat(TurnEnd {
        status: TurnStatus::Ok,
        say: "Привет!".into(),
        kept: None,
        marks: Vec::new(),
    });
    let run_away = |refused: Option<&str>, address: Option<VoiceAddress>, lang: VoiceLanguage| {
        let mut stack = Stack::default();
        let mut ctx = Context {
            language: lang,
            address,
            now: 1_000,
            stack: &mut stack,
            chat: Some(&ok_chat),
            refused,
        };
        execute(&cmd("none", "как дела", true), &*port, &mut ctx)
    };
    let ru_away = run_away(Some("unavailable"), None, VoiceLanguage::Ru);
    assert_eq!(ru_away.kind, StepKind::Chat);
    assert!(ru_away.outcome.speech.contains("не могу поболтать"));
    assert!(ru_away.outcome.speech.contains("назови"));
    let ru_formal = run_away(
        Some("rate_limited"),
        Some(VoiceAddress::Formal),
        VoiceLanguage::Ru,
    );
    assert!(ru_formal.outcome.speech.contains("много вопросов подряд"));
    assert!(ru_formal.outcome.speech.contains("назовите"));
    let ru_lost = run_away(Some("network"), None, VoiceLanguage::Ru);
    assert!(ru_lost.outcome.speech.contains("со связью"));
    let en_busy = run_away(Some("rate_limited"), None, VoiceLanguage::En);
    assert!(en_busy.outcome.speech.contains("questions in a row"));

    let butler = address_of(
        &scd_voice_agent::VoiceListenerConfig {
            gender: None,
            name: String::new(),
            address: None,
        },
        &scd_voice_agent::VoiceRelationConfig {
            role: Some(scd_voice_agent::VoiceRelationRole::Butler),
            own: String::new(),
        },
    );
    assert!(
        run_away(None, butler, VoiceLanguage::Ru)
            .outcome
            .speech
            .contains("назовите")
    );

    let failed_chat = StubChat(TurnEnd {
        status: TurnStatus::Failed("unavailable".into()),
        say: String::new(),
        kept: None,
        marks: Vec::new(),
    });
    let mut stack = Stack::default();
    let mut ctx = Context {
        language: VoiceLanguage::Ru,
        address: None,
        now: 1_000,
        stack: &mut stack,
        chat: Some(&failed_chat),
        refused: None,
    };
    let help = execute(&cmd("help", "что умеешь", false), &*port, &mut ctx);
    assert_eq!(help.kind, StepKind::Done);
    assert!(help.chat.is_none());
    assert!(help.outcome.speech.contains("пауза"));

    let cancelled_chat = StubChat(TurnEnd {
        status: TurnStatus::Cancelled,
        say: "Умею".into(),
        kept: None,
        marks: Vec::new(),
    });
    let mut ctx = Context {
        language: VoiceLanguage::Ru,
        address: None,
        now: 1_000,
        stack: &mut stack,
        chat: Some(&cancelled_chat),
        refused: None,
    };
    let help_cancel = execute(&cmd("help", "помощь", false), &*port, &mut ctx);
    assert_eq!(help_cancel.kind, StepKind::Cancelled);
    assert!(help_cancel.outcome.speech.is_empty());

    let mut ctx = Context {
        language: VoiceLanguage::Ru,
        address: None,
        now: 1_000,
        stack: &mut stack,
        chat: Some(&failed_chat),
        refused: None,
    };
    let none_fail = execute(&cmd("none", "как дела", false), &*port, &mut ctx);
    assert_eq!(refusal(&none_fail).as_deref(), Some("unavailable"));

    let star_chat = StubChat(TurnEnd {
        status: TurnStatus::Failed("star_required".into()),
        say: String::new(),
        kept: None,
        marks: Vec::new(),
    });
    let mut ctx = Context {
        language: VoiceLanguage::Ru,
        address: None,
        now: 1_000,
        stack: &mut stack,
        chat: Some(&star_chat),
        refused: None,
    };
    assert_eq!(
        refusal(&execute(&cmd("none", "как дела", false), &*port, &mut ctx)),
        None
    );

    let partial_fail = StubChat(TurnEnd {
        status: TurnStatus::Failed("network".into()),
        say: "Ну".into(),
        kept: None,
        marks: vec![VoiceToolMark {
            tool: "pause".into(),
            ok: true,
            intent: None,
            kind: None,
            text: None,
        }],
    });
    let mut ctx = Context {
        language: VoiceLanguage::Ru,
        address: None,
        now: 1_000,
        stack: &mut stack,
        chat: Some(&partial_fail),
        refused: None,
    };
    assert_eq!(
        refusal(&execute(&cmd("none", "как дела", false), &*port, &mut ctx)),
        None
    );
}
