//! Strangers portrait storage and CPU decode for VISE Game UI.
//!
//! Portraits remain in VISF's own `strangers/` directory. No game archive is opened, patched,
//! redirected, or intercepted. VISE receives the current portrait as an RGBA picture.

use crate::people::strangers::{self, CAPACITY};
use std::{
    fs::{self, File},
    io::{self, Read, Write},
    path::Path,
    sync::{
        OnceLock,
        atomic::{AtomicBool, Ordering},
    },
};

const PHOTO_BYTES: usize =
    crate::people::strangers::photo::W * crate::people::strangers::photo::H / 2;
const EMPTY: &[u8; PHOTO_BYTES] = include_bytes!("../../../../../assets/strangers/empty-card.bc1");

struct Picture {
    data: OnceLock<Box<[u8]>>,
    hidden: AtomicBool,
}

impl Picture {
    const fn new() -> Self {
        Self {
            data: OnceLock::new(),
            hidden: AtomicBool::new(false),
        }
    }

    fn bytes(&self) -> Option<&[u8]> {
        if self.hidden.load(Ordering::Acquire) {
            None
        } else {
            self.data.get().map(|data| data.as_ref())
        }
    }
}

static PHOTOS: [Picture; CAPACITY] = [const { Picture::new() }; CAPACITY];

pub fn ready() -> bool {
    true
}

fn portrait_path(dir: &Path, slot: usize) -> std::path::PathBuf {
    dir.join(format!("portrait-{slot:02}.bc1"))
}

fn read_portrait(path: &Path) -> Option<Box<[u8]>> {
    let mut file = File::open(path).ok()?;
    if file.metadata().ok()?.len() != PHOTO_BYTES as u64 {
        return None;
    }
    let mut data = vec![0; PHOTO_BYTES];
    file.read_exact(&mut data).ok()?;
    Some(data.into_boxed_slice())
}

fn write_portrait(dir: &Path, slot: usize, data: &[u8]) -> io::Result<()> {
    if data.len() != PHOTO_BYTES || slot >= CAPACITY {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    fs::create_dir_all(dir)?;
    let temp = dir.join(format!(
        "portrait-{slot:02}-{}-{}.tmp",
        std::process::id(),
        crate::now_ms()
    ));
    let mut file = File::options().write(true).create_new(true).open(&temp)?;
    let result = (|| {
        file.write_all(data)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temp, portrait_path(dir, slot))
    })();
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}

pub fn load(slot: usize) {
    if let (Some(dir), Some(picture)) = (strangers::dir(), PHOTOS.get(slot))
        && let Some(data) = read_portrait(&portrait_path(&dir, slot))
    {
        let _ = picture.data.set(data);
    }
}

pub fn has_photo(slot: usize) -> bool {
    PHOTOS
        .get(slot)
        .is_some_and(|picture| picture.bytes().is_some())
}

pub fn store(slot: usize, data: &[u8]) -> bool {
    let (Some(dir), Some(picture)) = (strangers::dir(), PHOTOS.get(slot)) else {
        return false;
    };
    if picture.data.get().is_some() {
        return false;
    }
    if let Err(error) = write_portrait(&dir, slot, data) {
        tracing::warn!("intimacy/strangers: could not save portrait {slot}: {error}");
        return false;
    }
    if picture.data.set(data.into()).is_err() {
        return false;
    }
    picture.hidden.store(false, Ordering::Release);
    true
}

pub fn clear(slot: usize) -> bool {
    let (Some(dir), Some(picture)) = (strangers::dir(), PHOTOS.get(slot)) else {
        return false;
    };
    match fs::remove_file(portrait_path(&dir, slot)) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => return false,
        _ => {}
    }
    picture.hidden.store(true, Ordering::Release);
    true
}

