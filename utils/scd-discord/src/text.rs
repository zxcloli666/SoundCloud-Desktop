const MAX_UNITS: usize = 128;
const MIN_CHARS: usize = 2;
const PAD: char = '\u{200b}';
const BUTTON_URL_MAX: usize = 512;

pub fn cut(text: &str) -> String {
    let mut out = String::new();
    let mut units = 0;
    for ch in text.trim().chars() {
        units += ch.len_utf16();
        if units > MAX_UNITS {
            break;
        }
        out.push(ch);
    }
    out
}

pub fn fit(text: &str) -> Option<String> {
    let mut out = cut(text);
    if out.is_empty() {
        return None;
    }
    while out.chars().count() < MIN_CHARS {
        out.push(PAD);
    }
    Some(out)
}

pub fn name(text: &str) -> Option<String> {
    let out = cut(text);
    (out.chars().count() >= MIN_CHARS).then_some(out)
}

pub fn track_url(raw: &str) -> Option<String> {
    let clean = raw.split('?').next().unwrap_or_default().trim();
    (!clean.is_empty() && clean.len() <= BUTTON_URL_MAX).then(|| clean.to_owned())
}

pub fn large_artwork(url: &str) -> String {
    let Some(dot) = url.rfind('.') else {
        return url.to_owned();
    };
    let (head, ext) = url.split_at(dot);
    let Some(dash) = head.rfind('-') else {
        return url.to_owned();
    };
    let size = &head[dash + 1..];
    if size.is_empty() || size.contains(['.', '/']) || ext.len() < 2 {
        return url.to_owned();
    }
    format!("{}-t500x500{ext}", &head[..dash])
}
