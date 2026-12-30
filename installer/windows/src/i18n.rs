use std::collections::HashMap;
use std::sync::OnceLock;

use sc_i18n::Lang;

type Table = HashMap<String, String>;

struct Catalog {
    en: Table,
    ru: Table,
    tr: Table,
    ko: Table,
    pt: Table,
    es: Table,
    fr: Table,
    uk: Table,
    de: Table,
    ar: Table,
    zh: Table,
}

static CATALOG: OnceLock<Catalog> = OnceLock::new();

fn catalog() -> &'static Catalog {
    CATALOG.get_or_init(|| Catalog {
        en: parse_table(include_str!("../locales/en.json")),
        ru: parse_table(include_str!("../locales/ru.json")),
        tr: parse_table(include_str!("../locales/tr.json")),
        ko: parse_table(include_str!("../locales/ko.json")),
        pt: parse_table(include_str!("../locales/pt.json")),
        es: parse_table(include_str!("../locales/es.json")),
        fr: parse_table(include_str!("../locales/fr.json")),
        uk: parse_table(include_str!("../locales/uk.json")),
        de: parse_table(include_str!("../locales/de.json")),
        ar: parse_table(include_str!("../locales/ar.json")),
        zh: parse_table(include_str!("../locales/zh.json")),
    })
}

fn parse_table(raw: &str) -> Table {
    serde_json::from_str(raw).expect("valid locale json")
}

fn table_for(lang: Lang) -> &'static Table {
    let cat = catalog();
    match lang {
        Lang::En => &cat.en,
        Lang::Ru => &cat.ru,
        Lang::Tr => &cat.tr,
        Lang::Ko => &cat.ko,
        Lang::Pt => &cat.pt,
        Lang::Es => &cat.es,
        Lang::Fr => &cat.fr,
        Lang::Uk => &cat.uk,
        Lang::De => &cat.de,
        Lang::Ar => &cat.ar,
        Lang::Zh => &cat.zh,
    }
}

pub fn t(lang: Lang, key: &str) -> String {
    table_for(lang)
        .get(key)
        .or_else(|| catalog().en.get(key))
        .cloned()
        .unwrap_or_else(|| key.to_owned())
}

pub fn t_args(lang: Lang, key: &str, args: &[(&str, &str)]) -> String {
    let mut text = t(lang, key);
    for &(name, value) in args {
        text = text.replace(&format!("{{{name}}}"), value);
    }
    text
}

pub fn all_keys(lang: Lang) -> &'static HashMap<String, String> {
    table_for(lang)
}

pub fn system_lang() -> Lang {
    #[cfg(windows)]
    if let Some(locale) = crate::sys::system_locale_tag() {
        return Lang::parse(&locale);
    }
    for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(val) = std::env::var(var)
            && !val.trim().is_empty()
            && !val.eq_ignore_ascii_case("C")
            && !val.eq_ignore_ascii_case("POSIX")
        {
            return Lang::parse(&val);
        }
    }
    Lang::En
}

pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    const GB: f64 = 1024.0 * 1024.0 * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.1} GB", b / GB)
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else if b >= KB {
        format!("{:.0} KB", b / KB)
    } else {
        format!("{bytes} B")
    }
}

pub fn format_mb_progress(done: u64, total: u64) -> String {
    const MB: f64 = 1024.0 * 1024.0;
    format!("{:.1} / {:.1} MB", done as f64 / MB, total as f64 / MB)
}
