#[cfg(target_os = "macos")]
pub const PAGE: &str = "x-apple.systempreferences:com.apple.Sharing-Settings.extension";
#[cfg(not(target_os = "macos"))]
pub const PAGE: &str = "gnome-control-center wifi";

pub fn get() -> Option<bool> {
    None
}

pub fn switch(_on: bool) -> bool {
    false
}
