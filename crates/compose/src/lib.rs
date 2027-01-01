//! The drawing side of the shell. Containers live in the system compositor, which animates
//! them on its own; what is inside them is painted with Direct2D only when it changes.
#[cfg(windows)]
pub mod effect;
#[cfg(windows)]
pub mod gfx;
#[cfg(not(windows))]
#[path = "soft/gfx.rs"]
pub mod gfx;
#[cfg(windows)]
pub mod glass;
#[cfg(not(windows))]
#[path = "soft/glass.rs"]
pub mod glass;
#[cfg(windows)]
pub mod painter;
#[cfg(not(windows))]
#[path = "soft/painter.rs"]
pub mod painter;
#[cfg(windows)]
pub mod parts;
#[cfg(windows)]
pub mod play;
pub mod reading;
#[cfg(windows)]
pub mod thumbs;
#[cfg(not(windows))]
#[path = "soft/thumbs.rs"]
pub mod thumbs;

pub use gfx::{Gfx, Layer};
pub use glass::{Backdrop, Glass, GlassStyle, Shape};
pub use painter::{Align, Bitmap, Painter, TextStyle};
pub use thumbs::Thumbs;
