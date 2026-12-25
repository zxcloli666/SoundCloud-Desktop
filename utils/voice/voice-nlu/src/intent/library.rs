use super::ctx::{Ctx, Detected};
use crate::lexicon::*;
use crate::types::Intent;

const QUEUE_PREPS: &[&str] = &["в", "во", "конец", "to", "the", "on", "into", "at"];
const WAS: &[&str] = &["было", "была", "был", "были"];

pub fn undo(c: &Ctx) -> Option<Detected> {
    if c.len() > 5 {
        return None;
    }
    let by_word = c.has(UNDO_WORDS);
    let by_phrase = (c.has(&["верни"]) && c.has(&["как"]) && c.has(WAS))
        || (c.has(&["верни"]) && c.has(&["обратно"]) && c.len() <= 2)
        || (c.has(&["не"]) && c.has(&["то"]) && c.len() <= 3)
        || (c.has(&["оставь"]) && c.has(&["как"]) && c.has(WAS))
        || (c.len() == 1 && c.w[0] == "верни");
    let used: Vec<usize> = (0..c.len())
        .filter(|&i| {
            UNDO_WORDS.contains(&c.w[i])
                || WAS.contains(&c.w[i])
                || matches!(
                    c.w[i],
                    "верни"
                        | "оставь"
                        | "обратно"
                        | "как"
                        | "не"
                        | "то"
                        | "действия"
                        | "действие"
                        | "последнее"
                        | "последние"
                )
        })
        .collect();
    if (by_word || by_phrase) && c.stray(&used) == 0 {
        return Some(Detected::new(Intent::Undo, vec![]));
    }
    None
}

const HELP_SET: &[&str] = &[
    "можно",
    "сказать",
    "спросить",
    "что",
    "чего",
    "ты",
    "умеешь",
    "умеете",
    "можешь",
    "можете",
    "чем",
    "помочь",
    "делать",
    "какие",
    "у",
    "тебя",
    "есть",
    "команды",
    "как",
    "тобой",
    "пользоваться",
    "помощь",
    "помоги",
    "помогите",
    "справка",
    "help",
    "возможности",
    "what",
    "can",
    "you",
    "do",
    "мне",
    "покажи",
    "пользоваться",
    "тобой",
];

pub fn help(c: &Ctx) -> Option<Detected> {
    let asked = |w: &str| {
        HELP_SET.contains(&w)
            || PRE.contains(&w)
            || GENERIC.contains(&w)
            || ENDEARMENTS.contains(&w)
    };
    if c.len() > 6 || !c.w.iter().all(|w| asked(w)) {
        return None;
    }
    let ability = c.has(&["умеешь", "умеете", "можешь", "can"]) && c.has(&["что", "чего", "what"]);
    let how = c.has(&["как"]) && c.has_stem(&["пользов"]);
    let commands = c.has(&["команды", "возможности"])
        || (c.has(&["что"]) && c.has(&["можно"]) && c.has(&["сказать", "спросить", "делать"]));
    let direct = c.has(&["помощь", "помоги", "помогите", "справка", "help"]) && !c.has(ENDEARMENTS);
    let of_use = c.has(&["чем"]) && c.has(&["можешь", "можете"]) && c.has(&["помочь"]);
    if ability || how || direct || commands || of_use {
        return Some(Detected::new(Intent::Help, vec![]));
    }
    None
}

