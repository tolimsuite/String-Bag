use std::sync::Arc;

use image::DynamicImage;
use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;

use crate::clock::now_rfc3339;
use crate::error::EndpointError;

pub(crate) const MAX_SCREENSHOT_BYTES: usize = 2_097_152;
const FRAME_MAX_WIDTH: u32 = 1280;
const FRAME_JPEG_QUALITY: u8 = 65;
const RETRY_WIDTH_FACTOR_NUMERATOR: u32 = 3;
const RETRY_WIDTH_FACTOR_DENOMINATOR: u32 = 4;
const RETRY_QUALITY_REDUCTION: u8 = 20;
const MIN_RETRY_QUALITY: u8 = 25;
const MIN_RETRY_WIDTH: u32 = 320;

pub(crate) type CaptureFn = Arc<dyn Fn() -> Result<CapturedFrame, EndpointError> + Send + Sync>;

#[derive(Debug, Clone)]
pub(crate) struct CapturedFrame {
    pub width: u32,
    pub height: u32,
    pub bytes: Vec<u8>,
    pub visual_hash: String,
    pub mime_type: String,
    pub captured_at: String,
}

#[cfg(target_os = "macos")]
fn macos_screen_capture_allowed() -> bool {
    #[link(name = "CoreGraphics", kind = "framework")]
    unsafe extern "C" {
        fn CGPreflightScreenCaptureAccess() -> bool;
    }
    // SAFETY: CoreGraphics preflight takes no pointers and has no thread affinity constraints.
    unsafe { CGPreflightScreenCaptureAccess() }
}

pub(crate) fn default_capture() -> Result<CapturedFrame, EndpointError> {
    #[cfg(target_os = "macos")]
    if !macos_screen_capture_allowed() {
        return Err(EndpointError::Capture(
            "screen recording permission is missing".to_string(),
        ));
    }
    let monitors = xcap::Monitor::all()
        .map_err(|error| EndpointError::Capture(format!("list monitors: {error}")))?;
    let monitor = monitors
        .iter()
        .find(|monitor| monitor.is_primary().unwrap_or(false))
        .or_else(|| monitors.first())
        .ok_or_else(|| EndpointError::Capture("no monitors available".to_string()))?;
    let rgba = monitor
        .capture_image()
        .map_err(|error| EndpointError::Capture(format!("capture monitor: {error}")))?;
    let image = DynamicImage::ImageRgba8(rgba);
    encode_frame(&image)
}

pub(crate) fn encode_frame(image: &DynamicImage) -> Result<CapturedFrame, EndpointError> {
    encode_frame_with_limits(
        image,
        FRAME_MAX_WIDTH,
        FRAME_JPEG_QUALITY,
        MAX_SCREENSHOT_BYTES,
    )
}

pub(crate) fn encode_frame_with_limits(
    image: &DynamicImage,
    max_width: u32,
    quality: u8,
    max_bytes: usize,
) -> Result<CapturedFrame, EndpointError> {
    let source_width = image.width().max(1);
    let source_height = image.height().max(1);
    let hash_value = visual_hash_u64(image);
    let mut target_width = max_width.max(1);
    let mut target_quality = quality;

    for attempt in 0..2 {
        let width = target_width.min(source_width).max(1);
        let height = scaled_height(source_height, width, source_width);
        let bytes = encode_jpeg(image, width, height, target_quality)?;
        if bytes.len() <= max_bytes {
            return Ok(CapturedFrame {
                width,
                height,
                bytes,
                visual_hash: format!("{hash_value:016x}"),
                mime_type: "image/jpeg".to_string(),
                captured_at: now_rfc3339(),
            });
        }
        if attempt == 0 {
            target_width = (target_width * RETRY_WIDTH_FACTOR_NUMERATOR
                / RETRY_WIDTH_FACTOR_DENOMINATOR)
                .max(MIN_RETRY_WIDTH.min(source_width));
            target_quality = target_quality
                .saturating_sub(RETRY_QUALITY_REDUCTION)
                .max(MIN_RETRY_QUALITY);
        }
    }
    Err(EndpointError::Capture(format!(
        "encoded frame exceeds {max_bytes} bytes"
    )))
}

