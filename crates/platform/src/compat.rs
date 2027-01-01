//! Windows capabilities of the build this process runs on.
pub use smooth_core::compat::{Capabilities, INPUT_PANE_BUILD, MINIMUM_BUILD, SESSION_API_BUILD, WIN11_BUILD};

pub fn current() -> Capabilities {
    Capabilities::for_build(crate::util::build())
}

pub fn supported() -> bool {
    current().supported()
}
