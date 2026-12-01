const DEFAULT_TEMPLATE: &str = "{artist} - {title}";

pub(crate) fn render(template: &str, artist: &str, title: &str) -> String {
    let template = if template.trim().is_empty() {
        DEFAULT_TEMPLATE
    } else {
        template
    };
    let mut out = String::with_capacity(template.len() + artist.len() + title.len());
    let mut rest = template;
    while let Some(at) = rest.find(['{', '\\']) {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        if let Some(tail) = rest.strip_prefix("{artist}") {
            out.push_str(artist.trim());
            rest = tail;
        } else if let Some(tail) = rest.strip_prefix("{title}") {
            out.push_str(title.trim());
            rest = tail;
        } else if let Some(tail) = rest.strip_prefix("\\n") {
            out.push('\n');
            rest = tail;
        } else {
            let mut chars = rest.chars();
            if let Some(first) = chars.next() {
                out.push(first);
            }
            rest = chars.as_str();
        }
    }
    out.push_str(rest);
    out
}
