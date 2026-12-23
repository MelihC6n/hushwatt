#![windows_subsystem = "windows"]
//! Tray icon, window, on-screen message and event wiring.
//!
//! Nothing polls. Windows reports changes, a short timer groups them, then `refresh`
//! reads the real state again. What is shown always comes from that reading.
//!
//! State lives in a thread-local cell. It is never borrowed across a call that can
//! deliver window messages, because those would come back here and borrow it again.

mod setup;

use hushwatt::autostart::{self, wide};
use hushwatt::canvas::{icon, Canvas, Rect};
use hushwatt::engine::{self, Fail, Mode, Power, Source};
use hushwatt::i18n::Lang;
use hushwatt::settings::{Level, Settings};
use hushwatt::status::{Note, Reading};
use hushwatt::store::FileStore;
use hushwatt::view::{self, Hit, Look, Page, HOTKEY_TEXT};
use hushwatt::win::{self, Windows};
use hushwatt::APP;
use std::cell::{Cell, RefCell};
use std::ffi::c_void;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicIsize, Ordering::SeqCst};
use windows_sys::core::GUID;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Globalization::GetUserDefaultUILanguage;
use windows_sys::Win32::Graphics::{Dwm::*, Gdi::*};
use windows_sys::Win32::System::{LibraryLoader::GetModuleHandleW, Power::*, SystemInformation::GetTickCount64, SystemServices::*, Threading::*};
use windows_sys::Win32::UI::{HiDpi::*, Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*};

// Missing from windows-sys: the tray icon was chosen with the keyboard.
const NIN_KEYSELECT: u32 = WM_USER + 1;
const WM_TRAY: u32 = WM_APP + 1;
const WM_EFFECTIVE: u32 = WM_APP + 2;
const WM_OPEN: u32 = WM_APP + 3;
const WM_QUIT_APP: u32 = WM_APP + 4;
const T_REFRESH: usize = 1;
const T_OSD: usize = 2;
const HOTKEY: i32 = 1;

fn class() -> String {
    format!("{APP}Window")
}
fn osd_class() -> String {
    format!("{APP}Osd")
}
/// The window of a running copy, if any.
fn find() -> HWND {
    unsafe { FindWindowW(wide(&class()).as_ptr(), null()) }
}

/// Written by a Windows worker thread, read by the window thread.
static EFFECTIVE: AtomicI32 = AtomicI32::new(-1);
static MAIN: AtomicIsize = AtomicIsize::new(0);

/// What was true when Windows refused a choice, to notice when the warning is outdated.
#[derive(Clone, Copy)]
struct Refused {
    source: Source,
    before: Option<engine::Guid>,
    active: Source,
}

struct State {
    settings: Settings,
    reading: Reading,
    autostart: bool,
    energy_saver: bool,
    /// Win32 code if Windows refused the last choice.
    mode_error: Option<u32>,
    refused: Option<Refused>,
    /// Win32 code if the speed limit doesn't match the modes; follows every refresh.
    limit_error: Option<u32>,
    hotkey_ok: bool,
    /// The user acted, so confirm on screen even if nothing changed.
    confirm: bool,
    /// What the last message or the start-up state showed.
    shown: Option<(Source, Option<Mode>, Option<Note>)>,
    hits: Vec<(Rect, Hit)>,
    /// The settings page is open instead of the modes.
    settings_open: bool,
    /// Until the window is closed for the first time after an install.
    welcome: bool,
    focus: Option<Hit>,
    pressed: Option<Hit>,
    unsaved: bool,
    icon: HICON,
}

thread_local! {
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
    static OSD: Cell<HWND> = const { Cell::new(null_mut()) };
    static HIDDEN_AT: Cell<u64> = const { Cell::new(0) };
    static TASKBAR: Cell<u32> = const { Cell::new(0) };
    /// The session is ending: the limit is gone and must not come back.
    static ENDING: Cell<bool> = const { Cell::new(false) };
    /// Explorer has accepted the current click protocol for our icon.
    static VERSIONED: Cell<bool> = const { Cell::new(false) };
    /// Scale of the window and of the message, as last placed. Painting must use the same.
    static SCALE: Cell<f32> = const { Cell::new(1.0) };
    static OSD_SCALE: Cell<f32> = const { Cell::new(1.0) };
}

impl State {
    fn reread(&mut self) {
        self.reading = Reading { mode_error: self.mode_error, limit_error: self.limit_error, ..read(&self.settings, self.energy_saver) };
    }
    fn save(&mut self) {
        self.unsaved = !self.settings.save();
    }
}

fn release_all() -> bool {
    engine::release_all(&mut Windows, &mut FileStore::default()).is_ok()
}

