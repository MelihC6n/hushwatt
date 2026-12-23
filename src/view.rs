//! Layout and painting of the window and the on-screen message. No window handles here.
use crate::canvas::*;
use crate::engine::{Mode, Source};
use crate::settings::{Level, Settings};
use crate::i18n::Text;
use crate::status::{Note, Reading};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hit {
    Mode(Source, Mode),
    Autostart,
    Osd,
    Lang,
    Level(Level),
    Hotkey,
    /// Opens the settings page, or goes back from it.
    Gear,
}

pub const HOTKEY_TEXT: &str = "Ctrl+Alt+Shift+P";

/// What the window shows besides the power state.
#[derive(Clone, Copy, Default)]
pub struct Page {
    pub settings: bool,
    /// First window after an install.
    pub welcome: bool,
    pub autostart: bool,
    pub hotkey_ok: bool,
    /// Processor base clock, 0 where the limit isn't available.
    pub base: u32,
    pub focus: Option<Hit>,
    /// Held down with the mouse, not released yet.
    pub pressed: Option<Hit>,
    /// The last change to the settings couldn't be written.
    pub unsaved: bool,
}

pub struct Look {
    pub bg: Rgb,
    pub ink: Rgb,
    pub muted: Rgb,
    pub line: Rgb,
    pub control: Rgb,
    pub selected: Rgb,
    pub note: Rgb,
    modes: [Rgb; 3],
    tiles: [Rgb; 3],
}

pub const DARK: Look = Look {
    bg: 0x26232c, ink: 0xf2eff7, muted: 0xb1abbd, line: 0x3b3644, control: 0x35313d, selected: 0x1d1a23, note: 0x4a3a10,
    modes: [0xff9a62, 0x8db4ff, 0xc4a3ff], tiles: [0xc2410c, 0x2f66d8, 0x7443c0],
};
pub const LIGHT: Look = Look {
    bg: 0xfbfafc, ink: 0x1b1822, muted: 0x5d5868, line: 0xdedae5, control: 0xe9e5ee, selected: 0xffffff, note: 0xfff0cc,
    modes: [0xc2410c, 0x2257c5, 0x6d3fb5], tiles: [0xc2410c, 0x2257c5, 0x6d3fb5],
};

impl Look {
    pub fn get(dark: bool) -> &'static Look {
        if dark { &DARK } else { &LIGHT }
    }
    pub fn mode(&self, m: Option<Mode>) -> Rgb {
        m.map_or(self.muted, |m| self.modes[m as usize])
    }
    fn tile(&self, m: Option<Mode>) -> Rgb {
        m.map_or(0x5d5868, |m| self.tiles[m as usize])
    }
}

/// The explanation, with the Win32 code of a failure so a bug report can name it.
pub fn note_text(r: &Reading, t: &Text, n: Note) -> String {
    let code = match n {
        Note::Failed => r.mode_error,
        Note::LimitFailed => r.limit_error,
        _ => None,
    };
    match code {
        Some(e) if e != u32::MAX => format!("{} ({e})", t.note(n)),
        _ => t.note(n).into(),
    }
}

/// "Plugged in · up to 3.4 GHz"
pub fn subtitle(r: &Reading, s: &Settings) -> String {
    let t = s.lang.t();
    let src = if r.source == Source::Ac { t.ac } else { t.dc };
    if r.cap > 0 { format!("{src} · {}", t.up_to(r.cap)) } else { src.into() }
}

