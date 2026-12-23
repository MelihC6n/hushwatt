//! Every Windows power call. Uses documented functions only.
use crate::engine::{Err, Guid, Power, Source};
use std::{ffi::c_void, mem::transmute, ptr::null, ptr::null_mut, sync::OnceLock};
use windows_sys::core::GUID;
use windows_sys::Win32::Foundation::LocalFree;
use windows_sys::Win32::System::{LibraryLoader::*, Power::*, SystemInformation::*, SystemServices::*};

pub const BALANCED_PLAN: Guid = 0x381b4222_f694_41f0_9685_ff5bb260df2e;
/// winnt.h GUID_ENERGY_SAVER_STATUS; windows-sys has no constant for it yet.
pub const ENERGY_SAVER: GUID = GUID::from_u128(0x550e8400_e29b_41d4_a716_446655440000);

type GetMode = unsafe extern "system" fn(*mut GUID) -> u32;
type SetMode = unsafe extern "system" fn(*const GUID) -> u32;
struct Api {
    get: [GetMode; 2],
    set: [SetMode; 2],
}

pub fn to_u128(g: &GUID) -> Guid {
    ((g.data1 as u128) << 96) | ((g.data2 as u128) << 80) | ((g.data3 as u128) << 64) | u64::from_be_bytes(g.data4) as u128
}

/// Looked up at run time: older Windows versions lack these and must get a message
/// instead of a loader error.
fn api() -> Option<&'static Api> {
    static API: OnceLock<Option<Api>> = OnceLock::new();
    API.get_or_init(|| unsafe {
        let name: Vec<u16> = "powrprof.dll\0".encode_utf16().collect();
        let dll = LoadLibraryExW(name.as_ptr(), null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32);
        if dll.is_null() {
            return None;
        }
        let f = |n: &[u8]| GetProcAddress(dll, n.as_ptr());
        Some(Api {
            get: [
                transmute::<_, GetMode>(f(b"PowerGetUserConfiguredACPowerMode\0")?),
                transmute::<_, GetMode>(f(b"PowerGetUserConfiguredDCPowerMode\0")?),
            ],
            set: [
                transmute::<_, SetMode>(f(b"PowerSetUserConfiguredACPowerMode\0")?),
                transmute::<_, SetMode>(f(b"PowerSetUserConfiguredDCPowerMode\0")?),
            ],
        })
    })
    .as_ref()
}

pub fn supported() -> bool {
    api().is_some()
}

fn check(rc: u32) -> Result<(), Err> {
    if rc == 0 {
        Ok(())
    } else {
        Err(rc)
    }
}

const NOT_SUPPORTED: Err = 50;

pub struct Windows;

impl Power for Windows {
    fn chosen(&self, s: Source) -> Result<Guid, Err> {
        let mut g = GUID::from_u128(0);
        check(unsafe { (api().ok_or(NOT_SUPPORTED)?.get[s as usize])(&mut g) })?;
        Ok(to_u128(&g))
    }
    fn set_chosen(&mut self, s: Source, g: Guid) -> Result<(), Err> {
        let g = GUID::from_u128(g);
        check(unsafe { (api().ok_or(NOT_SUPPORTED)?.set[s as usize])(&g) })
    }
    fn scheme(&self) -> Result<Guid, Err> {
        let mut p: *mut GUID = null_mut();
        unsafe {
            check(PowerGetActiveScheme(null_mut(), &mut p))?;
            let g = to_u128(&*p);
            LocalFree(p as *mut c_void as _);
            Ok(g)
        }
    }
    fn cap(&self, scheme: Guid, s: Source) -> Result<u32, Err> {
        let (g, mut v) = (GUID::from_u128(scheme), 0u32);
        let (sub, set) = (&GUID_PROCESSOR_SETTINGS_SUBGROUP, &GUID_PROCESSOR_FREQUENCY_LIMIT);
        check(unsafe {
            match s {
                Source::Ac => PowerReadACValueIndex(null_mut(), &g, sub, set, &mut v),
                Source::Dc => PowerReadDCValueIndex(null_mut(), &g, sub, set, &mut v),
            }
        })?;
        Ok(v)
    }
    fn set_cap(&mut self, scheme: Guid, s: Source, mhz: u32) -> Result<(), Err> {
        let old = self.cap(scheme, s)?;
        let g = GUID::from_u128(scheme);
        let (sub, set) = (&GUID_PROCESSOR_SETTINGS_SUBGROUP, &GUID_PROCESSOR_FREQUENCY_LIMIT);
        let write = |v| {
            check(unsafe {
                match s {
                    Source::Ac => PowerWriteACValueIndex(null_mut(), &g, sub, set, v),
                    Source::Dc => PowerWriteDCValueIndex(null_mut(), &g, sub, set, v),
                }
            })
        };
        write(mhz)?;
        let active = match self.scheme() {
            Ok(a) if a == scheme => self.activate(),
            r => r.map(|_| ()),
        };
        if active.is_err() {
            // Stored but not in effect would look like success on the next reading.
            let _ = write(old);
        }
        active
    }
}

impl Windows {
    /// Changed plan values take effect only when their plan is activated again.
    pub fn activate(&self) -> Result<(), Err> {
        let g = GUID::from_u128(self.scheme()?);
        check(unsafe { PowerSetActiveScheme(null_mut(), &g) })
    }
}

/// Current source and whether there is a battery.
pub fn source() -> (Source, bool) {
    let mut s: SYSTEM_POWER_STATUS = unsafe { std::mem::zeroed() };
    unsafe { GetSystemPowerStatus(&mut s) };
    let src = if s.ACLineStatus == 0 { Source::Dc } else { Source::Ac };
    (src, s.BatteryFlag == 255 || s.BatteryFlag & 128 == 0)
}

/// Base clock in MHz, or 0 when the processor mixes core types: there the limit has
/// separate settings per core type, which this version doesn't handle.
pub fn base_mhz() -> u32 {
    static BASE: OnceLock<u32> = OnceLock::new();
    *BASE.get_or_init(|| unsafe {
        let mut len = 0u32;
        GetSystemCpuSetInformation(null_mut(), 0, &mut len, null_mut(), 0);
        let mut buf = vec![0u64; len as usize / 8 + 1];
        if len == 0 || GetSystemCpuSetInformation(buf.as_mut_ptr() as _, len, &mut len, null_mut(), 0) == 0 {
            return 0;
        }
        let (mut at, mut class) = (0usize, None);
        while at + size_of::<SYSTEM_CPU_SET_INFORMATION>() <= len as usize {
            let e = &*((buf.as_ptr() as *const u8).add(at) as *const SYSTEM_CPU_SET_INFORMATION);
            let c = e.Anonymous.CpuSet.EfficiencyClass;
            if *class.get_or_insert(c) != c || e.Size == 0 {
                return 0;
            }
            at += e.Size as usize;
        }
        // PROCESSOR_POWER_INFORMATION: Number, MaxMhz, CurrentMhz, MhzLimit, MaxIdle, CurrentIdle.
        let mut info = vec![[0u32; 6]; 1024];
        let rc = CallNtPowerInformation(ProcessorInformation, null(), 0, info.as_mut_ptr() as _, (info.len() * 24) as u32);
        if rc == 0 {
            info[0][1]
        } else {
            0
        }
    })
}
