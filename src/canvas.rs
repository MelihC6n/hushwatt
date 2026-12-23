//! A small software canvas: smooth shapes by supersampling, text by GDI. It avoids
//! Direct2D, whose graphics driver alone would outweigh the rest of the program.
use crate::{autostart::wide, engine::Mode};
use std::{ffi::c_void, ptr::null_mut};
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::*, UI::WindowsAndMessaging::*};

pub type Rgb = u32;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Rect { x, y, w, h }
    }
    pub fn has(&self, px: f32, py: f32) -> bool {
        px >= self.x && px < self.x + self.w && py >= self.y && py < self.y + self.h
    }
    pub fn inset(&self, d: f32) -> Rect {
        Rect::new(self.x + d, self.y + d, self.w - 2.0 * d, self.h - 2.0 * d)
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Align {
    Left,
    Center,
    Right,
}

pub struct Canvas {
    pub dc: HDC,
    bmp: HBITMAP,
    old: HGDIOBJ,
    px: *mut u32,
    pub w: i32,
    pub h: i32,
}

/// Share of the pixel covered by the shape, from a 4x4 grid.
fn coverage(x: i32, y: i32, inside: &dyn Fn(f32, f32) -> bool) -> u32 {
    let mut n = 0;
    for i in 0..16 {
        let (dx, dy) = ((i % 4) as f32 * 0.25 + 0.125, (i / 4) as f32 * 0.25 + 0.125);
        n += inside(x as f32 + dx, y as f32 + dy) as u32;
    }
    n
}

pub fn round_rect(r: Rect, rad: f32) -> impl Fn(f32, f32) -> bool {
    move |x, y| {
        let cx = x.clamp(r.x + rad, r.x + r.w - rad);
        let cy = y.clamp(r.y + rad, r.y + r.h - rad);
        r.has(x, y) && (x - cx).powi(2) + (y - cy).powi(2) <= rad * rad
    }
}

/// Mode symbols in a 24-unit box. Each has its own outline, not just its own colour.
pub fn symbol(m: Option<Mode>) -> fn(f32, f32) -> bool {
    fn disc(x: f32, y: f32, cx: f32, cy: f32, r: f32) -> bool {
        (x - cx).powi(2) + (y - cy).powi(2) <= r * r
    }
    match m {
        Some(Mode::Performance) => |x, y| {
            const P: [(f32, f32); 6] = [(13.5, 1.5), (4.0, 13.8), (10.8, 13.8), (9.8, 22.5), (20.0, 9.6), (12.9, 9.6)];
            let mut c = false;
            for i in 0..6 {
                let ((x1, y1), (x2, y2)) = (P[i], P[(i + 1) % 6]);
                if (y1 > y) != (y2 > y) && x < (x2 - x1) * (y - y1) / (y2 - y1) + x1 {
                    c = !c;
                }
            }
            c
        },
        Some(Mode::Balanced) => |x, y| disc(x, y, 12.0, 12.0, 10.2) && (x >= 12.0 || !disc(x, y, 12.0, 12.0, 7.8)),
        Some(Mode::Quiet) => |x, y| disc(x, y, 11.2, 12.8, 9.4) && !disc(x, y, 16.8, 7.2, 8.0),
        None => |x, y| disc(x, y, 12.0, 12.0, 10.2) && !disc(x, y, 12.0, 12.0, 7.8),
    }
}

fn mix(under: u32, over: Rgb, n: u32) -> u32 {
    let ch = |s: u32| (((under >> s & 255) * (16 - n) + (over >> s & 255) * n) / 16) << s;
    ch(16) | ch(8) | ch(0)
}

impl Canvas {
    pub fn new(w: i32, h: i32, bg: Rgb) -> Canvas {
        unsafe {
            let dc = CreateCompatibleDC(null_mut());
            let mut bi: BITMAPINFO = std::mem::zeroed();
            bi.bmiHeader = BITMAPINFOHEADER { biSize: 40, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..std::mem::zeroed() };
            let mut bits: *mut c_void = null_mut();
            let bmp = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            assert!(!bmp.is_null() && !bits.is_null(), "no memory for drawing");
            let old = SelectObject(dc, bmp as _);
            SetBkMode(dc, TRANSPARENT as _);
            let c = Canvas { dc, bmp, old, px: bits as _, w, h };
            c.pixels().fill(bg);
            c
        }
    }
    #[allow(clippy::mut_from_ref)]
    pub fn pixels(&self) -> &mut [u32] {
        unsafe {
            GdiFlush();
            std::slice::from_raw_parts_mut(self.px, (self.w * self.h) as usize)
        }
    }
    pub fn fill(&self, r: Rect, color: Rgb, inside: &dyn Fn(f32, f32) -> bool) {
        let px = self.pixels();
        let (x0, x1) = ((r.x.floor() as i32).max(0), ((r.x + r.w).ceil() as i32).min(self.w));
        let (y0, y1) = ((r.y.floor() as i32).max(0), ((r.y + r.h).ceil() as i32).min(self.h));
        for y in y0..y1 {
            for x in x0..x1 {
                let n = coverage(x, y, inside);
                if n > 0 {
                    let p = &mut px[(y * self.w + x) as usize];
                    *p = mix(*p, color, n);
                }
            }
        }
    }
    pub fn rounded(&self, r: Rect, rad: f32, color: Rgb) {
        self.fill(r, color, &round_rect(r, rad));
    }
    pub fn symbol(&self, r: Rect, m: Option<Mode>, color: Rgb) {
        self.symbol_of(r, symbol(m), color);
    }
    /// Any shape defined in a 24-unit box.
    pub fn symbol_of(&self, r: Rect, f: fn(f32, f32) -> bool, color: Rgb) {
        let k = 24.0 / r.w;
        self.fill(r, color, &|x, y| f((x - r.x) * k, (y - r.y) * k));
    }
    /// Draws text and returns its height; with `color` None it only measures.
    /// Returns (width, height).
    pub fn text(&self, s: &str, r: Rect, size: f32, bold: bool, color: Option<Rgb>, align: Align, wrap: bool) -> (f32, f32) {
        unsafe {
            let face = wide(if bold { "Segoe UI Semibold" } else { "Segoe UI" });
            let font = CreateFontW(-(size.round() as i32), 0, 0, 0, if bold { 600 } else { 400 }, 0, 0, 0, 1, 0, 0, 5, 0, face.as_ptr());
            let old = SelectObject(self.dc, font as _);
            let mut t = wide(s);
            let mut rc = RECT { left: r.x.round() as i32, top: r.y.round() as i32, right: (r.x + r.w).round() as i32, bottom: (r.y + r.h).round() as i32 };
            let mut fl = DT_NOPREFIX | match align {
                Align::Left => DT_LEFT,
                Align::Center => DT_CENTER,
                Align::Right => DT_RIGHT,
            };
            fl |= if wrap { DT_WORDBREAK } else { DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS };
            match color {
                Some(c) => {
                    SetTextColor(self.dc, (c & 255) << 16 | c & 0xff00 | c >> 16 & 255);
                    DrawTextW(self.dc, t.as_mut_ptr(), -1, &mut rc, fl);
                }
                None => {
                    DrawTextW(self.dc, t.as_mut_ptr(), -1, &mut rc, fl & !DT_END_ELLIPSIS | DT_CALCRECT);
                }
            }
            SelectObject(self.dc, old);
            DeleteObject(font as _);
            ((rc.right - rc.left) as f32, (rc.bottom - rc.top) as f32)
        }
    }
    /// Uncompressed BMP, for looking at the result outside a window.
    pub fn bmp(&self) -> Vec<u8> {
        let size = (self.w * self.h * 4) as u32;
        let mut v = b"BM".to_vec();
        for n in [54 + size, 0, 54, 40, self.w as u32, -self.h as u32, 1 | 32 << 16, 0, size, 0, 0, 0, 0] {
            v.extend(n.to_le_bytes());
        }
        v.extend(self.pixels().iter().flat_map(|p| p.to_le_bytes()));
        v
    }
}

impl Drop for Canvas {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            DeleteObject(self.bmp as _);
            DeleteDC(self.dc);
        }
    }
}