pub fn window(r: &Reading, s: &Settings, page: Page, dark: bool, k: f32) -> (Canvas, Vec<(Rect, Hit)>) {
    let (t, c) = (s.lang.t(), Look::get(dark));
    const W: f32 = 360.0;
    const P: f32 = 18.0;
    let inner = W - 2.0 * P;
    let probe = Canvas::new(1, 1, 0);
    let warning = r.note().map(|n| note_text(r, t, n));
    let mut lines: Vec<&str> = vec![];
    if page.welcome {
        lines.push(t.welcome);
        if page.base > 0 {
            lines.push(t.quiet_cost);
        }
    }
    match &warning {
        Some(w) => lines.push(w),
        // Not a warning: nothing went wrong, but Quiet does less here than it promises.
        None if r.active() == Some(Mode::Quiet) && page.base == 0 && s.level != Level::Off => lines.push(t.unlimited),
        None => {}
    }
    let lines = lines.join("\n");
    let note = (!lines.is_empty()).then_some(lines.as_str());
    let note_h = note.map_or(0.0, |n| probe.text(n, Rect::new(0.0, 0.0, (inner - 24.0) * k, 0.0), 13.0 * k, false, None, Align::Left, true).1 / k);
    let sources: &[Source] = if r.has_battery { &Source::ALL } else { &[Source::Ac] };
    let levels = page.base > 0;
    let hint = if page.unsaved {
        t.unsaved
    } else if levels {
        t.limit_hint
    } else {
        t.no_limit_hybrid
    };
    let hint_h = probe.text(hint, Rect::new(0.0, 0.0, inner * k, 0.0), 13.0 * k, false, None, Align::Left, true).1 / k;
    let h = if page.settings {
        P + 52.0 + 24.0 + if levels { 48.0 } else { 0.0 } + hint_h + 14.0 + 4.0 * 44.0 + 8.0
    } else {
        P + 60.0 + if note.is_some() { note_h + 34.0 } else { 0.0 } + sources.len() as f32 * 104.0 + 4.0
    };
    let cv = Canvas::new((W * k).round() as i32, (h * k).round() as i32, c.bg);
    let z = |x: f32, y: f32, w: f32, h: f32| Rect::new(x * k, y * k, w * k, h * k);
    let mut hits = vec![];
    let ring = |a: Rect, rad: f32, hit: Hit, under: Rgb| {
        if page.focus == Some(hit) {
            cv.rounded(a, rad * k, c.ink);
            cv.rounded(a.inset(2.0 * k), (rad - 2.0) * k, under);
        }
        if page.pressed == Some(hit) {
            cv.rounded(a.inset(2.0 * k), (rad - 2.0) * k, c.line);
        }
    };

    let mut y = P;
    if page.settings {
        let back = z(P - 8.0, P - 4.0, 36.0, 36.0);
        ring(back, 8.0, Hit::Gear, c.bg);
        let (cx, cy) = ((P + 4.0) * k, (P + 14.0) * k);
        cv.fill(back, c.ink, &|x, y| {
            let d = (x - cx) - (y - cy).abs();
            (y - cy).abs() < 7.0 * k && d > 0.0 && d < 2.8 * k
        });
        cv.text(t.settings, z(P + 34.0, P - 4.0, inner - 34.0, 36.0), 20.0 * k, true, Some(c.ink), Align::Left, false);
        cv.text(env!("CARGO_PKG_VERSION"), z(P + 34.0, P - 4.0, inner - 34.0, 36.0), 13.0 * k, false, Some(c.muted), Align::Right, false);
        hits.push((back, Hit::Gear));
        y += 52.0;
        cv.text(t.limit, z(P, y, inner, 20.0), 13.0 * k, true, Some(c.ink), Align::Left, false);
        y += 24.0;
        if levels {
            cv.rounded(z(P, y, inner, 42.0), 10.0 * k, c.control);
            let cell = (inner - 15.0) / 4.0;
            for (i, l) in Level::ALL.into_iter().enumerate() {
                let a = z(P + 3.0 + i as f32 * (cell + 3.0), y + 3.0, cell, 36.0);
                let on = s.level == l;
                if on {
                    cv.rounded(a, 8.0 * k, c.selected);
                }
                ring(a, 8.0, Hit::Level(l), if on { c.selected } else { c.control });
                let text = l.mhz(page.base).map_or(t.off.into(), |v| format!("{} GHz", t.ghz(v)));
                if on {
                    marker(&cv, a, k, c.mode(Some(Mode::Quiet)));
                }
                cv.text(&text, a.inset(k), 13.0 * k, on, Some(if on { c.mode(Some(Mode::Quiet)) } else { c.ink }), Align::Center, false);
                hits.push((a, Hit::Level(l)));
            }
            y += 48.0;
        }
        cv.text(hint, z(P, y, inner, hint_h + 4.0), 13.0 * k, false, Some(c.muted), Align::Left, true);
        y += hint_h + 14.0;
        let rows = [
            (t.run, Hit::Autostart, Some(page.autostart)),
            (t.osd, Hit::Osd, Some(s.osd)),
            (t.hotkey, Hit::Hotkey, Some(s.hotkey)),
            (t.lang, Hit::Lang, None),
        ];
        for (label, hit, state) in rows {
            let row = z(P - 8.0, y + 3.0, inner + 16.0, 39.0);
            cv.fill(z(P, y, inner, 1.0), c.line, &|_, _| true);
            ring(row, 8.0, hit, c.bg);
            hits.push((row, hit));
            let value = match hit {
                Hit::Hotkey if s.hotkey && !page.hotkey_ok => t.key_taken,
                Hit::Hotkey => HOTKEY_TEXT,
                _ => t.name,
            };
            settings_row(&cv, c, k, (P, y, inner), label, hit, state, value);
            y += 44.0;
        }
        return (cv, hits);
    }
    let gear = z(W - P - 30.0, P - 4.0, 36.0, 36.0);
    ring(gear, 8.0, Hit::Gear, c.bg);
    cv.symbol_of(z(W - P - 22.0, P + 4.0, 20.0, 20.0), gear_shape, c.muted);
    let active = r.active();
    cv.rounded(z(P, y, 46.0, 46.0), 12.0 * k, c.tile(active));
    cv.symbol(z(P + 10.0, y + 10.0, 26.0, 26.0), active, 0xffffff);
    cv.text(t.mode(active), z(P + 60.0, y - 3.0, inner - 98.0, 30.0), 22.0 * k, true, Some(c.ink), Align::Left, false);
    cv.text(&subtitle(r, s), z(P + 60.0, y + 26.0, inner - 60.0, 20.0), 13.0 * k, false, Some(c.muted), Align::Left, false);
    y += 60.0;
    if let Some(n) = note {
        cv.rounded(z(P, y, inner, note_h + 20.0), 8.0 * k, if warning.is_some() { c.note } else { c.control });
        cv.text(n, z(P + 12.0, y + 10.0, inner - 24.0, note_h + 4.0), 13.0 * k, false, Some(c.ink), Align::Left, true);
        y += note_h + 34.0;
    }
    for &src in sources {
        let name = if src == Source::Ac { t.ac } else { t.dc };
        cv.text(name, z(P, y, inner, 20.0), 13.0 * k, true, Some(c.ink), Align::Left, false);
        if src == r.source && r.has_battery {
            cv.text(t.now, z(P, y, inner, 20.0), 13.0 * k, false, Some(c.muted), Align::Right, false);
        }
        cv.rounded(z(P, y + 24.0, inner, 66.0), 10.0 * k, c.control);
        let cell = (inner - 12.0) / 3.0;
        for (i, m) in Mode::ALL.into_iter().enumerate() {
            let a = z(P + 3.0 + i as f32 * (cell + 3.0), y + 27.0, cell, 60.0);
            let on = r.chosen[src as usize] == Some(m);
            if on {
                cv.rounded(a, 8.0 * k, c.selected);
            }
            ring(a, 8.0, Hit::Mode(src, m), if on { c.selected } else { c.control });
            let col = if on { c.mode(Some(m)) } else { c.ink };
            if on {
                marker(&cv, a, k, col);
            }
            cv.symbol(Rect::new(a.x + a.w / 2.0 - 10.0 * k, a.y + 9.0 * k, 20.0 * k, 20.0 * k), Some(m), col);
            cv.text(t.modes[i], Rect::new(a.x + 2.0 * k, a.y + 34.0 * k, a.w - 4.0 * k, 20.0 * k), 13.0 * k, on, Some(col), Align::Center, false);
            hits.push((a, Hit::Mode(src, m)));
        }
        y += 104.0;
    }
    hits.push((gear, Hit::Gear));
    (cv, hits)
}

