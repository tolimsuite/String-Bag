pub use smooth_core::compat::{Capabilities, INPUT_PANE_BUILD, MINIMUM_BUILD, SESSION_API_BUILD, WIN11_BUILD};

pub fn current() -> Capabilities {
    Capabilities { build: 0, host_backdrop: false, rounded_corners: true, modern_start_pins: false, media_sessions: false, notification_listener: false, input_pane: false }
}

pub fn supported() -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn non_windows_capabilities_are_explicitly_degraded() {
        let caps = current();
        assert!(supported());
        assert!(!caps.is_windows_11());
        assert!(!caps.host_backdrop && !caps.media_sessions && !caps.notification_listener);
    }
}
