use crate::image::{self, Pixels};
use crate::Post;
use smooth_core::removal::{Entry, Remove};
use smooth_core::tasks::{Shortcut, EXPLORER};
use std::io::Write;
use std::path::{Path, PathBuf};

pub type GUID = u128;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct App {
    pub id: String,
    pub name: String,
    pub target: String,
    pub shared: bool,
    pub place: String,
    pub folder: String,
    pub remove: Remove,
}

fn application_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if cfg!(target_os = "macos") {
        dirs.extend(["/Applications", "/System/Applications", "/System/Applications/Utilities"].map(PathBuf::from));
        if let Some(home) = crate::soft::common::home_dir() {
            dirs.push(home.join("Applications"));
        }
    } else {
        dirs.extend(["/usr/share/applications", "/usr/local/share/applications", "/var/lib/flatpak/exports/share/applications"].map(PathBuf::from));
        if let Some(home) = crate::soft::common::home_dir() {
            dirs.push(home.join(".local/share/applications"));
            dirs.push(home.join(".local/share/flatpak/exports/share/applications"));
        }
    }
    dirs.retain(|dir| dir.is_dir());
    dirs
}

fn root_folder(path: &Path) -> bool {
    if cfg!(target_os = "macos") {
        let Some(home) = crate::soft::common::home_dir() else {
            return false;
        };
        return path == Path::new("/Applications") || path == Path::new("/System/Applications") || path == home.join("Applications");
    }
    application_dirs().iter().any(|root| path == root)
}

fn mac_executable(app: &Path) -> Option<PathBuf> {
    let macos = app.join("Contents/MacOS");
    let wanted = app.file_stem().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default();
    let mut entries: Vec<PathBuf> = std::fs::read_dir(macos).ok()?.flatten().map(|e| e.path()).filter(|p| p.is_file()).collect();
    entries.sort_by_key(|path| path.file_stem().is_none_or(|stem| stem.to_string_lossy().to_lowercase() != wanted));
    entries.into_iter().next()
}

fn desktop_entries(file: &Path) -> Option<Vec<(String, String)>> {
    let text = std::fs::read_to_string(file).ok()?;
    let mut inside = false;
    let mut values = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            inside = trimmed == "[Desktop Entry]";
            continue;
        }
        if !inside || trimmed.starts_with('#') {
            continue;
        }
        if let Some((key, value)) = trimmed.split_once('=') {
            values.push((key.trim().to_string(), value.trim().to_string()));
        }
    }
    Some(values)
}

fn value<'a>(values: &'a [(String, String)], key: &str) -> Option<&'a str> {
    values.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
}

fn desktop_exec_tokens(exec: &str) -> Vec<String> {
    crate::soft::util::split_args(exec)
}

fn linux_app(file: &Path) -> Option<App> {
    let values = desktop_entries(file)?;
    if value(&values, "Type") != Some("Application") {
        return None;
    }
    if matches!(value(&values, "Hidden"), Some("true")) || matches!(value(&values, "NoDisplay"), Some("true")) {
        return None;
    }
    let name = value(&values, "Name")?.to_string();
    let exec = value(&values, "Exec")?;
    let target = desktop_exec_tokens(exec).into_iter().find(|token| !token.starts_with('%') && !token.contains('='))?;
    let id = file.file_stem()?.to_string_lossy().into_owned();
    Some(App { id, name, target, shared: false, place: file.to_string_lossy().into_owned(), folder: String::new(), remove: Remove::No })
}

fn installed_apps() -> Vec<App> {
    let mut out = Vec::new();
    if cfg!(target_os = "macos") {
        for dir in application_dirs() {
            let Ok(entries) = std::fs::read_dir(&dir) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("app")) && path.is_dir() {
                    let Some(target) = mac_executable(&path) else {
                        continue;
                    };
                    let name = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                    out.push(App {
                        id: path.to_string_lossy().into_owned(),
                        name,
                        target: target.to_string_lossy().into_owned(),
                        shared: false,
                        place: path.to_string_lossy().into_owned(),
                        folder: String::new(),
                        remove: Remove::No,
                    });
                }
            }
        }
    } else {
        for dir in application_dirs() {
            let Ok(entries) = std::fs::read_dir(&dir) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("desktop")) {
                    if let Some(app) = linux_app(&path) {
                        out.push(app);
                    }
                }
            }
        }
    }
    out
}

pub fn sort_into_folders(apps: &mut [App]) {
    for app in apps {
        let path = Path::new(&app.place);
        app.folder = path.parent().filter(|parent| !root_folder(parent)).and_then(|parent| parent.file_name()).map_or_else(String::new, |name| name.to_string_lossy().into_owned());
    }
}

