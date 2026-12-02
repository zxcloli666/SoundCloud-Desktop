use super::stream::Refused;

pub const CHAT_REST_MS: i64 = 30_000;

#[derive(Debug, Clone, Default)]
pub struct Rest {
    state: Option<(String, i64)>,
}

fn rests_on(code: &str) -> bool {
    code == "network" || code == "unavailable"
}

impl Rest {
    pub fn resting(&self, now: i64) -> Option<&str> {
        let (code, until) = self.state.as_ref()?;
        (now < *until).then_some(code.as_str())
    }

    pub fn refused(&self, now: i64) -> Option<Refused> {
        let code = if self.resting(now)? == "unavailable" {
            "unavailable"
        } else {
            "network"
        };
        Some(Refused::new(code))
    }

    pub fn until(&self, now: i64) -> Option<i64> {
        let (_, until) = self.state.as_ref()?;
        (now < *until).then_some(*until)
    }

    pub fn note_failure(&mut self, code: &str, now: i64) {
        if rests_on(code) {
            self.state = Some((code.to_owned(), now + CHAT_REST_MS));
        }
    }

    pub fn clear_if_expired(&mut self, now: i64) {
        if self.state.as_ref().is_some_and(|(_, until)| now >= *until) {
            self.state = None;
        }
    }
}
