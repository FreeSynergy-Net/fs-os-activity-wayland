//! Reads the picture file the portal named: only inside an expected place, below its folder with no link on the way, bounded, owned by
//! this user, then decoded to pixels. The part never deletes a file.
//!
//! Pattern: Checked Handle - the folder of the place is opened first and the file below it by `openat2` with `RESOLVE_BENEATH |
//! RESOLVE_NO_SYMLINKS | RESOLVE_NO_MAGICLINKS`, so no link on the way (not even one swapped in by the same user after the canonical check)
//! can lead out of the place; every look is then made on the OPEN file (type, owner, size), never on the path again.

use std::fs::File;
use std::io::{Cursor, Read};
use std::os::unix::fs::MetadataExt;
use std::path::Path;

use fs_core_os::{Answer, MAX_PIXELS, Pixels, Refusal, RefusedReason};
use rustix::fs::{Mode, OFlags, ResolveFlags, open, openat2};
use rustix::io::Errno;

use crate::places::Places;

/// The most bytes of a picture file the part reads (a 4K PNG is far below).
pub const MAX_FILE_BYTES: u64 = 128 * 1024 * 1024;

fn refuse<T>(reason: RefusedReason) -> Answer<T> {
    Err(Refusal::Refused(reason))
}

/// Reads and decodes the picture at `path` (a path of the portal's URI).
///
/// # Errors
/// `Gone` (not there), `NotTrusted` (outside every expected place, or a link on the way), `WrongKind` (not a regular file, or not a PNG of
/// a known colour type), `NotOwner` (another user's file), `TooLarge` (file or picture over its bound), `Unlookable` (cannot be read).
pub fn read_picture(path: &Path, places: &Places) -> Answer<Pixels> {
    let Ok(canonical) = path.canonicalize() else {
        return refuse(RefusedReason::Gone);
    };
    let Some((root, below)) = places.locate(&canonical) else {
        return refuse(RefusedReason::NotTrusted);
    };
    let file = open_below(root, &below)?;
    let bytes = read_bounded(file)?;
    decode(&bytes)
}

fn open_below(root: &Path, below: &Path) -> Answer<File> {
    let unlookable = Refusal::Refused(RefusedReason::Unlookable);
    let folder = open(
        root,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
        Mode::empty(),
    )
    .map_err(|_| unlookable)?;
    let opened = openat2(
        &folder,
        below,
        OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NONBLOCK,
        Mode::empty(),
        ResolveFlags::BENEATH | ResolveFlags::NO_SYMLINKS | ResolveFlags::NO_MAGICLINKS,
    );
    let file = match opened {
        Ok(fd) => File::from(fd),
        Err(Errno::LOOP | Errno::XDEV) => return refuse(RefusedReason::NotTrusted),
        Err(Errno::NOENT) => return refuse(RefusedReason::Gone),
        Err(_) => return refuse(RefusedReason::Unlookable),
    };
    let meta = file
        .metadata()
        .map_err(|_| Refusal::Refused(RefusedReason::Unlookable))?;
    if !meta.is_file() {
        return refuse(RefusedReason::WrongKind);
    }
    let own =
        std::fs::metadata("/proc/self").map_err(|_| Refusal::Refused(RefusedReason::Unlookable))?;
    if meta.uid() != own.uid() {
        return refuse(RefusedReason::NotOwner);
    }
    if meta.len() > MAX_FILE_BYTES {
        return refuse(RefusedReason::TooLarge);
    }
    Ok(file)
}

fn read_bounded(file: File) -> Answer<Vec<u8>> {
    let mut bytes = Vec::new();
    file.take(MAX_FILE_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| Refusal::Refused(RefusedReason::Unlookable))?;
    if bytes.len() as u64 > MAX_FILE_BYTES {
        return refuse(RefusedReason::TooLarge);
    }
    Ok(bytes)
}

fn decode(bytes: &[u8]) -> Answer<Pixels> {
    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder
        .read_info()
        .map_err(|_| Refusal::Refused(RefusedReason::WrongKind))?;
    let header = reader.info();
    if u64::from(header.width) * u64::from(header.height) > MAX_PIXELS {
        return refuse(RefusedReason::TooLarge);
    }
    let size = reader
        .output_buffer_size()
        .ok_or(Refusal::Refused(RefusedReason::TooLarge))?;
    let mut buffer = vec![0; size];
    let frame = reader
        .next_frame(&mut buffer)
        .map_err(|_| Refusal::Refused(RefusedReason::WrongKind))?;
    let data = &buffer[..frame.buffer_size()];
    let rgba = match frame.color_type {
        png::ColorType::Rgba => data.to_vec(),
        png::ColorType::Rgb => data
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|p| [p[0], p[1], p[2], 255])
            .collect(),
        png::ColorType::GrayscaleAlpha => data
            .as_chunks::<2>()
            .0
            .iter()
            .flat_map(|p| [p[0], p[0], p[0], p[1]])
            .collect(),
        png::ColorType::Grayscale => data.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        png::ColorType::Indexed => return refuse(RefusedReason::WrongKind),
    };
    Pixels::new(frame.width, frame.height, rgba).map_err(Refusal::Refused)
}
