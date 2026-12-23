//! Turns raw readings into what the user sees. Pure, so every override case is tested.
use crate::engine::{Mode, Source};

/// Values of EFFECTIVE_POWER_MODE.
pub const EFF_SAVER: i32 = 0;
pub const EFF_BETTER_BATTERY: i32 = 1;
pub const EFF_BALANCED: i32 = 2;
pub const EFF_HIGH: i32 = 3;
pub const EFF_MAX: i32 = 4;
pub const EFF_GAME: i32 = 5;
pub const EFF_MIXED_REALITY: i32 = 6;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Note {
    EnergySaver,
    GameMode,
    Plan,
    Overridden,
    LimitFailed,
    Failed,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Reading {
    pub source: Source,
    pub has_battery: bool,
    /// Per source; None when Windows holds a mode we do not know.
    pub chosen: [Option<Mode>; 2],
    /// None until Windows has reported it.
    pub effective: Option<i32>,
    pub energy_saver: bool,
    pub plan_is_balanced: bool,
    /// Limit in force on the active source, 0 for none.
    pub cap: u32,
    pub want_cap: Option<u32>,
    /// Win32 code if Windows refused the last mode the user picked.
    pub mode_error: Option<u32>,
    /// Win32 code if the speed limit couldn't be changed, on either power source.
    pub limit_error: Option<u32>,
}

impl Reading {
    pub fn active(&self) -> Option<Mode> {
        self.chosen[self.source as usize]
    }

    /// Why what runs may differ from what was chosen. None means they agree.
    pub fn note(&self) -> Option<Note> {
        if self.mode_error.is_some() {
            return Some(Note::Failed);
        }
        let matches = match (self.active(), self.effective) {
            (_, None) | (None, _) => true,
            (Some(Mode::Performance), Some(e)) => e == EFF_MAX,
            (Some(Mode::Balanced), Some(e)) => e == EFF_BALANCED,
            (Some(Mode::Quiet), Some(e)) => e == EFF_BETTER_BATTERY,
        };
        if !matches {
            // Before 24H2 only the effective mode reports battery saver.
            return Some(if self.energy_saver || self.effective == Some(EFF_SAVER) {
                Note::EnergySaver
            } else if self.effective == Some(EFF_GAME) {
                Note::GameMode
            } else if !self.plan_is_balanced {
                Note::Plan
            } else {
                Note::Overridden
            });
        }
        if self.limit_error.is_some() {
            return Some(Note::LimitFailed);
        }
        match self.want_cap {
            Some(w) if self.active() == Some(Mode::Quiet) && (self.cap == 0 || self.cap > w) => Some(Note::LimitFailed),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn r(m: Mode, e: i32) -> Reading {
        Reading {
            source: Source::Ac,
            has_battery: true,
            chosen: [Some(m), Some(Mode::Quiet)],
            effective: Some(e),
            energy_saver: false,
            plan_is_balanced: true,
            cap: 0,
            want_cap: Some(3400),
            mode_error: None,
            limit_error: None,
        }
    }
    #[test]
    fn failures_name_the_part_that_failed() {
        let ok = r(Mode::Balanced, EFF_BALANCED);
        assert_eq!(Reading { mode_error: Some(5), limit_error: Some(5), ..ok }.note(), Some(Note::Failed));
        assert_eq!(Reading { limit_error: Some(5), ..ok }.note(), Some(Note::LimitFailed));
    }
    #[test]
    fn battery_saver_is_named_without_its_own_event() {
        assert_eq!(r(Mode::Balanced, EFF_SAVER).note(), Some(Note::EnergySaver));
    }
    #[test]
    fn agreement_has_no_note() {
        assert_eq!(r(Mode::Performance, EFF_MAX).note(), None);
        assert_eq!(r(Mode::Balanced, EFF_BALANCED).note(), None);
        assert_eq!(Reading { cap: 3400, ..r(Mode::Quiet, EFF_BETTER_BATTERY) }.note(), None);
    }
    #[test]
    fn energy_saver_is_named() {
        let x = Reading { energy_saver: true, ..r(Mode::Balanced, EFF_BETTER_BATTERY) };
        assert_eq!(x.note(), Some(Note::EnergySaver));
        assert_eq!(Reading { effective: Some(EFF_SAVER), ..x }.note(), Some(Note::EnergySaver));
    }
    #[test]
    fn other_overrides_are_named() {
        assert_eq!(r(Mode::Balanced, EFF_GAME).note(), Some(Note::GameMode));
        assert_eq!(Reading { plan_is_balanced: false, ..r(Mode::Balanced, EFF_HIGH) }.note(), Some(Note::Plan));
        assert_eq!(r(Mode::Performance, EFF_BALANCED).note(), Some(Note::Overridden));
        assert_eq!(r(Mode::Performance, EFF_MIXED_REALITY).note(), Some(Note::Overridden));
    }
    #[test]
    fn quiet_without_limit_is_not_hidden() {
        assert_eq!(r(Mode::Quiet, EFF_BETTER_BATTERY).note(), Some(Note::LimitFailed));
        assert_eq!(Reading { want_cap: None, ..r(Mode::Quiet, EFF_BETTER_BATTERY) }.note(), None);
        assert_eq!(Reading { cap: 2000, ..r(Mode::Quiet, EFF_BETTER_BATTERY) }.note(), None);
    }
    #[test]
    fn follows_active_source() {
        let x = Reading { source: Source::Dc, cap: 3400, ..r(Mode::Balanced, EFF_BETTER_BATTERY) };
        assert_eq!((x.active(), x.note()), (Some(Mode::Quiet), None));
    }
}
