use serde_json::Value;

use crate::ui_shell::ToastTone;

pub type ToastSpec = (
    ToastTone,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
);

pub fn toast_from_event(name: &str, payload: &Value) -> Option<ToastSpec> {
    match name {
        "player.notice" => {
            let kind = payload.get("kind")?.as_str()?;
            let detail = payload
                .get("detail")
                .and_then(Value::as_str)
                .map(str::to_owned);
            let title = payload
                .get("title")
                .and_then(Value::as_str)
                .map(str::to_owned);
            let tone = if kind == "slowLoad" {
                ToastTone::Warn
            } else {
                ToastTone::Bad
            };
            Some((
                tone,
                format!("notice.player.{kind}"),
                detail.or(title),
                None,
                None,
            ))
        }
        "themes.notice" => {
            let key = payload.get("i18nKey")?.as_str()?.to_owned();
            let text = payload
                .get("message")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .map(str::to_owned);
            let kind = payload.get("kind").and_then(Value::as_str).unwrap_or("");
            let tone = match kind {
                "updated" => ToastTone::Ok,
                "safeModeOff" | "safeModeOn" | "safeModeRelaunch" => ToastTone::Info,
                _ => ToastTone::Warn,
            };
            Some((tone, key, text, None, None))
        }
        "rooms.notice" => {
            let text = payload
                .get("text")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)?;
            let is_err = payload
                .get("kind")
                .and_then(|k| k.get("kind"))
                .and_then(Value::as_str)
                == Some("error");
            let tone = if is_err {
                ToastTone::Bad
            } else {
                ToastTone::Info
            };
            Some((tone, "notice.rooms".to_owned(), Some(text), None, None))
        }
        "local.imported" => {
            let text = payload
                .get("message")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)?;
            let outcome = payload.get("outcome").and_then(Value::as_str).unwrap_or("");
            let tone = match outcome {
                "added" => ToastTone::Ok,
                "failed" => ToastTone::Bad,
                _ => ToastTone::Info,
            };
            Some((
                tone,
                "notice.local".to_owned(),
                Some(text),
                Some("/offline".to_owned()),
                Some("open".to_owned()),
            ))
        }
        "perf.notice" => {
            let kind = payload.get("kind")?.as_str()?;
            Some((
                ToastTone::Info,
                format!("notice.perf.{kind}"),
                None,
                Some("/settings".to_owned()),
                Some("settings".to_owned()),
            ))
        }
        "library.notice" => {
            let kind = payload.get("kind")?.as_str()?;
            let text = payload
                .get("message")
                .or_else(|| payload.get("body"))
                .and_then(Value::as_str)
                .map(str::to_owned);
            let tone = if kind.contains("Failed") || kind == "superlikeLimit" {
                ToastTone::Warn
            } else {
                ToastTone::Info
            };
            Some((tone, format!("notice.library.{kind}"), text, None, None))
        }
        _ => None,
    }
}
