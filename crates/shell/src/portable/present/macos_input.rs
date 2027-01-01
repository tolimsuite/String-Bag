use objc2::msg_send;
use objc2::runtime::{AnyObject, Bool};
use objc2_core_foundation::CGPoint;
use std::collections::HashMap;
use std::ffi::c_void;
use std::ptr;
use std::sync::{Mutex, Once, OnceLock};

struct WinRegion {
    ns_window: usize,
    rects: Vec<[f32; 4]>,
    ignores: bool,
}

static WINDOWS: OnceLock<Mutex<HashMap<usize, WinRegion>>> = OnceLock::new();
static CLICKS: OnceLock<Mutex<Vec<(f32, f32, bool)>>> = OnceLock::new();
static PRIMARY_HEIGHT: OnceLock<f64> = OnceLock::new();
static TIMER_REF: OnceLock<usize> = OnceLock::new();

#[repr(C)]
struct BlockDescriptor {
    reserved: usize,
    size: usize,
}

#[repr(C)]
struct GlobalBlock {
    isa: *const c_void,
    flags: i32,
    reserved: i32,
    invoke: *const c_void,
    descriptor: *const BlockDescriptor,
}

type CFRunLoopRef = *mut c_void;
type CFRunLoopTimerRef = *mut c_void;

#[allow(non_camel_case_types)]
type CFTimeInterval = f64;

unsafe extern "C" {
    static _NSConcreteGlobalBlock: c_void;
    static kCFRunLoopCommonModes: *const c_void;
    fn CFRunLoopGetMain() -> CFRunLoopRef;
    fn CFRunLoopTimerCreate(
        allocator: *const c_void,
        fire_date: f64,
        interval: CFTimeInterval,
        flags: u32,
        order: i32,
        callout: unsafe extern "C" fn(CFRunLoopTimerRef, *mut c_void),
        context: *mut c_void,
    ) -> CFRunLoopTimerRef;
    fn CFRunLoopAddTimer(rl: CFRunLoopRef, timer: CFRunLoopTimerRef, mode: *const c_void);
    fn CFAbsoluteTimeGetCurrent() -> f64;
}

fn windows_map() -> &'static Mutex<HashMap<usize, WinRegion>> {
    WINDOWS.get_or_init(|| Mutex::new(HashMap::new()))
}

fn clicks_queue() -> &'static Mutex<Vec<(f32, f32, bool)>> {
    CLICKS.get_or_init(|| Mutex::new(Vec::new()))
}

fn point_in_rects(x: f32, y: f32, rects: &[[f32; 4]]) -> bool {
    rects.iter().any(|r| x >= r[0] && x < r[0] + r[2] && y >= r[1] && y < r[1] + r[3])
}

fn update_mouse_regions() {
    let loc: CGPoint = unsafe { msg_send![objc2::class!(NSEvent), mouseLocation] };
    let Some(ph) = PRIMARY_HEIGHT.get() else { return };
    let (px, py) = (loc.x as f32, (*ph - loc.y) as f32);
    let buttons: usize = unsafe { msg_send![objc2::class!(NSEvent), pressedMouseButtons] };
    if buttons != 0 {
        return;
    }
    let changes: Vec<(usize, bool)> = {
        let guard = windows_map().lock().unwrap_or_else(|e| e.into_inner());
        guard
            .values()
            .filter_map(|w| {
                let inside = point_in_rects(px, py, &w.rects);
                let ignore = !inside;
                (ignore != w.ignores).then_some((w.ns_window, ignore))
            })
            .collect()
    };
    if changes.is_empty() {
        return;
    }
    // SAFETY: all NSWindow handles in WINDOWS belong to live windows on the main thread, and timer runs on main.
    unsafe {
        for (ns_win, ignore) in &changes {
            if let Some(win_obj) = (*ns_win as *const AnyObject).as_ref() {
                let b = if *ignore { Bool::YES } else { Bool::NO };
                let _: () = msg_send![win_obj, setIgnoresMouseEvents: b];
            }
        }
    }
    let mut guard = windows_map().lock().unwrap_or_else(|e| e.into_inner());
    for w in guard.values_mut() {
        for (ns_win, ignore) in &changes {
            if w.ns_window == *ns_win {
                w.ignores = *ignore;
            }
        }
    }
}

