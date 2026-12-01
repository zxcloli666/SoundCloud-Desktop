use crate::driver::PreparedAlert;
use crate::sound::windows_sound;

const MAX_KEY_LEN: usize = 64;
const DEFAULT_GROUP: &str = "default";

pub fn build(alert: &PreparedAlert) -> String {
    let launch = escape_xml(&alert.id);
    let title = escape_xml(&alert.title);
    let body = escape_xml(&alert.body);
    let audio = match windows_sound(alert.sound) {
        Some(src) => format!(r#"<audio src="{src}"/>"#),
        None => r#"<audio silent="true"/>"#.to_owned(),
    };
    format!(
        r#"<toast launch="{launch}"><visual><binding template="ToastGeneric"><text>{title}</text><text>{body}</text></binding></visual>{audio}</toast>"#
    )
}

pub fn tag_and_group(alert: &PreparedAlert) -> (String, String) {
    match alert.group.as_deref() {
        Some(group) => {
            let key = compact_key(group);
            (key.clone(), key)
        }
        None => (compact_key(&alert.id), DEFAULT_GROUP.to_owned()),
    }
}

fn compact_key(raw: &str) -> String {
    if !raw.is_empty() && raw.len() <= MAX_KEY_LEN && raw.is_ascii() {
        return raw.to_owned();
    }
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in raw.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{hash:016x}")
}

fn escape_xml(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            '\t' | '\n' | '\r' => out.push(ch),
            ch if ch.is_control() => {}
            other => out.push(other),
        }
    }
    out
}
