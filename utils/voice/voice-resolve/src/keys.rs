use crate::entity::{Entity, Said};
use voice_nlu::{Kind, Variant, fold, skeleton, word_ends};

type Grams = Vec<(char, char)>;

fn grams(key: &str) -> Grams {
    let sk: Vec<char> = skeleton(key).chars().collect();
    let mut out: Grams = sk.windows(2).map(|w| (w[0], w[1])).collect();
    out.sort();
    out.dedup();
    out
}

fn dice(a: &Grams, b: &Grams) -> f32 {
    if a.is_empty() || b.is_empty() {
        return 1.0;
    }
    let (mut i, mut j, mut shared) = (0, 0, 0);
    while i < a.len() && j < b.len() {
        match a[i].cmp(&b[j]) {
            std::cmp::Ordering::Equal => {
                shared += 1;
                i += 1;
                j += 1;
            }
            std::cmp::Ordering::Less => i += 1,
            std::cmp::Ordering::Greater => j += 1,
        }
    }
    2.0 * shared as f32 / (a.len() + b.len()) as f32
}

pub struct Keys {
    grams: Vec<Grams>,
    name_grams: Vec<Grams>,
    names: Vec<(String, f32)>,
    artist: Option<String>,
    artist_parts: Vec<String>,
    own_artist_name: bool,
    kind: Kind,
}

fn credits(name: &str) -> Vec<String> {
    let mut parts = vec![name.to_string()];
    for sep in [
        " & ", " feat. ", " feat ", " ft. ", " x ", ", ", " и ", " and ",
    ] {
        if name.contains(sep) {
            parts = parts
                .iter()
                .flat_map(|p| {
                    p.split(sep)
                        .map(|s| s.trim().to_string())
                        .collect::<Vec<_>>()
                })
                .collect();
        }
    }
    if parts.len() == 1 {
        parts.clear();
    }
    parts
}

fn name_words(name: &str) -> Vec<&str> {
    let words: Vec<&str> = name
        .split(|c: char| c.is_whitespace() || c == '-')
        .filter(|w| !w.is_empty())
        .collect();
    if words.len() < 2 {
        return Vec::new();
    }
    words
        .into_iter()
        .filter(|w| w.chars().count() >= 4 && w.chars().all(char::is_alphabetic))
        .collect()
}

fn without_parens(name: &str) -> Option<String> {
    let open = name.find('(')?;
    let head = name[..open].trim();
    (!head.is_empty()).then(|| head.to_string())
}

const DASHES: &[&str] = &[" - ", " — ", " – "];

fn halves(e: &Entity) -> Option<(&str, &str)> {
    let cut = DASHES.iter().find_map(|dash| e.name.split_once(dash))?;
    (e.kind != Kind::Artist).then_some(cut)
}

fn parts_swapped(e: &Entity) -> Option<String> {
    let (first, second) = halves(e)?;
    Some(format!("{second} {first}"))
}

fn title_beside_its_artist(e: &Entity) -> Option<&str> {
    let (first, second) = halves(e)?;
    let by = fold(e.artist.as_deref()?);
    let credits = |half: &str| near(&fold(half), &by) >= CREDIT_MIN;
    match (credits(first), credits(second)) {
        (true, false) => Some(second),
        (false, true) => Some(first),
        _ => None,
    }
}

impl Keys {
    pub fn new(e: &Entity) -> Keys {
        let mut names = vec![(fold(&e.name), 1.0)];
        if let Some(head) = without_parens(&e.name) {
            names.push((fold(&head), 1.0));
        }
        if let Some(turned) = parts_swapped(e) {
            names.push((fold(&turned), 1.0));
        }
        if let Some(title) = title_beside_its_artist(e) {
            names.push((fold(title), 1.0));
        }
        for a in &e.aliases {
            names.push((fold(a), CALLED));
        }
        if e.kind == Kind::Artist {
            for part in credits(&e.name) {
                names.push((fold(&part), 0.95));
            }
            for word in name_words(&e.name) {
                names.push((fold(word), ONE_WORD));
            }
        }
        names.retain(|(k, _)| !k.is_empty());
        let artist = e.artist.as_deref().map(fold);
        let mut all = Vec::new();
        let mut name_grams = Vec::new();
        for (n, _) in &names {
            name_grams.push(grams(n));
            all.push(grams(n));
            if let Some(a) = &artist {
                all.push(grams(&format!("{a}{n}")));
                all.push(grams(&format!("{n}{a}")));
            }
        }
        Keys {
            grams: all,
            name_grams,
            names,
            artist: e.artist.as_deref().map(fold),
            artist_parts: e
                .artist
                .as_deref()
                .map(|a| {
                    credits(a)
                        .iter()
                        .map(|p| fold(p))
                        .chain(name_words(a).into_iter().map(fold))
                        .chain(e.artist_aliases.iter().map(|x| fold(x)))
                        .collect()
                })
                .unwrap_or_default(),
            own_artist_name: e.kind == Kind::Artist,
            kind: e.kind,
        }
    }

