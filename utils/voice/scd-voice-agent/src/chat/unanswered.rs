pub const UNANSWERED_MS: i64 = 20_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveTurn {
    pub id: String,
    pub heard: String,
    pub answered: bool,
}

#[derive(Debug, Clone)]
struct Left {
    id: String,
    heard: String,
    at: i64,
}

#[derive(Debug, Clone)]
pub struct Unanswered {
    keep_ms: i64,
    left: Vec<Left>,
}

impl Default for Unanswered {
    fn default() -> Self {
        Self::new(UNANSWERED_MS)
    }
}

impl Unanswered {
    pub fn new(keep_ms: i64) -> Self {
        Self {
            keep_ms,
            left: Vec::new(),
        }
    }

    pub fn leave(&mut self, turn: &ActiveTurn, at: i64) {
        if turn.answered || self.left.iter().any(|kept| kept.id == turn.id) {
            return;
        }
        self.left.push(Left {
            id: turn.id.clone(),
            heard: turn.heard.clone(),
            at,
        });
    }

    pub fn text(&self, id: &str, heard: &str, now: i64, pending: Option<&ActiveTurn>) -> String {
        let recent: Vec<&Left> = self
            .left
            .iter()
            .filter(|kept| kept.id != id && now - kept.at <= self.keep_ms)
            .collect();
        let mut parts: Vec<&str> = recent.iter().map(|kept| kept.heard.as_str()).collect();
        if let Some(open) = pending
            && open.id != id
            && !open.answered
            && !recent.iter().any(|kept| kept.id == open.id)
        {
            parts.push(open.heard.as_str());
        }
        parts.push(heard);
        parts.join("\n")
    }

    pub fn clear(&mut self) {
        self.left.clear();
    }
}