pub fn queue(c: &Ctx) -> Option<Detected> {
    if let Some(q) = c.pos_stem(&["очеред", "queue"]) {
        let mut used = vec![q];
        for i in 0..q {
            if QUEUE_PREPS.contains(&c.w[i])
                || ADD_WORDS.contains(&c.w[i])
                || PLAY_STRONG.contains(&c.w[i])
            {
                used.push(i);
            }
        }
        for i in q + 1..c.len() {
            if QUEUE_PREPS.contains(&c.w[i]) && i == q + 1 {
                used.push(i);
            }
        }
        for i in 0..c.len() {
            if (ADD_WORDS.contains(&c.w[i]) || c.w[i] == "to" || c.w[i] == "the")
                && !used.contains(&i)
            {
                used.push(i);
            }
        }
        return Some(Detected::new(Intent::QueueAdd, used));
    }
    let upcoming = c.pos(&["следующим", "следующей", "следующее", "следующей"]);
    if let (Some(k), true) = (upcoming, c.has(PLAY_STRONG)) {
        let mut used = c.all(PLAY_STRONG);
        used.push(k);
        let rest = (0..c.len())
            .filter(|i| !used.contains(i))
            .filter(|&i| !PRE.contains(&c.w[i]) && !GENERIC.contains(&c.w[i]))
            .count();
        if rest > 0 {
            return Some(Detected::new(Intent::QueueAdd, used));
        }
    }
    let queued = |used: &[usize]| {
        let named = |i: &usize| !PRE.contains(&c.w[*i]) && !GENERIC.contains(&c.w[*i]);
        (0..c.len())
            .filter(|i| !used.contains(i))
            .any(|i| named(&i))
    };
    if c.has(PLAY_STRONG) && c.w.last() == Some(&"next") {
        let mut used = c.all(PLAY_STRONG);
        used.push(c.len() - 1);
        if queued(&used) {
            return Some(Detected::new(Intent::QueueAdd, used));
        }
    }
    if let Some(a) = c.pos(&["after"]).filter(|_| c.has(PLAY_STRONG))
        && matches!(c.at(a + 1), "this" | "that" | "it")
    {
        let mut used = vec![a, a + 1];
        used.extend(c.all(PLAY_STRONG));
        if queued(&used) {
            return Some(Detected::new(Intent::QueueAdd, used));
        }
    }
    let after = c.pos(&["после"]);
    if let Some(a) = after {
        let obj = c.at(a + 1);
        if matches!(obj, "этого" | "этой" | "нее" | "неё" | "текущей") {
            let mut used = vec![a, a + 1];
            used.extend(c.all(PLAY_STRONG));
            return Some(Detected::new(Intent::QueueAdd, used));
        }
    }
    if c.has(QUEUE_AFTER) && c.has(PLAY_STRONG) && c.len() > 2 {
        let mut used = c.all(QUEUE_AFTER);
        used.extend(c.all(PLAY_STRONG));
        return Some(Detected::new(Intent::QueueAdd, used));
    }
    None
}

pub fn into_likes(c: &Ctx) -> Option<Detected> {
    let at = c.pos(&["в", "во"])?;
    let target = c.at(at + 1);
    let likes = stem(&["избранн", "любим"], target) || target == "лайки";
    let plays =
        c.w.iter()
            .any(|w| PLAY_STRONG.contains(w) && !THROW_VERBS.contains(w));
    let thrown = c.has(THROW_VERBS) && c.stray(&[at, at + 1]) == 0;
    (likes && !plays && (c.len() <= 3 || thrown)).then(|| Detected::new(Intent::Like, vec![]))
}

const LIKED_THINGS: &[&str] = &["this", "that", "it", "the", "song", "track", "1"];

fn like_as_a_filler(c: &Ctx) -> bool {
    let Some(at) = c.pos(&["like"]) else {
        return false;
    };
    let hedged = at > 0 && LIKE_HEDGES.contains(&c.w[at - 1]);
    hedged && !LIKED_THINGS.contains(&c.at(at + 1))
}

