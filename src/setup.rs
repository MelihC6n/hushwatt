//! Per-user install and removal, built into the program: HushWatt-Setup.exe is this same
//! file. No administrator rights and no separate installer.
//!
//!   --install [--silent]     copy to %LOCALAPPDATA%\Programs, Start menu, "Installed apps"
//!   --uninstall [--silent]   the reverse
use crate::{close_running, find, release_all};
use hushwatt::autostart::{self, wide};
use hushwatt::{i18n::Text, store, win, APP};
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};
use std::{env, ffi::c_void, fs, io, process::Command, thread, time::Duration};
use windows_sys::core::GUID;
use windows_sys::Win32::System::{Com::*, Registry::*};
use windows_sys::Win32::UI::{Shell::*, WindowsAndMessaging::*};

const EXE: &str = "hushwatt.exe";
const UNINSTALL: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall";

fn var(name: &str) -> io::Result<PathBuf> {
    env::var_os(name).map(PathBuf::from).ok_or_else(|| io::Error::other(name.to_string()))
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
            if !silent && !ask(t.remove) {
                return Some(1);
            }
            hand_over(&me, silent)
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
            if !silent && !ask(t.install) {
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

fn ask(text: &str) -> bool {
    unsafe { MessageBoxW(null_mut(), wide(text).as_ptr(), wide("HushWatt").as_ptr(), MB_YESNO | MB_ICONQUESTION | MB_SETFOREGROUND) == IDYES }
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
    let (had_autostart, first) = (autostart::registered(), !exe.exists());
    if me != exe {
        stop()?;
        fs::create_dir_all(&dir)?;
        // Copied next to the old file first, so a failed copy leaves the old version usable.
        let new = dir.join("hushwatt.new");
        fs::copy(me, &new)?;
        retry(|| fs::rename(&new, &exe))?;
    }
    link(&shortcut()?, &exe)?;
    let kb = fs::metadata(&exe)?.len().div_ceil(1024) as u32;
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
    // An update keeps the user's choice. A silent first install doesn't make it for them.
    if had_autostart || (first && !silent) {
        autostart::register(&exe);
    }
    if !silent {
        // Opens the window with a note, so it's clear that it worked and where the icon is.
        Command::new(&exe).arg("--welcome").spawn()?;
    }
    Ok(())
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
fn hand_over(me: &Path, silent: bool) -> io::Result<()> {
    let copy = env::temp_dir().join(format!("{APP}-remove.exe"));
    retry(|| fs::copy(me, &copy))?;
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
    // The backup is the only record of the original value: without it nothing is deleted.
    if !release_all() {
        return Err(io::Error::other("speed limit"));
    }
    let dir = target()?;
    let gone = |r: io::Result<()>| match r {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        r => r,
    };
    // Only files this program made, by name. Folders go only when that empties them.
    retry(|| gone(fs::remove_file(dir.join(EXE))))?;
    let _ = fs::remove_dir(&dir);
    let _ = fs::remove_file(shortcut()?);
    autostart::set(false);
    for f in ["settings.txt", "restore.txt", "settings.tmp", "restore.tmp"] {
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
