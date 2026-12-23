//! Per-user install and removal, built into the program: HushWatt-Setup.exe is this same
//! file. No administrator rights and no separate installer.
//!
//!   --install [--silent]     copy to %LOCALAPPDATA%\Programs, Start menu, "Installed apps"
//!   --uninstall [--silent]   the reverse
use crate::{close_running, find, release_all};
use hushwatt::autostart::{self, wide};
use hushwatt::{engine, i18n::Text, store, win, APP};
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};
use std::{env, ffi::c_void, fs, io, process::Command, thread, time::Duration};
use windows_sys::core::GUID;
use windows_sys::Win32::System::{Com::*, Registry::*};
use windows_sys::Win32::UI::{Shell::*, WindowsAndMessaging::*};

const EXE: &str = "hushwatt.exe";
const NEW: &str = "hushwatt.new";
const UNINSTALL: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall";

fn var(name: &str) -> io::Result<PathBuf> {
    env::var_os(name).map(PathBuf::from).ok_or_else(|| io::Error::other(name.to_string()))
}
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Version of the installed copy, from its entry in "Installed apps".
fn installed() -> Option<String> {
    if !target().ok()?.join(EXE).exists() {
        return None;
    }
    let (k, n, mut b, mut len) = (wide(&key()), wide("DisplayVersion"), [0u16; 64], 128u32);
    let rc = unsafe { RegGetValueW(HKEY_CURRENT_USER, k.as_ptr(), n.as_ptr(), RRF_RT_REG_SZ, null_mut(), b.as_mut_ptr() as _, &mut len) };
    (rc == 0).then(|| String::from_utf16_lossy(&b).trim_end_matches('\0').into())
}

fn newer(a: &str, b: &str) -> bool {
    let n = |v: &str| v.split('.').map(|x| x.parse().unwrap_or(0)).collect::<Vec<u32>>();
    n(a) > n(b)
}

fn target() -> io::Result<PathBuf> {
    Ok(var("LOCALAPPDATA")?.join("Programs").join(APP))
}
fn shortcut() -> io::Result<PathBuf> {
    Ok(var("APPDATA")?.join(r"Microsoft\Windows\Start Menu\Programs").join(format!("{APP}.lnk")))
}

/// Exit code when the arguments asked for setup work, None to start normally.
pub fn run(args: &[String], t: &Text) -> Option<i32> {
    let me = env::current_exe().ok()?;
    let silent = args.iter().any(|a| a == "--silent");
    let named_setup = me.file_stem()?.to_string_lossy().to_lowercase().contains("setup");
    let r = match args.first().map(String::as_str) {
        Some("--uninstall") => {
            if !silent && !ask(t.remove, false) {
                return Some(1);
            }
            uninstall(&me, silent)
        }
        Some("--finish-uninstall") => remove().map(|()| {
            if !silent {
                tell(t.removed, MB_ICONINFORMATION);
            }
        }),
        a if a == Some("--install") || named_setup && (a.is_none() || a == Some("--silent")) => {
            // Checked before anything is copied: installed on an older Windows, the app would
            // only show this message, and again at every sign-in.
            if !win::supported() {
                if !silent {
                    tell(t.unsupported, MB_ICONINFORMATION);
                }
                return Some(2);
            }
            let agreed = silent
                || match installed() {
                    Some(v) if newer(&v, VERSION) => ask(&t.older.replace("{}", &v), true),
                    Some(_) => ask(&t.update.replace("{}", VERSION), false),
                    None => ask(t.install, false),
                };
            if !agreed {
                return Some(1);
            }
            install(&me, silent)
        }
        _ => return None,
    };
    if r.is_err() && !silent {
        tell(t.setup_failed, MB_ICONWARNING);
    }
    Some(r.is_err() as i32)
}

fn ask(text: &str, no_first: bool) -> bool {
    let style = MB_YESNO | MB_ICONQUESTION | MB_SETFOREGROUND | if no_first { MB_DEFBUTTON2 } else { 0 };
    unsafe { MessageBoxW(null_mut(), wide(text).as_ptr(), wide(&format!("HushWatt {VERSION}")).as_ptr(), style) == IDYES }
}
fn tell(text: &str, icon: MESSAGEBOX_STYLE) {
    unsafe { MessageBoxW(null_mut(), wide(text).as_ptr(), wide("HushWatt").as_ptr(), icon | MB_SETFOREGROUND) };
}

