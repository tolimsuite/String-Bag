fn enabled() -> Option<bool> {
    if cfg!(target_os = "macos") {
        return None;
    }
    match crate::soft::common::output("gsettings", &["get", "org.gnome.settings-daemon.plugins.color", "night-light-enabled"])?.trim() {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

pub fn get() -> Option<bool> {
    enabled()
}

pub fn switch(on: bool) {
    if !cfg!(target_os = "macos") {
        let _ = crate::soft::common::output("gsettings", &["set", "org.gnome.settings-daemon.plugins.color", "night-light-enabled", if on { "true" } else { "false" }]);
    }
}