    fn plausible(&self, v: &QueryKeys) -> bool {
        if self.grams.iter().any(|g| dice(&v.grams, g) >= 0.2) {
            return true;
        }
        match &v.title_grams {
            Some(t) => self.name_grams.iter().any(|g| dice(t, g) >= 0.2),
            None => false,
        }
    }

    fn fallback_sim(&self, v: &QueryKeys, floor: f32) -> f32 {
        if !self.own_artist_name {
            return 0.0;
        }
        let weight = |w: f32| if w < CALLED { ONE_WORD } else { w };
        let mut best = if floor > 0.0 {
            (floor / FALLBACK_FACTOR - 1e-5).max(0.0)
        } else {
            0.0
        };
        let mut found = false;
        for (name, w) in &self.names {
            let wt = weight(*w);
            if wt >= best {
                let s = near_above(&v.text, name, best / wt) * wt;
                if s > best || (!found && s >= best && floor == 0.0) {
                    best = s;
                    found = true;
                }
            }
        }
        if found { best * FALLBACK_FACTOR } else { 0.0 }
    }

    pub fn sim(&self, v: &QueryKeys) -> f32 {
        self.sim_above(v, 0.0)
    }

    pub fn sim_above(&self, v: &QueryKeys, floor: f32) -> f32 {
        if !self.plausible(v) {
            return 0.0;
        }
        if v.alias_kind
            .is_some_and(|k| v.title.is_none() && k != self.kind)
        {
            return 0.0;
        }
        if v.fallback {
            return self.fallback_sim(v, floor);
        }
        let mut scale = 1.0f32;
        if v.alias_kind.is_some() {
            scale *= ALIAS_FACTOR;
        }
        if v.kept {
            scale *= 1.06;
        }
        if v.lemmatized {
            scale *= 0.96;
        }
        let raw_floor = if floor > 0.0 {
            (floor / scale - 1e-5).max(0.0)
        } else {
            0.0
        };
        let mut best = raw_floor;
        let mut found = false;
        let mut scratch = String::new();
        for (name, w) in &self.names {
            if *w >= best {
                let s = near_above(&v.text, name, best / *w) * w;
                if s > best || (!found && s >= raw_floor) {
                    best = s;
                    found = true;
                }
            }
            if let Some(artist) = &self.artist {
                if *w >= best {
                    let s = combo(v, artist, name, best / *w, &mut scratch) * w;
                    if s > best || (!found && s >= raw_floor) {
                        best = s;
                        found = true;
                    }
                }
                let pw = w * 0.95;
                if pw >= best {
                    for part in &self.artist_parts {
                        if pw < best {
                            break;
                        }
                        let s = combo(v, part, name, best / pw, &mut scratch) * pw;
                        if s > best || (!found && s >= raw_floor) {
                            best = s;
                            found = true;
                        }
                    }
                }
            }
        }
        if let (Some(qa), Some(qt)) = (&v.artist, &v.title) {
            let st = self.titled_above(qt, best);
            if st >= best {
                let lone = if self.own_artist_name { 0.0 } else { 0.2 };
                let sa = self.by(qa).unwrap_or(lone);
                let s = st * (0.35 + 0.65 * sa);
                if s > best || (!found && s >= raw_floor) {
                    best = s;
                    found = true;
                }
            }
        }
        if !found {
            return 0.0;
        }
        best * scale
    }

    pub fn credited(&self, v: &QueryKeys) -> bool {
        let said = v.alias_kind.is_none_or(|kind| kind == Kind::Artist);
        let (Some(artist), Some(title), true) = (&v.artist, &v.title, said) else {
            return false;
        };
        let credits = |part: &String| self.by(part).is_some_and(|sim| sim >= CREDIT_MIN);
        credits(artist) || credits(title)
    }

