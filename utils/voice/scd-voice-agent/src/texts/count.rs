pub struct Forms(pub &'static str, pub &'static str, pub &'static str);

pub const RU_SECONDS: Forms = Forms("секунду", "секунды", "секунд");
pub const RU_MINUTES: Forms = Forms("минуту", "минуты", "минут");
pub const EN_SECONDS: Forms = Forms("second", "seconds", "seconds");
pub const EN_MINUTES: Forms = Forms("minute", "minutes", "minutes");

pub fn ru(n: u32, forms: &Forms) -> String {
    let (mod10, mod100) = (n % 10, n % 100);
    let form = if mod10 == 1 && mod100 != 11 {
        forms.0
    } else if (2..=4).contains(&mod10) && !(12..=14).contains(&mod100) {
        forms.1
    } else {
        forms.2
    };
    format!("{n} {form}")
}

pub fn en(n: u32, forms: &Forms) -> String {
    format!("{n} {}", if n == 1 { forms.0 } else { forms.2 })
}

pub fn position(
    n: u32,
    count: fn(u32, &Forms) -> String,
    minutes: &Forms,
    seconds: &Forms,
) -> String {
    let (m, s) = (n / 60, n % 60);
    match (m, s) {
        (0, s) => count(s, seconds),
        (m, 0) => count(m, minutes),
        (m, s) => format!("{} {}", count(m, minutes), count(s, seconds)),
    }
}

pub fn clock(n: u32) -> String {
    format!("{}:{:02}", n / 60, n % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn russian_numbers_take_their_forms() {
        let said = |n| ru(n, &RU_SECONDS);
        assert_eq!(said(1), "1 секунду");
        assert_eq!(said(2), "2 секунды");
        assert_eq!(said(5), "5 секунд");
        assert_eq!(said(11), "11 секунд");
        assert_eq!(said(21), "21 секунду");
        assert_eq!(said(112), "112 секунд");
    }

    #[test]
    fn a_position_names_minutes_and_seconds() {
        assert_eq!(position(45, ru, &RU_MINUTES, &RU_SECONDS), "45 секунд");
        assert_eq!(position(120, ru, &RU_MINUTES, &RU_SECONDS), "2 минуты");
        assert_eq!(
            position(61, en, &EN_MINUTES, &EN_SECONDS),
            "1 minute 1 second"
        );
        assert_eq!(clock(65), "1:05");
    }
}
