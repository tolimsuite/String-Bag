use crate::gfx::{Gfx, Result};
use smooth_motion::Spring;
use smooth_shapes::color::Palette;
use smooth_shapes::{rect, Rect};
use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

#[derive(Clone)]
pub enum Backdrop {
    Live,
    Wallpaper,
    Solid,
}

pub struct GlassStyle {
    pub backdrop: Backdrop,
}

impl GlassStyle {
    pub fn new(_gfx: &Rc<Gfx>, backdrop: Backdrop, _scale: f32, _shadow: (f32, f32), _way: (f32, f32)) -> Result<GlassStyle> {
        Ok(GlassStyle { backdrop })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub rect: Rect,
    pub radius: f32,
}

pub struct Glass {
    shape: Cell<Shape>,
    anchor: Cell<(f32, f32)>,
    visible: Cell<bool>,
}

impl Glass {
    pub fn new(_gfx: &Rc<Gfx>, overlay: (f32, f32)) -> Result<Glass> {
        Ok(Glass { shape: Cell::new(Shape { rect: rect(0.0, 0.0, overlay.0, overlay.1), radius: 0.0 }), anchor: Cell::new((0.0, 0.0)), visible: Cell::new(false) })
    }

    pub fn style(&self, _style: &GlassStyle, _palette: &Palette) -> Result<()> {
        Ok(())
    }

    pub fn resize_overlay(&self, w: f32, h: f32) -> Result<()> {
        let mut shape = self.shape.get();
        shape.rect = rect(0.0, 0.0, w, h);
        self.shape.set(shape);
        Ok(())
    }

    pub fn set_anchor(&self, ax: f32, ay: f32) -> Result<()> {
        self.anchor.set((ax, ay));
        Ok(())
    }

    pub fn move_to(&self, shape: Shape, _spring: Option<Spring>) -> Result<()> {
        self.shape.set(shape);
        Ok(())
    }

    pub fn settle(&self) -> Result<()> {
        Ok(())
    }

    pub fn shape(&self, _now: Instant) -> Shape {
        self.shape.get()
    }

    pub fn target(&self) -> Shape {
        self.shape.get()
    }

    pub fn left(&self, _now: Instant) -> Duration {
        Duration::ZERO
    }

    pub fn settled(&self, _now: Instant) -> bool {
        true
    }

    pub fn visible(&self) -> bool {
        self.visible.get()
    }

    pub fn show(&self) -> Result<()> {
        self.visible.set(true);
        Ok(())
    }

    pub fn hide(&self) -> Result<()> {
        self.visible.set(false);
        Ok(())
    }

    pub fn freshen(&self) -> Result<()> {
        Ok(())
    }

    pub fn bare(&self, _on: bool, _time: Duration) -> Result<()> {
        Ok(())
    }

    pub fn flat(&self) -> Result<()> {
        Ok(())
    }

    pub fn press(&self, _down: bool, _on: Option<Spring>) -> Result<()> {
        Ok(())
    }

    pub fn lift(&self, _by: (f32, f32), _on: Option<Spring>) -> Result<()> {
        Ok(())
    }

    pub fn anchor(&self) -> (f32, f32) {
        self.anchor.get()
    }

    pub fn pop_in(&self, _from: (f32, f32), _time: Duration) -> Result<()> {
        Ok(())
    }

    pub fn pop_out(&self, _time: Duration) -> Result<()> {
        Ok(())
    }

    pub fn fade_in(&self, _time: Duration) -> Result<()> {
        Ok(())
    }

    pub fn fade_out(&self, _time: Duration) -> Result<()> {
        Ok(())
    }

    pub fn leaving(&self) -> bool {
        false
    }

    pub fn tick(&self, _now: Instant) -> Result<Option<Instant>> {
        Ok(None)
    }
}

pub fn fade<T>(_target: &T, _from: Option<f32>, _to: f32, _time: Duration, _delay: Duration) -> Result<()> {
    Ok(())
}

pub fn fade_late<T>(_target: &T, _to: f32, _time: Duration, _delay: Duration) -> Result<()> {
    Ok(())
}

pub fn zoom<T>(_target: &T, _from: Option<f32>, _to: f32, _time: Duration) -> Result<()> {
    Ok(())
}

pub fn put<T>(_target: &T, _name: &str, _value: f32) -> Result<()> {
    Ok(())
}

pub fn go<T>(_target: &T, _name: &str, _from: Option<f32>, _to: f32, _spring: Option<Spring>, _after: Duration) -> Result<()> {
    Ok(())
}

pub fn go_at<T>(_target: &T, _name: &str, _from: Option<f32>, _to: f32, _spring: Option<Spring>, _after: Duration, _speed: Option<f32>) -> Result<()> {
    Ok(())
}

pub fn scale<T>(_target: &T, _from: Option<f32>, _to: f32, _spring: Option<Spring>, _after: Duration) -> Result<()> {
    Ok(())
}
