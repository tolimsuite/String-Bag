use crate::Post;
use smooth_core::toast::{Click, Face};
use std::sync::mpsc::{channel, Sender};

#[derive(Clone, Debug, PartialEq)]
pub struct Note {
    pub id: u32,
    pub app: String,
    pub aumid: String,
    pub title: String,
    pub body: String,
    pub at: i64,
    pub face: Option<Face>,
    pub click: Option<Click>,
    pub source: Option<String>,
    pub tray: Option<crate::tray::Icon>,
    pub asks: bool,
}

impl Note {
    pub fn whole_sender(&self) -> String {
        self.source.as_ref().map_or_else(|| self.app.clone(), |s| format!("{} · {s}", self.app))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Denied,
    All(Vec<Note>, Vec<u32>),
}

#[derive(Clone, Copy, Debug)]
pub enum Cmd {
    Look,
    Remove(u32),
    Clear,
    Stop,
}

pub fn clicked(_aumid: &str, _click: &Click) -> bool {
    false
}

pub fn start(post: Post<Event>) -> Sender<Cmd> {
    let (tx, rx) = channel();
    post(Event::All(Vec::new(), Vec::new()));
    crate::util::thread("notifications", move || {
        while let Ok(cmd) = rx.recv() {
            match cmd {
                Cmd::Stop => break,
                Cmd::Look => post(Event::All(Vec::new(), Vec::new())),
                Cmd::Remove(_) | Cmd::Clear => {}
            }
        }
    });
    tx
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notification_center_is_reported_empty_without_access() {
        let (tx, rx) = std::sync::mpsc::channel();
        let sender = start(std::sync::Arc::new(move |event: Event| {
            let _ = tx.send(event);
        }));
        assert_eq!(rx.try_recv(), Ok(Event::All(Vec::new(), Vec::new())));
        assert!(!clicked("app", &Click::Named("action".into())));
        let _ = sender.send(Cmd::Stop);
    }

    #[test]
    fn note_source_names_are_stable() {
        let mut note = Note { id: 1, app: "App".into(), aumid: String::new(), title: String::new(), body: String::new(), at: 0, face: None, click: None, source: None, tray: None, asks: false };
        assert_eq!(note.whole_sender(), "App");
        note.source = Some("Chat".into());
        assert_eq!(note.whole_sender(), "App · Chat");
    }
}
