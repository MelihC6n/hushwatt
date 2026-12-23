//! Mode logic without any Windows call, so every rule can be tested with a fake.
//!
//! One rule drives the CPU speed limit: a power source has the limit exactly when the
//! mode chosen for it is Quiet. `reconcile` re-applies that rule after every event, so a
//! change made in Windows Settings can never leave the limit behind.

pub type Guid = u128;
/// A Win32 error code.
pub type Err = u32;

pub const EFFICIENCY: Guid = 0x961cc777_2547_4f9d_8174_7d86181b8a7a;
pub const BALANCED: Guid = 0;
pub const PERFORMANCE: Guid = 0xded574b5_45a0_4f42_8737_46345c09c238;

const FILE_NOT_FOUND: Err = 2;
/// Reported when a value was written without an error but reads back differently.
pub const NOT_APPLIED: Err = u32::MAX;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Performance,
    Balanced,
    Quiet,
}

impl Mode {
    pub const ALL: [Mode; 3] = [Mode::Performance, Mode::Balanced, Mode::Quiet];
    pub fn guid(self) -> Guid {
        match self {
            Mode::Performance => PERFORMANCE,
            Mode::Balanced => BALANCED,
            Mode::Quiet => EFFICIENCY,
        }
    }
    pub fn from_guid(g: Guid) -> Option<Mode> {
        Mode::ALL.into_iter().find(|m| m.guid() == g)
    }
    pub fn next(self) -> Mode {
        match self {
            Mode::Performance => Mode::Balanced,
            Mode::Balanced => Mode::Quiet,
            Mode::Quiet => Mode::Performance,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Source {
    Ac,
    Dc,
}

impl Source {
    pub const ALL: [Source; 2] = [Source::Ac, Source::Dc];
    pub fn other(self) -> Source {
        match self {
            Source::Ac => Source::Dc,
            Source::Dc => Source::Ac,
        }
    }
}

/// What was in the power plan before the limit, and what we wrote instead.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Backup {
    pub scheme: Guid,
    pub source: Source,
    pub original: u32,
    pub applied: u32,
}

pub trait Power {
    fn chosen(&self, s: Source) -> Result<Guid, Err>;
    fn set_chosen(&mut self, s: Source, g: Guid) -> Result<(), Err>;
    fn scheme(&self) -> Result<Guid, Err>;
    /// CPU speed limit in MHz; 0 means no limit.
    fn cap(&self, scheme: Guid, s: Source) -> Result<u32, Err>;
    /// Stores the limit and puts it into effect. An error means the old value is back.
    fn set_cap(&mut self, scheme: Guid, s: Source, mhz: u32) -> Result<(), Err>;
}

pub trait Store {
    fn load(&self) -> Result<Vec<Backup>, Err>;
    fn save(&mut self, b: &[Backup]) -> Result<(), Err>;
}

/// Which half of a mode change failed: the messages to the user differ.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fail {
    Mode(Err),
    Limit(Err),
}

pub fn set_mode(p: &mut dyn Power, st: &mut dyn Store, s: Source, m: Mode, limit: Option<u32>) -> Result<(), Fail> {
    p.set_chosen(s, m.guid()).map_err(Fail::Mode)?;
    if p.chosen(s).map_err(Fail::Mode)? != m.guid() {
        return Err(Fail::Mode(NOT_APPLIED));
    }
    reconcile(p, st, limit).map_err(Fail::Limit)
}

/// Makes the speed limit match the chosen modes. Writes nothing when it already does.
/// Handles both power sources even if one of them fails, then reports the first error.
pub fn reconcile(p: &mut dyn Power, st: &mut dyn Store, limit: Option<u32>) -> Result<(), Err> {
    let mut list = st.load()?;
    let scheme = p.scheme()?;
    let mut first = Ok(());
    for b in list.clone().into_iter().filter(|b| b.scheme != scheme) {
        first = first.and(release(p, st, &mut list, b));
    }
    for s in Source::ALL {
        let r = match (p.chosen(s), limit) {
            (Err(e), _) => Err(e),
            (Ok(EFFICIENCY), Some(mhz)) => apply(p, st, &mut list, scheme, s, mhz),
            _ => match list.iter().copied().find(|b| b.scheme == scheme && b.source == s) {
                Some(b) => release(p, st, &mut list, b),
                None => Ok(()),
            },
        };
        first = first.and(r);
    }
    first
}

/// Removes every limit we set; used on exit and by `--restore`.
pub fn release_all(p: &mut dyn Power, st: &mut dyn Store) -> Result<(), Err> {
    let mut list = st.load()?;
    let mut first = Ok(());
    for b in list.clone() {
        first = first.and(release(p, st, &mut list, b));
    }
    first
}

/// True when every plan we ever limited already stores its original value.
pub fn all_original(p: &dyn Power, st: &dyn Store) -> bool {
    st.load().is_ok_and(|l| l.iter().all(|b| p.cap(b.scheme, b.source) == Ok(b.original)))
}

fn apply(p: &mut dyn Power, st: &mut dyn Store, list: &mut Vec<Backup>, scheme: Guid, s: Source, mhz: u32) -> Result<(), Err> {
    let mut now = p.cap(scheme, s)?;
    let known = list.iter().copied().find(|b| b.scheme == scheme && b.source == s);
    let original = match known {
        Some(b) if b.applied == now => b.original,
        _ => now,
    };
    // Never raise a stricter limit that somebody else set.
    let want = if original != 0 { original.min(mhz) } else { mhz };
    let b = Backup { scheme, source: s, original, applied: want };
    if known != Some(b) {
        // Go back to the original before moving to another limit. Otherwise a failed write
        // would leave the old limit in force while the file names the new one.
        if let Some(old) = known.filter(|o| o.applied == now && now != want) {
            release(p, st, list, old)?;
            now = p.cap(scheme, s)?;
        }
        // Saved before the write, so a crash in between can still be undone.
        let mut next = list.clone();
        next.retain(|x| !(x.scheme == scheme && x.source == s));
        next.push(b);
        st.save(&next)?;
        *list = next;
    }
    if now != want {
        if let Err(e) = p.set_cap(scheme, s, want) {
            // Nothing was changed, so there is nothing to undo later either.
            if now == original && p.cap(scheme, s) == Ok(original) {
                let mut next = list.clone();
                next.retain(|x| *x != b);
                if st.save(&next).is_ok() {
                    *list = next;
                }
            }
            return Err(e);
        }
        if p.cap(scheme, s)? != want {
            return Err(NOT_APPLIED);
        }
    }
    Ok(())
}

fn release(p: &mut dyn Power, st: &mut dyn Store, list: &mut Vec<Backup>, b: Backup) -> Result<(), Err> {
    match p.cap(b.scheme, b.source) {
        // Also when the original is stored already: a crash may have hit before it took effect.
        Ok(now) if now == b.applied || now == b.original => {
            p.set_cap(b.scheme, b.source, b.original)?;
            if p.cap(b.scheme, b.source)? != b.original {
                return Err(NOT_APPLIED);
            }
        }
        // Changed by somebody else since: their value stays.
        Ok(_) => {}
        // The plan was deleted, nothing left to restore.
        Err(FILE_NOT_FOUND) => {}
        Err(e) => return Err(e),
    }
    let mut next = list.clone();
    next.retain(|x| *x != b);
    st.save(&next)?;
    *list = next;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    const PLAN: Guid = 0x381b4222;
    const OTHER: Guid = 0x8c5e7fda;

    #[derive(Default)]
    struct Fake {
        chosen: [Guid; 2],
        scheme: Guid,
        caps: HashMap<(Guid, bool), u32>,
        writes: u32,
        fail_cap: Option<Err>,
        ignore_mode: bool,
    }
    fn ac(s: Source) -> bool {
        s == Source::Ac
    }
    impl Fake {
        fn new() -> Self {
            let mut f = Fake { scheme: PLAN, ..Default::default() };
            for g in [PLAN, OTHER] {
                f.caps.insert((g, true), 0);
                f.caps.insert((g, false), 0);
            }
            f
        }
        fn at(&self, s: Source) -> u32 {
            self.caps[&(PLAN, ac(s))]
        }
    }
    impl Power for Fake {
        fn chosen(&self, s: Source) -> Result<Guid, Err> {
            Ok(self.chosen[s as usize])
        }
        fn set_chosen(&mut self, s: Source, g: Guid) -> Result<(), Err> {
            if !self.ignore_mode {
                self.chosen[s as usize] = g;
            }
            Ok(())
        }
        fn scheme(&self) -> Result<Guid, Err> {
            Ok(self.scheme)
        }
        fn cap(&self, g: Guid, s: Source) -> Result<u32, Err> {
            self.caps.get(&(g, ac(s))).copied().ok_or(FILE_NOT_FOUND)
        }
        fn set_cap(&mut self, g: Guid, s: Source, v: u32) -> Result<(), Err> {
            if let Some(e) = self.fail_cap {
                return Err(e);
            }
            self.writes += 1;
            self.caps.insert((g, ac(s)), v);
            Ok(())
        }
    }
    #[derive(Default)]
    struct Mem(Vec<Backup>, bool);
    impl Store for Mem {
        fn load(&self) -> Result<Vec<Backup>, Err> {
            Ok(self.0.clone())
        }
        fn save(&mut self, b: &[Backup]) -> Result<(), Err> {
            if self.1 {
                return Err(5);
            }
            self.0 = b.to_vec();
            Ok(())
        }
    }
    const L: Option<u32> = Some(3400);

    #[test]
    fn quiet_limits_only_its_own_source() {
        let (mut p, mut s) = (Fake::new(), Mem::default());
        set_mode(&mut p, &mut s, Source::Dc, Mode::Quiet, L).unwrap();
        assert_eq!((p.at(Source::Ac), p.at(Source::Dc)), (0, 3400));
        assert_eq!(p.chosen, [BALANCED, EFFICIENCY]);
    }

    #[test]
    fn leaving_quiet_restores_original() {
        let (mut p, mut s) = (Fake::new(), Mem::default());
        p.caps.insert((PLAN, true), 4000);
        set_mode(&mut p, &mut s, Source::Ac, Mode::Quiet, L).unwrap();
        assert_eq!(p.at(Source::Ac), 3400);
        set_mode(&mut p, &mut s, Source::Ac, Mode::Performance, L).unwrap();
        assert_eq!(p.at(Source::Ac), 4000);
        assert!(s.0.is_empty());
    }

    #[test]
    fn change_in_windows_settings_lifts_limit() {
        let (mut p, mut s) = (Fake::new(), Mem::default());
        set_mode(&mut p, &mut s, Source::Ac, Mode::Quiet, L).unwrap();
        p.chosen[0] = PERFORMANCE;
        reconcile(&mut p, &mut s, L).unwrap();
        assert_eq!(p.at(Source::Ac), 0);
    }

    #[test]
    fn reconcile_is_idempotent() {
        let (mut p, mut s) = (Fake::new(), Mem::default());
        set_mode(&mut p, &mut s, Source::Ac, Mode::Quiet, L).unwrap();
        let w = p.writes;
        reconcile(&mut p, &mut s, L).unwrap();
        reconcile(&mut p, &mut s, L).unwrap();
        assert_eq!(p.writes, w);
    }

    #[test]
    fn changing_level_keeps_true_original() {
        let (mut p, mut s) = (Fake::new(), Mem::default());
        set_mode(&mut p, &mut s, Source::Ac, Mode::Quiet, L).unwrap();
        reconcile(&mut p, &mut s, Some(3000)).unwrap();
        assert_eq!(p.at(Source::Ac), 3000);
        reconcile(&mut p, &mut s, None).unwrap();
        assert_eq!(p.at(Source::Ac), 0);
    }

    #[test]
    fn crash_between_level_save_and_write_still_restores() {
        let (mut p, mut s) = (Fake::new(), Mem::default());
        set_mode(&mut p, &mut s, Source::Ac, Mode::Quiet, L).unwrap();
        p.fail_cap = Some(5);
        assert_eq!(reconcile(&mut p, &mut s, Some(3000)), Err(5));
        p.fail_cap = None;
        release_all(&mut p, &mut s).unwrap();
        assert_eq!(p.at(Source::Ac), 0);
    }

    #[test]
    fn stricter_foreign_limit_is_not_raised() {
        let (mut p, mut s) = (Fake::new(), Mem::default());
        p.caps.insert((PLAN, true), 2000);
        set_mode(&mut p, &mut s, Source::Ac, Mode::Quiet, L).unwrap();
        assert_eq!(p.at(Source::Ac), 2000);
        release_all(&mut p, &mut s).unwrap();
        assert_eq!(p.at(Source::Ac), 2000);
    }

    #[test]
    fn foreign_value_survives_release() {
        let (mut p, mut s) = (Fake::new(), Mem::default());
        set_mode(&mut p, &mut s, Source::Ac, Mode::Quiet, L).unwrap();
        p.caps.insert((PLAN, true), 2800);
        release_all(&mut p, &mut s).unwrap();
        assert_eq!(p.at(Source::Ac), 2800);
        assert!(s.0.is_empty());
    }

    #[test]
    fn own_limit_equal_to_ours_is_kept() {
        let (mut p, mut s) = (Fake::new(), Mem::default());
        p.caps.insert((PLAN, true), 3400);
        set_mode(&mut p, &mut s, Source::Ac, Mode::Quiet, L).unwrap();
        set_mode(&mut p, &mut s, Source::Ac, Mode::Balanced, L).unwrap();
        assert_eq!(p.at(Source::Ac), 3400);
        assert!(s.0.is_empty());
    }

    #[test]
    fn restore_is_put_into_effect_after_a_crash() {
        let (mut p, mut s) = (Fake::new(), Mem::default());
        set_mode(&mut p, &mut s, Source::Ac, Mode::Quiet, L).unwrap();
        // The original was stored, but the process died before activating it.
        p.caps.insert((PLAN, true), 0);
        let w = p.writes;
        release_all(&mut p, &mut s).unwrap();
        assert_eq!((p.at(Source::Ac), p.writes), (0, w + 1));
    }

    #[test]
    fn plan_switch_moves_limit() {
        let (mut p, mut s) = (Fake::new(), Mem::default());
        set_mode(&mut p, &mut s, Source::Ac, Mode::Quiet, L).unwrap();
        p.scheme = OTHER;
        reconcile(&mut p, &mut s, L).unwrap();
        assert_eq!(p.caps[&(PLAN, true)], 0);
        assert_eq!(p.caps[&(OTHER, true)], 3400);
    }

    #[test]
    fn deleted_plan_does_not_block() {
        let (mut p, mut s) = (Fake::new(), Mem::default());
        set_mode(&mut p, &mut s, Source::Ac, Mode::Quiet, L).unwrap();
        p.scheme = OTHER;
        p.caps.remove(&(PLAN, true));
        reconcile(&mut p, &mut s, L).unwrap();
        assert_eq!(s.0.len(), 1);
    }

    #[test]
    fn no_write_without_saved_backup() {
        let (mut p, mut s) = (Fake::new(), Mem(vec![], true));
        assert_eq!(set_mode(&mut p, &mut s, Source::Ac, Mode::Quiet, L), Err(Fail::Limit(5)));
        assert_eq!(p.at(Source::Ac), 0);
    }

    #[test]
    fn failed_restore_keeps_backup() {
        let (mut p, mut s) = (Fake::new(), Mem::default());
        set_mode(&mut p, &mut s, Source::Ac, Mode::Quiet, L).unwrap();
        p.fail_cap = Some(5);
        assert_eq!(release_all(&mut p, &mut s), Err(5));
        assert_eq!(s.0.len(), 1);
    }

    #[test]
    fn refused_limit_leaves_no_trace() {
        // Set_cap reports an error with the old value back, as win.rs does when the plan
        // can't be activated. Choosing another mode and uninstalling must still work.
        let (mut p, mut s) = (Fake::new(), Mem::default());
        p.fail_cap = Some(1260);
        assert_eq!(set_mode(&mut p, &mut s, Source::Ac, Mode::Quiet, L), Err(Fail::Limit(1260)));
        assert!(s.0.is_empty());
        assert_eq!(set_mode(&mut p, &mut s, Source::Ac, Mode::Balanced, L), Ok(()));
        assert!(all_original(&p, &s));
    }

    #[test]
    fn all_original_sees_a_limit_in_force() {
        let (mut p, mut s) = (Fake::new(), Mem::default());
        set_mode(&mut p, &mut s, Source::Ac, Mode::Quiet, L).unwrap();
        assert!(!all_original(&p, &s));
    }

    #[test]
    fn silently_ignored_mode_is_an_error() {
        let (mut p, mut s) = (Fake::new(), Mem::default());
        p.ignore_mode = true;
        assert_eq!(set_mode(&mut p, &mut s, Source::Ac, Mode::Performance, L), Err(Fail::Mode(NOT_APPLIED)));
    }

    #[test]
    fn cycle_visits_all_modes() {
        assert_eq!(Mode::Performance.next().next().next(), Mode::Performance);
        assert_eq!(Mode::from_guid(0x3af9b8d9), None);
    }
}
