use std::num::NonZeroU32;
use std::sync::Arc;
use winit::window::Window;

pub struct Presenter {
    context: softbuffer::Context<Arc<Window>>,
    surface: softbuffer::Surface<Arc<Window>, Arc<Window>>,
    size: Option<(u32, u32)>,
}

fn pack_bgra(px: &[u8]) -> u32 {
    ((px[3] as u32) << 24) | ((px[2] as u32) << 16) | ((px[1] as u32) << 8) | px[0] as u32
}

impl Presenter {
    pub fn new(window: &Arc<Window>) -> Result<Self, String> {
        let context = softbuffer::Context::new(window.clone()).map_err(|e| e.to_string())?;
        let surface = softbuffer::Surface::new(&context, window.clone()).map_err(|e| e.to_string())?;
        Ok(Self { context, surface, size: None })
    }

    pub fn set_interactive_rects(&self, _rects: Vec<[f32; 4]>) {}

    pub fn present(&mut self, pixels: &[u8], width: u32, height: u32, _scale: f32) -> Result<(), String> {
        let _ = &self.context;
        let (Some(w), Some(h)) = (NonZeroU32::new(width), NonZeroU32::new(height)) else {
            return Err("a scene needs a positive size".into());
        };
        if self.size != Some((width, height)) {
            self.surface.resize(w, h).map_err(|e| e.to_string())?;
            self.size = Some((width, height));
        }
        let mut buffer = self.surface.buffer_mut().map_err(|e| e.to_string())?;
        for (dst, px) in buffer.iter_mut().zip(pixels.as_chunks::<4>().0) {
            *dst = pack_bgra(px);
        }
        buffer.present().map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pack_bgra_keeps_premultiplied_alpha_in_the_high_byte() {
        assert_eq!(pack_bgra(&[0x10, 0x20, 0x30, 0x80]), 0x8030_2010);
        assert_eq!(pack_bgra(&[0, 0, 0, 0]), 0);
        assert_eq!(pack_bgra(&[0xff, 0xff, 0xff, 0xff]), 0xffff_ffff);
    }
}