unsafe extern "C" fn timer_callback(_timer: CFRunLoopTimerRef, _info: *mut c_void) {
    let _ = std::panic::catch_unwind(update_mouse_regions);
}

unsafe extern "C-unwind" fn outside_click_invoke(_block: *const GlobalBlock, event: *mut AnyObject) -> *mut AnyObject {
    if event.is_null() {
        return ptr::null_mut();
    }
    // SAFETY: event is an NSEvent supplied to the global monitor block on the main thread.
    let Some(ev) = (unsafe { event.as_ref() }) else {
        return ptr::null_mut();
    };
    let etype: usize = unsafe { msg_send![ev, type] };
    let right = etype == 3;
    let loc: CGPoint = unsafe { msg_send![objc2::class!(NSEvent), mouseLocation] };
    if let Some(ph) = PRIMARY_HEIGHT.get() {
        clicks_queue().lock().unwrap_or_else(|e| e.into_inner()).push((loc.x as f32, (*ph - loc.y) as f32, right));
    }
    // Global monitor return value is ignored by AppKit; return null so no ownership is taken.
    ptr::null_mut()
}

static BLOCK_DESC: BlockDescriptor = BlockDescriptor { reserved: 0, size: std::mem::size_of::<GlobalBlock>() };

fn install_once() {
    static INSTALL: Once = Once::new();
    INSTALL.call_once(|| {
        // SAFETY: CoreFoundation timer and AppKit global monitor are installed on the main run loop once.
        unsafe {
            let screens: *mut AnyObject = msg_send![objc2::class!(NSScreen), screens];
            if !screens.is_null() {
                let first: *mut AnyObject = msg_send![screens, firstObject];
                if !first.is_null() {
                    let f: objc2_foundation::NSRect = msg_send![first, frame];
                    PRIMARY_HEIGHT.set(f.size.height).ok();
                }
            }
            let block = GlobalBlock { isa: ptr::addr_of!(_NSConcreteGlobalBlock), flags: 1 << 24, reserved: 0, invoke: outside_click_invoke as *const c_void, descriptor: &BLOCK_DESC };
            let mask: usize = (1 << 1) | (1 << 3);
            let _: *mut AnyObject = msg_send![objc2::class!(NSEvent), addGlobalMonitorForEventsMatchingMask: mask, handler: (&block as *const GlobalBlock).cast_mut().cast::<AnyObject>()];

            let now = CFAbsoluteTimeGetCurrent();
            let timer = CFRunLoopTimerCreate(ptr::null(), now + 0.02, 0.02, 0, 0, timer_callback, ptr::null_mut());
            if !timer.is_null() {
                let rl = CFRunLoopGetMain();
                if !rl.is_null() {
                    CFRunLoopAddTimer(rl, timer, kCFRunLoopCommonModes);
                    TIMER_REF.set(timer as usize).ok();
                }
            }
        }
    });
}

pub fn register_view(view_ptr: usize, ns_window_ptr: usize) {
    install_once();
    if view_ptr == 0 || ns_window_ptr == 0 {
        return;
    }
    windows_map().lock().unwrap_or_else(|e| e.into_inner()).insert(view_ptr, WinRegion { ns_window: ns_window_ptr, rects: Vec::new(), ignores: false });
}

pub fn unregister_view(view_ptr: usize) {
    windows_map().lock().unwrap_or_else(|e| e.into_inner()).remove(&view_ptr);
}

pub fn take_outside_clicks() -> Vec<(f32, f32, bool)> {
    std::mem::take(&mut *clicks_queue().lock().unwrap_or_else(|e| e.into_inner()))
}

pub fn set_interactive_rects(view_ptr: usize, rects: Vec<[f32; 4]>) {
    if let Some(w) = windows_map().lock().unwrap_or_else(|e| e.into_inner()).get_mut(&view_ptr) {
        w.rects = rects;
    }
    update_mouse_regions();
}

#[cfg(test)]
mod tests {
    use super::point_in_rects;

    #[test]
    fn hit_regions_include_interior_and_exclude_exterior_points() {
        let rects = [[10.0, 20.0, 100.0, 40.0]];
        assert!(point_in_rects(10.0, 20.0, &rects));
        assert!(point_in_rects(109.9, 59.9, &rects));
        assert!(!point_in_rects(110.0, 30.0, &rects));
        assert!(!point_in_rects(50.0, 60.0, &rects));
    }
}