/// None while the state is not set up yet.
fn with<R>(f: impl FnOnce(&mut State) -> R) -> Option<R> {
    STATE.with(|s| s.borrow_mut().as_mut().map(f))
}

fn main_hwnd() -> HWND {
    MAIN.load(SeqCst) as HWND
}

fn dark(value: &str) -> bool {
    autostart::dword(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize", value) == Some(0)
}

fn limit(s: &Settings) -> Option<u32> {
    s.level.mhz(win::base_mhz())
}

/// Reads everything from Windows; nothing here is remembered from an earlier click.
fn read(s: &Settings, energy_saver: bool) -> Reading {
    let (p, (source, has_battery)) = (Windows, win::source());
    let get = |s| p.chosen(s).ok().and_then(Mode::from_guid);
    let scheme = p.scheme().unwrap_or(0);
    let eff = EFFECTIVE.load(SeqCst);
    Reading {
        source,
        has_battery,
        chosen: [get(Source::Ac), get(Source::Dc)],
        effective: (eff >= 0).then_some(eff),
        energy_saver,
        plan_is_balanced: scheme == win::BALANCED_PLAN,
        cap: p.cap(scheme, source).unwrap_or(0),
        want_cap: limit(s),
        mode_error: None,
        limit_error: None,
    }
}

fn main() {
    let arg: Vec<String> = std::env::args().skip(1).collect();
    unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    let system = Lang::from_langid(unsafe { GetUserDefaultUILanguage() });
    let settings = Settings::load(system);
    if let Some(code) = setup::run(&arg, settings.lang.t()) {
        std::process::exit(code);
    }
    match arg.first().map(String::as_str) {
        Some("--quit") => {
            let ok = unsafe { close_running(find()) };
            std::process::exit(!ok as i32);
        }
        Some("--restore") => {
            // A running copy would put the limit back at its next event.
            let ok = unsafe { close_running(find()) } && release_all();
            println!("{}", if ok { "restored" } else { "failed" });
            std::process::exit(!ok as i32);
        }
        Some("--status") => {
            print_status(&settings);
            return;
        }
        _ => {}
    }
    unsafe {
        let mutex = CreateMutexW(null(), 0, wide(&format!("Local\\{APP}")).as_ptr());
        if !mutex.is_null() && GetLastError() == ERROR_ALREADY_EXISTS {
            AllowSetForegroundWindow(ASFW_ANY);
            PostMessageW(find(), WM_OPEN, 0, 0);
            return;
        }
        if !win::supported() {
            MessageBoxW(null_mut(), wide(settings.lang.t().unsupported).as_ptr(), wide("HushWatt").as_ptr(), MB_ICONINFORMATION);
            return;
        }
        on_panic();
        let start = arg.first().map_or("", String::as_str);
        run(settings, start != "--startup", start == "--welcome");
    }
}

fn print_status(s: &Settings) {
    let r = read(s, false);
    let mode = |m: Option<Mode>| m.map_or("other".into(), |m| format!("{m:?}"));
    println!("HushWatt {}", env!("CARGO_PKG_VERSION"));
    println!("power source: {:?}, battery: {}", r.source, r.has_battery);
    println!("chosen mode: plugged in {}, on battery {}", mode(r.chosen[0]), mode(r.chosen[1]));
    println!("speed limit now: {} MHz, wanted in Quiet: {:?}, base clock used: {} MHz", r.cap, r.want_cap, win::base_mhz());
    println!("plan is Balanced: {}", r.plan_is_balanced);
    println!("energy saver and mode in effect: not read here, see the window");
}

/// After a crash nobody would watch the speed limit, so it goes first. The hook runs even
/// though the program aborts on panic.
fn on_panic() {
    static ONCE: AtomicBool = AtomicBool::new(false);
    std::panic::set_hook(Box::new(|info| {
        if !ONCE.swap(true, SeqCst) {
            release_all();
            let text = format!("HushWatt {}\n{info}\n", env!("CARGO_PKG_VERSION"));
            let _ = std::fs::create_dir_all(hushwatt::store::dir());
            let _ = std::fs::write(hushwatt::store::dir().join("crash.txt"), text);
        }
    }));
}

unsafe fn close_running(hwnd: HWND) -> bool {
    if hwnd.is_null() {
        return true;
    }
    let mut pid = 0;
    GetWindowThreadProcessId(hwnd, &mut pid);
    let p = OpenProcess(PROCESS_SYNCHRONIZE, 0, pid);
    if p.is_null() {
        return false;
    }
    PostMessageW(hwnd, WM_QUIT_APP, 0, 0);
    let done = WaitForSingleObject(p, 5000) == WAIT_OBJECT_0;
    CloseHandle(p);
    done
}

unsafe fn run(settings: Settings, show: bool, welcome: bool) {
    let inst = GetModuleHandleW(null());
    for (name, proc) in [(class(), main_proc as unsafe extern "system" fn(_, _, _, _) -> _), (osd_class(), osd_proc)] {
        let n = wide(&name);
        let wc = WNDCLASSW { lpfnWndProc: Some(proc), hInstance: inst, lpszClassName: n.as_ptr(), hCursor: LoadCursorW(null_mut(), IDC_ARROW), ..std::mem::zeroed() };
        RegisterClassW(&wc);
    }
    TASKBAR.set(RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()));
    let make = |class: &str, ex: u32| CreateWindowExW(ex, wide(class).as_ptr(), wide("HushWatt").as_ptr(), WS_POPUP, 0, 0, 10, 10, null_mut(), null_mut(), inst, null());
    let hwnd = make(&class(), WS_EX_TOOLWINDOW | WS_EX_TOPMOST);
    let osd = make(&osd_class(), WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_LAYERED | WS_EX_TRANSPARENT);
    if hwnd.is_null() || osd.is_null() {
        return;
    }
    MAIN.store(hwnd as isize, SeqCst);
    OSD.set(osd);
    SetLayeredWindowAttributes(osd, 0, 245, LWA_ALPHA);
    for w in [hwnd, osd] {
        let round = DWMWCP_ROUND;
        DwmSetWindowAttribute(w, DWMWA_WINDOW_CORNER_PREFERENCE as _, &round as *const _ as _, 4);
    }
    // After a crash the stored limit may not be the one in effect.
    if engine::Store::load(&FileStore::default()).is_ok_and(|b| !b.is_empty()) {
        let _ = Windows.activate();
    }
    let reading = read(&settings, false);
    STATE.with(|s| {
        *s.borrow_mut() = Some(State { settings, reading, autostart: autostart::enabled(), energy_saver: false, mode_error: None, refused: None, limit_error: None, hotkey_ok: false, confirm: false, shown: None, hits: vec![], settings_open: false, welcome, focus: None, pressed: None, unsaved: false, icon: null_mut() })
    });

    for g in [GUID_ACDC_POWER_SOURCE, win::ENERGY_SAVER, GUID_ACTIVE_POWERSCHEME] {
        RegisterPowerSettingNotification(hwnd as _, &g, DEVICE_NOTIFY_WINDOW_HANDLE);
    }
    let mut eff: *mut c_void = null_mut();
    PowerRegisterForEffectivePowerModeNotifications(EFFECTIVE_POWER_MODE_V2, Some(on_effective), null(), &mut eff);
    apply_hotkey(hwnd);
    update_tray(hwnd, NIM_ADD);
    later(hwnd, 300);
    if show {
        open(hwnd);
    }

    let mut m: MSG = std::mem::zeroed();
    while GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
        TranslateMessage(&m);
        DispatchMessageW(&m);
    }
    PowerUnregisterFromEffectivePowerModeNotifications(eff);
}