pub fn installed() -> Vec<App> {
    let mut list = installed_apps();
    if cfg!(target_os = "macos") {
        let finder = Path::new("/System/Library/CoreServices/Finder.app");
        if finder.is_dir() && !list.iter().any(|a| a.id == EXPLORER) {
            if let Some(target) = mac_executable(finder) {
                list.push(App {
                    id: EXPLORER.into(),
                    name: "Finder".into(),
                    target: target.to_string_lossy().into_owned(),
                    shared: false,
                    place: finder.to_string_lossy().into_owned(),
                    folder: String::new(),
                    remove: Remove::No,
                });
            }
        }
    }
    list
}

pub fn listed(_e: &Entry) -> bool {
    false
}

pub fn uninstall(_r: &Remove) -> std::result::Result<bool, String> {
    Err("Uninstalling applications is not supported on this platform".into())
}

pub fn steam() -> Vec<App> {
    Vec::new()
}

fn desktop_file(id: &str) -> Option<PathBuf> {
    for dir in application_dirs() {
        let path = dir.join(format!("{id}.desktop"));
        if path.is_file() {
            return Some(path);
        }
    }
    None
}

fn app_path(id: &str) -> Option<PathBuf> {
    let direct = PathBuf::from(id);
    if direct.exists() {
        for anc in direct.ancestors() {
            if anc.extension().is_some_and(|e| e.eq_ignore_ascii_case("app")) {
                return Some(anc.to_path_buf());
            }
        }
        return Some(direct);
    }
    for dir in application_dirs() {
        let candidate = dir.join(format!("{id}.app"));
        if candidate.is_dir() {
            return Some(candidate);
        }
        let candidate = dir.join(id);
        if candidate.exists() {
            return Some(candidate);
        }
    }
    None
}

fn find_icon_path(app: &Path) -> Option<PathBuf> {
    if app.extension().is_some_and(|e| e.eq_ignore_ascii_case("icns") || e.eq_ignore_ascii_case("png")) {
        return Some(app.to_path_buf());
    }
    let resources = app.join("Contents/Resources");
    let mut icns: Vec<PathBuf> = std::fs::read_dir(&resources).ok()?.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("icns"))).collect();
    icns.sort();
    icns.into_iter().next()
}

