mod blunt;
mod ctx;
mod english;
mod guard;
mod indirect;
mod library;
mod play;
mod seek;
mod talk;
mod transport;
mod volume;

use crate::lexicon;
use crate::normalize::Tok;
pub use ctx::{Ctx, Detected};
pub use guard::{Negation, absence, hushing, lyric, negation, orders, remark, retold};

pub fn threat(toks: &[Tok]) -> bool {
    talk::threat_of_the_speaker(&Ctx::new(toks))
}

pub fn indirect_hit(toks: &[Tok]) -> bool {
    indirect::detect(&Ctx::new(toks)).is_some()
}

pub fn asks_to_look(toks: &[Tok]) -> bool {
    play::asks_to_look(&Ctx::new(toks))
}

pub fn detect(toks: &[Tok]) -> Detected {
    let c = Ctx::new(toks);
    if c.len() == 0 {
        return Detected::none();
    }
    if c.has(lexicon::WATCH) || c.w.iter().any(|w| lexicon::stem(lexicon::DEVICES, w)) {
        return Detected::blocked();
    }
    let next_time =
        c.w.windows(2)
            .any(|p| lexicon::stem(lexicon::NEXT_STRONG, p[0]) && p[1] == "раз");
    let sarcasm = c.has(&["еще"]) && c.has(&["раз"]) && c.has(lexicon::JUNK);
    if next_time || sarcasm || talk::sentence(&c) {
        return Detected::blocked();
    }
    if let Some(d) = indirect::detect(&c) {
        return d;
    }
    if let Some(d) = library::undo(&c) {
        return d;
    }
    if let Some(d) = library::help(&c) {
        return d;
    }
    if let Some(d) = library::queue(&c) {
        return d;
    }
    if play::forced(&c) {
        return play::detect(&c, true);
    }
    if let Some(d) = volume::detect(&c) {
        return d;
    }
    if let Some(d) = seek::detect(&c) {
        return d;
    }
    if let Some(d) = library::into_likes(&c) {
        return d;
    }
    if let Some(d) = play::content(&c) {
        return d;
    }
    if !play::asks_to_look(&c)
        && let Some(d) = library::like(&c)
    {
        return d;
    }
    if let Some(d) = library::shuffle(&c) {
        return d;
    }
    if let Some(d) = library::repeat(&c) {
        return d;
    }
    if let Some(d) = library::recognize(&c) {
        return d;
    }
    if let Some(d) = library::now_playing(&c) {
        return d;
    }
    if let Some(d) = transport::detect(&c) {
        return d;
    }
    play::detect(&c, false)
}

pub fn fuzzy_fix(toks: &[Tok]) -> Option<Vec<Tok>> {
    let mut changed = false;
    let fixed: Vec<Tok> = toks
        .iter()
        .enumerate()
        .map(
            |(i, t)| match closest(&t.w, toks.get(i + 1).is_some_and(|n| n.w == "бы")) {
                Some(target) => {
                    changed = true;
                    Tok {
                        w: target.to_string(),
                        amb: t.amb,
                    }
                }
                None => t.clone(),
            },
        )
        .collect();
    changed.then_some(fixed)
}

fn closest(w: &str, subjunctive: bool) -> Option<&'static str> {
    let len = w.chars().count();
    let past = !subjunctive && (w.ends_with('л') || w.ends_with("ла") || w.ends_with("ли"));
    if past || len < 5 || lexicon::is_known(w) || w.chars().any(|c| c.is_ascii_digit()) {
        return None;
    }
    let limit = if len >= 8 { 2 } else { 1 };
    let mut best: Option<(&'static str, usize)> = None;
    let targets = lexicon::FUZZY_TARGETS
        .iter()
        .filter(|t| !first_person(w) || first_person(t));
    for &target in targets {
        let d = edit_distance(w, target);
        if d <= limit && best.is_none_or(|(_, b)| d < b) {
            best = Some((target, d));
        }
    }
    best.map(|(t, _)| t)
}

fn first_person(w: &str) -> bool {
    w.ends_with('у') || w.ends_with('ю')
}

const EDIT_STACK: usize = 64;

fn edit_slice<T: PartialEq>(a: &[T], b: &[T]) -> usize {
    if a == b {
        return 0;
    }
    let mut stack = [0usize; EDIT_STACK + 1];
    let mut heap = Vec::new();
    let row: &mut [usize] = if b.len() <= EDIT_STACK {
        &mut stack[..=b.len()]
    } else {
        heap.resize(b.len() + 1, 0);
        &mut heap
    };
    for (j, slot) in row.iter_mut().enumerate() {
        *slot = j;
    }
    for (i, ai) in a.iter().enumerate() {
        let mut diag = row[0];
        row[0] = i + 1;
        for (j, bj) in b.iter().enumerate() {
            let prev_up = row[j + 1];
            let cost = usize::from(ai != bj);
            let best = (prev_up + 1).min(row[j] + 1).min(diag + cost);
            diag = prev_up;
            row[j + 1] = best;
        }
    }
    row[b.len()]
}

fn edit_slice_bounded<T: PartialEq>(a: &[T], b: &[T], max_d: usize) -> Option<usize> {
    if a == b {
        return Some(0);
    }
    if a.len().abs_diff(b.len()) > max_d {
        return None;
    }
    let mut stack = [0usize; EDIT_STACK + 1];
    let mut heap = Vec::new();
    let row: &mut [usize] = if b.len() <= EDIT_STACK {
        &mut stack[..=b.len()]
    } else {
        heap.resize(b.len() + 1, 0);
        &mut heap
    };
    for (j, slot) in row.iter_mut().enumerate() {
        *slot = j;
    }
    for (i, ai) in a.iter().enumerate() {
        let mut diag = row[0];
        row[0] = i + 1;
        let mut row_min = row[0];
        for (j, bj) in b.iter().enumerate() {
            let prev_up = row[j + 1];
            let cost = usize::from(ai != bj);
            let best = (prev_up + 1).min(row[j] + 1).min(diag + cost);
            diag = prev_up;
            row[j + 1] = best;
            if best < row_min {
                row_min = best;
            }
        }
        if row_min > max_d {
            return None;
        }
    }
    (row[b.len()] <= max_d).then_some(row[b.len()])
}

pub fn edit_distance(a: &str, b: &str) -> usize {
    if a == b {
        return 0;
    }
    if a.is_ascii() && b.is_ascii() {
        return edit_slice(a.as_bytes(), b.as_bytes());
    }
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    edit_slice(&a, &b)
}

pub fn edit_distance_bounded(a: &str, b: &str, max_d: usize) -> Option<usize> {
    if a == b {
        return Some(0);
    }
    if a.is_ascii() && b.is_ascii() {
        return edit_slice_bounded(a.as_bytes(), b.as_bytes(), max_d);
    }
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    edit_slice_bounded(&a, &b, max_d)
}