/// A program file stays locked for a moment after its process ends.
fn retry<T>(mut f: impl FnMut() -> io::Result<T>) -> io::Result<T> {
    let mut last = f();
    for _ in 0..20 {
        if last.is_ok() {
            break;
        }
        thread::sleep(Duration::from_millis(150));
        last = f();
    }
    last
}

fn stop() -> io::Result<()> {
    if unsafe { close_running(find()) } {
        Ok(())
    } else {
        Err(io::Error::other("still running"))
    }
}

fn install(me: &Path, silent: bool) -> io::Result<()> {
    let dir = target()?;
    let exe = dir.join(EXE);
    // The same test that decided the question, which mentions starting with Windows.
    let (had_autostart, first) = (autostart::registered(), installed().is_none());
    let was_running = !find().is_null();
    let done = replace(me, &dir, &exe).and_then(|()| register(&dir, &exe));
    if done.is_ok() && (had_autostart || (first && !silent)) {
        // An update keeps the user's choice. A silent first install doesn't make it for them.
        autostart::register(&exe);
    }
    if done.is_ok() && !silent {
        // Opens the window with a note, so it's clear that it worked and where the icon is.
        if elevated() {
            // Started directly it would run as administrator too, and then no normal setup
            // could close it. The desktop starts it with the user's own rights.
            Command::new(var("SystemRoot")?.join("explorer.exe")).arg(&exe).spawn()?;
        } else {
            Command::new(&exe).arg("--welcome").spawn()?;
        }
    } else if was_running {
        resume(&exe);
    }
    done
}

fn elevated() -> bool {
    unsafe { IsUserAnAdmin() != 0 }
}

/// Starts a copy again that was closed for setup. Without it the icon and the speed limit
/// would be missing until the next sign-in.
fn resume(exe: &Path) {
    if find().is_null() && exe.exists() && !elevated() {
        let _ = Command::new(exe).arg("--startup").spawn();
    }
}

fn replace(me: &Path, dir: &Path, exe: &Path) -> io::Result<()> {
    if me == exe {
        return Ok(());
    }
    // Copied next to the old file before that one is closed, so a full disk or a locked
    // folder leaves the running version alone.
    let new = dir.join(NEW);
    fs::create_dir_all(dir)?;
    let r = fs::copy(me, &new).and_then(|_| stop()).and_then(|()| retry(|| fs::rename(&new, exe)));
    if r.is_err() {
        let _ = fs::remove_file(&new);
    }
    r
}

fn register(dir: &Path, exe: &Path) -> io::Result<()> {
    link(&shortcut()?, exe)?;
    let kb = fs::metadata(exe)?.len().div_ceil(1024) as u32;
    let q = format!("\"{}\"", exe.display());
    for (name, value) in [
        ("DisplayName", "HushWatt".to_string()),
        ("DisplayVersion", env!("CARGO_PKG_VERSION").into()),
        ("Publisher", "HushWatt".into()),
        ("DisplayIcon", exe.display().to_string()),
        ("InstallLocation", dir.display().to_string()),
        ("UninstallString", format!("{q} --uninstall")),
        ("QuietUninstallString", format!("{q} --uninstall --silent")),
    ] {
        let v = wide(&value);
        set_value(name, REG_SZ, v.as_ptr() as _, v.len() * 2)?;
    }
    for (name, value) in [("NoModify", 1u32), ("NoRepair", 1), ("EstimatedSize", kb)] {
        set_value(name, REG_DWORD, &value as *const u32 as _, 4)?;
    }
    Ok(())
}

/// The backup is the only record of the original value, so removal goes on only once every
/// plan has its own value back.
fn lift_limit() -> io::Result<()> {
    if release_all() || engine::all_original(&win::Windows, &store::FileStore::default()) {
        Ok(())
    } else {
        Err(io::Error::other("speed limit"))
    }
}

fn key() -> String {
    format!(r"{UNINSTALL}\{APP}")
}

fn set_value(name: &str, kind: u32, data: *const c_void, bytes: usize) -> io::Result<()> {
    match unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, wide(&key()).as_ptr(), wide(name).as_ptr(), kind, data, bytes as u32) } {
        0 => Ok(()),
        e => Err(io::Error::from_raw_os_error(e as i32)),
    }
}

