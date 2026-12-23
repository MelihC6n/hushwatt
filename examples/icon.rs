//! Draws the program icon as raw BGRA files for tools/make-icon.mjs.
use hushwatt::{canvas::*, engine::Mode};
fn main() {
    let out = std::path::PathBuf::from(std::env::args().nth(1).expect("output folder"));
    for s in [16, 20, 24, 32, 40, 48, 64, 128, 256] {
        let n = s as f32;
        // Black shows where the tile doesn't cover; its coverage becomes the alpha channel.
        let (mask, art) = (Canvas::new(s, s, 0), Canvas::new(s, s, 0x7443c0));
        let tile = Rect::new(n * 0.03, n * 0.03, n * 0.94, n * 0.94);
        mask.rounded(tile, n * 0.22, 0xffffff);
        art.symbol(Rect::new(n * 0.2, n * 0.2, n * 0.6, n * 0.6), Some(Mode::Quiet), 0xffffff);
        let px: Vec<u8> = art.pixels().iter().zip(mask.pixels().iter()).flat_map(|(c, m)| (c & 0xffffff | (m & 255) << 24).to_le_bytes()).collect();
        std::fs::write(out.join(format!("{s}.bgra")), px).unwrap();
    }
}