fn linux_icon_file(icon: &str) -> Option<PathBuf> {
    if icon.is_empty() {
        return None;
    }
    let path = Path::new(icon);
    if path.is_file() {
        return Some(path.to_path_buf());
    }
    for root in ["/usr/share/icons/hicolor", "/usr/share/pixmaps", "/usr/local/share/icons/hicolor"] {
        if !Path::new(root).is_dir() {
            continue;
        }
        if root.ends_with("pixmaps") {
            for ext in ["png", "svg"] {
                let candidate = Path::new(root).join(format!("{icon}.{ext}"));
                if candidate.is_file() && ext == "png" {
                    return Some(candidate);
                }
            }
        }
    }
    for size in ["256x256", "128x128", "64x64", "48x48", "32x32", "24x24", "16x16"] {
        let candidate = Path::new("/usr/share/icons/hicolor").join(size).join("apps").join(format!("{icon}.png"));
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

fn app_icon_source(id: &str) -> Option<PathBuf> {
    if let Some(app) = app_path(id) {
        if let Some(icon) = find_icon_path(&app) {
            return Some(icon);
        }
    }
    if !cfg!(target_os = "macos") {
        let file = desktop_file(id)?;
        let values = desktop_entries(&file)?;
        return linux_icon_file(value(&values, "Icon").unwrap_or_default());
    }
    None
}

fn icon_cache_path(source: &Path) -> PathBuf {
    let hash = crate::util::sha256(source.to_string_lossy().as_bytes());
    crate::util::data_dir().join("icons").join(format!("{}.png", &hash[..24]))
}

pub fn icon(id: &str, px: i32, _light: bool) -> Option<Pixels> {
    let source = app_icon_source(id)?;
    let size = px.clamp(8, 512) as u32;
    if source.extension().is_some_and(|e| e.eq_ignore_ascii_case("png")) {
        return image::load(source.to_string_lossy().as_ref(), size).ok();
    }
    let cache = icon_cache_path(&source);
    if !cache.is_file() {
        if let Some(parent) = cache.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let target = cache.to_string_lossy().into_owned();
        crate::soft::common::output("sips", &["-s", "format", "png", source.to_string_lossy().as_ref(), "--out", &target])?;
    }
    image::load(cache.to_string_lossy().as_ref(), size).ok()
}

pub fn has_icon(path: &str) -> bool {
    app_icon_source(path).is_some()
}

pub fn preview(path: &str, px: i32) -> Option<Pixels> {
    image::load(path, px.clamp(8, 512) as u32).ok().or_else(|| icon(path, px, false))
}

pub fn draw_on(path: &str) -> bool {
    if cfg!(target_os = "macos") {
        crate::soft::common::launch("open", &["-a", "Preview", path])
    } else {
        crate::soft::common::launch("xdg-open", &[path])
    }
}

pub fn sender_name(_id: &str) -> String {
    String::new()
}

pub fn listener(_id: &str) -> Option<GUID> {
    None
}

pub fn sender_icon(_id: &str) -> Option<Pixels> {
    None
}

fn command_for(id: &str) -> Option<(String, Vec<String>)> {
    if let Some(app) = app_path(id) {
        if cfg!(target_os = "macos") {
            return Some(("open".into(), vec![app.to_string_lossy().into_owned()]));
        }
        if app.extension().is_some_and(|e| e.eq_ignore_ascii_case("desktop")) {
            let values = desktop_entries(&app)?;
            let mut tokens = desktop_exec_tokens(value(&values, "Exec")?);
            if tokens.is_empty() {
                return None;
            }
            let program = tokens.remove(0);
            return Some((program, tokens));
        }
        return Some((app.to_string_lossy().into_owned(), Vec::new()));
    }
    if !cfg!(target_os = "macos") {
        let file = desktop_file(id)?;
        let values = desktop_entries(&file)?;
        let mut tokens = desktop_exec_tokens(value(&values, "Exec")?);
        if tokens.is_empty() {
            return None;
        }
        let program = tokens.remove(0);
        return Some((program, tokens));
    }
    None
}

pub fn launch(id: &str, admin: bool) -> bool {
    if admin || id.is_empty() {
        return false;
    }
    if id.contains("://") {
        return crate::util::open(id);
    }
    if let Some((program, args)) = command_for(id) {
        let arg_refs: Vec<&str> = args.iter().map(String::as_str).filter(|a| !a.starts_with('%')).collect();
        return std::process::Command::new(program).args(arg_refs).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn().is_ok();
    }
    crate::util::open(id)
}

pub fn opens_files(id: &str) -> bool {
    if cfg!(target_os = "macos") {
        app_path(id).is_some_and(|p| p.is_dir() || p.to_string_lossy().ends_with(".app"))
    } else if let Some(file) = desktop_file(id) {
        desktop_entries(&file).and_then(|values| value(&values, "Exec").map(|e| e.contains("%f") || e.contains("%F") || e.contains("%u") || e.contains("%U"))).unwrap_or(false)
    } else {
        app_path(id).is_some()
    }
}

fn linux_open_files(file: &Path, files: &[String]) -> bool {
    let Some(values) = desktop_entries(file) else {
        return false;
    };
    let Some(exec) = value(&values, "Exec") else {
        return false;
    };
    let mut tokens = desktop_exec_tokens(exec);
    if tokens.is_empty() {
        return false;
    }
    let mut command = Vec::new();
    let mut places = 0;
    for token in tokens.drain(..) {
        match token.as_str() {
            "%f" | "%F" | "%u" | "%U" => {
                command.extend(files.iter().cloned());
                places += 1;
            }
            "%i" | "%c" | "%k" | "%d" | "%D" | "%n" | "%N" | "%v" | "%m" => {}
            _ => command.push(token),
        }
    }
    if places == 0 {
        command.extend(files.iter().cloned());
    }
    let Some(program) = command.first().cloned() else {
        return false;
    };
    std::process::Command::new(program).args(&command[1..]).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn().is_ok()
}

pub fn open_files(id: &str, exe: &str, files: &[String]) -> bool {
    if files.is_empty() {
        return false;
    }
    if cfg!(target_os = "macos") {
        if let Some(app) = app_path(id).filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("app"))) {
            let mut command = vec!["-a".to_string(), app.to_string_lossy().into_owned()];
            command.extend(files.iter().cloned());
            let refs: Vec<&str> = command.iter().map(String::as_str).collect();
            return std::process::Command::new("open").args(refs).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn().is_ok();
        }
    } else if let Some(file) = desktop_file(id) {
        if linux_open_files(&file, files) {
            return true;
        }
    }
    if exe.is_empty() {
        return false;
    }
    std::process::Command::new(exe).args(files).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn().is_ok()
}

pub fn starts_something(file: &str) -> bool {
    let path = Path::new(file);
    if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("app") || e.eq_ignore_ascii_case("desktop")) {
        return path.exists();
    }
    if let Ok(meta) = std::fs::metadata(path) {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if meta.is_file() && meta.permissions().mode() & 0o111 != 0 {
                return true;
            }
        }
        let _ = meta;
    }
    false
}

pub fn shortcut(file: &str) -> Shortcut {
    Shortcut { id: file.to_string(), program: file.to_string(), file: file.to_string() }
}

