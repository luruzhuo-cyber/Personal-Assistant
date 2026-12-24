#[derive(Default)]
pub struct AutoHide {
    outside_since: Option<u64>,
}
impl AutoHide {
    pub fn sample(
        &mut self,
        active: bool,
        pinned: bool,
        editing: bool,
        inside: bool,
        now: u64,
    ) -> bool {
        if !active || pinned || editing || inside {
            self.outside_since = None;
            return false;
        }
        let start = *self.outside_since.get_or_insert(now);
        now.saturating_sub(start) >= 300
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn waits_before_hiding() {
        let mut g = AutoHide::default();
        assert!(!g.sample(true, false, false, false, 0));
        assert!(!g.sample(true, false, false, false, 299));
        assert!(g.sample(true, false, false, false, 300));
    }
    #[test]
    fn returning_resets_timer() {
        let mut g = AutoHide::default();
        g.sample(true, false, false, false, 0);
        g.sample(true, false, false, true, 200);
        assert!(!g.sample(true, false, false, false, 300));
        assert!(g.sample(true, false, false, false, 600));
    }
    #[test]
    fn pinned_and_manual_stay_visible() {
        let mut g = AutoHide::default();
        assert!(!g.sample(true, true, false, false, 0));
        assert!(!g.sample(true, true, false, false, 1000));
        assert!(!g.sample(false, false, false, false, 2000));
        assert!(!g.sample(false, false, false, false, 3000));
    }
}

#[cfg(test)]
mod editing_tests {
    use super::*;
    #[test]
    fn editing_blocks_auto_hide() {
        let mut gate = AutoHide::default();
        assert!(!gate.sample(true, false, true, false, 0));
        assert!(!gate.sample(true, false, true, false, 1000));
        assert!(!gate.sample(true, false, false, false, 1100));
        assert!(gate.sample(true, false, false, false, 1400));
    }
}
