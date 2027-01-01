use crate::painter::{Painter, Shared};
use std::cell::{Cell, RefCell};
use std::fmt;
use std::rc::Rc;
use tiny_skia::Pixmap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    message: &'static str,
}

impl Error {
    pub(crate) const fn new(message: &'static str) -> Self {
        Self { message }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.message)
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

pub(crate) struct Surface {
    pub(crate) pixmap: Pixmap,
}

pub struct Gfx {
    pub shared: Rc<Shared>,
    generation: Cell<u64>,
}

impl Gfx {
    pub fn new() -> Result<Rc<Gfx>> {
        Ok(Rc::new(Gfx { shared: Rc::new(Shared::new()?), generation: Cell::new(1) }))
    }

    pub fn fonts() -> Result<Shared> {
        Shared::new()
    }

    pub fn generation(&self) -> u64 {
        self.generation.get()
    }

    pub fn recover(&self) -> bool {
        false
    }

    pub fn trim(&self) {}

    pub fn layer(self: &Rc<Self>) -> Result<Layer> {
        Ok(Layer { gfx: self.clone(), pixels: RefCell::new(Vec::new()), size: Cell::new((0, 0)), painted: Cell::new(0) })
    }

    fn render(&self, w: u32, h: u32, scale: f32, draw: impl FnOnce(&mut Painter)) -> Result<Pixmap> {
        if w == 0 || h == 0 {
            return Err(Error::new("an offscreen surface needs a positive size"));
        }
        if !scale.is_finite() || scale <= 0.0 {
            return Err(Error::new("an offscreen scale must be finite and positive"));
        }
        let Some(pixmap) = Pixmap::new(w, h) else {
            return Err(Error::new("the offscreen surface is too large"));
        };
        let surface = Rc::new(RefCell::new(Surface { pixmap }));
        let mut painter = Painter::new(Rc::clone(&surface), self, (0.0, 0.0), scale, (w as f32 / scale, h as f32 / scale));
        draw(&mut painter);
        drop(painter);
        match Rc::try_unwrap(surface) {
            Ok(cell) => Ok(cell.into_inner().pixmap),
            Err(_) => Err(Error::new("a painter outlived its offscreen surface")),
        }
    }

    /// Paint into memory. Pixels are premultiplied BGRA, like the Windows surface.
    pub fn offscreen(&self, w: u32, h: u32, scale: f32, draw: impl FnOnce(&mut Painter)) -> Result<Vec<u8>> {
        let pixmap = self.render(w, h, scale, draw)?;
        let data = pixmap.data();
        let mut out = vec![0u8; data.len()];
        for (dst, src) in out.as_chunks_mut::<4>().0.iter_mut().zip(data.as_chunks::<4>().0.iter()) {
            dst[0] = src[2];
            dst[1] = src[1];
            dst[2] = src[0];
            dst[3] = src[3];
        }
        Ok(out)
    }

    /// The same painting as premultiplied RGBA.
    pub fn offscreen_rgba(&self, w: u32, h: u32, scale: f32, draw: impl FnOnce(&mut Painter)) -> Result<Vec<u8>> {
        let pixmap = self.render(w, h, scale, draw)?;
        Ok(pixmap.data().to_vec())
    }
}

pub struct Layer {
    gfx: Rc<Gfx>,
    pixels: RefCell<Vec<u8>>,
    size: Cell<(u32, u32)>,
    painted: Cell<u64>,
}

impl Layer {
    pub fn paint(&self, w: f32, h: f32, scale: f32, draw: impl FnOnce(&mut Painter)) -> Result<()> {
        let px = ((w * scale).ceil().max(1.0) as u32, (h * scale).ceil().max(1.0) as u32);
        let pixels = self.gfx.offscreen(px.0, px.1, scale, draw)?;
        *self.pixels.borrow_mut() = pixels;
        self.size.set(px);
        self.painted.set(self.gfx.generation());
        Ok(())
    }

    pub fn stretch(&self) -> Result<()> {
        Ok(())
    }

    pub fn stale(&self) -> bool {
        self.painted.get() != self.gfx.generation()
    }

    pub fn pixels(&self) -> Vec<u8> {
        self.pixels.borrow().clone()
    }

    pub fn size(&self) -> (u32, u32) {
        self.size.get()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_shapes::color::rgb;
    use smooth_shapes::{rect, Rect};

    fn solid_red(p: &mut Painter, area: Rect) {
        p.fill(area, 0.0, rgb(0xff0000));
    }

    #[test]
    fn offscreen_reports_its_size_and_premultiplied_bgra_pixels() {
        let gfx = Gfx::new().unwrap();
        let out = gfx.offscreen(4, 3, 1.0, |p| solid_red(p, rect(0.0, 0.0, 4.0, 3.0))).unwrap();
        assert_eq!(out.len(), 4 * 3 * 4);
        assert_eq!(&out[..4], &[0, 0, 255, 255]);
        let rgba = gfx.offscreen_rgba(4, 3, 1.0, |p| solid_red(p, rect(0.0, 0.0, 4.0, 3.0))).unwrap();
        assert_eq!(&rgba[..4], &[255, 0, 0, 255]);
    }

    #[test]
    fn offscreen_swaps_premultiplied_channels_without_changing_pixels() {
        let gfx = Gfx::new().unwrap();
        let paint = |p: &mut Painter| p.fill(p.area(), 0.0, rgb(0x3366cc).alpha(0.5));
        let bgra = gfx.offscreen(3, 2, 1.0, paint).unwrap();
        let rgba = gfx.offscreen_rgba(3, 2, 1.0, paint).unwrap();
        assert_eq!(bgra.len(), 3 * 2 * 4);
        assert_eq!(rgba.len(), bgra.len());
        for (b, r) in bgra.as_chunks::<4>().0.iter().zip(rgba.as_chunks::<4>().0.iter()) {
            assert_eq!([b[2], b[1], b[0], b[3]], *r);
        }
        assert!(bgra[3] > 0 && bgra[3] < 255);
    }

    #[test]
    fn offscreen_rejects_an_empty_surface() {
        let gfx = Gfx::new().unwrap();
        let err = gfx.offscreen(0, 4, 1.0, |_| {}).unwrap_err();
        assert_eq!(err.to_string(), "an offscreen surface needs a positive size");
    }

    #[test]
    fn a_layer_keeps_the_painted_pixels_at_its_rounded_pixel_size() {
        let gfx = Gfx::new().unwrap();
        let layer = gfx.layer().unwrap();
        layer.paint(10.0, 5.0, 2.0, |p| solid_red(p, p.area())).unwrap();
        assert_eq!(layer.size(), (20, 10));
        assert_eq!(layer.pixels().len(), 20 * 10 * 4);
        assert!(!layer.stale());
    }
}
