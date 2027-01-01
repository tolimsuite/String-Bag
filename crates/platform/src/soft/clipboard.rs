use crate::image::{decode as decode_image, Pixels};
use arboard::{Clipboard, ImageData};
use std::borrow::Cow;
use std::path::Path;
use std::sync::atomic::{AtomicIsize, Ordering};
use std::sync::Mutex;

#[derive(Clone, Debug, PartialEq)]
pub enum Clip {
    Text(String),
    Files(Vec<String>),
    Image(Pixels),
    Png(Vec<u8>),
}

#[derive(Clone, Copy, Debug, Default)]
pub struct HDROP(pub isize);

#[derive(Clone, Copy, Debug, Default)]
pub struct HGLOBAL(pub isize);

static OWNER: AtomicIsize = AtomicIsize::new(0);
static PROGRAM: Mutex<Option<String>> = Mutex::new(None);
static SELF_SIGNATURE: Mutex<Option<u32>> = Mutex::new(None);
static WATCHER: AtomicIsize = AtomicIsize::new(0);

fn checksum(parts: &[&[u8]]) -> u32 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for part in parts {
        for byte in *part {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
        hash ^= 0xff;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    (hash ^ (hash >> 32)) as u32
}

fn current_program() -> Option<String> {
    std::env::current_exe().ok().map(|p| p.to_string_lossy().into_owned())
}

fn pixels_to_rgba(p: &Pixels) -> Vec<u8> {
    let mut out = Vec::with_capacity(p.bgra.len());
    for q in p.bgra.as_chunks::<4>().0 {
        let a = u32::from(q[3]);
        let straight = |c: u8| (u32::from(c) * 255 + a / 2).checked_div(a).map_or(0, |v| v.min(255) as u8);
        out.extend([straight(q[2]), straight(q[1]), straight(q[0]), q[3]]);
    }
    out
}

fn pixels_from_rgba(width: usize, height: usize, rgba: &[u8]) -> Option<Pixels> {
    if width == 0 || height == 0 || rgba.len() != width.checked_mul(height)?.checked_mul(4)? {
        return None;
    }
    let mut bgra = Vec::with_capacity(rgba.len());
    for p in rgba.as_chunks::<4>().0 {
        let a = u32::from(p[3]);
        bgra.extend([((u32::from(p[2]) * a + 127) / 255) as u8, ((u32::from(p[1]) * a + 127) / 255) as u8, ((u32::from(p[0]) * a + 127) / 255) as u8, p[3]]);
    }
    Some(Pixels { w: width as u32, h: height as u32, bgra })
}

fn read_current() -> Option<(Clip, u32)> {
    let mut clipboard = Clipboard::new().ok()?;
    if let Ok(files) = clipboard.get().file_list() {
        if !files.is_empty() && files.len() <= 2000 {
            let paths: Vec<String> = files.iter().map(|p| p.to_string_lossy().into_owned()).collect();
            if paths.iter().all(|p| p.len() <= 32_768) {
                let parts: Vec<&[u8]> = paths.iter().map(|p| p.as_bytes()).collect();
                let signature = checksum(&parts);
                return Some((Clip::Files(paths), signature));
            }
        }
    }
    if let Ok(text) = clipboard.get().text() {
        if !text.is_empty() && text.len() <= 200_000 {
            return Some((Clip::Text(text.clone()), checksum(&[b"text", text.as_bytes()])));
        }
    }
    if let Ok(image) = clipboard.get().image() {
        if let Some(pixels) = pixels_from_rgba(image.width, image.height, &image.bytes) {
            let signature = checksum(&[b"image", &pixels.w.to_le_bytes(), &pixels.h.to_le_bytes(), &pixels.bgra]);
            return Some((Clip::Image(pixels), signature));
        }
    }
    None
}

fn current_signature() -> Option<u32> {
    read_current().map(|(_, signature)| signature)
}

pub fn owner() -> isize {
    let Some(current) = current_signature() else {
        return 0;
    };
    let own = SELF_SIGNATURE.lock().ok().and_then(|slot| *slot);
    if own == Some(current) {
        OWNER.load(Ordering::Relaxed)
    } else {
        0
    }
}

#[cfg(target_os = "macos")]
fn parse_front_app(output: &str) -> Option<String> {
    let line = output.lines().find(|line| !line.trim().is_empty())?;
    let start = line.find('"')?;
    let rest = &line[start + 1..];
    let end = rest.find('"')?;
    let name = rest[..end].trim();
    (!name.is_empty()).then(|| name.to_string())
}

#[cfg(target_os = "macos")]
fn frontmost_app() -> Option<String> {
    let asn = crate::soft::common::output("lsappinfo", &["front"])?;
    let info = crate::soft::common::output("lsappinfo", &["info", "-only", "name", &asn])?;
    parse_front_app(&info)
}

pub fn owner_program() -> Option<String> {
    if owner() == 0 {
        #[cfg(target_os = "macos")]
        {
            frontmost_app()
        }
        #[cfg(not(target_os = "macos"))]
        {
            None
        }
    } else {
        PROGRAM.lock().ok().and_then(|p| p.clone())
    }
}

pub fn watch(h: isize) {
    WATCHER.store(h, Ordering::Relaxed);
}

#[allow(clippy::missing_safety_doc)]
pub unsafe fn text_in(_g: HGLOBAL) -> Option<String> {
    None
}

#[cfg(target_os = "macos")]
fn plain_text_fallback() -> Option<String> {
    let out = std::process::Command::new("pbpaste").stdin(std::process::Stdio::null()).stderr(std::process::Stdio::null()).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8(out.stdout).ok()?;
    (!text.is_empty()).then_some(text)
}

pub fn read_text(_owner: isize) -> Option<String> {
    if let Ok(mut clipboard) = Clipboard::new() {
        if let Ok(text) = clipboard.get().text() {
            if !text.is_empty() {
                return Some(text);
            }
        }
    }
    #[cfg(target_os = "macos")]
    {
        plain_text_fallback()
    }
    #[cfg(not(target_os = "macos"))]
    {
        None
    }
}

pub fn reader() -> isize {
    let watcher = WATCHER.load(Ordering::Relaxed);
    if watcher != 0 {
        watcher
    } else {
        OWNER.load(Ordering::Relaxed)
    }
}

pub fn read_changed(_owner: isize, last: &mut u32) -> Option<Clip> {
    let (clip, signature) = read_current()?;
    if *last == signature {
        return None;
    }
    *last = signature;
    Some(clip)
}

pub fn dropped(_d: HDROP) -> Vec<String> {
    Vec::new()
}

fn set_clipboard(owner: isize, clip: &Clip, secret: bool) -> bool {
    let Ok(mut clipboard) = Clipboard::new() else {
        return false;
    };
    let result = match clip {
        Clip::Text(text) => {
            #[cfg(target_os = "macos")]
            {
                use arboard::SetExtApple;
                if secret {
                    clipboard.set().exclude_from_history().text(text.clone())
                } else {
                    clipboard.set().text(text.clone())
                }
            }
            #[cfg(all(unix, not(target_os = "macos")))]
            {
                use arboard::SetExtLinux;
                if secret {
                    clipboard.set().exclude_from_history().text(text.clone())
                } else {
                    clipboard.set().text(text.clone())
                }
            }
            #[cfg(all(not(unix), not(target_os = "macos")))]
            {
                let _ = secret;
                clipboard.set().text(text.clone())
            }
        }
        Clip::Files(files) => {
            let paths: Vec<&Path> = files.iter().map(Path::new).collect();
            clipboard.set().file_list(&paths)
        }
        Clip::Image(pixels) => {
            let rgba = pixels_to_rgba(pixels);
            clipboard.set().image(ImageData { width: pixels.w as usize, height: pixels.h as usize, bytes: Cow::Owned(rgba) })
        }
        Clip::Png(bytes) => match decode_image(bytes, 0) {
            Ok(pixels) => {
                let rgba = pixels_to_rgba(&pixels);
                clipboard.set().image(ImageData { width: pixels.w as usize, height: pixels.h as usize, bytes: Cow::Owned(rgba) })
            }
            Err(_) => return false,
        },
    };
    if result.is_err() {
        return false;
    }
    OWNER.store(owner, Ordering::Relaxed);
    if let Ok(mut program) = PROGRAM.lock() {
        *program = current_program();
    }
    if let Ok(mut signature) = SELF_SIGNATURE.lock() {
        *signature = current_signature();
    }
    true
}

pub fn write(owner: isize, c: &Clip) -> bool {
    set_clipboard(owner, c, false)
}

pub fn write_secret(owner: isize, t: &str) -> bool {
    set_clipboard(owner, &Clip::Text(t.to_string()), true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pixel_conversion_premultiplies_and_round_trips() {
        let rgba = [255u8, 128, 0, 255, 200, 100, 50, 100];
        let pixels = pixels_from_rgba(2, 1, &rgba).unwrap();
        assert_eq!(pixels.bgra[..4], [0, 128, 255, 255]);
        assert_eq!(pixels.bgra[4..], [20, 39, 78, 100]);
        assert_eq!(pixels_to_rgba(&pixels)[..4], rgba[..4]);
    }

    #[test]
    fn checksum_is_stable_and_order_sensitive() {
        assert_eq!(checksum(&[b"abc"]), checksum(&[b"abc"]));
        assert_ne!(checksum(&[b"abc"]), checksum(&[b"acb"]));
        assert_ne!(checksum(&[b"ab", b"c"]), checksum(&[b"a", b"bc"]));
    }

    #[test]
    fn unix_pasteboard_shims_are_empty() {
        assert!(dropped(HDROP(0)).is_empty());
        assert!(unsafe { text_in(HGLOBAL(0)) }.is_none());
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn frontmost_app_is_read_from_lsappinfo() {
        let text = "\"RustRover\" ASN:0x0-0xf90f90: (in front)\n    bundleID=[ NULL ]\n";
        assert_eq!(parse_front_app(text).as_deref(), Some("RustRover"));
        assert_eq!(parse_front_app("\"\" ASN:0x0-1:"), None);
        assert_eq!(parse_front_app("no quotes here"), None);
        assert_eq!(parse_front_app(""), None);
    }
}
