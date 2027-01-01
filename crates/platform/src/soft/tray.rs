use crate::image::Pixels;
use crate::Post;
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Icon {
    pub hwnd: isize,
    pub uid: u32,
    guid: u128,
    pub pin_key: String,
    pub tip: String,
    pub image: Option<Arc<Pixels>>,
    pub hidden: bool,
    callback: u32,
    version: u32,
}

impl Icon {
    pub fn available(&self) -> bool {
        !self.hidden && !self.of_windows() && self.image.is_some()
    }

    pub fn of_windows(&self) -> bool {
        (0x7820_AE73..=0x7820_AE76).contains(&(self.guid as u32))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Icons(Vec<Icon>),
    Badges(Badges),
    Progress(HashMap<isize, Progress>),
    Balloon { hwnd: isize, title: String, body: String, icon: Option<Icon> },
}

pub type Badges = HashMap<isize, Arc<Pixels>>;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Progress {
    pub percent: u8,
    pub pace: Pace,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pace {
    Going,
    Paused,
    Failed,
}

pub fn return_tasks() {}

pub fn start(post: Post<Event>) {
    post(Event::Icons(Vec::new()));
}

pub fn ask_again() {}

pub fn stop() {}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Click {
    Left,
    Double,
    Right,
    Middle,
}

pub fn balloon_clicked(_i: &Icon) -> bool {
    false
}

#[derive(Default)]
pub struct Hover;

impl Hover {
    pub fn to(&mut self, _i: &Icon, _x: i32, _y: i32, _place: crate::util::RECT) {}

    pub fn rest(&mut self) {}

    pub fn end(&mut self) {}
}

pub fn click(_i: &Icon, _c: Click, _x: i32, _y: i32, _place: crate::util::RECT) {}

pub fn window_pid(_w: isize) -> u32 {
    0
}

pub fn owner_pid(_i: &Icon) -> u32 {
    0
}

pub fn double_click_time() -> std::time::Duration {
    std::time::Duration::from_millis(500)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tray_reports_no_icons_where_there_is_no_tray() {
        let (tx, rx) = std::sync::mpsc::channel();
        start(std::sync::Arc::new(move |event: Event| {
            let _ = tx.send(event);
        }));
        assert_eq!(rx.try_recv(), Ok(Event::Icons(Vec::new())));
        assert!(!balloon_clicked(&Icon::default()));
        assert_eq!(window_pid(1), 0);
        assert_eq!(owner_pid(&Icon::default()), 0);
    }
}
