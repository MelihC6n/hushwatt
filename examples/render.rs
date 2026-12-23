//! Draws every state to BMP files, to review the look without touching power settings.
use hushwatt::{engine::*, i18n::Lang, settings::*, status::*, view};
/// `cargo run --example render -- <folder> shots` draws the pictures for the website instead.
fn shots(out: &std::path::Path) {
    let r = Reading { source: Source::Ac, has_battery: true, chosen: [Some(Mode::Balanced), Some(Mode::Quiet)], effective: Some(EFF_BETTER_BATTERY), energy_saver: true, plan_is_balanced: true, cap: 0, want_cap: Some(3400), mode_error: None, limit_error: None };
    for lang in Lang::ALL {
        let s = Settings { lang, osd: true, hotkey: true, level: Level::Medium };
        let page = view::Page { base: 2611, ..Default::default() };
        std::fs::write(out.join(format!("app-{}.bmp", lang.code())), view::window(&r, &s, page, true, 2.0).0.bmp()).unwrap();
    }
}

fn main() {
    let out = std::path::PathBuf::from(std::env::args().nth(1).expect("output folder"));
    if std::env::args().nth(2).as_deref() == Some("shots") {
        return shots(&out);
    }
    let base = Reading { source: Source::Ac, has_battery: true, chosen: [Some(Mode::Quiet), Some(Mode::Balanced)], effective: Some(EFF_BETTER_BATTERY), energy_saver: false, plan_is_balanced: true, cap: 3400, want_cap: Some(3400), mode_error: None, limit_error: None };
    let saver = Reading { chosen: [Some(Mode::Performance), Some(Mode::Quiet)], energy_saver: true, cap: 0, ..base };
    let desk = Reading { has_battery: false, chosen: [Some(Mode::Performance), None], effective: Some(EFF_MAX), cap: 0, ..base };
    for (n, r, l, dark, k) in [("tr-dark", base, Lang::Tr, true, 1.0), ("tr-saver", saver, Lang::Tr, false, 1.0), ("de-saver", saver, Lang::De, true, 1.5), ("fr-desk", desk, Lang::Fr, false, 1.0), ("pt", saver, Lang::Pt, true, 1.0), ("es", base, Lang::Es, false, 1.25)] {
        let s = Settings { lang: l, osd: true, hotkey: true, level: Level::Medium };
        std::fs::write(out.join(format!("win-{n}.bmp")), view::window(&r, &s, view::Page { base: 2611, welcome: n != "es", ..Default::default() }, dark, k).0.bmp()).unwrap();
        let page = view::Page { settings: true, welcome: false, autostart: true, hotkey_ok: true, base: if n == "pt" { 0 } else { 2611 }, focus: (n == "es").then_some(view::Hit::Osd), ..Default::default() };
        std::fs::write(out.join(format!("set-{n}.bmp")), view::window(&r, &s, page, dark, k).0.bmp()).unwrap();
        std::fs::write(out.join(format!("osd-{n}.bmp")), view::osd(&r, &s, k).bmp()).unwrap();
    }
}
