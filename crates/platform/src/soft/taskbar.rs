use crate::util::{Monitor, HWND, RECT};
use smooth_core::config::Edge;
use smooth_core::layout::Sides;
use std::time::{Duration, Instant};

pub fn explorer_bars() -> Vec<HWND> {
    Vec::new()
}

pub fn main_bar() -> isize {
    0
}

pub fn toggle_desktop() -> bool {
    false
}

pub fn close_start() {}

pub fn open_start() {}

pub fn run_dialog() -> bool {
    if cfg!(target_os = "macos") {
        crate::soft::common::launch("open", &["-a", "Terminal"])
    } else {
        ["x-terminal-emulator", "gnome-terminal", "konsole", "xterm"].iter().any(|program| crate::soft::common::launch(program, &[]))
    }
}

pub fn calm(_time: Duration) -> bool {
    true
}

pub fn finish(_time: Duration) -> bool {
    true
}

pub fn hidden() -> bool {
    false
}

pub fn hide() {}

pub fn cover() {}

pub fn cover_again() {}

pub fn give_back(_time: Duration) {}

pub fn restore() {}

pub fn settle() {}

pub fn strip_rect(m: &Monitor, edge: Edge, deep: i32) -> RECT {
    let deep = deep.max(0);
    match edge {
        Edge::Bottom => RECT { left: m.x, top: m.y + m.h - deep, right: m.x + m.w, bottom: m.y + m.h },
        Edge::Top => RECT { left: m.x, top: m.y, right: m.x + m.w, bottom: m.y + deep },
        Edge::Left => RECT { left: m.x, top: m.y, right: m.x + deep, bottom: m.y + m.h },
        Edge::Right => RECT { left: m.x + m.w - deep, top: m.y, right: m.x + m.w, bottom: m.y + m.h },
    }
}

pub fn strip_uncovered(work: (i32, i32, i32, i32), m: &Monitor, edge: Edge, deep: i32) -> bool {
    let strip = strip_rect(m, edge, deep);
    work.0 < strip.right && work.2 > strip.left && work.1 < strip.bottom && work.3 > strip.top
}

pub fn work_area(monitor: isize) -> Option<(i32, i32, i32, i32)> {
    let m = crate::util::monitors().into_iter().find(|m| m.id == monitor)?;
    Some((m.x, m.y, m.x + m.w, m.y + m.h))
}

#[derive(Clone, Debug, PartialEq)]
pub struct Rooms(Vec<(isize, Sides)>);

impl Rooms {
    pub fn now() -> Rooms {
        Rooms(crate::util::monitors().iter().filter_map(|m| work_area(m.id).map(|(l, t, r, b)| (m.id, [l, t, r, b]))).collect())
    }

    pub fn follow(&mut self) {
        let old = std::mem::replace(self, Rooms::now());
        let was = |m: isize| old.0.iter().find(|x| x.0 == m);
        crate::wins::follow(&self.0.iter().filter_map(|(m, new)| Some((*m, was(*m)?.1, *new))).collect::<Vec<_>>());
    }

    pub fn follow_soon(mut self) {
        let since = Instant::now();
        while Rooms::now() == self {
            if since.elapsed() > Duration::from_millis(600) {
                return;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        self.follow();
    }
}

pub struct Strip {
    _hwnd: isize,
}

impl Strip {
    pub fn new(hwnd: isize, _message: u32) -> Strip {
        Strip { _hwnd: hwnd }
    }

    pub fn set(&self, _m: &Monitor, _edge: Edge, _deep: i32) {}
}