/// One line of the settings page: a switch, or the language when `state` is None.
#[allow(clippy::too_many_arguments)]
fn settings_row(cv: &Canvas, c: &Look, k: f32, (x0, y, w): (f32, f32, f32), label: &str, hit: Hit, state: Option<bool>, value: &str) {
    let z = |x: f32, y: f32, w: f32, h: f32| Rect::new(x * k, y * k, w * k, h * k);
    let end = x0 + w;
    cv.text(label, z(x0, y, w - 56.0, 44.0), 14.0 * k, false, Some(c.ink), Align::Left, false);
    if hit == Hit::Hotkey {
        cv.text(value, z(x0, y, w - 54.0, 44.0), 13.0 * k, false, Some(c.muted), Align::Right, false);
    }
    let Some(on) = state else {
        cv.text(value, z(x0, y, w - 20.0, 44.0), 14.0 * k, false, Some(c.muted), Align::Right, false);
        let (cx, cy) = ((end - 6.0) * k, (y + 23.0) * k);
        cv.fill(z(end - 14.0, y + 14.0, 16.0, 16.0), c.muted, &|x, y| {
            let d = (y - cy) + (x - cx).abs();
            (x - cx).abs() < 5.0 * k && d > 0.0 && d < 2.2 * k
        });
        return;
    };
    let track = z(end - 42.0, y + 11.0, 42.0, 22.0);
    cv.rounded(track, 11.0 * k, if on { c.mode(Some(Mode::Balanced)) } else { c.muted });
    if !on {
        cv.rounded(track.inset(1.5 * k), 9.5 * k, c.control);
    }
    let x = if on { end - 19.0 } else { end - 37.0 };
    cv.rounded(z(x, y + 15.0, 14.0, 14.0), 7.0 * k, if on { c.bg } else { c.muted });
}