unsafe extern "system" fn on_effective(mode: EFFECTIVE_POWER_MODE, _: *const c_void) {
    EFFECTIVE.store(mode, SeqCst);
    PostMessageW(main_hwnd(), WM_EFFECTIVE, 0, 0);
}

/// Groups bursts of events (plug, plan, mode) into one reading.
unsafe fn later(hwnd: HWND, ms: u32) {
    if !ENDING.get() {
        SetTimer(hwnd, T_REFRESH, ms, None);
    }
}

unsafe fn refresh(hwnd: HWND) {
    if ENDING.get() {
        return;
    }
    let message = with(|s| {
        s.limit_error = engine::reconcile(&mut Windows, &mut FileStore::default(), limit(&s.settings)).err();
        // Over once that mode changed after all, by whatever means, or the power source did.
        if s.refused.is_some_and(|r| Windows.chosen(r.source).ok() != r.before || win::source().0 != r.active) {
            s.mode_error = None;
        }
        s.reread();
        let now = (s.reading.source, s.reading.active(), s.reading.note());
        let first = s.shown.is_none();
        let changed = s.shown.replace(now) != Some(now);
        let confirm = std::mem::take(&mut s.confirm);
        s.settings.osd && !first && (changed || confirm)
    });
    update_tray(hwnd, NIM_MODIFY);
    if IsWindowVisible(hwnd) != 0 {
        place(hwnd);
    }
    if message == Some(true) {
        show_osd();
    }
}

