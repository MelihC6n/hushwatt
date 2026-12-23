//! "Start with Windows" through the current user's Run key.
use std::{path::Path, ptr::null_mut};
use windows_sys::Win32::System::Registry::*;

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
/// Task Manager records a disabled startup app here; the Run value itself stays.
const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
const NAME: &str = crate::APP;

pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

fn read(key: &str, name: &str, kind: u32) -> Option<Vec<u8>> {
    let (k, n, mut buf, mut len) = (wide(key), wide(name), vec![0u8; 2048], 2048u32);
    let rc = unsafe { RegGetValueW(HKEY_CURRENT_USER, k.as_ptr(), n.as_ptr(), kind, null_mut(), buf.as_mut_ptr() as _, &mut len) };
    (rc == 0).then(|| {
        buf.truncate(len as usize);
        buf
    })
}

pub fn dword(key: &str, name: &str) -> Option<u32> {
    read(key, name, RRF_RT_REG_DWORD).and_then(|b| Some(u32::from_le_bytes(b.try_into().ok()?)))
}

fn command() -> Option<Vec<u16>> {
    Some(command_for(&std::env::current_exe().ok()?))
}

fn command_for(exe: &Path) -> Vec<u16> {
    // The argument keeps a start with Windows silent; any other start opens the window.
    wide(&format!("\"{}\" --startup", exe.display()))
}

/// Whether any copy is registered, even one in another folder.
pub fn registered() -> bool {
    read(RUN, NAME, RRF_RT_REG_SZ).is_some()
}

/// Points an existing or new entry at `exe`. Leaves a choice made in Task Manager alone.
pub fn register(exe: &Path) -> bool {
    let (run, name, c) = (wide(RUN), wide(NAME), command_for(exe));
    unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, run.as_ptr(), name.as_ptr(), REG_SZ, c.as_ptr() as _, (c.len() * 2) as u32) == 0 }
}

/// True only if Windows will really start this copy.
pub fn enabled() -> bool {
    let bytes = |v: Vec<u16>| v.iter().flat_map(|c| c.to_le_bytes()).collect::<Vec<u8>>();
    let ours = read(RUN, NAME, RRF_RT_REG_SZ).is_some() && read(RUN, NAME, RRF_RT_REG_SZ) == command().map(bytes);
    ours && read(APPROVED, NAME, RRF_RT_REG_BINARY).is_none_or(|b| b.first().is_none_or(|f| f & 1 == 0))
}

/// Removes every trace, including the switch Task Manager keeps.
pub fn forget() {
    set(false);
    unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, wide(APPROVED).as_ptr(), wide(NAME).as_ptr()) };
}

pub fn set(on: bool) -> bool {
    let (run, approved, name) = (wide(RUN), wide(APPROVED), wide(NAME));
    unsafe {
        if on {
            let Some(c) = command() else { return false };
            RegDeleteKeyValueW(HKEY_CURRENT_USER, approved.as_ptr(), name.as_ptr());
            RegSetKeyValueW(HKEY_CURRENT_USER, run.as_ptr(), name.as_ptr(), REG_SZ, c.as_ptr() as _, (c.len() * 2) as u32) == 0
        } else {
            matches!(RegDeleteKeyValueW(HKEY_CURRENT_USER, run.as_ptr(), name.as_ptr()), 0 | 2)
        }
    }
}
