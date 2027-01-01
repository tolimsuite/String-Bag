use crate::notify::Cmd;
use crate::Post;
use std::collections::HashMap;
use std::sync::mpsc::{channel, Sender};

pub type Numbers = HashMap<String, String>;

pub fn start(post: Post<Numbers>) -> Sender<Cmd> {
    let (tx, rx) = channel();
    post(Numbers::new());
    crate::util::thread("badges", move || {
        while let Ok(cmd) = rx.recv() {
            match cmd {
                Cmd::Stop => break,
                Cmd::Look => post(Numbers::new()),
                Cmd::Remove(_) | Cmd::Clear => {}
            }
        }
    });
    tx
}
