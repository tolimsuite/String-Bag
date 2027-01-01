use crate::image::Pixels;
use crate::Post;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq)]
pub enum Picture {
    File(String),
    Colour(u8, u8, u8),
}

fn mac_current() -> Option<String> {
    let script = "ObjC.import('AppKit'); const url = $.NSWorkspace.sharedWorkspace.desktopImageURLForScreen($.NSScreen.mainScreen); url ? ObjC.unwrap(url.path) : '';";
    let output = crate::soft::common::output("osascript", &["-l", "JavaScript", "-e", script])?;
    let path = output.trim();
    (!path.is_empty() && Path::new(path).is_file()).then(|| path.to_string())
}

fn linux_current() -> Option<String> {
    for key in ["picture-uri-dark", "picture-uri"] {
        let output = crate::soft::common::output("gsettings", &["get", "org.gnome.desktop.background", key])?;
        let value = output.trim().trim_matches('\'').trim_matches('"');
        let path = value.strip_prefix("file://").unwrap_or(value);
        if Path::new(path).is_file() {
            return Some(path.to_string());
        }
    }
    None
}

pub fn current(_x: i32, _y: i32) -> Picture {
    let path = if cfg!(target_os = "macos") { mac_current() } else { linux_current() };
    path.map_or(Picture::Colour(20, 22, 30), Picture::File)
}

fn load_wallpaper(path: &str, max: u32) -> Option<Pixels> {
    if let Ok(pixels) = crate::image::load(path, max) {
        return Some(pixels);
    }
    #[cfg(target_os = "macos")]
    {
        let unique = format!("smooth-wallpaper-{}-{}.png", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos()));
        let target = std::env::temp_dir().join(unique);
        let target_text = target.to_string_lossy().into_owned();
        let converted = crate::soft::common::output("sips", &["-s", "format", "png", path, "--out", &target_text]).is_some();
        let pixels = converted.then(|| crate::image::load(&target_text, max).ok()).flatten();
        let _ = std::fs::remove_file(&target);
        pixels
    }
    #[cfg(not(target_os = "macos"))]
    {
        None
    }
}

fn crop(i: &Pixels, w: u32, h: u32) -> Pixels {
    let k = (w as f32 / i.w as f32).max(h as f32 / i.h as f32);
    let (sw, sh) = ((w as f32 / k) as u32, (h as f32 / k) as u32);
    let (x, y) = ((i.w - sw.min(i.w)) / 2, (i.h - sh.min(i.h)) / 2);
    let mut out = Vec::with_capacity((w * h * 4) as usize);
    for r in 0..h {
        let sy = (y + (r as f32 / k) as u32).min(i.h - 1);
        for c in 0..w {
            let sx = (x + (c as f32 / k) as u32).min(i.w - 1);
            let at = ((sy * i.w + sx) * 4) as usize;
            out.extend_from_slice(&i.bgra[at..at + 4]);
        }
    }
    Pixels { w, h, bgra: out }
}

pub fn pixels(p: &Picture, w: u32, h: u32) -> Pixels {
    let plain = |r: u8, g: u8, b: u8| Pixels { w, h, bgra: [b, g, r, 255].repeat((w * h) as usize) };
    match p {
        Picture::Colour(r, g, b) => plain(*r, *g, *b),
        Picture::File(f) => match load_wallpaper(f, w.max(h) * 2) {
            Some(i) => crop(&i, w, h),
            None => plain(20, 22, 30),
        },
    }
}

fn current_key() -> String {
    match current(0, 0) {
        Picture::File(path) => format!("file:{path}"),
        Picture::Colour(r, g, b) => format!("colour:{r},{g},{b}"),
    }
}

pub fn watch(post: Post<()>) {
    crate::util::thread("desktop", move || {
        let mut last = current_key();
        loop {
            std::thread::sleep(std::time::Duration::from_secs(3));
            let now = current_key();
            if now != last {
                last = now;
                post(());
            }
        }
    });
}

fn mac_set(path: &str) -> bool {
    let script = "ObjC.import('AppKit'); const url = $.NSURL.fileURLWithPath($(argv[0])); const screens = $.NSScreen.screens; for (let i = 0; i < screens.count; i++) { $.NSWorkspace.sharedWorkspace.setDesktopImageURLForScreenOptionsError(url, screens.objectAtIndex(i), $({}), null); }";
    crate::soft::common::output("osascript", &["-l", "JavaScript", "-e", script, path]).is_some()
}

fn linux_set(path: &str) -> bool {
    let uri = format!("file://{path}");
    crate::soft::common::output("gsettings", &["set", "org.gnome.desktop.background", "picture-uri", &uri]).is_some()
        && crate::soft::common::output("gsettings", &["set", "org.gnome.desktop.background", "picture-uri-dark", &uri]).is_some()
}

pub fn set(path: &str, _x: i32, _y: i32) -> bool {
    if !Path::new(path).is_file() {
        return false;
    }
    if cfg!(target_os = "macos") {
        mac_set(path)
    } else {
        linux_set(path)
    }
}

fn collect(dir: &Path, out: &mut Vec<String>, depth: usize) {
    if depth > 3 || out.len() >= 200 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect(&path, out, depth + 1);
        } else if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            if matches!(ext.to_ascii_lowercase().as_str(), "png" | "jpg" | "jpeg" | "heic" | "tif" | "tiff" | "webp" | "bmp") {
                out.push(path.to_string_lossy().into_owned());
            }
        }
    }
}

pub fn choices(max: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    if let Picture::File(path) = current(0, 0) {
        out.push(path);
    }
    let mut dirs: Vec<PathBuf> = Vec::new();
    if cfg!(target_os = "macos") {
        dirs.push(PathBuf::from("/System/Library/Desktop Pictures"));
        dirs.push(PathBuf::from("/Library/Desktop Pictures"));
        if let Some(home) = crate::soft::common::home_dir() {
            dirs.push(home.join("Pictures"));
        }
    } else {
        dirs.push(PathBuf::from("/usr/share/backgrounds"));
        dirs.push(PathBuf::from("/usr/share/wallpapers"));
        if let Some(home) = crate::soft::common::home_dir() {
            dirs.push(home.join("Pictures"));
        }
    }
    for dir in dirs {
        collect(&dir, &mut out, 0);
    }
    out.sort();
    out.dedup();
    out.truncate(max);
    out
}
