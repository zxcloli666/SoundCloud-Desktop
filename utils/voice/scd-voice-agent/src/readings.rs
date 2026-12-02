use crate::legacy::{READINGS_CAP, Reading};

pub fn key_of(name: &str) -> String {
    name.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

fn latin(text: &str) -> bool {
    text.chars().any(|c| c.is_ascii_alphabetic())
}

fn cyrillic(text: &str) -> bool {
    text.chars()
        .any(|c| matches!(c, 'а'..='я' | 'ё' | 'А'..='Я' | 'Ё'))
}

fn fits(name: &str, said: &str) -> bool {
    latin(name) && !cyrillic(name) && cyrillic(said) && !latin(said)
}

pub fn learned(readings: &[Reading], pairs: &[(String, String)]) -> Vec<Reading> {
    let mut next = readings.to_vec();
    for (name, said) in pairs {
        let key = key_of(name);
        let said = said.split_whitespace().collect::<Vec<_>>().join(" ");
        if !fits(&key, &said) {
            continue;
        }
        next.retain(|r| r.name != key);
        next.push(Reading { name: key, said });
    }
    if next.len() > READINGS_CAP {
        next.drain(..next.len() - READINGS_CAP);
    }
    next
}

pub fn marked(kept: &str) -> Vec<(String, String)> {
    let mut found = Vec::new();
    let mut rest = kept;
    while let Some(start) = rest.find("[[") {
        let after = &rest[start + 2..];
        let Some(end) = after.find("]]") else { break };
        let body = &after[..end];
        if let Some((name, said)) = body.split_once('|')
            && !name.is_empty()
            && !said.is_empty()
            && !name.contains(']')
            && !said.contains(']')
        {
            found.push((name.to_owned(), said.to_owned()));
            rest = &after[end + 2..];
        } else {
            rest = after;
        }
    }
    found
}

fn word(c: char) -> bool {
    c.is_alphanumeric()
}

fn titled(said: &str) -> String {
    let mut out = String::with_capacity(said.len());
    let mut gap = true;
    for c in said.chars() {
        if gap && c.is_lowercase() {
            out.extend(c.to_uppercase());
        } else {
            out.push(c);
        }
        gap = c.is_whitespace() || c == '-';
    }
    out
}

fn replace_word(text: &str, key: &str, with: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let lowered: Vec<char> = chars
        .iter()
        .map(|c| c.to_lowercase().next().unwrap_or(*c))
        .collect();
    let needle: Vec<char> = key.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        let end = i + needle.len();
        let hit = end <= chars.len()
            && lowered[i..end] == needle[..]
            && (i == 0 || !word(chars[i - 1]))
            && (end == chars.len() || !word(chars[end]));
        if hit {
            out.push_str(with);
            i = end;
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    out
}

pub fn spoken(readings: &[Reading], text: &str) -> String {
    let lower = text.to_lowercase();
    let mut known: Vec<&Reading> = readings
        .iter()
        .filter(|r| lower.contains(&r.name))
        .collect();
    known.sort_by_key(|r| std::cmp::Reverse(r.name.chars().count()));
    known.into_iter().fold(text.to_owned(), |out, r| {
        replace_word(&out, &r.name, &titled(&r.said))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reading(name: &str, said: &str) -> Reading {
        Reading {
            name: name.into(),
            said: said.into(),
        }
    }

    fn pair(name: &str, said: &str) -> (String, String) {
        (name.into(), said.into())
    }

    #[test]
    fn a_reading_must_turn_latin_into_cyrillic() {
        let out = learned(
            &[],
            &[
                pair("Skrillex", "скриллекс"),
                pair("Кино", "кино"),
                pair("Muse", "muse"),
                pair("Billie  Eilish", "  били   айлиш "),
            ],
        );
        assert_eq!(
            out,
            vec![
                reading("skrillex", "скриллекс"),
                reading("billie eilish", "били айлиш")
            ]
        );
    }

    #[test]
    fn a_relearned_name_moves_to_the_end() {
        let first = learned(&[], &[pair("Muse", "мьюз"), pair("Pink", "пинк")]);
        let again = learned(&first, &[pair("muse", "мьюз")]);
        assert_eq!(
            again,
            vec![reading("pink", "пинк"), reading("muse", "мьюз")]
        );
    }

    #[test]
    fn the_oldest_go_past_the_cap() {
        let many: Vec<(String, String)> = (0..READINGS_CAP + 5)
            .map(|i| (format!("band{i}x"), "бэнд".to_owned()))
            .collect();
        let out = learned(&[], &many);
        assert_eq!(out.len(), READINGS_CAP);
        assert_eq!(out[0].name, "band5x");
    }

    #[test]
    fn marks_are_read_from_kept_text() {
        let found = marked("Играет [[Muse|мьюз]] и [[Pink|пинк]] а [[bad]] [[x|]]");
        assert_eq!(found, vec![pair("Muse", "мьюз"), pair("Pink", "пинк")]);
    }

    #[test]
    fn speech_swaps_whole_words_with_a_title_case() {
        let readings = [
            reading("muse", "мьюз"),
            reading("billie eilish", "били айлиш"),
        ];
        assert_eq!(spoken(&readings, "Включаю Muse"), "Включаю Мьюз");
        assert_eq!(spoken(&readings, "Музей Museum"), "Музей Museum");
        assert_eq!(
            spoken(&readings, "billie eilish и MUSE."),
            "Били Айлиш и Мьюз."
        );
    }

    #[test]
    fn the_longer_name_goes_first() {
        let readings = [reading("a", "эй"), reading("a b", "эй би")];
        assert_eq!(spoken(&readings, "a b"), "Эй Би");
    }
}
