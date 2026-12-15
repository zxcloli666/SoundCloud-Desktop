#[cfg_attr(target_os = "macos", allow(dead_code))]
const MAX_UNCOVERED_RECTS: usize = 256;

#[cfg_attr(target_os = "macos", allow(dead_code))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScreenRect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[cfg_attr(target_os = "macos", allow(dead_code))]
impl ScreenRect {
    pub const fn new(left: i32, top: i32, right: i32, bottom: i32) -> Self {
        Self {
            left,
            top,
            right,
            bottom,
        }
    }

    pub const fn is_empty(self) -> bool {
        self.right <= self.left || self.bottom <= self.top
    }

    pub fn intersect(self, other: Self) -> Option<Self> {
        let r = Self {
            left: self.left.max(other.left),
            top: self.top.max(other.top),
            right: self.right.min(other.right),
            bottom: self.bottom.min(other.bottom),
        };
        (!r.is_empty()).then_some(r)
    }

    #[cfg_attr(not(windows), allow(dead_code))]
    pub fn inset(self, px: i32) -> Self {
        Self {
            left: self.left.saturating_add(px),
            top: self.top.saturating_add(px),
            right: self.right.saturating_sub(px),
            bottom: self.bottom.saturating_sub(px),
        }
    }

    #[cfg_attr(not(windows), allow(dead_code))]
    pub fn contains(self, other: Self) -> bool {
        !self.is_empty()
            && !other.is_empty()
            && self.left <= other.left
            && self.top <= other.top
            && self.right >= other.right
            && self.bottom >= other.bottom
    }
}

#[cfg_attr(target_os = "macos", allow(dead_code))]
pub fn is_rect_covered(target: ScreenRect, occluders: &[ScreenRect]) -> bool {
    if target.is_empty() {
        return false;
    }
    let mut uncovered = Vec::with_capacity(8);
    uncovered.push(target);
    let mut next = Vec::with_capacity(8);

    for &occ in occluders {
        if occ.is_empty() {
            continue;
        }
        next.clear();
        for &rem in &uncovered {
            let Some(cut) = rem.intersect(occ) else {
                next.push(rem);
                continue;
            };
            if cut.top > rem.top {
                next.push(ScreenRect::new(rem.left, rem.top, rem.right, cut.top));
            }
            if cut.bottom < rem.bottom {
                next.push(ScreenRect::new(rem.left, cut.bottom, rem.right, rem.bottom));
            }
            if cut.left > rem.left {
                next.push(ScreenRect::new(rem.left, cut.top, cut.left, cut.bottom));
            }
            if cut.right < rem.right {
                next.push(ScreenRect::new(cut.right, cut.top, rem.right, cut.bottom));
            }
            if next.len() > MAX_UNCOVERED_RECTS {
                return false;
            }
        }
        std::mem::swap(&mut uncovered, &mut next);
        if uncovered.is_empty() {
            return true;
        }
    }

    false
}

#[cfg(test)]
mod tests {
    use super::{ScreenRect, is_rect_covered};

    #[test]
    fn empty_target_is_never_reported_covered() {
        let empty = ScreenRect::new(0, 0, 0, 0);
        let full = ScreenRect::new(0, 0, 1920, 1080);
        assert!(!is_rect_covered(empty, &[full]));
    }

    #[test]
    fn single_window_covering_target_reports_covered() {
        let target = ScreenRect::new(100, 100, 1100, 800);
        let full = ScreenRect::new(0, 0, 1920, 1080);
        assert!(is_rect_covered(target, &[full]));
    }

    #[test]
    fn two_side_by_side_windows_cover_target() {
        let target = ScreenRect::new(100, 100, 1100, 800);
        let left = ScreenRect::new(0, 0, 600, 1080);
        let right = ScreenRect::new(600, 0, 1920, 1080);
        assert!(is_rect_covered(target, &[left, right]));
    }

    #[test]
    fn one_pixel_gap_keeps_target_visible() {
        let target = ScreenRect::new(100, 100, 1100, 800);
        let left = ScreenRect::new(0, 0, 599, 1080);
        let right = ScreenRect::new(600, 0, 1920, 1080);
        assert!(!is_rect_covered(target, &[left, right]));
    }

    #[test]
    fn window_on_another_monitor_does_not_cover_target() {
        let target = ScreenRect::new(1920, 0, 3840, 1080);
        let other = ScreenRect::new(0, 0, 1920, 1080);
        assert!(!is_rect_covered(target, &[other]));
    }

    #[test]
    fn inset_prevents_exact_same_size_rounded_window_false_positive() {
        let target = ScreenRect::new(100, 100, 1100, 800);
        let same_size = ScreenRect::new(100, 100, 1100, 800).inset(8);
        assert!(!is_rect_covered(target, &[same_size]));
        let larger = ScreenRect::new(80, 80, 1120, 820).inset(8);
        assert!(is_rect_covered(target, &[larger]));
    }
}
