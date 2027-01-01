use objc2::msg_send;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Bool};
use objc2_core_foundation::{CFRetained, CGPoint};
use objc2_core_graphics::{CGBitmapInfo, CGColorRenderingIntent, CGColorSpace, CGDataProvider, CGImage, CGImageAlphaInfo, CGImageByteOrderInfo, CGImageComponentInfo, CGImagePixelFormatInfo};
use objc2_quartz_core::{kCAGravityTopLeft, CALayer, CATransaction};
use std::ffi::c_void;
use std::ptr::{self, slice_from_raw_parts_mut, NonNull};
use std::sync::Arc;
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::Window;

pub struct Presenter {
    layer: Retained<CALayer>,
    root: Retained<CALayer>,
    color_space: CFRetained<CGColorSpace>,
    view_ptr: usize,
}

unsafe extern "C-unwind" fn release(_info: *mut c_void, data: NonNull<c_void>, size: usize) {
    let data = data.cast::<u8>();
    let slice = slice_from_raw_parts_mut(data.as_ptr(), size);
    // SAFETY: the pointer and length are exactly the boxed slice handed to CGDataProvider.
    drop(unsafe { Box::from_raw(slice) });
}

impl Presenter {
    pub fn new(window: &Arc<Window>) -> Result<Self, String> {
        let handle = window.window_handle().map_err(|e| format!("window handle is not available: {e}"))?;
        let RawWindowHandle::AppKit(handle) = handle.as_raw() else {
            return Err("the window is not a macOS AppKit window".into());
        };
        // SAFETY: the raw handle points to the live NSView of this window.
        let view: &AnyObject = unsafe { handle.ns_view.cast().as_ref() };
        // SAFETY: setWantsLayer is a property setter on NSView.
        let _: () = unsafe { msg_send![view, setWantsLayer: Bool::YES] };
        // SAFETY: the view is layer backed after setWantsLayer.
        let root: Option<Retained<CALayer>> = unsafe { msg_send![view, layer] };
        let root = root.ok_or_else(|| "the window view has no backing layer".to_string())?;
        let ns_window: Option<Retained<AnyObject>> = unsafe { msg_send![view, window] };
        let ns_win_ptr = ns_window.as_ref().map_or(0usize, |w| &**w as *const AnyObject as usize);
        if let Some(ns_window) = ns_window {
            let window: &AnyObject = &ns_window;
            // SAFETY: 25 is NSStatusWindowLevel and the collection behavior bits keep the bar on every space.
            let _: () = unsafe { msg_send![window, setLevel: 25isize] };
            let behavior: usize = (1 << 0) | (1 << 4) | (1 << 6);
            // SAFETY: setCollectionBehavior takes an NSWindowCollectionBehavior bit mask.
            let _: () = unsafe { msg_send![window, setCollectionBehavior: behavior] };
            // SAFETY: hidesOnDeactivate is a BOOL property of NSWindow.
            let _: () = unsafe { msg_send![window, setHidesOnDeactivate: Bool::NO] };
            let _: () = unsafe { msg_send![window, setOpaque: Bool::NO] };
            // SAFETY: AppKit implements this private NSWindow setter for nonactivating overlay windows.
            let _: () = unsafe { msg_send![window, _setPreventsActivation: Bool::YES] };
            // SAFETY: NSColor is an AppKit class linked by winit; clearColor returns an autoreleased color.
            let clear: Option<Retained<AnyObject>> = unsafe { msg_send![objc2::class!(NSColor), clearColor] };
            if let Some(clear) = clear {
                let _: () = unsafe { msg_send![window, setBackgroundColor: &*clear] };
            }
        }
        super::macos_input::register_view(view as *const AnyObject as usize, ns_win_ptr);
        let layer = CALayer::new();
        layer.setAnchorPoint(CGPoint::new(0.0, 0.0));
        layer.setGeometryFlipped(true);
        root.addSublayer(&layer);
        // SAFETY: kCAGravityTopLeft is a constant string owned by QuartzCore.
        layer.setContentsGravity(unsafe { kCAGravityTopLeft });
        let color_space = CGColorSpace::new_device_rgb().ok_or_else(|| "no device RGB color space".to_string())?;
        Ok(Self { layer, root, color_space, view_ptr: view as *const AnyObject as usize })
    }

    pub fn set_interactive_rects(&self, rects: Vec<[f32; 4]>) {
        super::macos_input::set_interactive_rects(self.view_ptr, rects);
    }

    pub fn present(&mut self, pixels: &[u8], width: u32, height: u32, scale: f32) -> Result<(), String> {
        if width == 0 || height == 0 {
            return Err("a scene needs a positive size".into());
        }
        let Some(expected) = (width as usize).checked_mul(height as usize).and_then(|px| px.checked_mul(4)) else {
            return Err("the scene surface is too large".into());
        };
        if pixels.len() != expected {
            return Err(format!("scene buffer has {} bytes, expected {expected}", pixels.len()));
        }
        let boxed: Box<[u8]> = pixels.to_vec().into_boxed_slice();
        let len = boxed.len();
        let raw: *mut [u8] = Box::into_raw(boxed);
        // SAFETY: CGDataProvider copies this thin pointer and frees it through release.
        let data_ptr = raw.cast::<c_void>();
        // SAFETY: data_ptr stays valid until release is called by CGImage.
        let provider = unsafe { CGDataProvider::with_data(ptr::null_mut(), data_ptr, len, Some(release)) }.ok_or_else(|| "could not create an image data provider".to_string())?;
        let bitmap_info = CGBitmapInfo(CGImageAlphaInfo::PremultipliedFirst.0 | CGImageComponentInfo::Integer.0 | CGImageByteOrderInfo::Order32Little.0 | CGImagePixelFormatInfo::Packed.0);
        // SAFETY: the provider has width*height*4 bytes of premultiplied BGRA pixels and the color space is device RGB.
        let image = unsafe {
            CGImage::new(
                width as usize,
                height as usize,
                8,
                32,
                width as usize * 4,
                Some(&self.color_space),
                bitmap_info,
                Some(&provider),
                ptr::null(),
                false,
                CGColorRenderingIntent::RenderingIntentDefault,
            )
        }
        .ok_or_else(|| "could not create a CGImage for the scene".to_string())?;
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        self.layer.setContentsScale(scale as f64);
        self.layer.setFrame(self.root.bounds());
        // SAFETY: the layer retains the CGImage and the image owns its pixel provider until replaced.
        unsafe { self.layer.setContents(Some(image.as_ref())) };
        CATransaction::commit();
        Ok(())
    }
}

impl Drop for Presenter {
    fn drop(&mut self) {
        super::macos_input::unregister_view(self.view_ptr);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_frees_the_boxed_byte_slice_handed_to_the_provider() {
        let boxed: Box<[u8]> = vec![1, 2, 3, 4].into_boxed_slice();
        let len = boxed.len();
        let raw: *mut [u8] = Box::into_raw(boxed);
        let data = NonNull::new(raw.cast::<c_void>()).unwrap();
        // SAFETY: the pointer and length come from a Box<[u8]> and are released once.
        unsafe { release(ptr::null_mut(), data, len) };
    }
}
