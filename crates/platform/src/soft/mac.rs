use std::ffi::c_void;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct CGPoint {
    pub x: f64,
    pub y: f64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct CGSize {
    pub width: f64,
    pub height: f64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct CGRect {
    pub origin: CGPoint,
    pub size: CGSize,
}

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGGetActiveDisplayList(max_displays: u32, active_displays: *mut u32, display_count: *mut u32) -> i32;
    fn CGDisplayBounds(display: u32) -> CGRect;
    fn CGDisplayIsMain(display: u32) -> u32;
    fn CGDisplayCopyDisplayMode(display: u32) -> *mut c_void;
    fn CGDisplayModeGetPixelWidth(mode: *mut c_void) -> usize;
    fn CGDisplayModeRelease(mode: *mut c_void);
    fn CGEventCreate(source: *const c_void) -> *mut c_void;
    fn CGEventGetLocation(event: *mut c_void) -> CGPoint;
    fn CGEventSourceSecondsSinceLastEventType(state: i32, event_type: u32) -> f64;
    fn CGEventSourceFlagsState(state: i32) -> u64;
    fn CGEventSourceKeyState(state: i32, key: u16) -> u8;
    fn CGEventCreateKeyboardEvent(source: *const c_void, key: u16, down: bool) -> *mut c_void;
    fn CGEventSetFlags(event: *mut c_void, flags: u64);
    fn CGEventPost(tap: u32, event: *mut c_void);
    fn CFRelease(value: *const c_void);
    fn CGWindowListCopyWindowInfo(option: u32, relative_to_window: u32) -> *const c_void;
    fn CGRectMakeWithDictionaryRepresentation(dict: *const c_void, rect: *mut CGRect) -> bool;
    static kCGWindowLayer: *const c_void;
    static kCGWindowOwnerPID: *const c_void;
    static kCGWindowBounds: *const c_void;
    static kCGWindowAlpha: *const c_void;
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFArrayGetCount(array: *const c_void) -> isize;
    fn CFArrayGetValueAtIndex(array: *const c_void, index: isize) -> *const c_void;
    fn CFDictionaryGetValue(dict: *const c_void, key: *const c_void) -> *const c_void;
    fn CFNumberGetValue(number: *const c_void, number_type: i32, value: *mut c_void) -> bool;
}

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    fn AXIsProcessTrusted() -> u8;
}

#[derive(Clone, Debug)]
pub(crate) struct Display {
    pub id: u32,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub scale: f32,
    pub primary: bool,
}

pub(crate) fn displays() -> Vec<Display> {
    let mut ids = [0u32; 32];
    let mut count = 0u32;
    let status = unsafe { CGGetActiveDisplayList(ids.len() as u32, ids.as_mut_ptr(), &mut count) };
    if status != 0 {
        return Vec::new();
    }
    let mut out = Vec::new();
    for &id in ids.iter().take(count as usize) {
        let bounds = unsafe { CGDisplayBounds(id) };
        let width = bounds.size.width.round() as i32;
        let height = bounds.size.height.round() as i32;
        if width <= 0 || height <= 0 {
            continue;
        }
        let mut scale = 1.0f32;
        let mode = unsafe { CGDisplayCopyDisplayMode(id) };
        if !mode.is_null() {
            let pixel_width = unsafe { CGDisplayModeGetPixelWidth(mode) };
            if pixel_width > 0 {
                scale = pixel_width as f32 / bounds.size.width as f32;
            }
            unsafe { CGDisplayModeRelease(mode) };
        }
        out.push(Display {
            id,
            x: bounds.origin.x.round() as i32,
            y: bounds.origin.y.round() as i32,
            width,
            height,
            scale: if scale.is_finite() && scale > 0.0 { scale } else { 1.0 },
            primary: unsafe { CGDisplayIsMain(id) != 0 },
        });
    }
    out.sort_by_key(|d| (!d.primary, d.x, d.y));
    out
}

pub(crate) fn idle_seconds() -> u32 {
    let seconds = unsafe { CGEventSourceSecondsSinceLastEventType(0, 0xffff_ffff) };
    if seconds.is_finite() && seconds >= 0.0 {
        seconds as u32
    } else {
        0
    }
}