unsafe fn choose(hwnd: HWND, src: Source, m: Mode) {
    if ENDING.get() {
        return;
    }
    with(|s| {
        let before = Windows.chosen(src).ok();
        let active = win::source().0;
        let r = engine::set_mode(&mut Windows, &mut FileStore::default(), src, m, limit(&s.settings));
        (s.mode_error, s.limit_error) = match r {
            Ok(()) => (None, None),
            Err(Fail::Mode(e)) => (Some(e), s.limit_error),
            Err(Fail::Limit(e)) => (None, Some(e)),
        };
        s.refused = Some(Refused { source: src, before, active });
        s.welcome = false;
        s.confirm = r.is_err() || src == active;
    });
    // Windows reports the effective mode within about 40 ms; wait for it before showing.
    later(hwnd, 150);
}

unsafe fn set_level(hwnd: HWND, l: Level) {
    with(|s| {
        s.settings.level = l;
        s.save();
        // In another mode the limit isn't in use, so there is nothing to announce.
        s.confirm = s.reading.active() == Some(Mode::Quiet);
    });
    later(hwnd, 10);
}

unsafe fn apply_hotkey(hwnd: HWND) {
    UnregisterHotKey(hwnd, HOTKEY);
    if with(|s| s.settings.hotkey) == Some(true) {
        let ok = RegisterHotKey(hwnd, HOTKEY, MOD_CONTROL | MOD_ALT | MOD_SHIFT | MOD_NOREPEAT, b'P' as u32) != 0;
        with(|s| s.hotkey_ok = ok);
    }
}

unsafe fn toggle_hotkey(hwnd: HWND) {
    with(|s| {
        s.settings.hotkey = !s.settings.hotkey;
        s.save();
    });
    apply_hotkey(hwnd);
}

unsafe fn update_tray(hwnd: HWND, op: u32) {
    let taskbar_dark = dark("SystemUsesLightTheme");
    // The system DPI is fixed at sign-in; the taskbar follows later scale changes.
    let dpi = match GetDpiForWindow(FindWindowW(wide("Shell_TrayWnd").as_ptr(), null())) {
        0 => GetDpiForSystem(),
        d => d,
    };
    let size = GetSystemMetricsForDpi(SM_CXSMICON, dpi);
    let Some((new, old, tip)) = with(|s| {
        let r = &s.reading;
        let t = s.settings.lang.t();
        let new = icon(r.active(), size, Look::get(taskbar_dark).mode(r.active()), r.note().is_some());
        let tip = format!("HushWatt: {}\n{}", t.mode(r.active()), r.note().map_or_else(|| view::subtitle(r, &s.settings), |n| view::note_text(r, t, n)));
        (new, std::mem::replace(&mut s.icon, new), tip)
    }) else {
        return;
    };
    let mut d: NOTIFYICONDATAW = std::mem::zeroed();
    d.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    d.hWnd = hwnd;
    d.uID = 1;
    d.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP | NIF_SHOWTIP;
    d.uCallbackMessage = WM_TRAY;
    d.hIcon = new;
    let mut chars = wide(&tip);
    chars.truncate(127);
    d.szTip[..chars.len()].copy_from_slice(&chars);
    d.szTip[127] = 0;
    // Explorer may not be ready at sign-in; TaskbarCreated adds the icon again then.
    let other = if op == NIM_ADD { NIM_MODIFY } else { NIM_ADD };
    if op == NIM_ADD {
        VERSIONED.set(false);
    }
    let done = Shell_NotifyIconW(op, &d) != 0 || {
        // Falling back to adding means there was no icon, or a new one just appeared.
        VERSIONED.set(false);
        Shell_NotifyIconW(other, &d) != 0
    };
    // Without this Explorer reports clicks in a form we don't handle. A slow Explorer can
    // add the icon after reporting a timeout, so it is repeated until it is accepted.
    if done && !VERSIONED.get() {
        d.Anonymous.uVersion = NOTIFYICON_VERSION_4;
        VERSIONED.set(Shell_NotifyIconW(NIM_SETVERSION, &d) != 0);
    }
    if !old.is_null() {
        DestroyIcon(old);
    }
}

unsafe fn monitor(at: POINT) -> (RECT, f32) {
    let m = MonitorFromPoint(at, MONITOR_DEFAULTTONEAREST);
    let mut mi: MONITORINFO = std::mem::zeroed();
    mi.cbSize = size_of::<MONITORINFO>() as u32;
    GetMonitorInfoW(m, &mut mi);
    let (mut x, mut y) = (96, 96);
    GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut x, &mut y);
    (mi.rcWork, x as f32 / 96.0)
}

/// The user's "Make text bigger" setting. The whole window grows with it.
fn text_scale() -> f32 {
    autostart::dword(r"Software\Microsoft\Accessibility", "TextScaleFactor").unwrap_or(100).clamp(100, 225) as f32 / 100.0
}

