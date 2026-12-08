use sc_i18n::Lang;

pub fn resolve_lang(raw: &str) -> Lang {
    Lang::parse(raw)
}

pub fn t(lang: Lang, key: &str) -> String {
    sc_i18n::text(lang, key)
}

pub fn t_args(lang: Lang, key: &str, args: &[(&str, &str)]) -> String {
    sc_i18n::text_with(lang, key, args)
}

pub fn format_duration(seconds: f64) -> String {
    if !seconds.is_finite() || seconds <= 0.0 {
        return "0:00".to_owned();
    }
    let total = seconds.floor() as u64;
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let s = total % 60;
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

pub fn format_countdown(seconds: u64) -> String {
    let h = seconds / 3600;
    let m = (seconds % 3600) / 60;
    let s = seconds % 60;
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

pub fn format_short_date(lang: Lang, epoch_ms: u64) -> String {
    let days = (epoch_ms / 86_400_000) as i64;
    let (month, day) = civil_month_day(days);
    let month_key = match month {
        1 => "tray.month_1",
        2 => "tray.month_2",
        3 => "tray.month_3",
        4 => "tray.month_4",
        5 => "tray.month_5",
        6 => "tray.month_6",
        7 => "tray.month_7",
        8 => "tray.month_8",
        9 => "tray.month_9",
        10 => "tray.month_10",
        11 => "tray.month_11",
        _ => "tray.month_12",
    };
    let month_label = t(lang, month_key);
    let day_str = day.to_string();
    t_args(
        lang,
        "tray.date_short",
        &[("month", &month_label), ("day", &day_str)],
    )
}

fn civil_month_day(days_since_epoch: i64) -> (u32, u32) {
    let z = days_since_epoch + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (m as u32, d as u32)
}
