#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusLine {
    Name,
    State,
    Details,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Button {
    pub label: String,
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Party {
    pub id: String,
    pub size: i32,
    pub max: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Activity {
    pub name: Option<String>,
    pub details: Option<String>,
    pub state: Option<String>,
    pub status_line: StatusLine,
    pub large_image: String,
    pub large_text: Option<String>,
    pub start: Option<i64>,
    pub end: Option<i64>,
    pub party: Option<Party>,
    pub button: Option<Button>,
}

const DRIFT_SECS: u64 = 2;

impl Activity {
    pub fn near(&self, other: &Activity) -> bool {
        let mut shifted = other.clone();
        if close(self.start, other.start) {
            shifted.start = self.start;
        }
        if close(self.end, other.end) {
            shifted.end = self.end;
        }
        *self == shifted
    }
}

fn close(a: Option<i64>, b: Option<i64>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => a.abs_diff(b) < DRIFT_SECS,
        (None, None) => true,
        _ => false,
    }
}
