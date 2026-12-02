use voice_chat::{ChatMessage, ChatRole};

pub const DIALOG_TTL_MS: i64 = 30 * 60 * 1000;
pub const DIALOG_TURNS: usize = 10;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exchange {
    pub at: i64,
    pub user: String,
    pub assistant: String,
}

pub fn live_dialog(dialog: &[Exchange], now: i64) -> Vec<Exchange> {
    match dialog.last() {
        Some(last) if now - last.at <= DIALOG_TTL_MS => dialog.to_vec(),
        _ => Vec::new(),
    }
}

pub fn with_exchange(dialog: &[Exchange], exchange: Exchange) -> Vec<Exchange> {
    let mut kept = live_dialog(dialog, exchange.at);
    if exchange.user.trim().is_empty() || exchange.assistant.trim().is_empty() {
        return kept;
    }
    kept.push(exchange);
    if kept.len() > DIALOG_TURNS {
        kept.drain(..kept.len() - DIALOG_TURNS);
    }
    kept
}

pub fn dialog_messages(dialog: &[Exchange], now: i64) -> Vec<ChatMessage> {
    live_dialog(dialog, now)
        .into_iter()
        .flat_map(|exchange| {
            [
                ChatMessage {
                    role: ChatRole::User,
                    text: exchange.user,
                },
                ChatMessage {
                    role: ChatRole::Assistant,
                    text: exchange.assistant,
                },
            ]
        })
        .collect()
}