    pub fn said(&self, v: &QueryKeys) -> Option<Said> {
        if v.fallback || v.alias_kind.is_some() {
            return None;
        }
        if v.title.is_none() && self.titled(&v.text) >= SAID_MIN {
            return Some(Said {
                name: v.spoken.name.clone(),
                artist: None,
            });
        }
        let (Some(qa), Some(qt)) = (&v.artist, &v.title) else {
            return None;
        };
        let named = self.titled(qt) >= SAID_MIN;
        let credited = self
            .artist
            .as_ref()
            .is_some_and(|a| near(qa, a) >= SAID_MIN);
        (named || credited).then(|| Said {
            name: v.spoken.name.clone().filter(|_| named),
            artist: v.spoken.artist.clone().filter(|_| credited),
        })
    }

    fn titled(&self, title: &str) -> f32 {
        self.titled_above(title, 0.0)
    }

    fn titled_above(&self, title: &str, floor: f32) -> f32 {
        let mut best = floor;
        let mut found = false;
        for (name, w) in &self.names {
            if *w >= best {
                let s = near_above(title, name, best / *w) * w;
                if s > best || (!found && s >= floor) {
                    best = s;
                    found = true;
                }
            }
        }
        if found { best } else { 0.0 }
    }

    fn by(&self, artist: &str) -> Option<f32> {
        let whole = near(artist, self.artist.as_ref()?);
        let parts = self.artist_parts.iter().map(|p| near(artist, p) * 0.95);
        Some(parts.fold(whole, f32::max))
    }
}

const CALLED: f32 = 0.97;
const ONE_WORD: f32 = 0.9;
const STRICT_SLACK: f32 = 0.2;
const CREDIT_MIN: f32 = 0.88;
const SAID_MIN: f32 = 0.75;
const SAID_EXACT: f32 = 0.95;
const WEAK_HALF: f32 = 0.5;
const FALLBACK_FACTOR: f32 = 0.92;
const ALIAS_FACTOR: f32 = 0.96;
const CREDIT_LIFT: f32 = 1.03;
const WEAK_MIN_CHARS: usize = 6;

pub fn near(a: &str, b: &str) -> f32 {
    voice_nlu::similarity(a, b).min(voice_nlu::strict_similarity(a, b) + STRICT_SLACK)
}

fn char_len(s: &str) -> usize {
    if s.is_ascii() {
        s.len()
    } else {
        s.chars().count()
    }
}

fn near_above(a: &str, b: &str, floor: f32) -> f32 {
    if floor <= 0.0 {
        return near(a, b);
    }
    let la = char_len(a);
    let lb = char_len(b);
    let longest = la.max(lb);
    if longest == 0 {
        return 0.0;
    }
    if (la.min(lb) as f32) / (longest as f32) + STRICT_SLACK < floor {
        return 0.0;
    }
    let Some(strict) = voice_nlu::strict_similarity_at_least(a, b, floor - STRICT_SLACK) else {
        return 0.0;
    };
    let strict_cap = strict + STRICT_SLACK;
    if strict_cap < floor {
        return 0.0;
    }
    voice_nlu::similarity(a, b).min(strict_cap)
}

fn concat_into<'a>(buf: &'a mut String, first: &str, second: &str) -> &'a str {
    buf.clear();
    buf.push_str(first);
    buf.push_str(second);
    buf.as_str()
}