/// A bar under the selected choice: the fill alone differs too little from its track.
fn marker(cv: &Canvas, a: Rect, k: f32, color: Rgb) {
    cv.rounded(Rect::new(a.x + a.w * 0.32, a.y + a.h - 4.5 * k, a.w * 0.36, 2.5 * k), 1.25 * k, color);
}

/// Eight teeth around a ring, in a 24-unit box.
fn gear_shape(x: f32, y: f32) -> bool {
    let (dx, dy) = (x - 12.0, y - 12.0);
    let r = dx.hypot(dy);
    let tooth = (dy.atan2(dx) * 8.0).cos() > 0.0;
    r > 3.9 && r < if tooth { 11.2 } else { 8.6 }
}

pub fn osd(r: &Reading, s: &Settings, k: f32) -> Canvas {
    let (t, m) = (s.lang.t(), r.active());
    let sub = r.note().map_or_else(|| subtitle(r, s), |n| note_text(r, t, n));
    let title = t.mode(m);
    let probe = Canvas::new(1, 1, 0);
    let any = Rect::new(0.0, 0.0, 9999.0, 0.0);
    let line = |s: &str, size: f32, bold: bool| probe.text(s, any, size * k, bold, None, Align::Left, false).0 / k;
    // As wide as the longest regular message in this language, so it keeps its size and
    // place while the modes or the power source change. Only a warning can make it wider.
    let mut tw = Mode::ALL.iter().map(|m| line(t.modes[*m as usize], 19.0, true)).fold(line(title, 19.0, true), f32::max);
    for source in Source::ALL {
        for cap in [0, r.want_cap.unwrap_or(0)] {
            tw = tw.max(line(&subtitle(&Reading { source, cap, ..*r }, s), 14.0, false));
        }
    }
    let tw = tw.max(line(&sub, 14.0, false).min(320.0)) + 2.0;
    let sh = probe.text(&sub, Rect::new(0.0, 0.0, tw * k, 0.0), 14.0 * k, false, None, Align::Left, true).1 / k;
    let (w, h) = (12.0 + 46.0 + 14.0 + tw + 22.0, 24.0 + (24.0 + sh).max(46.0));
    let cv = Canvas::new((w * k).round() as i32, (h * k).round() as i32, 0x1c1922);
    let z = |x: f32, y: f32, w: f32, h: f32| Rect::new(x * k, y * k, w * k, h * k);
    let ty = (h - 46.0) / 2.0;
    cv.rounded(z(12.0, ty, 46.0, 46.0), 12.0 * k, DARK.tile(m));
    cv.symbol(z(22.0, ty + 10.0, 26.0, 26.0), m, 0xffffff);
    let y = (h - 24.0 - sh) / 2.0;
    cv.text(title, z(72.0, y - 4.0, tw, 30.0), 19.0 * k, true, Some(0xffffff), Align::Left, false);
    cv.text(&sub, z(72.0, y + 24.0, tw, sh + 2.0), 14.0 * k, false, Some(0xcfc8da), Align::Left, true);
    cv
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{i18n::Lang, settings::Level, status::*};

    #[test]
    fn message_keeps_its_size_in_every_mode() {
        for lang in Lang::ALL {
            for level in [Level::Off, Level::Medium] {
                let s = Settings { lang, osd: true, hotkey: true, level };
                let want_cap = level.mhz(2611);
                let mut sizes = vec![];
                for source in Source::ALL {
                    for (m, e) in [(Mode::Performance, EFF_MAX), (Mode::Balanced, EFF_BALANCED), (Mode::Quiet, EFF_BETTER_BATTERY)] {
                        let cap = if m == Mode::Quiet { want_cap.unwrap_or(0) } else { 0 };
                        let r = Reading { source, has_battery: true, chosen: [Some(m); 2], effective: Some(e), energy_saver: false, plan_is_balanced: true, cap, want_cap, mode_error: None, limit_error: None };
                        assert_eq!(r.note(), None);
                        let c = osd(&r, &s, 1.75);
                        sizes.push((c.w, c.h));
                    }
                }
                assert!(sizes.iter().all(|x| *x == sizes[0]), "{lang:?} {level:?}: {sizes:?}");
            }
        }
    }
}