/// Paints the window's current state and remembers where its controls are.
fn paint_window(k: f32) -> Option<Canvas> {
    let is_dark = dark("AppsUseLightTheme");
    with(|s| {
        let page = Page { settings: s.settings_open, welcome: s.welcome, autostart: s.autostart, hotkey_ok: s.hotkey_ok, base: win::base_mhz(), focus: s.focus, pressed: s.pressed, unsaved: s.unsaved };
        let (c, hits) = view::window(&s.reading, &s.settings, page, is_dark, k);
        s.hits = hits;
        c
    })
}

/// Sizes the window for its content and keeps it in the corner next to the tray.
unsafe fn place(hwnd: HWND) {
    let mut r: RECT = std::mem::zeroed();
    GetWindowRect(hwnd, &mut r);
    let at = if IsWindowVisible(hwnd) != 0 {
        POINT { x: r.right - 5, y: r.bottom - 5 }
    } else {
        let mut p = POINT { x: 0, y: 0 };
        GetCursorPos(&mut p);
        p
    };
    let (work, dpi) = monitor(at);
    let gap = (12.0 * dpi) as i32;
    let (w, h) = ((work.right - work.left - 2 * gap) as f32, (work.bottom - work.top - 2 * gap) as f32);
    let mut k = (dpi * text_scale()).min(w / 360.0);
    let Some(mut c) = paint_window(k) else { return };
    if c.h as f32 > h {
        k *= h / c.h as f32 * 0.99;
        let Some(smaller) = paint_window(k) else { return };
        c = smaller;
    }
    SCALE.set(k);
    SetWindowPos(hwnd, HWND_TOPMOST, work.right - c.w - gap, work.bottom - c.h - gap, c.w, c.h, SWP_NOACTIVATE);
    InvalidateRect(hwnd, null(), 0);
}

unsafe fn open(hwnd: HWND) {
    with(|s| {
        s.focus = None;
        s.settings_open = false;
        s.autostart = autostart::enabled();
        s.reread();
    });
    place(hwnd);
    ShowWindow(hwnd, SW_SHOW);
    SetForegroundWindow(hwnd);
    SetFocus(hwnd);
    update_tray(hwnd, NIM_MODIFY);
    // Repairs a limit that another program changed without any event reaching us.
    later(hwnd, 10);
}

unsafe fn show_osd() {
    let mut q = 0;
    SHQueryUserNotificationState(&mut q);
    if matches!(q, QUNS_BUSY | QUNS_RUNNING_D3D_FULL_SCREEN | QUNS_PRESENTATION_MODE) {
        return;
    }
    let mut r: RECT = std::mem::zeroed();
    let mut at = POINT { x: 0, y: 0 };
    let front = GetForegroundWindow();
    let hidden = front == main_hwnd() && IsWindowVisible(front) == 0;
    if !hidden && GetWindowRect(front, &mut r) != 0 {
        at = POINT { x: (r.left + r.right) / 2, y: (r.top + r.bottom) / 2 };
    } else {
        GetCursorPos(&mut at);
    }
    let (work, dpi) = monitor(at);
    // The widest message is about 420 units.
    let k = (dpi * text_scale()).min((work.right - work.left) as f32 / 440.0);
    OSD_SCALE.set(k);
    let Some((c, long)) = with(|s| (view::osd(&s.reading, &s.settings, k), s.reading.note().is_some())) else { return };
    let osd = OSD.get();
    SetWindowPos(osd, HWND_TOPMOST, (work.left + work.right - c.w) / 2, work.top + (40.0 * k) as i32, c.w, c.h, SWP_NOACTIVATE | SWP_SHOWWINDOW);
    InvalidateRect(osd, null(), 0);
    // A message with an explanation takes longer to read.
    SetTimer(osd, T_OSD, if long { 4000 } else { 1800 }, None);
}

unsafe fn blit(hwnd: HWND, c: Option<Canvas>) {
    let mut ps: PAINTSTRUCT = std::mem::zeroed();
    let dc = BeginPaint(hwnd, &mut ps);
    if let Some(c) = c {
        GdiFlush();
        BitBlt(dc, 0, 0, c.w, c.h, c.dc, 0, 0, SRCCOPY);
    }
    EndPaint(hwnd, &ps);
}