/// A running program can't delete its own file, so a copy in the temp folder finishes.
/// Everything that can fail happens here, so a script gets the real result.
fn uninstall(me: &Path, silent: bool) -> io::Result<()> {
    let was_running = !find().is_null();
    let copy = env::temp_dir().join(format!("{APP}-remove.exe"));
    let r = retry(|| fs::copy(me, &copy)).and_then(|_| stop()).and_then(|()| lift_limit()).and_then(|()| finish(&copy, silent));
    if r.is_err() && was_running {
        resume(me);
    }
    r
}

fn finish(copy: &Path, silent: bool) -> io::Result<()> {
    let mut c = Command::new(copy);
    c.arg("--finish-uninstall");
    if silent {
        c.arg("--silent");
    }
    // Not the install folder, which is about to be removed.
    c.current_dir(env::temp_dir()).spawn().map(|_| ())
}

fn remove() -> io::Result<()> {
    stop()?;
    lift_limit()?;
    let dir = target()?;
    let gone = |r: io::Result<()>| match r {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        r => r,
    };
    // Only files this program made, by name. Folders go only when that empties them.
    retry(|| gone(fs::remove_file(dir.join(EXE))))?;
    let _ = fs::remove_file(dir.join(NEW));
    let _ = fs::remove_dir(&dir);
    let _ = fs::remove_file(shortcut()?);
    autostart::forget();
    for f in ["settings.txt", "restore.txt", "settings.tmp", "restore.tmp", "crash.txt"] {
        let _ = fs::remove_file(store::dir().join(f));
    }
    let _ = fs::remove_dir(store::dir());
    unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, wide(&key()).as_ptr()) };
    Ok(())
}

/// Start menu shortcut. windows-sys has no COM interfaces, so the few methods needed are
/// called through their position in shobjidl_core.h (IShellLinkW) and objidl.h (IPersistFile).
fn link(path: &Path, exe: &Path) -> io::Result<()> {
    const IID_LINK: GUID = GUID::from_u128(0x000214f9_0000_0000_c000_000000000046);
    const IID_FILE: GUID = GUID::from_u128(0x0000010b_0000_0000_c000_000000000046);
    type Obj = *mut *const *const c_void;
    type Query = unsafe extern "system" fn(Obj, *const GUID, *mut *mut c_void) -> i32;
    type Release = unsafe extern "system" fn(Obj) -> u32;
    type SetPath = unsafe extern "system" fn(Obj, *const u16) -> i32;
    type Save = unsafe extern "system" fn(Obj, *const u16, i32) -> i32;
    let ok = |hr: i32| if hr >= 0 { Ok(()) } else { Err(io::Error::from_raw_os_error(hr)) };
    unsafe {
        let method = |o: Obj, n: usize| *(*o).add(n);
        ok(CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32))?;
        let mut p: *mut c_void = null_mut();
        let mut r = ok(CoCreateInstance(&ShellLink, null_mut(), CLSCTX_INPROC_SERVER, &IID_LINK, &mut p));
        if r.is_ok() {
            let l = p as Obj;
            let mut f: *mut c_void = null_mut();
            r = ok(std::mem::transmute::<*const c_void, SetPath>(method(l, 20))(l, wide(&exe.display().to_string()).as_ptr()))
                .and_then(|()| ok(std::mem::transmute::<*const c_void, Query>(method(l, 0))(l, &IID_FILE, &mut f)));
            if r.is_ok() {
                let f = f as Obj;
                r = ok(std::mem::transmute::<*const c_void, Save>(method(f, 6))(f, wide(&path.display().to_string()).as_ptr(), 1));
                std::mem::transmute::<*const c_void, Release>(method(f, 2))(f);
            }
            std::mem::transmute::<*const c_void, Release>(method(l, 2))(l);
        }
        CoUninitialize();
        r
    }
}

#[cfg(test)]
mod tests {
    use super::newer;
    #[test]
    fn versions_compare_by_number() {
        assert!(newer("0.10.0", "0.9.9"));
        assert!(newer("1.0", "0.9.9"));
        assert!(!newer("0.2.0", "0.2.0"));
        assert!(!newer("0.1.3", "0.2.0"));
    }
}
