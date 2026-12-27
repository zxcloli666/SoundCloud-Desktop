const PAUSE_GAP_CS: u64 = 100;

pub(super) struct TimedLine<'a> {
    pub text: &'a str,
    pub start_cs: u64,
    pub end_cs: u64,
    pub word_tags: Option<Vec<(usize, u64)>>,
}

pub(super) fn render_lines(
    lines: &[TimedLine<'_>],
    body: impl Fn(&TimedLine<'_>) -> String,
) -> String {
    let mut rows = Vec::with_capacity(lines.len() * 2);
    for (idx, line) in lines.iter().enumerate() {
        if let Some(prev) = idx.checked_sub(1).map(|i| &lines[i])
            && line.start_cs.saturating_sub(prev.end_cs) >= PAUSE_GAP_CS
        {
            rows.push(format!("[{}]", clock(prev.end_cs)));
        }
        rows.push(format!("[{}]{}", clock(line.start_cs), body(line)));
    }
    rows.join("\n")
}

pub(super) fn tagged_line(line: &TimedLine<'_>) -> String {
    let Some(tags) = &line.word_tags else {
        return line.text.to_owned();
    };
    let mut out = String::with_capacity(line.text.len() + (tags.len() + 1) * 11);
    let mut cursor = 0usize;
    for &(offset, cs) in tags {
        out.push_str(&line.text[cursor..offset]);
        out.push_str(&format!("<{}>", clock(cs)));
        cursor = offset;
    }
    out.push_str(&line.text[cursor..]);
    out.push_str(&format!("<{}>", clock(line.end_cs)));
    out
}

pub(super) fn to_cs(ms: i64) -> u64 {
    ((ms.max(0) + 5) / 10) as u64
}

fn clock(cs: u64) -> String {
    format!("{:02}:{:02}.{:02}", cs / 6000, (cs / 100) % 60, cs % 100)
}
