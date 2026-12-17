// SPDX-License-Identifier: AGPL-3.0-or-later
//! Clipboard images.
//!
//! egui 0.29 treats Ctrl+V as a text paste and then drops the key, so a
//! screenshot never arrives as a key event. On Windows the chord is read
//! from the keyboard itself, and the bitmap is decoded from the clipboard
//! formats Windows actually stores (PNG, CF_DIB, CF_DIBV5).

use std::path::{Path, PathBuf};

use super::state::{Item, Picture, State};

/// Attach an image when Ctrl+V is pressed, or when a picture file is dropped
/// on the window. Text paste is left to the text field.
pub fn take(ctx: &egui::Context, state: &mut State) {
    let focused = ctx.input(|i| i.focused);
    let down = focused && paste_chord();
    let rising = down && !state.paste_held;
    state.paste_held = down;
    if rising {
        if let Some((width, height, rgba)) = clipboard_image() {
            hold(state, width, height, rgba);
            ctx.input_mut(|input| {
                input.events.retain(|event| !matches!(event, egui::Event::Paste(_)));
            });
        }
    }
    let dropped: Vec<PathBuf> = ctx.input(|input| {
        input
            .raw
            .dropped_files
            .iter()
            .filter_map(|file| file.path.clone())
            .collect()
    });
    for path in dropped {
        if let Some((width, height, rgba)) = file_image(&path) {
            hold(state, width, height, rgba);
        }
    }
}

fn hold(state: &mut State, width: usize, height: usize, rgba: Vec<u8>) {
    let root = PathBuf::from(&state.workspace);
    if root.as_os_str().is_empty() {
        state.chat.push(Item::Error(
            "paste needs an open workspace".to_string(),
        ));
        return;
    }
    let Some(path) = write_png(&root.join("pastes"), width, height, &rgba) else {
        state.chat.push(Item::Error(
            "the clipboard had an image, and it could not be written".to_string(),
        ));
        return;
    };
    state.attached.push(Picture {
        path: short(&root, &path),
        width,
        height,
        rgba,
    });
}

/// RGBA from the clipboard, if it holds an image.
fn clipboard_image() -> Option<(usize, usize, Vec<u8>)> {
    #[cfg(windows)]
    if let Some(image) = windows_image() {
        return Some(image);
    }
    arboard_image()
}

fn arboard_image() -> Option<(usize, usize, Vec<u8>)> {
    let mut board = arboard::Clipboard::new().ok()?;
    let image = board.get_image().ok()?;
    if image.width == 0 || image.height == 0 {
        return None;
    }
    let rgba = image.bytes.into_owned();
    if rgba.len() != image.width * image.height * 4 {
        return None;
    }
    Some((image.width, image.height, rgba))
}

fn file_image(path: &Path) -> Option<(usize, usize, Vec<u8>)> {
    let image = image::ImageReader::open(path).ok()?.decode().ok()?;
    let rgba = image.to_rgba8();
    let (width, height) = rgba.dimensions();
    let width = width as usize;
    let height = height as usize;
    if width == 0 || height == 0 || width > 8192 || height > 8192 {
        return None;
    }
    Some((width, height, rgba.into_raw()))
}

/// True while Ctrl and V are held. egui eats that chord before it becomes
/// a key event, so the keys are read from the OS. The caller keeps the
/// previous frame so a hold attaches once.
fn paste_chord() -> bool {
    #[cfg(windows)]
    {
        use device_query::{DeviceQuery, DeviceState, Keycode};
        let keys = DeviceState::new().get_keys();
        let ctrl = keys.contains(&Keycode::LControl) || keys.contains(&Keycode::RControl);
        ctrl && keys.contains(&Keycode::V)
    }
    #[cfg(not(windows))]
    {
        false
    }
}

