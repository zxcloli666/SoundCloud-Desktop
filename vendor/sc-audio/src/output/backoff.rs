use std::time::Duration;

pub const RECONNECT_DELAY: Duration = Duration::from_millis(500);
pub const MAX_RECONNECT_DELAY: Duration = Duration::from_secs(10);
const RECONNECT_BACKOFF_WINDOW: Duration = Duration::from_secs(30);

pub fn next_delay(current: Duration, since_last_reconnect: Option<Duration>) -> Duration {
    match since_last_reconnect {
        Some(elapsed) if elapsed < RECONNECT_BACKOFF_WINDOW => {
            (current * 2).min(MAX_RECONNECT_DELAY)
        }
        _ => RECONNECT_DELAY,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_reconnect_waits_the_base_delay() {
        assert_eq!(
            next_delay(RECONNECT_DELAY, None),
            Duration::from_millis(500)
        );
    }

    #[test]
    fn quick_repeats_double_the_delay_up_to_the_cap() {
        let soon = Some(Duration::from_secs(2));
        let mut delay = RECONNECT_DELAY;
        let mut seen = Vec::new();
        for _ in 0..7 {
            delay = next_delay(delay, soon);
            seen.push(delay.as_millis());
        }
        assert_eq!(seen, [1_000, 2_000, 4_000, 8_000, 10_000, 10_000, 10_000]);
    }

    #[test]
    fn a_long_quiet_spell_resets_the_delay() {
        let late = Some(Duration::from_secs(60));
        assert_eq!(next_delay(Duration::from_secs(8), late), RECONNECT_DELAY);
    }
}
