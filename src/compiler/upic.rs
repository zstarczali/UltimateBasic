//! `upic`: a 320x200 picture with any of the 16 colours on every pixel, for a C64 Ultimate /
//! Ultimate 64 Elite-II at 64 MHz (the VIC's display is off, the CPU writes $D020 once a pixel).
//!
//! `upic load` puts one block at $1000-$BFFF: zeros up to $1AFF (the display code is built there at
//! run time), the driver at $1B00 (`upic/driver.asm`) and the picture at $2000: one page per byte
//! column, rows 0-199, two pixels a byte (low nibble = left), the 16 colours at offset 200 of page 0,
//! "UPIC", version, border and the own-colours flag at offset 200 of page 1. The main program stays
//! below $1000, the subs go to $C000. `upic on` / `show` / `off` are a JSR, `upic()` a PEEK.

/// Start of the block.
pub const BLOCK: u16 = 0x1000;
/// Where the subs go when the program has no `org` of its own.
pub const SUBS: u16 = 0xC000;
const DRIVER_AT: usize = 0x1B00;
const PICTURE_AT: usize = 0x2000;
pub const ON: u16 = 0x1B00;
pub const SHOW: u16 = 0x1B03;
pub const OFF: u16 = 0x1B06;
pub const READY: u16 = 0x1B09;

static DRIVER: &[u8] = include_bytes!("upic/driver.bin");

const SIZE: usize = 40960;
const META: usize = 256 + 200;
// the 320x200 window of a .upic file (384x256)
const FILE_X: usize = 32;
const FILE_Y: usize = 26;

/// A picture file as the 40960 bytes of the display code: Upic 1.3 (.upic, 49408 bytes), the same
/// without its header (49152, no colours), or the viewer data of VisualAssembler's Hi-Res editor.
pub fn picture(src: &[u8]) -> Option<Vec<u8>> {
    if src.len() == SIZE {
        return (&src[META..META + 5] == b"UPIC\x01").then(|| src.to_vec());
    }
    let v13 = src.len() == 49408 && src[0] == 0x55 && src[7] == 0xAE;
    if !v13 && src.len() != 49152 {
        return None;
    }
    let pixels = if v13 { &src[256..] } else { src };
    let mut out = vec![0u8; SIZE];
    for c in 0..160 {
        let from = (c + FILE_X / 2) * 256 + FILE_Y;
        out[c * 256..c * 256 + 200].copy_from_slice(&pixels[from..from + 200]);
    }
    if v13 {
        out[200..248].copy_from_slice(&src[0xD0..0x100]);
    }
    out[META..META + 7].copy_from_slice(&[b'U', b'P', b'I', b'C', 1, pixels[0] & 15, v13 as u8]);
    Some(out)
}

/// The block of `upic load` from a picture file; None: not a UPIC picture.
pub fn block(file: &[u8]) -> Option<Vec<u8>> {
    let picture = picture(file)?;
    let base = BLOCK as usize;
    let mut out = vec![0u8; PICTURE_AT - base];
    out[DRIVER_AT - base..DRIVER_AT - base + DRIVER.len()].copy_from_slice(DRIVER);
    out.extend(picture);
    Some(out)
}