fn scaled_height(source_height: u32, target_width: u32, source_width: u32) -> u32 {
    if target_width >= source_width {
        source_height
    } else {
        ((u64::from(source_height) * u64::from(target_width)) / u64::from(source_width)).max(1)
            as u32
    }
}

fn encode_jpeg(
    image: &DynamicImage,
    width: u32,
    height: u32,
    quality: u8,
) -> Result<Vec<u8>, EndpointError> {
    let mut bytes = Vec::new();
    {
        let mut encoder = JpegEncoder::new_with_quality(&mut bytes, quality);
        let result = if width == image.width() && height == image.height() {
            encoder.encode_image(image)
        } else {
            let resized = image.resize(width, height, FilterType::Triangle);
            encoder.encode_image(&resized)
        };
        result.map_err(|error| EndpointError::Capture(format!("encode JPEG: {error}")))?;
    }
    Ok(bytes)
}

#[cfg(test)]
pub(crate) fn visual_hash(image: &DynamicImage) -> String {
    format!("{:016x}", visual_hash_u64(image))
}

pub(crate) fn visual_hash_u64(image: &DynamicImage) -> u64 {
    let gray = image.resize_exact(9, 8, FilterType::Triangle).to_luma8();
    let mut hash = 0_u64;
    for y in 0..8 {
        for x in 0..8 {
            hash <<= 1;
            if gray.get_pixel(x, y)[0] > gray.get_pixel(x + 1, y)[0] {
                hash |= 1;
            }
        }
    }
    hash
}

#[cfg(test)]
pub(crate) fn hamming_distance(left: u64, right: u64) -> u32 {
    (left ^ right).count_ones()
}

#[cfg(test)]
pub(crate) fn hamming_distance_hex(left: &str, right: &str) -> Option<u32> {
    let left = u64::from_str_radix(left, 16).ok()?;
    let right = u64::from_str_radix(right, 16).ok()?;
    Some(hamming_distance(left, right))
}

#[cfg(test)]
mod tests {
    use image::{DynamicImage, Rgba, RgbaImage};

    use super::*;

    fn gradient_image(width: u32, height: u32) -> DynamicImage {
        let image = RgbaImage::from_fn(width, height, |x, y| {
            let value = ((x * 255 / width.max(1)) + (y * 255 / height.max(1))) % 256;
            Rgba([
                value as u8,
                (255 - value) as u8,
                ((value / 2) + 64) as u8,
                255,
            ])
        });
        DynamicImage::ImageRgba8(image)
    }

    #[test]
    fn dhash_is_stable_and_detects_visual_change() {
        let base = gradient_image(64, 48);
        let hash = visual_hash(&base);
        assert_eq!(hash.len(), 16);
        assert_eq!(visual_hash(&base), hash);

        let mut similar_pixels = base.to_rgba8();
        similar_pixels.put_pixel(0, 0, Rgba([0, 0, 0, 255]));
        let similar = DynamicImage::ImageRgba8(similar_pixels);
        let distance = hamming_distance_hex(&hash, &visual_hash(&similar)).unwrap();
        assert!(distance <= 2, "distance was {distance}");

        let inverted = DynamicImage::ImageRgba8(RgbaImage::from_fn(64, 48, |x, y| {
            let pixel = base.to_rgba8().get_pixel(x, y).0;
            Rgba([255 - pixel[0], 255 - pixel[1], 255 - pixel[2], 255])
        }));
        let changed = hamming_distance_hex(&hash, &visual_hash(&inverted)).unwrap();
        assert!(changed > 2, "distance was {changed}");
    }

    #[test]
    fn encode_frame_scales_width_and_enforces_payload_budget() {
        let image = gradient_image(2000, 1000);
        let frame = encode_frame(&image).unwrap();
        assert_eq!(frame.width, 1280);
        assert_eq!(frame.height, 640);
        assert_eq!(frame.mime_type, "image/jpeg");
        assert_eq!(frame.bytes.first().copied(), Some(0xFF));
        assert_eq!(frame.bytes.get(1).copied(), Some(0xD8));
        assert!(frame.bytes.len() <= MAX_SCREENSHOT_BYTES);
        assert_eq!(frame.visual_hash.len(), 16);
        assert!(frame.captured_at.ends_with('Z'));

        let rejected = encode_frame_with_limits(&image, 1280, 65, 32);
        assert!(matches!(rejected, Err(EndpointError::Capture(_))));
    }
}