pub fn like(c: &Ctx) -> Option<Detected> {
    if c.len() > 6 || like_as_a_filler(c) {
        return None;
    }
    let unlike_word = c.has(UNLIKE_WORDS) || c.has_stem(&["разлайк", "дизлайк"]);
    let like_word = c.has(LIKE_WORDS)
        || c.w
            .iter()
            .any(|w| w.starts_with("лайк") && !matches!(*w, "лайки" | "лайков"));
    let enjoys = c.has(&["нравится"]) && {
        let used = c.all(&["нравится"]);
        c.stray(&used) == 0
            || c.w
                .iter()
                .all(|w| LIKE_OBJECT.contains(w) || PRE.contains(w) || GENERIC.contains(w))
    };
    let has_kind = c.has(KIND_TRACK)
        || c.has(KIND_ALBUM)
        || c.has(KIND_ARTIST)
        || c.has(KIND_PLAYLIST)
        || c.has(KIND_TRACK_PLURAL);
    let used: Vec<usize> = (0..c.len())
        .filter(|&i| {
            let w = c.w[i];
            w.starts_with("лайк")
                || (PLAY_STRONG.contains(&w) && !has_kind)
                || w.starts_with("понравивш")
                || w.starts_with("избран")
                || w.starts_with("любим")
                || w == "из"
                || w == "нравится"
                || LIKE_WORDS.contains(&w)
                || UNLIKE_WORDS.contains(&w)
                || REMOVE_WORDS.contains(&w)
                || matches!(w, "добавь" | "добавить" | "сохрани" | "save")
        })
        .collect();
    let lone = c.stray(&used) == 0;
    if !lone {
        return None;
    }
    if unlike_word {
        return Some(Detected::new(Intent::Unlike, vec![]));
    }
    if like_word && c.has(REMOVE_WORDS) {
        return Some(Detected::new(Intent::Unlike, vec![]));
    }
    if enjoys && c.has(&["не"]) {
        return Some(Detected::new(Intent::Unlike, vec![]));
    }
    if (c.has(&["из"]) && c.has_stem(&["избранн", "любим", "понравивш"]) && c.has(REMOVE_WORDS))
        || (c.has(REMOVE_WORDS) && c.has(&["из"]) && c.has_stem(&["избран", "лайк"]))
    {
        return Some(Detected::new(Intent::Unlike, vec![]));
    }
    if like_word && !c.has(MINE) {
        return Some(Detected::new(Intent::Like, vec![]));
    }
    if enjoys {
        return Some(Detected::new(Intent::Like, vec![]));
    }
    if c.has_stem(&["избранн", "любим"])
        && c.has(&["добавь", "добавить", "в", "save", "сохрани"])
        && c.has(&["в"])
    {
        return Some(Detected::new(Intent::Like, vec![]));
    }
    None
}

pub fn shuffle(c: &Ctx) -> Option<Detected> {
    if c.len() > 7 {
        return None;
    }
    let word = c.has(SHUFFLE_WORDS) || c.has_stem(&["перемеш", "перемиш", "шафл"]);
    let ordered = c.has(&["порядку"]) && c.has(&["по"]);
    let random_order = c.has_stem(&["случайн"]) && c.has_stem(&["поряд"]);
    if !word && !ordered && !random_order {
        return None;
    }
    let known = |w: &str| {
        SHUFFLE_WORDS.contains(&w)
            || NEGATE.contains(&w)
            || PLAY_STRONG.contains(&w)
            || PRE.contains(&w)
            || GENERIC.contains(&w)
            || TRANSPORT_VERBS.contains(&w)
            || SHUFFLE_FILL.contains(&w)
            || stem(&["перемеш", "перемиш", "шафл", "случайн", "поряд"], w)
    };
    if !c.w.iter().all(|w| known(w)) {
        return None;
    }
    let off = c.has(NEGATE) || c.has(&["off"]) || ordered;
    let on = c.has(&["on"]);
    if off && !on {
        return Some(Detected::new(Intent::ShuffleOff, vec![]));
    }
    Some(Detected::new(Intent::ShuffleOn, vec![]))
}

pub fn repeat(c: &Ctx) -> Option<Detected> {
    if c.len() > 7 {
        return None;
    }
    let circle = |w: &str| matches!(w, "по" | "кругу");
    let round =
        c.has(&["по"]) && c.has(&["кругу"]) && c.w.iter().any(|w| !circle(w) && !PRE.contains(w));
    let asked = |w: &&str| {
        let told = PRESENT_ENDINGS.iter().any(|e| w.ends_with(e));
        stem(&["повтор", "повтар", "зацикл"], w) && !told
    };
    let word = c.has(REPEAT_WORDS) || c.w.iter().any(asked);
    if !word && !round {
        return None;
    }
    let known = |w: &str| {
        REPEAT_WORDS.contains(&w)
            || REPEAT_ALL.contains(&w)
            || PLAY_STRONG.contains(&w)
            || PRE.contains(&w)
            || GENERIC.contains(&w)
            || TRANSPORT_VERBS.contains(&w)
            || REPEAT_FILL.contains(&w)
            || OFF_VERBS.contains(&w)
            || NEGATE.contains(&w)
            || stem(
                &["повтор", "повтар", "зацикл", "плейлист", "очеред", "альбом"],
                w,
            )
    };
    if !c.w.iter().all(|w| known(w)) {
        return None;
    }
    if c.has(NEGATE) || c.has(OFF_VERBS) {
        return Some(Detected::new(Intent::RepeatOff, vec![]));
    }
    let all = c.has(REPEAT_ALL)
        || c.has_stem(&["плейлист", "очеред", "альбом"])
        || c.has(&["playlist", "album", "queue", "everything"]);
    if all && !c.has(&["1", "one", "трек", "песню", "эту", "этот"]) {
        return Some(Detected::new(Intent::RepeatAll, vec![]));
    }
    Some(Detected::new(Intent::RepeatOne, vec![]))
}