unsafe fn activate(hwnd: HWND, h: Hit) {
    match h {
        Hit::Mode(s, m) => choose(hwnd, s, m),
        Hit::Autostart => {
            with(|s| {
                autostart::set(!s.autostart);
                s.autostart = autostart::enabled();
            });
        }
        Hit::Osd => {
            with(|s| {
                s.settings.osd = !s.settings.osd;
                s.save();
            });
        }
        Hit::Level(l) => set_level(hwnd, l),
        Hit::Hotkey => toggle_hotkey(hwnd),
        Hit::Gear => {
            with(|s| s.settings_open = !s.settings_open);
        }
        Hit::Lang => {
            let m = CreatePopupMenu();
            fill_languages(m);
            // Next to its row, so it is in the right place for the keyboard too.
            let r = with(|s| s.hits.iter().find(|(_, h)| *h == Hit::Lang).map(|(r, _)| *r)).flatten();
            let mut p = r.map_or(POINT { x: 0, y: 0 }, |r| POINT { x: (r.x + r.w) as i32, y: r.y as i32 });
            ClientToScreen(hwnd, &mut p);
            let id = TrackPopupMenu(m, TPM_RETURNCMD | TPM_RIGHTALIGN | TPM_BOTTOMALIGN, p.x, p.y, 0, hwnd, null());
            DestroyMenu(m);
            command(hwnd, id as usize);
        }
    }
    if IsWindowVisible(hwnd) != 0 {
        place(hwnd);
    }
}

// Menu command numbers; the last digit is the choice.
const C_MODE: usize = 10;
const C_LEVEL: usize = 20;
const C_LANG: usize = 30;
const C_RUN: usize = 40;
const C_OSD: usize = 41;
const C_KEY: usize = 42;
const C_EXIT: usize = 43;
const C_NEW: usize = 44;
/// The modes again, for the power source that isn't in use.
const C_OTHER: usize = 50;

const RELEASES: &str = "https://github.com/MelihC6n/hushwatt/releases/latest";

unsafe fn item(m: HMENU, id: usize, text: &str, checked: bool, radio: bool) {
    AppendMenuW(m, if checked { MF_CHECKED } else { 0 }, id, wide(text).as_ptr());
    if checked && radio {
        CheckMenuRadioItem(m, id as u32, id as u32, id as u32, MF_BYCOMMAND);
    }
}

unsafe fn fill_languages(m: HMENU) {
    let cur = with(|s| s.settings.lang);
    for (i, l) in Lang::ALL.into_iter().enumerate() {
        item(m, C_LANG + i, l.t().name, Some(l) == cur, true);
    }
}

/// Offers everything the window does, and as a standard menu it works with Narrator.
unsafe fn menu(hwnd: HWND, x: i32, y: i32) {
    let Some((r, s, auto, key_ok)) = with(|s| {
        s.autostart = autostart::enabled();
        s.reread();
        (s.reading, s.settings, s.autostart, s.hotkey_ok)
    }) else {
        return;
    };
    let t = s.lang.t();
    let (m, levels, langs) = (CreatePopupMenu(), CreatePopupMenu(), CreatePopupMenu());
    let name = |s| if s == Source::Ac { t.ac } else { t.dc };
    if let Some(n) = r.note() {
        AppendMenuW(m, MF_GRAYED, 0, wide(&view::note_text(&r, t, n)).as_ptr());
        AppendMenuW(m, MF_SEPARATOR, 0, null());
    }
    if r.has_battery {
        AppendMenuW(m, MF_GRAYED, 0, wide(&format!("{} ({})", name(r.source), t.now)).as_ptr());
    }
    for (i, mode) in Mode::ALL.into_iter().enumerate() {
        item(m, C_MODE + i, t.modes[i], r.active() == Some(mode), true);
    }
    if r.has_battery {
        let (o, sub) = (r.source.other(), CreatePopupMenu());
        for (i, mode) in Mode::ALL.into_iter().enumerate() {
            item(sub, C_OTHER + i, t.modes[i], r.chosen[o as usize] == Some(mode), true);
        }
        AppendMenuW(m, MF_POPUP, sub as usize, wide(name(o)).as_ptr());
    }
    AppendMenuW(m, MF_SEPARATOR, 0, null());
    if win::base_mhz() == 0 {
        AppendMenuW(levels, MF_GRAYED, 0, wide(t.no_limit_hybrid).as_ptr());
    } else {
        for (i, l) in Level::ALL.into_iter().enumerate() {
            let text = l.mhz(win::base_mhz()).map_or(t.off.into(), |v| format!("{} GHz", t.ghz(v)));
            item(levels, C_LEVEL + i, &text, s.level == l, true);
        }
    }
    AppendMenuW(m, MF_POPUP, levels as usize, wide(t.limit).as_ptr());
    item(m, C_RUN, t.run, auto, false);
    item(m, C_OSD, t.osd, s.osd, false);
    item(m, C_KEY, &format!("{}\t{}", t.hotkey, if s.hotkey && !key_ok { t.key_taken } else { HOTKEY_TEXT }), s.hotkey, false);
    fill_languages(langs);
    AppendMenuW(m, MF_POPUP, langs as usize, wide(t.lang).as_ptr());
    AppendMenuW(m, MF_SEPARATOR, 0, null());
    item(m, C_NEW, &format!("{}\tHushWatt {}", t.updates, env!("CARGO_PKG_VERSION")), false, false);
    item(m, C_EXIT, t.exit, false, false);
    // Without this the menu would stay open when the user clicks elsewhere.
    let front = GetForegroundWindow();
    SetForegroundWindow(hwnd);
    let id = TrackPopupMenu(m, TPM_RETURNCMD | TPM_RIGHTBUTTON, x, y, 0, hwnd, null()) as usize;
    PostMessageW(hwnd, WM_NULL, 0, 0);
    // Hand the keyboard back instead of keeping it in a hidden window.
    if IsWindowVisible(hwnd) == 0 && GetForegroundWindow() == hwnd && !front.is_null() {
        SetForegroundWindow(front);
    }
    DestroyMenu(m);
    // For the source the menu named, even if the plug moved while it was open.
    match id {
        C_MODE..=12 => choose(hwnd, r.source, Mode::ALL[id - C_MODE]),
        C_OTHER..=52 => choose(hwnd, r.source.other(), Mode::ALL[id - C_OTHER]),
        _ => command(hwnd, id),
    }
}