fn deswizzle_bc1(raw: &[u8]) -> Option<Vec<u8>> {
    const BLOCK_WIDTH: usize = crate::people::strangers::photo::W / 4;
    const BLOCK_HEIGHT: usize = crate::people::strangers::photo::H / 4;
    if raw.len() != PHOTO_BYTES {
        return None;
    }
    let mut linear = vec![0u8; BLOCK_WIDTH * BLOCK_HEIGHT * 8];
    let bit = |value: usize, from: usize, to: usize| ((value >> from) & 1) << to;
    for y in 0..BLOCK_HEIGHT {
        for x in 0..BLOCK_WIDTH {
            let micro = bit(x, 0, 3) | bit(y, 0, 4) | bit(x, 1, 5) | bit(x, 2, 6) | bit(y, 1, 7);
            let upper = bit(y, 2, 8)
                | bit(x, 3, 9)
                | bit(y, 3, 10)
                | bit(x, 4, 11)
                | bit(y, 4, 12)
                | bit(x, 5, 13)
                | bit(y, 5, 14)
                | bit(x, 6, 15);
            let source = (y / 64) * 65536 + (micro | upper);
            let target = (y * BLOCK_WIDTH + x) * 8;
            linear[target..target + 8].copy_from_slice(&raw[source..source + 8]);
        }
    }
    Some(linear)
}

pub fn rgba(slot: usize) -> Option<Vec<u8>> {
    if slot > CAPACITY {
        return None;
    }
    let compressed = PHOTOS.get(slot).and_then(Picture::bytes).unwrap_or(EMPTY);
    let linear = deswizzle_bc1(compressed)?;
    let mut packed =
        vec![0u32; crate::people::strangers::photo::W * crate::people::strangers::photo::H];
    texture2ddecoder::decode_bc1(
        &linear,
        crate::people::strangers::photo::W,
        crate::people::strangers::photo::H,
        &mut packed,
    )
    .ok()?;
    let mut rgba = Vec::with_capacity(packed.len() * 4);
    for pixel in packed {
        rgba.extend_from_slice(&[
            ((pixel >> 16) & 0xFF) as u8,
            ((pixel >> 8) & 0xFF) as u8,
            (pixel & 0xFF) as u8,
            ((pixel >> 24) & 0xFF) as u8,
        ]);
    }
    Some(rgba)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_photo_slot_decodes_to_rgba() {
        let rgba = rgba(CAPACITY).expect("empty-card decodes");
        assert_eq!(
            rgba.len(),
            crate::people::strangers::photo::W * crate::people::strangers::photo::H * 4
        );
    }

    #[test]
    fn stranger_photo_tile_layout_roundtrips() {
        let mut linear = vec![0u8; PHOTO_BYTES];
        for block in 0..linear.len() / 8 {
            let start = block * 8;
            linear[start..start + 8].copy_from_slice(&(block as u64).to_le_bytes());
        }
        let mut tiled = vec![0u8; PHOTO_BYTES];
        for y in 0..crate::people::strangers::photo::H / 4 {
            for x in 0..crate::people::strangers::photo::W / 4 {
                let bit = |value: usize, from: usize, to: usize| ((value >> from) & 1) << to;
                let micro =
                    bit(x, 0, 3) | bit(y, 0, 4) | bit(x, 1, 5) | bit(x, 2, 6) | bit(y, 1, 7);
                let upper = bit(y, 2, 8)
                    | bit(x, 3, 9)
                    | bit(y, 3, 10)
                    | bit(x, 4, 11)
                    | bit(y, 4, 12)
                    | bit(x, 5, 13)
                    | bit(y, 5, 14)
                    | bit(x, 6, 15);
                let target = (y / 64) * 65536 + (micro | upper);
                let source = (y * (crate::people::strangers::photo::W / 4) + x) * 8;
                tiled[target..target + 8].copy_from_slice(&linear[source..source + 8]);
            }
        }
        assert_eq!(deswizzle_bc1(&tiled).unwrap(), linear);
    }
}