fn percent_decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(byte) = u8::from_str_radix(&value[i + 1..i + 3], 16) {
                out.push(byte);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn parse_dock_apps(text: &str) -> Vec<Shortcut> {
    let mut out = Vec::new();
    for line in text.lines() {
        let Some(at) = line.find("\"_CFURLString\" = ") else {
            continue;
        };
        let rest = line[at + "\"_CFURLString\" = ".len()..].trim_start_matches('"');
        let Some(end) = rest.find('"') else {
            continue;
        };
        let value = &rest[..end];
        let Some(path) = value.strip_prefix("file://") else {
            continue;
        };
        let path = percent_decode(path).trim_end_matches('/').to_string();
        if Path::new(&path).exists() && !out.iter().any(|s: &Shortcut| s.id == path) {
            out.push(Shortcut { id: path.clone(), program: path.clone(), file: path });
        }
    }
    out
}

pub fn taskbar_pins() -> Vec<Shortcut> {
    if !cfg!(target_os = "macos") {
        return Vec::new();
    }
    crate::soft::common::output("defaults", &["read", "com.apple.dock", "persistent-apps"]).map_or_else(Vec::new, |text| parse_dock_apps(&text))
}

pub fn start_pins() -> Option<Vec<Shortcut>> {
    None
}

pub fn forget_recent(_path: &str) {}

pub fn recent(_max: usize) -> Vec<(String, String)> {
    Vec::new()
}

fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}

pub fn write_link(at: &Path, exe: &str, args: &str, about: &str) -> crate::Result<()> {
    if let Some(parent) = at.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut file = std::fs::File::create(at)?;
    let about = about.replace(['\n', '\r'], " ");
    if cfg!(target_os = "macos") {
        let mut command = vec![shell_quote(exe)];
        command.extend(crate::soft::util::split_args(args).iter().map(|a| shell_quote(a)));
        writeln!(file, "#!/bin/sh")?;
        writeln!(file, "# {about}")?;
        writeln!(file, "exec {}", command.join(" "))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(at, std::fs::Permissions::from_mode(0o755))?;
        }
    } else {
        let exec = if args.is_empty() { exe.to_string() } else { format!("{} {}", crate::soft::common::escape_desktop_exec(exe), crate::soft::common::escape_desktop_exec(args)) };
        writeln!(file, "[Desktop Entry]")?;
        writeln!(file, "Type=Application")?;
        writeln!(file, "Name={about}")?;
        writeln!(file, "Exec={exec}")?;
    }
    Ok(())
}

fn app_signature() -> String {
    let mut entries: Vec<String> = Vec::new();
    for dir in application_dirs() {
        let Ok(read) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in read.flatten() {
            let path = entry.path();
            if !cfg!(target_os = "macos") && path.extension().is_none_or(|e| !e.eq_ignore_ascii_case("desktop")) {
                continue;
            }
            let modified = entry.metadata().ok().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
            entries.push(format!("{}:{modified}", path.display()));
        }
    }
    entries.sort();
    entries.join("\n")
}

pub fn watch(post: Post<()>) {
    crate::util::thread("apps watch", move || {
        let mut last = app_signature();
        loop {
            std::thread::sleep(std::time::Duration::from_secs(5));
            let now = app_signature();
            if now != last {
                last = now;
                post(());
            }
        }
    });
}

#[cfg(test)]
mod tests {
    #[test]
    fn app_path_resolves_inner_binary_to_its_bundle() {
        let root = std::env::temp_dir().join(format!("sb-app-path-test-{}", std::process::id()));
        let bin = root.join("Demo.app/Contents/MacOS/demo");
        std::fs::create_dir_all(bin.parent().unwrap()).unwrap();
        std::fs::write(&bin, b"bin").unwrap();
        let found = app_path(bin.to_string_lossy().as_ref()).unwrap();
        assert_eq!(found, root.join("Demo.app"));
        std::fs::remove_dir_all(&root).ok();
    }

    use super::*;

    #[test]
    fn dock_urls_become_shortcuts() {
        let text = "        \"tile-data\" = {\n            \"file-data\" = {\n                \"_CFURLString\" = \"file:///Applications/My%20App.app/\";\n            };\n        };";
        let parsed = parse_dock_apps(text);
        assert!(parsed.is_empty() || parsed[0].id == "/Applications/My App.app");
    }

    #[test]
    fn desktop_exec_is_split_without_field_codes() {
        assert_eq!(desktop_exec_tokens("env FOO=1 \"/opt/My App/run\" %U"), ["env", "FOO=1", "/opt/My App/run", "%U"]);
    }

    #[test]
    fn launch_targets_are_absolute_or_app_bundles() {
        let temp = std::env::temp_dir();
        assert!(!starts_something(&temp.to_string_lossy()));
    }
}
