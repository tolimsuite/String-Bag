//! Which Windows build capabilities are present, independent of the running system.

/// The oldest supported build: Windows 10 version 2004 (20H1).
pub const MINIMUM_BUILD: u32 = 19_041;
/// The first build of Windows 11.
pub const WIN11_BUILD: u32 = 22_000;
/// The first build with the notification listener and media session APIs.
pub const SESSION_API_BUILD: u32 = 17_763;
/// The first build with the touch keyboard input pane.
pub const INPUT_PANE_BUILD: u32 = 10_240;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Capabilities {
    pub build: u32,
    /// Windows 11 DWM host backdrop attribute.
    pub host_backdrop: bool,
    /// Windows 11 DWM rounded window corners.
    pub rounded_corners: bool,
    /// Windows 11 Start layout export with a JSON pinned list.
    pub modern_start_pins: bool,
    /// Windows.Media.Control media sessions.
    pub media_sessions: bool,
    /// Windows.UI.Notifications.Management notification listener.
    pub notification_listener: bool,
    /// Windows.UI.ViewManagement.InputPane touch keyboard.
    pub input_pane: bool,
}

impl Capabilities {
    pub const fn for_build(build: u32) -> Self {
        Self {
            build,
            host_backdrop: build >= WIN11_BUILD,
            rounded_corners: build >= WIN11_BUILD,
            modern_start_pins: build >= WIN11_BUILD,
            media_sessions: build >= SESSION_API_BUILD,
            notification_listener: build >= SESSION_API_BUILD,
            input_pane: build >= INPUT_PANE_BUILD,
        }
    }

    pub const fn supported(self) -> bool {
        self.build >= MINIMUM_BUILD
    }

    pub const fn is_windows_11(self) -> bool {
        self.build >= WIN11_BUILD
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_10_builds_are_supported_with_their_own_apis() {
        for build in [19_041, 19_045] {
            let caps = Capabilities::for_build(build);
            assert!(caps.supported(), "build {build}");
            assert!(!caps.is_windows_11(), "build {build}");
            assert!(!caps.host_backdrop, "build {build}");
            assert!(!caps.rounded_corners, "build {build}");
            assert!(!caps.modern_start_pins, "build {build}");
            assert!(caps.media_sessions, "build {build}");
            assert!(caps.notification_listener, "build {build}");
            assert!(caps.input_pane, "build {build}");
        }
    }

    #[test]
    fn windows_11_builds_enable_the_newer_apis() {
        for build in [22_000, 22_631, 26_100] {
            let caps = Capabilities::for_build(build);
            assert!(caps.supported(), "build {build}");
            assert!(caps.is_windows_11(), "build {build}");
            assert!(caps.host_backdrop, "build {build}");
            assert!(caps.rounded_corners, "build {build}");
            assert!(caps.modern_start_pins, "build {build}");
            assert!(caps.media_sessions, "build {build}");
            assert!(caps.notification_listener, "build {build}");
            assert!(caps.input_pane, "build {build}");
        }
    }

    #[test]
    fn capability_thresholds_are_exact() {
        assert!(!Capabilities::for_build(19_040).supported());
        assert!(Capabilities::for_build(19_041).supported());
        assert!(!Capabilities::for_build(17_762).media_sessions);
        assert!(Capabilities::for_build(17_763).media_sessions);
        assert!(!Capabilities::for_build(17_762).notification_listener);
        assert!(Capabilities::for_build(17_763).notification_listener);
        assert!(!Capabilities::for_build(10_239).input_pane);
        assert!(Capabilities::for_build(10_240).input_pane);
        assert!(!Capabilities::for_build(21_999).host_backdrop);
        assert!(Capabilities::for_build(22_000).host_backdrop);
        assert!(!Capabilities::for_build(21_999).rounded_corners);
        assert!(Capabilities::for_build(22_000).rounded_corners);
        assert!(!Capabilities::for_build(21_999).modern_start_pins);
        assert!(Capabilities::for_build(22_000).modern_start_pins);
    }
}