pub fn recognize(c: &Ctx) -> Option<Detected> {
    if c.len() == 0 || c.len() > 7 {
        return None;
    }
    let known = |w: &str| {
        RECOGNIZE_DIRECT.contains(&w)
            || RECOGNIZE_VERBS.contains(&w)
            || RECOGNIZE_FILL.contains(&w)
            || PRE.contains(&w)
            || GENERIC.contains(&w)
            || ENDEARMENTS.contains(&w)
    };
    if !c.w.iter().all(|w| known(w)) {
        return None;
    }
    if c.has(RECOGNIZE_DIRECT) {
        return Some(Detected::new(Intent::Recognize, vec![]));
    }
    if c.has(RECOGNIZE_VERBS)
        && (c.has(&[
            "трек",
            "песня",
            "песню",
            "музыка",
            "музыку",
            "композиция",
            "композицию",
            "мелодия",
            "мелодию",
            "track",
            "song",
            "music",
            "играет",
            "звучит",
            "playing",
        ]) || c.len() <= 2)
    {
        return Some(Detected::new(Intent::Recognize, vec![]));
    }
    None
}

pub const NOW_SET: &[&str] = &[
    "что",
    "чё",
    "кто",
    "what",
    "whats",
    "who",
    "whos",
    "это",
    "за",
    "какая",
    "какой",
    "играет",
    "playing",
    "звучит",
    "как",
    "называется",
    "название",
    "поет",
    "исполняет",
    "исполнитель",
    "артист",
    "группа",
    "певец",
    "singer",
    "sings",
    "singing",
    "this",
    "is",
    "song",
    "track",
    "called",
    "right",
    "now",
    "сейчас",
    "эта",
    "этот",
    "песня",
    "трек",
    "музыка",
    "композиция",
    "вообще",
    "там",
    "такой",
    "чей",
    "чья",
    "напомни",
    "автор",
    "зовут",
    "мелодия",
    "мелодию",
];

pub fn now_playing(c: &Ctx) -> Option<Detected> {
    if c.len() > 8 {
        return None;
    }
    if !c.w.iter().all(|w| {
        NOW_SET.contains(w)
            || PRE.contains(w)
            || GENERIC.contains(w)
            || KIND_ARTIST.contains(w)
            || ENDEARMENTS.contains(w)
    }) {
        return None;
    }
    let what = c.has(&[
        "что",
        "what",
        "whats",
        "кто",
        "who",
        "whos",
        "какая",
        "какой",
    ]);
    let playing = c.has(PLAYING_WORDS);
    let song_q = c.has(&["за"])
        && c.has_stem(&[
            "песн",
            "трек",
            "музык",
            "композиц",
            "исполн",
            "артист",
            "групп",
            "певец",
            "мелод",
        ]);
    let english = c.has(&["song", "track"]) && c.has(&["this", "is", "playing", "called"]) && what;
    let named = c.has(&["как"]) && c.has_stem(&["называ"]);
    let which = c.has(&["какой", "какая"]) && c.has_stem(&["трек", "песн", "композиц", "мелод"]);
    let who = c.has(&["кто", "who", "whos"]) && c.has(WHO_WORDS);
    let title = c.has_stem(&["название"]);
    if (what && playing) || song_q || english || named || who || title || which {
        return Some(Detected::new(Intent::NowPlaying, vec![]));
    }
    None
}