/// Tray icon; `warn` adds a dot when something overrides the chosen mode.
pub fn icon(m: Option<Mode>, size: i32, color: Rgb, warn: bool) -> HICON {
    let (f, k) = (symbol(m), 24.0 / size as f32);
    let c = Canvas::new(size, size, 0);
    let px = c.pixels();
    let dot = |x: f32, y: f32, r: f32| (x - 18.5).powi(2) + (y - 18.5).powi(2) <= r * r;
    for y in 0..size {
        for x in 0..size {
            let shape = coverage(x, y, &|x, y| f(x * k, y * k) && !(warn && dot(x * k, y * k, 7.0)));
            let d = if warn { coverage(x, y, &|x, y| dot(x * k, y * k, 5.5)) } else { 0 };
            let (n, col) = if d > 0 { (d, 0xffb020) } else { (shape, color) };
            let a = n * 255 / 16;
            let pre = |s: u32| ((col >> s & 255) * a / 255) << s;
            px[(y * size + x) as usize] = a << 24 | pre(16) | pre(8) | pre(0);
        }
    }
    unsafe {
        let mask = CreateBitmap(size, size, 1, 1, vec![0u8; (size as usize).div_ceil(16) * 2 * size as usize].as_ptr() as _);
        let h = CreateIconIndirect(&ICONINFO { fIcon: 1, xHotspot: 0, yHotspot: 0, hbmMask: mask, hbmColor: c.bmp });
        DeleteObject(mask as _);
        h
    }
}