/// Write one PNG. The name is the time, so a second paste does not overwrite
/// the first. Returns nothing when the pixels are not a rectangle.
pub fn write_png(dir: &Path, width: usize, height: usize, rgba: &[u8]) -> Option<PathBuf> {
    let w = u32::try_from(width).ok()?;
    let h = u32::try_from(height).ok()?;
    let size = tiny_skia::IntSize::from_wh(w, h)?;
    let pixmap = tiny_skia::Pixmap::from_vec(rgba.to_vec(), size)?;
    std::fs::create_dir_all(dir).ok()?;
    let name = format!(
        "paste-{}.png",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .ok()?
            .as_millis()
    );
    let path = dir.join(name);
    pixmap.save_png(&path).ok()?;
    Some(path)
}

fn short(workspace: &Path, path: &Path) -> String {
    path.strip_prefix(workspace)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

/// Decode a packed Windows DIB (CF_DIB or CF_DIBV5) into top-down RGBA.
/// 24-bit and 32-bit, BI_RGB and BI_BITFIELDS. Masks that live inside a
/// BITMAPV5 header stay there; they are not treated as extra pixels.
pub fn decode_dib(bytes: &[u8]) -> Option<(usize, usize, Vec<u8>)> {
    if bytes.len() < 40 {
        return None;
    }
    let hdr = u32::from_le_bytes(bytes[0..4].try_into().ok()?) as usize;
    if hdr < 40 || bytes.len() < hdr {
        return None;
    }
    let width_i = i32::from_le_bytes(bytes[4..8].try_into().ok()?);
    let height_raw = i32::from_le_bytes(bytes[8..12].try_into().ok()?);
    let planes = u16::from_le_bytes(bytes[12..14].try_into().ok()?);
    let bit_count = u16::from_le_bytes(bytes[14..16].try_into().ok()?);
    let compression = u32::from_le_bytes(bytes[16..20].try_into().ok()?);
    let clr_used = u32::from_le_bytes(bytes[32..36].try_into().ok()?);
    if planes != 1 || width_i <= 0 || height_raw == 0 {
        return None;
    }
    if bit_count != 24 && bit_count != 32 {
        return None;
    }
    // BI_RGB = 0, BI_BITFIELDS = 3.
    if compression != 0 && compression != 3 {
        return None;
    }
    let top_down = height_raw < 0;
    let height = height_raw.unsigned_abs() as usize;
    let width = width_i as usize;
    if width > 8192 || height > 8192 {
        return None;
    }

    let (masks, mut pixel_off) = if compression == 3 && hdr == 40 {
        if bytes.len() < 52 {
            return None;
        }
        let masks = (
            u32::from_le_bytes(bytes[40..44].try_into().ok()?),
            u32::from_le_bytes(bytes[44..48].try_into().ok()?),
            u32::from_le_bytes(bytes[48..52].try_into().ok()?),
            0u32,
        );
        (masks, 52)
    } else if compression == 3 && hdr >= 56 {
        let masks = (
            u32::from_le_bytes(bytes[40..44].try_into().ok()?),
            u32::from_le_bytes(bytes[44..48].try_into().ok()?),
            u32::from_le_bytes(bytes[48..52].try_into().ok()?),
            u32::from_le_bytes(bytes[52..56].try_into().ok()?),
        );
        (masks, hdr)
    } else {
        ((0u32, 0, 0, 0), hdr)
    };
    if clr_used > 0 {
        pixel_off += clr_used as usize * 4;
    }

    let stride = (width * bit_count as usize + 31) / 32 * 4;
    let need = pixel_off + stride * height;
    if bytes.len() < need {
        return None;
    }

    let mut rgba = vec![0u8; width * height * 4];
    let mut saw_alpha = false;
    for y in 0..height {
        let src_y = if top_down { y } else { height - 1 - y };
        let row = pixel_off + src_y * stride;
        for x in 0..width {
            let i = (y * width + x) * 4;
            if bit_count == 24 {
                let p = row + x * 3;
                rgba[i] = bytes[p + 2];
                rgba[i + 1] = bytes[p + 1];
                rgba[i + 2] = bytes[p];
                rgba[i + 3] = 255;
            } else if compression == 0 {
                let p = row + x * 4;
                rgba[i] = bytes[p + 2];
                rgba[i + 1] = bytes[p + 1];
                rgba[i + 2] = bytes[p];
                let alpha = bytes[p + 3];
                if alpha != 0 {
                    saw_alpha = true;
                }
                rgba[i + 3] = alpha;
            } else {
                let p = row + x * 4;
                let pixel = u32::from_le_bytes(bytes[p..p + 4].try_into().ok()?);
                rgba[i] = channel(pixel, masks.0);
                rgba[i + 1] = channel(pixel, masks.1);
                rgba[i + 2] = channel(pixel, masks.2);
                rgba[i + 3] = if masks.3 == 0 { 255 } else { channel(pixel, masks.3) };
            }
        }
    }
    if bit_count == 32 && compression == 0 && !saw_alpha {
        for pixel in rgba.chunks_exact_mut(4) {
            pixel[3] = 255;
        }
    }
    Some((width, height, rgba))
}

fn channel(pixel: u32, mask: u32) -> u8 {
    if mask == 0 {
        return 0;
    }
    let shift = mask.trailing_zeros();
    let bits = mask.count_ones();
    let value = (pixel & mask) >> shift;
    if bits >= 8 {
        (value >> (bits - 8)) as u8
    } else {
        let max = (1u32 << bits) - 1;
        ((value * 255) / max) as u8
    }
}

#[cfg(windows)]
fn windows_image() -> Option<(usize, usize, Vec<u8>)> {
    use clipboard_win::formats::RawData;
    use clipboard_win::raw::{is_format_avail, register_format};

    const CF_DIB: u32 = 8;
    const CF_DIBV5: u32 = 17;

    let png = register_format("PNG")
        .filter(|fmt| is_format_avail(fmt.get()))
        .and_then(|fmt| clipboard_win::get(RawData(fmt.get())).ok())
        .and_then(|bytes| decode_encoded(&bytes));
    if png.is_some() {
        return png;
    }
    raw_dib(CF_DIB).or_else(|| raw_dib(CF_DIBV5))
}

#[cfg(windows)]
fn raw_dib(fmt: u32) -> Option<(usize, usize, Vec<u8>)> {
    use clipboard_win::formats::RawData;
    use clipboard_win::raw::is_format_avail;
    if !is_format_avail(fmt) {
        return None;
    }
    let bytes = clipboard_win::get(RawData(fmt)).ok()?;
    if bytes.len() > 64 * 1024 * 1024 {
        return None;
    }
    decode_dib(&bytes)
}

fn decode_encoded(bytes: &[u8]) -> Option<(usize, usize, Vec<u8>)> {
    let image = image::load_from_memory(bytes).ok()?;
    let rgba = image.to_rgba8();
    let (width, height) = rgba.dimensions();
    let width = width as usize;
    let height = height as usize;
    if width == 0 || height == 0 || width > 8192 || height > 8192 {
        return None;
    }
    Some((width, height, rgba.into_raw()))
}

#[cfg(test)]
mod tests {
    use super::super::state::Action;
    use super::*;

    #[test]
    fn a_pixel_is_written_as_a_png() {
        let dir = std::env::temp_dir().join(format!("gaia-paste-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = write_png(&dir, 1, 1, &[10, 20, 30, 255]).expect("png");
        let bytes = std::fs::read(&path).expect("read");
        assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_24bit_dib_becomes_opaque_rgba() {
        // BITMAPINFOHEADER, 1x1, bottom-up, BGR 10,20,30 plus one pad byte.
        let mut bytes = vec![0u8; 44];
        bytes[0..4].copy_from_slice(&40u32.to_le_bytes());
        bytes[4..8].copy_from_slice(&1i32.to_le_bytes());
        bytes[8..12].copy_from_slice(&1i32.to_le_bytes());
        bytes[12..14].copy_from_slice(&1u16.to_le_bytes());
        bytes[14..16].copy_from_slice(&24u16.to_le_bytes());
        bytes[40] = 10;
        bytes[41] = 20;
        bytes[42] = 30;
        let (w, h, rgba) = decode_dib(&bytes).expect("dib");
        assert_eq!((w, h), (1, 1));
        assert_eq!(rgba, vec![30, 20, 10, 255]);
    }

    #[test]
    fn a_v5_bitfields_screenshot_keeps_its_masks_inside_the_header() {
        // BITMAPV5HEADER is 124 bytes. Masks at byte 40. One bottom-up pixel,
        // stored BGRA, which is what Win+Shift+S puts in CF_DIBV5.
        let mut bytes = vec![0u8; 128];
        bytes[0..4].copy_from_slice(&124u32.to_le_bytes());
        bytes[4..8].copy_from_slice(&1i32.to_le_bytes());
        bytes[8..12].copy_from_slice(&1i32.to_le_bytes());
        bytes[12..14].copy_from_slice(&1u16.to_le_bytes());
        bytes[14..16].copy_from_slice(&32u16.to_le_bytes());
        bytes[16..20].copy_from_slice(&3u32.to_le_bytes());
        bytes[40..44].copy_from_slice(&0x00FF_0000u32.to_le_bytes());
        bytes[44..48].copy_from_slice(&0x0000_FF00u32.to_le_bytes());
        bytes[48..52].copy_from_slice(&0x0000_00FFu32.to_le_bytes());
        bytes[52..56].copy_from_slice(&0xFF00_0000u32.to_le_bytes());
        bytes[124] = 10;
        bytes[125] = 20;
        bytes[126] = 30;
        bytes[127] = 255;
        let (w, h, rgba) = decode_dib(&bytes).expect("v5");
        assert_eq!((w, h), (1, 1));
        assert_eq!(rgba, vec![30, 20, 10, 255]);
    }

    #[test]
    fn a_bottom_up_dib_is_flipped_to_top_down() {
        // Two rows, 32-bit BI_RGB. File order is bottom row first: red, then green.
        let mut bytes = vec![0u8; 48];
        bytes[0..4].copy_from_slice(&40u32.to_le_bytes());
        bytes[4..8].copy_from_slice(&1i32.to_le_bytes());
        bytes[8..12].copy_from_slice(&2i32.to_le_bytes());
        bytes[12..14].copy_from_slice(&1u16.to_le_bytes());
        bytes[14..16].copy_from_slice(&32u16.to_le_bytes());
        // bottom row (file first): BGRA blue
        bytes[40] = 255;
        bytes[43] = 255;
        // top row: BGRA green
        bytes[45] = 255;
        bytes[47] = 255;
        let (_, _, rgba) = decode_dib(&bytes).expect("rows");
        assert_eq!(&rgba[0..4], &[0, 255, 0, 255], "top row is green");
        assert_eq!(&rgba[4..8], &[0, 0, 255, 255], "bottom row is blue");
    }

    #[test]
    fn an_attachment_is_sent_with_the_question() {
        let mut state = State::new(Some("N:/Gaia".into()), None);
        state.model = "qwen".into();
        state.input = "what is this".into();
        state.attached.push(Picture {
            path: "pastes/a.png".into(),
            width: 1,
            height: 1,
            rgba: vec![0, 0, 0, 255],
        });
        let sent = state.ask();
        let Action::Agent(body) = &sent[0] else {
            panic!("a question is sent");
        };
        assert_eq!(body["text"], "what is this\npastes/a.png");
        assert!(state.attached.is_empty());
        assert_eq!(state.pictures.len(), 1);
    }
}