unsafe fn command(hwnd: HWND, id: usize) {
    match id {
        // Opens the user's browser; HushWatt itself never goes online.
        C_NEW => {
            ShellExecuteW(null_mut(), null(), wide(RELEASES).as_ptr(), null(), null(), SW_SHOWNORMAL);
        }
        C_LEVEL..=23 => set_level(hwnd, Level::ALL[id - C_LEVEL]),
        C_LANG..=35 => {
            with(|s| {
                s.settings.lang = Lang::ALL[id - C_LANG];
                s.save();
            });
            update_tray(hwnd, NIM_MODIFY);
        }
        C_RUN => activate(hwnd, Hit::Autostart),
        C_OSD => activate(hwnd, Hit::Osd),
        C_KEY => toggle_hotkey(hwnd),
        C_EXIT => {
            KillTimer(hwnd, T_REFRESH);
            ENDING.set(true);
            if !release_all() && !release_all() {
                let text = with(|s| s.settings.lang.t().stuck).unwrap_or_default();
                MessageBoxW(null_mut(), wide(text).as_ptr(), wide("HushWatt").as_ptr(), MB_ICONWARNING);
            }
            DestroyWindow(hwnd);
        }
        _ => {}
    }
}

unsafe fn key(hwnd: HWND, vk: u16) {
    if vk == VK_ESCAPE {
        with(|s| s.welcome = false);
        // One step at a time: settings, then the window.
        if with(|s| std::mem::take(&mut s.settings_open)) == Some(true) {
            with(|s| s.focus = Some(Hit::Gear));
            place(hwnd);
        } else {
            ShowWindow(hwnd, SW_HIDE);
        }
        return;
    }
    let step: isize = match vk {
        VK_TAB if GetKeyState(VK_SHIFT as i32) < 0 => -1,
        VK_LEFT | VK_UP => -1,
        VK_TAB | VK_RIGHT | VK_DOWN => 1,
        VK_RETURN | VK_SPACE => {
            if let Some(Some(h)) = with(|s| s.focus) {
                activate(hwnd, h);
            }
            return;
        }
        _ => return,
    };
    with(|s| {
        let n = s.hits.len() as isize;
        if n > 0 {
            let at = s.hits.iter().position(|(_, h)| Some(*h) == s.focus).map(|i| i as isize);
            let next = at.map_or(if step > 0 { 0 } else { n - 1 }, |i| (i + step).rem_euclid(n));
            s.focus = Some(s.hits[next as usize].1);
        }
    });
    InvalidateRect(hwnd, null(), 0);
}

fn hit(s: &State, lp: LPARAM) -> Option<Hit> {
    let (x, y) = (lp as i16 as f32, (lp >> 16) as i16 as f32);
    s.hits.iter().find(|(r, _)| r.has(x, y)).map(|(_, h)| *h)
}

fn same(a: &GUID, b: &GUID) -> bool {
    win::to_u128(a) == win::to_u128(b)
}

