use crate::Post;
use std::sync::Mutex;

static POST: Mutex<Option<Post<u8>>> = Mutex::new(None);

pub fn restore() {}

pub fn wake() {}

pub fn replace(on: bool, post: impl FnOnce() -> Post<u8>) {
    if on {
        if let Ok(mut slot) = POST.lock() {
            *slot = Some(post());
        }
    } else {
        stop();
    }
}

pub fn stop() {
    if let Ok(mut slot) = POST.lock() {
        *slot = None;
    }
}

pub fn told(level: u8, changed: bool) {
    if !changed {
        return;
    }
    if let Ok(slot) = POST.lock() {
        if let Some(post) = slot.as_ref() {
            post(level);
        }
    }
}

pub fn volume_ends(_yes: bool) {}
