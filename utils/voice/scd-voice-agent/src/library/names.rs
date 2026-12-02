use std::collections::HashMap;

use super::owned::OwnedTrack;
use crate::legacy::Reading;
use crate::readings::key_of;
use crate::types::VoiceLanguage;

pub const MOST_SPOKEN: usize = 200;

pub type Heard = HashMap<String, Vec<String>>;

fn latin(text: &str) -> bool {
    text.chars().any(|c| c.is_ascii_alphabetic())
}

fn cyrillic(text: &str) -> bool {
    text.chars()
        .any(|c| matches!(c, 'а'..='я' | 'ё' | 'А'..='Я' | 'Ё'))
}

pub fn unspoken(language: VoiceLanguage, name: &str) -> bool {
    let (latin, cyrillic) = (latin(name), cyrillic(name));
    match language {
        VoiceLanguage::Ru => latin && !cyrillic,
        VoiceLanguage::En => cyrillic && !latin,
    }
}

pub fn library_names(
    language: VoiceLanguage,
    artists: &[String],
    tracks: &[OwnedTrack],
) -> Vec<String> {
    let named = artists
        .iter()
        .chain(tracks.iter().flat_map(|track| [&track.name, &track.artist]));
    let mut seen: Vec<String> = Vec::new();
    let mut out = Vec::new();
    for name in named {
        let key = key_of(name);
        if key.is_empty() || seen.contains(&key) || !unspoken(language, name) {
            continue;
        }
        seen.push(key);
        out.push(name.clone());
    }
    out
}

pub fn with_asked(heard: &Heard, asked: &[Reading]) -> Heard {
    let mut joined = heard.clone();
    for reading in asked {
        let mut said = vec![reading.said.clone()];
        for old in heard.get(&reading.name).into_iter().flatten() {
            if !said.contains(old) {
                said.push(old.clone());
            }
        }
        joined.insert(reading.name.clone(), said);
    }
    joined
}

pub fn spoken_names(
    language: VoiceLanguage,
    asked: &[Reading],
    artists: &[String],
    favourite: &[OwnedTrack],
    heard: &Heard,
) -> Vec<String> {
    let said = |name: &str| -> Vec<String> {
        if unspoken(language, name) {
            heard.get(&key_of(name)).cloned().unwrap_or_default()
        } else {
            vec![name.to_owned()]
        }
    };
    let recent = asked.iter().rev().map(|reading| reading.said.clone());
    let named = recent
        .chain(artists.iter().flat_map(|name| said(name)))
        .chain(favourite.iter().flat_map(|track| said(&track.name)));
    let mut kept: Vec<String> = Vec::new();
    for name in named {
        if !name.trim().is_empty() && !kept.contains(&name) {
            kept.push(name);
        }
    }
    kept.truncate(MOST_SPOKEN);
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track(name: &str, artist: &str) -> OwnedTrack {
        OwnedTrack {
            id: name.into(),
            name: name.into(),
            artist: artist.into(),
            plays: 0,
            said: Vec::new(),
            artist_said: Vec::new(),
        }
    }

    fn reading(name: &str, said: &str) -> Reading {
        Reading {
            name: name.into(),
            said: said.into(),
        }
    }

    #[test]
    fn a_name_is_unspoken_when_it_is_in_the_other_script() {
        assert!(unspoken(VoiceLanguage::Ru, "Muse"));
        assert!(!unspoken(VoiceLanguage::Ru, "Кино"));
        assert!(!unspoken(VoiceLanguage::Ru, "Кино Kino"));
        assert!(!unspoken(VoiceLanguage::Ru, "1234"));
        assert!(unspoken(VoiceLanguage::En, "Кино"));
        assert!(!unspoken(VoiceLanguage::En, "Muse"));
    }

    #[test]
    fn the_names_to_ask_are_unique_and_in_order() {
        let tracks = [
            track("Uprising", "Muse"),
            track("Песня", "Кино"),
            track("uprising", "MUSE"),
        ];
        let names = library_names(VoiceLanguage::Ru, &["Pink".into(), "muse".into()], &tracks);
        assert_eq!(names, ["Pink", "muse", "Uprising"]);
    }

    #[test]
    fn learned_readings_come_first_in_the_heard() {
        let mut heard = Heard::new();
        heard.insert("muse".into(), vec!["мьюз".into(), "муз".into()]);
        heard.insert("pink".into(), vec!["пинк".into()]);
        let joined = with_asked(&heard, &[reading("muse", "муз"), reading("moby", "моби")]);
        assert_eq!(joined["muse"], ["муз", "мьюз"]);
        assert_eq!(joined["moby"], ["моби"]);
        assert_eq!(joined["pink"], ["пинк"]);
    }

    #[test]
    fn spoken_names_start_with_the_newest_readings() {
        let mut heard = Heard::new();
        heard.insert("muse".into(), vec!["мьюз".into()]);
        heard.insert("uprising".into(), vec!["апрайзинг".into()]);
        let asked = [reading("a", "старое"), reading("b", "новое")];
        let names = spoken_names(
            VoiceLanguage::Ru,
            &asked,
            &["Muse".into(), "Кино".into(), "Unknown".into()],
            &[track("Uprising", "Muse"), track("Песня", "Кино")],
            &heard,
        );
        assert_eq!(
            names,
            ["новое", "старое", "мьюз", "Кино", "апрайзинг", "Песня"]
        );
    }

    #[test]
    fn the_spoken_list_is_capped() {
        let artists: Vec<String> = (0..MOST_SPOKEN + 50).map(|n| format!("Имя{n}")).collect();
        let names = spoken_names(VoiceLanguage::Ru, &[], &artists, &[], &Heard::new());
        assert_eq!(names.len(), MOST_SPOKEN);
    }
}