fn combo(query: &QueryKeys, artist: &str, name: &str, floor: f32, scratch: &mut String) -> f32 {
    let q = query.text.as_str();
    let total = query.chars.len();
    if total < 3 {
        return 0.0;
    }
    let min_close = 0.5f32;
    let ab_len = char_len(artist) + char_len(name);
    let longest = total.max(ab_len);
    if (total.min(ab_len) as f32) / (longest as f32) + STRICT_SLACK < min_close {
        return 0.0;
    }
    let c1 = near_above(q, concat_into(scratch, artist, name), min_close);
    let c2 = near_above(q, concat_into(scratch, name, artist), c1.max(min_close));
    let close = c1.max(c2);
    if close < min_close {
        return 0.0;
    }
    let mut best = 0.0f32;
    let ascii = q.is_ascii();
    for (first, second) in [(artist, name), (name, artist)] {
        let l1 = char_len(first);
        let l2 = char_len(second);
        let lo = l1.saturating_sub(3).max(1);
        let hi = (l1 + 3).min(total - 1);
        for p in (lo..=hi).filter(|p| query.meets_at(*p)) {
            let (s1, s2) = if ascii {
                let s1 = near_above(&q[..p], first, WEAK_HALF);
                if s1 < WEAK_HALF {
                    continue;
                }
                let s2 = near_above(&q[p..], second, WEAK_HALF);
                if s2 < WEAK_HALF {
                    continue;
                }
                (s1, s2)
            } else {
                let left: String = query.chars[..p].iter().collect();
                let s1 = near_above(&left, first, WEAK_HALF);
                if s1 < WEAK_HALF {
                    continue;
                }
                let right: String = query.chars[p..].iter().collect();
                let s2 = near_above(&right, second, WEAK_HALF);
                if s2 < WEAK_HALF {
                    continue;
                }
                (s1, s2)
            };
            let (exact, other) = (s1.max(s2), s1.min(s2));
            let long = l1.min(l2) >= WEAK_MIN_CHARS;
            let said = exact >= SAID_EXACT && long;
            if other < WEAK_HALF || (other < 0.6 && !said) {
                continue;
            }
            let (w1, w2) = (l1 as f32, l2 as f32);
            let split = (s1 * w1 + s2 * w2) / (w1 + w2);
            best = best.max(if said {
                split.max((close * CREDIT_LIFT).min(1.0))
            } else {
                split
            });
        }
    }
    if best > floor { best } else { 0.0 }
}

pub struct QueryKeys {
    pub text: String,
    pub artist: Option<String>,
    pub title: Option<String>,
    pub spoken: Said,
    pub kept: bool,
    pub lemmatized: bool,
    pub fallback: bool,
    pub alias_kind: Option<Kind>,
    chars: Vec<char>,
    grams: Grams,
    title_grams: Option<Grams>,
    word_ends: Vec<usize>,
}

impl QueryKeys {
    pub fn new(v: &Variant) -> QueryKeys {
        let text = fold(&v.text);
        let title = v.title.as_deref().map(fold);
        let chars: Vec<char> = text.chars().collect();
        QueryKeys {
            grams: grams(&text),
            title_grams: title.as_deref().map(grams),
            word_ends: word_ends(&v.text),
            chars,
            text,
            artist: v.artist.as_deref().map(fold),
            title,
            spoken: Said {
                name: v.title.clone().or_else(|| Some(v.text.clone())),
                artist: v.artist.clone(),
            },
            kept: v.kept_fillers,
            lemmatized: v.lemmatized,
            fallback: v.fallback,
            alias_kind: v.alias_kind,
        }
    }

    fn meets_at(&self, split: usize) -> bool {
        self.word_ends.len() < 2 || self.word_ends.contains(&split)
    }

    pub fn edge_words(&self) -> Vec<String> {
        let chars: Vec<char> = self.text.chars().collect();
        let ends = &self.word_ends;
        if ends.len() < 2 {
            return Vec::new();
        }
        let first = ends[0].min(chars.len());
        let last = ends[ends.len() - 2].min(chars.len());
        vec![
            chars[..first].iter().collect(),
            chars[last..].iter().collect(),
        ]
    }

    pub fn names_an_artist(&self) -> bool {
        self.alias_kind == Some(Kind::Artist) && self.title.is_none() && !self.fallback
    }

    pub fn list(variants: &[Variant]) -> Vec<QueryKeys> {
        let mut out: Vec<QueryKeys> = Vec::new();
        for v in variants {
            let q = QueryKeys::new(v);
            match out.iter_mut().find(|o| {
                o.text == q.text
                    && o.artist == q.artist
                    && o.title == q.title
                    && o.fallback == q.fallback
                    && o.alias_kind == q.alias_kind
            }) {
                Some(o) => {
                    o.kept |= q.kept;
                    o.lemmatized &= q.lemmatized;
                }
                None => out.push(q),
            }
        }
        out
    }
}

pub fn best_sim(keys: &Keys, queries: &[QueryKeys], min_sim: f32) -> f32 {
    let mut best = min_sim;
    let mut found = false;
    for q in queries {
        let floor = if found { best } else { min_sim };
        let sim = keys.sim_above(q, floor);
        if sim > best || (!found && sim >= min_sim) {
            best = sim;
            found = true;
        }
    }
    if found { best } else { 0.0 }
}

pub fn best_match<'a>(keys: &Keys, queries: &'a [QueryKeys]) -> (f32, Option<&'a QueryKeys>) {
    let mut best = (0.0f32, None);
    for q in queries {
        let sim = keys.sim_above(q, best.0);
        if sim > best.0 {
            best = (sim, Some(q));
        }
    }
    best
}
