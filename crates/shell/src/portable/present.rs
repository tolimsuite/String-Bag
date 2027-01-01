use std::sync::Arc;
use winit::window::Window;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
mod macos_input;
#[cfg(target_os = "macos")]
pub use macos::Presenter;

#[cfg(target_os = "macos")]
pub fn take_outside_clicks() -> Vec<(f32, f32, bool)> {
    macos_input::take_outside_clicks()
}

#[cfg(not(target_os = "macos"))]
pub fn take_outside_clicks() -> Vec<(f32, f32, bool)> {
    Vec::new()
}

#[cfg(not(target_os = "macos"))]
mod soft;
#[cfg(not(target_os = "macos"))]
pub use soft::Presenter;

pub fn create(window: &Arc<Window>) -> Result<Presenter, String> {
    Presenter::new(window)
}
