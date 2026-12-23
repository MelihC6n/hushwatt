use crate::{i18n::Lang, store};
use std::fs;

/// Quiet speed limit, relative to the processor's base clock.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Level {
    Off,
    Low,
    Medium,
    High,
}

impl Level {
    pub const ALL: [Level; 4] = [Level::Off, Level::Low, Level::Medium, Level::High];
    /// Medium was measured on an i9-11950H (base 2611 MHz): 3.4 GHz halves full-load power.
    /// Other processors use the same ratio, which has not been measured there.
    pub fn mhz(self, base: u32) -> Option<u32> {
        let pct = match self {
            Level::Off => return None,
            Level::Low => 115,
            Level::Medium => 130,
            Level::High => 145,
        };
        // The base clock alone misleads: 800 MHz on chips that reach 3.4 GHz, 4.2 GHz on
        // desktop chips. The bounds are reasoned, not measured.
        let base = (base > 0).then(|| base.clamp(1800, 2800))?;
        Some((base * pct / 100 + 50) / 100 * 100)
    }
    fn key(self) -> &'static str {
        ["off", "low", "medium", "high"][self as usize]
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Settings {
    pub lang: Lang,
    pub osd: bool,
    pub hotkey: bool,
    pub level: Level,
}

fn path() -> std::path::PathBuf {
    store::dir().join("settings.txt")
}

impl Settings {
    pub fn parse(text: &str, system: Lang) -> Settings {
        let mut s = Settings { lang: system, osd: true, hotkey: true, level: Level::Medium };
        for (k, v) in text.lines().filter_map(|l| l.split_once('=')) {
            let v = v.trim();
            match k.trim() {
                "lang" => s.lang = Lang::from_code(v).unwrap_or(system),
                "osd" => s.osd = v != "0",
                "hotkey" => s.hotkey = v != "0",
                "quiet" => s.level = Level::ALL.into_iter().find(|l| l.key() == v).unwrap_or(Level::Medium),
                _ => {}
            }
        }
        s
    }
    pub fn text(&self) -> String {
        format!("lang={}\nosd={}\nhotkey={}\nquiet={}\n", self.lang.code(), self.osd as u8, self.hotkey as u8, self.level.key())
    }
    pub fn load(system: Lang) -> Settings {
        Settings::parse(&fs::read_to_string(path()).unwrap_or_default(), system)
    }
    #[must_use]
    pub fn save(&self) -> bool {
        store::write_atomic(&path(), &self.text()).is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn measured_levels() {
        let v: Vec<_> = Level::ALL.iter().map(|l| l.mhz(2611)).collect();
        assert_eq!(v, [None, Some(3000), Some(3400), Some(3800)]);
        assert_eq!(Level::Medium.mhz(0), None);
        let all = |b| [Level::Low, Level::Medium, Level::High].map(|l| l.mhz(b).unwrap());
        assert_eq!(all(800), [2100, 2300, 2600]);
        assert_eq!(all(4200), [3200, 3600, 4100]);
    }
    #[test]
    fn settings_round_trip() {
        let s = Settings { lang: Lang::De, osd: false, hotkey: false, level: Level::Low };
        assert_eq!(Settings::parse(&s.text(), Lang::En), s);
        assert_eq!(Settings::parse("lang=xx\nquiet=?", Lang::Tr).lang, Lang::Tr);
    }
}