pub(crate) fn cursor() -> Option<(i32, i32)> {
    unsafe {
        let event = CGEventCreate(std::ptr::null());
        if event.is_null() {
            return None;
        }
        let at = CGEventGetLocation(event);
        CFRelease(event.cast());
        Some((at.x.round() as i32, at.y.round() as i32))
    }
}

pub(crate) fn flags_state() -> u64 {
    unsafe { CGEventSourceFlagsState(0) }
}

pub(crate) fn key_state(key: u16) -> bool {
    unsafe { CGEventSourceKeyState(0, key) != 0 }
}

fn window_number(dict: *const c_void, key: *const c_void, kind: i32) -> Option<f64> {
    unsafe {
        let value = CFDictionaryGetValue(dict, key);
        if value.is_null() {
            return None;
        }
        if kind == 5 {
            let mut out = 0f32;
            CFNumberGetValue(value, kind, (&mut out as *mut f32).cast()).then_some(out as f64)
        } else {
            let mut out = 0i32;
            CFNumberGetValue(value, kind, (&mut out as *mut i32).cast()).then_some(out as f64)
        }
    }
}

fn covers_monitor(x: f64, y: f64, w: f64, h: f64, monitor: (i32, i32, i32, i32)) -> bool {
    let (mx, my, mw, mh) = (monitor.0 as f64, monitor.1 as f64, monitor.2 as f64, monitor.3 as f64);
    x <= mx + 1.0 && y <= my + 1.0 && x + w >= mx + mw - 1.0 && y + h >= my + mh - 1.0
}

pub(crate) fn fullscreen_covering(monitor: (i32, i32, i32, i32)) -> bool {
    let list = unsafe { CGWindowListCopyWindowInfo(1 | 16, 0) };
    if list.is_null() {
        return false;
    }
    let own_pid = std::process::id() as i32;
    let count = unsafe { CFArrayGetCount(list) };
    let mut covered = false;
    for i in 0..count {
        let dict = unsafe { CFArrayGetValueAtIndex(list, i) };
        if dict.is_null() {
            continue;
        }
        let layer = unsafe { window_number(dict, kCGWindowLayer, 3) };
        if layer != Some(0.0) {
            continue;
        }
        if unsafe { window_number(dict, kCGWindowOwnerPID, 3) } == Some(own_pid as f64) {
            continue;
        }
        if unsafe { window_number(dict, kCGWindowAlpha, 5) }.is_some_and(|alpha| alpha <= 0.01) {
            continue;
        }
        let bounds = unsafe { CFDictionaryGetValue(dict, kCGWindowBounds) };
        if bounds.is_null() {
            continue;
        }
        let mut rect = CGRect::default();
        if unsafe { CGRectMakeWithDictionaryRepresentation(bounds, &mut rect) } && covers_monitor(rect.origin.x, rect.origin.y, rect.size.width, rect.size.height, monitor) {
            covered = true;
            break;
        }
    }
    unsafe { CFRelease(list) };
    covered
}

pub(crate) fn post_shortcut(key: u16, flags: u64) -> bool {
    if unsafe { AXIsProcessTrusted() } == 0 {
        return false;
    }
    let down = unsafe { CGEventCreateKeyboardEvent(std::ptr::null(), key, true) };
    let up = unsafe { CGEventCreateKeyboardEvent(std::ptr::null(), key, false) };
    if down.is_null() || up.is_null() {
        if !down.is_null() {
            unsafe { CFRelease(down.cast()) };
        }
        if !up.is_null() {
            unsafe { CFRelease(up.cast()) };
        }
        return false;
    }
    for event in [down, up] {
        unsafe {
            CGEventSetFlags(event, flags);
            CGEventPost(0, event);
            CFRelease(event.cast());
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn covers_monitor_accepts_full_bounds_and_rejects_partial_windows() {
        assert!(covers_monitor(0.0, 0.0, 1440.0, 900.0, (0, 0, 1440, 900)));
        assert!(covers_monitor(-10.0, -1.0, 1460.0, 902.0, (0, 0, 1440, 900)));
        assert!(!covers_monitor(0.0, 25.0, 1440.0, 875.0, (0, 0, 1440, 900)));
        assert!(!covers_monitor(0.0, 0.0, 720.0, 900.0, (0, 0, 1440, 900)));
    }
}