unsafe extern "system" fn main_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => {
            blit(hwnd, paint_window(SCALE.get()));
            return 0;
        }
        WM_ERASEBKGND => return 1,
        WM_TRAY => {
            match (lp & 0xffff) as u32 {
                NIN_SELECT | NIN_KEYSELECT => {
                    // The click that opens the window also closes it by taking the focus.
                    if IsWindowVisible(hwnd) == 0 && GetTickCount64() - HIDDEN_AT.get() > 250 {
                        // Whoever clicks the icon has found it.
                        with(|s| s.welcome = false);
                        open(hwnd);
                    }
                }
                WM_CONTEXTMENU => menu(hwnd, wp as i16 as i32, (wp >> 16) as i16 as i32),
                _ => {}
            }
            return 0;
        }
        WM_OPEN => open(hwnd),
        WM_QUIT_APP => {
            DestroyWindow(hwnd);
        }
        WM_EFFECTIVE => later(hwnd, 150),
        WM_HOTKEY => {
            let src = win::source().0;
            let now = Windows.chosen(src).ok().and_then(Mode::from_guid);
            choose(hwnd, src, now.map_or(Mode::Balanced, Mode::next));
        }
        WM_POWERBROADCAST => {
            if wp as u32 == PBT_POWERSETTINGCHANGE && lp != 0 {
                let p = &*(lp as *const POWERBROADCAST_SETTING);
                if same(&p.PowerSetting, &win::ENERGY_SAVER) && p.DataLength >= 4 {
                    let v = (p.Data.as_ptr() as *const u32).read_unaligned();
                    with(|s| s.energy_saver = v != 0);
                }
            }
            later(hwnd, 200);
            return 1;
        }
        WM_TIMER if wp == T_REFRESH => {
            KillTimer(hwnd, T_REFRESH);
            refresh(hwnd);
            return 0;
        }
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => {
            with(|s| s.pressed = hit(s, lp));
            SetCapture(hwnd);
            InvalidateRect(hwnd, null(), 0);
            return 0;
        }
        // Counts only where it started, so sliding away cancels it.
        WM_LBUTTONUP => {
            let chosen = with(|s| s.pressed.take().filter(|h| hit(s, lp) == Some(*h))).flatten();
            ReleaseCapture();
            InvalidateRect(hwnd, null(), 0);
            if let Some(h) = chosen {
                activate(hwnd, h);
            }
            return 0;
        }
        WM_CAPTURECHANGED => {
            with(|s| s.pressed = None);
            InvalidateRect(hwnd, null(), 0);
        }
        WM_KEYDOWN => {
            if IsWindowVisible(hwnd) != 0 {
                key(hwnd, wp as u16);
            }
            return 0;
        }
        // Alt+F4 closes the window, not the program.
        WM_SYSCOMMAND if wp & 0xfff0 == SC_CLOSE as usize => {
            ShowWindow(hwnd, SW_HIDE);
            return 0;
        }
        WM_DISPLAYCHANGE => update_tray(hwnd, NIM_MODIFY),
        WM_ACTIVATE if wp & 0xffff == WA_INACTIVE as usize && IsWindowVisible(hwnd) != 0 => {
            HIDDEN_AT.set(GetTickCount64());
            ShowWindow(hwnd, SW_HIDE);
        }
        // The window has explained a refused choice; the icon needn't keep warning. Clearing
        // `shown` keeps the next refresh from announcing it.
        WM_SHOWWINDOW if wp == 0 => {
            if with(|s| s.mode_error.take()).flatten().is_some() {
                with(|s| s.shown = None);
                later(hwnd, 10);
            }
        }
        WM_SETTINGCHANGE => {
            update_tray(hwnd, NIM_MODIFY);
            if IsWindowVisible(hwnd) != 0 {
                place(hwnd);
            }
        }
        // Nobody watches the limit once we are gone, so it goes too. Windows keeps the mode.
        WM_ENDSESSION if wp != 0 => {
            ENDING.set(true);
            KillTimer(hwnd, T_REFRESH);
            release_all();
        }
        WM_DESTROY => {
            ENDING.set(true);
            KillTimer(hwnd, T_REFRESH);
            release_all();
            let mut d: NOTIFYICONDATAW = std::mem::zeroed();
            d.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
            d.hWnd = hwnd;
            d.uID = 1;
            Shell_NotifyIconW(NIM_DELETE, &d);
            PostQuitMessage(0);
            return 0;
        }
        m if m != 0 && m == TASKBAR.get() => update_tray(hwnd, NIM_ADD),
        _ => {}
    }
    DefWindowProcW(hwnd, msg, wp, lp)
}

unsafe extern "system" fn osd_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => {
            let k = OSD_SCALE.get();
            blit(hwnd, with(|s| view::osd(&s.reading, &s.settings, k)));
            0
        }
        WM_TIMER => {
            KillTimer(hwnd, T_OSD);
            ShowWindow(hwnd, SW_HIDE);
            0
        }
        WM_MOUSEACTIVATE => MA_NOACTIVATE as LRESULT,
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}
