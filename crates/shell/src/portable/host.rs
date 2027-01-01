#[cfg(test)]
use super::compose;
use super::desk::{refresh_windows, Desk};
use super::present;
use super::surfaces;
use crate::arrange;
use crate::render::{self, Layers};
use crate::state::{Act, Display, Field, Menu, Page, Quick, Slide, State, What};
use crate::views;
use smooth_compose::Gfx;
use smooth_core::config::{Config, Edge, Island, MotionSpeed, MotionStyle};
use smooth_core::date::Date;
use smooth_core::Rect;
use smooth_motion::{Motion, Speed, Style};
use smooth_platform as os;
use std::collections::HashSet;
use std::process::{Command, Stdio};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalPosition, LogicalSize, PhysicalPosition, PhysicalSize};
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, NamedKey};
use winit::window::{Window, WindowId, WindowLevel};

const TITLE: &str = "String Bag";
const TICK: Duration = Duration::from_secs(1);
const WINDOW_REFRESH: Duration = Duration::from_secs(60);
const IDLE_STATS: Duration = Duration::from_secs(1);
const FRAME: Duration = Duration::from_millis(16);
const WAVE_FRAME: Duration = Duration::from_millis(33);
const CARET_BLINK: Duration = Duration::from_millis(530);
const LIVE_TICK: Duration = Duration::from_millis(500);

#[derive(Clone, Copy, Debug, PartialEq)]
struct WorkArea {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}

fn build_event_loop() -> Result<EventLoop<()>, winit::error::EventLoopError> {
    #[cfg(target_os = "macos")]
    {
        use winit::platform::macos::{ActivationPolicy, EventLoopBuilderExtMacOS};
        let mut builder = EventLoop::<()>::with_user_event();
        builder.with_activation_policy(ActivationPolicy::Accessory);
        builder.build()
    }
    #[cfg(not(target_os = "macos"))]
    {
        EventLoop::<()>::with_user_event().build()
    }
}

pub fn run(try_mode: bool) -> Result<(), Box<dyn std::error::Error>> {
    let event_loop = build_event_loop()?;
    let dock = if try_mode { None } else { super::dock::take_over() };
    crate::boost::start();
    let mut app = match App::new(try_mode) {
        Ok(app) => app,
        Err(e) => {
            crate::boost::stop();
            drop(dock);
            return Err(e);
        }
    };
    let result = event_loop.run_app(&mut app);
    crate::boost::stop();
    drop(app);
    drop(dock);
    result.map_err(|e| -> Box<dyn std::error::Error> { Box::new(e) })
}

fn full_work_area(monitor: &os::util::Monitor) -> WorkArea {
    WorkArea { x: monitor.x, y: monitor.y, w: monitor.w, h: monitor.h }
}

#[cfg(target_os = "macos")]
fn parse_visible_work_area(monitor: &os::util::Monitor, value: &serde_json::Value) -> Option<WorkArea> {
    let screens = value.as_array()?;
    let primary_height = screens.iter().find_map(|s| {
        let x = s.get("fx")?.as_f64()?;
        let y = s.get("fy")?.as_f64()?;
        (x.abs() < 0.5 && y.abs() < 0.5).then(|| s.get("fh")?.as_f64()).flatten()
    })?;
    for screen in screens {
        let field = |key: &str| screen.get(key).and_then(serde_json::Value::as_f64);
        let (fx, fy, fw, fh) = (field("fx")?, field("fy")?, field("fw")?, field("fh")?);
        let (vx, vy, vw, vh) = (field("vx")?, field("vy")?, field("vw")?, field("vh")?);
        // NSScreen uses a bottom-left origin; the rest of the host works from the top left.
        let frame_y = (primary_height - (fy + fh)).round() as i32;
        if (fx.round() as i32 - monitor.x).abs() > 2 || (frame_y - monitor.y).abs() > 2 || (fw.round() as i32 - monitor.w).abs() > 2 || (fh.round() as i32 - monitor.h).abs() > 2 {
            continue;
        }
        let left = vx.round() as i32;
        let top = (primary_height - (vy + vh)).round() as i32;
        let right = (vx + vw).round() as i32;
        let bottom = (primary_height - vy).round() as i32;
        if left < monitor.x - 1 || top < monitor.y - 1 || right > monitor.x + monitor.w + 1 || bottom > monitor.y + monitor.h + 1 || right - left < 100 || bottom - top < 100 {
            return None;
        }
        return Some(WorkArea { x: left, y: top, w: right - left, h: bottom - top });
    }
    None
}

#[cfg(target_os = "macos")]
fn visible_work_area(monitor: &os::util::Monitor) -> Option<WorkArea> {
    let script = "ObjC.import('AppKit'); const arr=[]; const screens=$.NSScreen.screens; for (let i=0;i<screens.count;i++){const s=screens.objectAtIndex(i); const f=s.frame; const v=s.visibleFrame; arr.push({fx:f.origin.x,fy:f.origin.y,fw:f.size.width,fh:f.size.height,vx:v.origin.x,vy:v.origin.y,vw:v.size.width,vh:v.size.height});} JSON.stringify(arr);";
    let output = Command::new("osascript").args(["-l", "JavaScript", "-e", script]).stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).ok()?;
    parse_visible_work_area(monitor, &value)
}

#[cfg(not(target_os = "macos"))]
fn visible_work_area(_monitor: &os::util::Monitor) -> Option<WorkArea> {
    None
}

fn initial_panel() -> Option<What> {
    let name = std::env::var("SMOOTH_PANEL").ok()?;
    match name.trim().to_ascii_lowercase().as_str() {
        "start" | "launcher" => Some(What::Start),
        "home" => Some(What::Home),
        "player" => Some(What::Player),
        "calendar" => Some(What::Calendar),
        "clips" => Some(What::Clips),
        "settings" => Some(What::Settings(Page::General)),
        "quick" => Some(What::Quick(Quick::Main)),
        "boost" => Some(What::Widget(Island::Boost)),
        "cpu" => Some(What::Widget(Island::Cpu)),
        "memory" => Some(What::Widget(Island::Memory)),
        "gpu" => Some(What::Widget(Island::Gpu)),
        "disk" => Some(What::Widget(Island::Disk)),
        "network" => Some(What::Widget(Island::Network)),
        "apps" => Some(What::Widget(Island::Apps)),
        "note" => Some(What::Note),
        "welcome" => Some(What::Welcome(0)),
        _ => None,
    }
}

fn live_panel(open: &Option<What>) -> bool {
    matches!(open, Some(What::Widget(i)) if matches!(i, Island::Boost | Island::Memory | Island::Cpu | Island::Gpu | Island::Disk | Island::Network))
}

fn motion(st: &State) -> Motion {
    let style = match st.cfg.look.style {
        MotionStyle::Calm => Style::Calm,
        MotionStyle::Springy => Style::Springy,
    };
    let speed = match st.cfg.look.speed {
        MotionSpeed::Relaxed => Speed::Relaxed,
        MotionSpeed::Normal => Speed::Normal,
        MotionSpeed::Snappy => Speed::Snappy,
    };
    Motion { style, speed, reduced: !st.moves() || st.saving() }
}

fn window_origin_for(work: WorkArea, scale: f32, edge: Edge, pw: u32, ph: u32) -> (i32, i32) {
    let wx = (work.x as f32 * scale).round() as i32;
    let wy = (work.y as f32 * scale).round() as i32;
    let ww = (work.w as f32 * scale).round() as i32;
    let wh = (work.h as f32 * scale).round() as i32;
    match edge {
        Edge::Bottom => (wx, wy + wh - ph as i32),
        Edge::Top | Edge::Left => (wx, wy),
        Edge::Right => (wx + ww - pw as i32, wy),
    }
}

fn size_factor(st: &State) -> f32 {
    let s = st.cfg.general.size;
    if s.is_finite() && (50.0..=300.0).contains(&s) {
        s / 100.0
    } else {
        1.0
    }
}

fn render_scale_for(st: &State, monitor_scale: f32) -> f32 {
    monitor_scale * size_factor(st)
}

fn screen_ui_for(work: WorkArea, st: &State) -> (f32, f32) {
    let f = size_factor(st);
    (work.w as f32 / f, work.h as f32 / f)
}

fn clicked_again(from: (f32, f32), at: (f32, f32), since: Duration, empty: bool) -> bool {
    (at.0 - from.0).abs().max((at.1 - from.1).abs()) <= 4.0 && (empty || since < Duration::from_millis(500))
}

struct Screen {
    desk: Desk,
    monitor: os::util::Monitor,
    work: WorkArea,
    scale: f32,
    render_scale: f32,
    window: Option<Arc<Window>>,
    window_id: Option<WindowId>,
    presenter: Option<present::Presenter>,
    applied: Option<(u32, u32, i32, i32)>,
    last_hit_rects: Vec<[f32; 4]>,
    layers: Option<Layers>,
    buffer: Vec<u8>,
    active: (u32, u32),
    animating: bool,
    engine: surfaces::Engine,
    next_frame: Instant,
    pointer: Option<(f32, f32)>,
    dirty: bool,
    needs_present: bool,
    recompose: bool,
    caret_on: bool,
    next_caret: Instant,
    next_wave: Instant,
    sampler: os::stats::Sampler,
    lister: os::wins::Lister,
    next_tick: Instant,
    next_windows: Instant,
    next_stats: Instant,
    next_fullscreen: Instant,
    hidden_fullscreen: bool,
    drag_slide: Option<(Slide, Rect)>,
    consume_release: bool,
    modifiers: winit::keyboard::ModifiersState,
}

fn fallback_monitor() -> os::util::Monitor {
    os::util::Monitor { id: 1, name: "display".into(), x: 0, y: 0, w: 1920, h: 1080, scale: 1.0, primary: true }
}

impl Screen {
    fn new(gfx: Rc<Gfx>, try_mode: bool, monitor: &os::util::Monitor, primary: isize, displays: &[Display], bars: &[isize]) -> Result<Self, Box<dyn std::error::Error>> {
        let monitor = monitor.clone();
        let scale = if monitor.scale.is_finite() && monitor.scale > 0.0 { monitor.scale } else { 1.0 };
        let work = if try_mode { visible_work_area(&monitor).unwrap_or_else(|| full_work_area(&monitor)) } else { full_work_area(&monitor) };
        let mut desk = Desk::new(gfx, &monitor);
        desk.st.displays = displays.to_vec();
        desk.st.main = primary;
        desk.st.bars = bars.to_vec();
        desk.st.monitor = monitor.id;
        desk.work_size = (work.w as f32, work.h as f32);
        if monitor.id == primary {
            desk.open = initial_panel();
            if matches!(desk.open, Some(What::Start)) {
                desk.st.field = Some(Field::Search);
            }
        }
        let render_scale = render_scale_for(&desk.st, scale);
        let screen_ui = screen_ui_for(work, &desk.st);
        let active = ((screen_ui.0 * render_scale).round().max(1.0) as u32, (screen_ui.1 * render_scale).round().max(1.0) as u32);
        let now = Instant::now();
        let mut screen = Screen {
            desk,
            monitor,
            work,
            scale,
            render_scale,
            window: None,
            window_id: None,
            presenter: None,
            applied: None,
            last_hit_rects: Vec::new(),
            layers: None,
            buffer: Vec::new(),
            active,
            animating: false,
            engine: surfaces::Engine::new(now),
            next_frame: now,
            pointer: None,
            dirty: true,
            needs_present: true,
            recompose: true,
            caret_on: true,
            next_caret: now + CARET_BLINK,
            next_wave: now + WAVE_FRAME,
            sampler: os::stats::Sampler::default(),
            lister: os::wins::Lister::default(),
            next_tick: now + TICK,
            next_windows: now + WINDOW_REFRESH,
            next_stats: now,
            next_fullscreen: now + Duration::from_millis(600),
            hidden_fullscreen: false,
            drag_slide: None,
            consume_release: false,
            modifiers: winit::keyboard::ModifiersState::empty(),
        };
        refresh_windows(&mut screen.desk.st, &screen.lister);
        screen.sample_stats();
        screen.desk.st.boost = crate::boost::snapshot();
        Ok(screen)
    }

    fn mark_dirty(&mut self) {
        self.dirty = true;
        self.needs_present = true;
        self.recompose = true;
        if let Some(w) = &self.window {
            w.request_redraw();
        }
    }

    fn request_present(&mut self) {
        self.needs_present = true;
        self.recompose = true;
        if let Some(w) = &self.window {
            w.request_redraw();
        }
    }

    fn window_origin(&self, _pw: u32, _ph: u32) -> (i32, i32) {
        ((self.work.x as f32 * self.scale).round() as i32, (self.work.y as f32 * self.scale).round() as i32)
    }

    fn screen_ui(&self) -> (f32, f32) {
        screen_ui_for(self.work, &self.desk.st)
    }

    fn island_owner_from(&self, what: &What) -> Rect {
        let st = &self.desk.st;
        let ctx = crate::ui::Ctx { apps: 10, monitor: self.monitor.id, w: self.screen_ui().0, h: self.screen_ui().1 };
        let owner = match what {
            What::Widget(i) => *i,
            What::Weather | What::Calendar | What::Quick(_) => Island::Status,
            What::Start if arrange::floats(st, what) => Island::Apps,
            What::Windows(_) => Island::Apps,
            _ => Island::Pill,
        };
        let mut ctx = ctx;
        let islands = crate::layout::islands(st, &self.desk.gfx.shared, &mut ctx, None);
        let island_rect = islands.iter().find(|p| p.0 == owner).map(|p| p.1).unwrap_or_else(|| {
            let edge = st.cfg.bar.edge;
            edge.place((ctx.w, ctx.h), smooth_core::layout::Seat { at: crate::layout::alone(st, ctx, 0.0), off: st.cfg.bar.distance, ..Default::default() })
        });
        if !arrange::floats(st, what) {
            return island_rect;
        }
        let target = if matches!(what, What::Quick(_)) { What::Quick(Quick::Main) } else { what.clone() };
        if let Some(layers) = &self.layers {
            if let Some(isl) = layers.surfaces.iter().find(|l| l.slot == arrange::Slot::Bar(owner) && matches!(l.what, What::Island(_))) {
                if let Some(spot) = isl.spots.iter().find(|b| matches!(&b.act, Act::Toggle(w) if *w == target)) {
                    return spot.r;
                }
            }
        }
        island_rect
    }

    fn context_inputs(&self, prev_layers: Option<&Layers>) -> (Vec<(Island, Rect)>, Option<f32>, Option<Rect>) {
        let st = &self.desk.st;
        let prev_islands = prev_layers
            .map(|pl| {
                pl.surfaces
                    .iter()
                    .filter_map(|l| match l.slot {
                        arrange::Slot::Bar(i) => Some((i, l.rect)),
                        _ => None,
                    })
                    .collect()
            })
            .unwrap_or_default();
        let status_quick_x = prev_layers.and_then(|pl| {
            pl.surfaces.iter().find(|l| l.slot == arrange::Slot::Bar(Island::Status)).and_then(|l| {
                if self.desk.open.as_ref().is_some_and(|open| matches!((open, &l.what), (What::Quick(crate::state::Quick::Main | crate::state::Quick::Tray), _) if open == &l.what)) {
                    Some(l.rect.x)
                } else {
                    None
                }
            })
        });
        let folder_icon = st.start_folder.and_then(|fid| {
            let pl = prev_layers?;
            let parent = pl.surfaces.iter().find(|l| l.what == What::Start)?;
            let spot = parent.spots.iter().find(|s| matches!(s.act, Act::StartTile(smooth_core::start::Tile::Folder(id)) if id == fid))?;
            Some(views::start::tile_icon(spot.r))
        });
        (prev_islands, status_quick_x, folder_icon)
    }

    fn paint_layers(&mut self, prev_layers: Option<&Layers>) -> Result<Layers, Box<dyn std::error::Error>> {
        self.render_scale = render_scale_for(&self.desk.st, self.scale);
        self.desk.work_size = (self.work.w as f32, self.work.h as f32);
        let scale = self.render_scale;
        let screen_ui = self.screen_ui();
        let (prev_islands, status_quick_x, folder_icon) = self.context_inputs(prev_layers);
        let mut rounds = 0;
        loop {
            let open_panel = self.desk.open.as_ref().map(|w| {
                let from = self.desk.panel_from.unwrap_or_else(|| self.island_owner_from(w));
                arrange::Panel { what: w.clone(), monitor: self.monitor.id, from }
            });
            let menu_panel = self.desk.menu.as_ref().map(|m| arrange::Panel { what: m.what.clone(), monitor: self.monitor.id, from: m.from });
            let tip_panel = self.desk.tip.as_ref().map(|(t, r)| arrange::Panel { what: What::Tip(t.clone()), monitor: self.monitor.id, from: *r });
            let frame = render::SceneFrame {
                open: open_panel.as_ref(),
                menu: menu_panel.as_ref(),
                tip: tip_panel.as_ref(),
                screen: screen_ui,
                scale,
                scrolls: &self.desk.scrolls,
                folder_icon,
                prev_islands: prev_islands.clone(),
                status_quick_x,
            };
            let layers = render::paint_layers(&self.desk.gfx, &self.desk.st, frame)?;
            let mut clamped = false;
            for s in &layers.surfaces {
                if let Some((visible, total)) = s.scroll_extent {
                    let max = (total - visible).max(0.0);
                    let cur = self.desk.scrolls.get(&s.slot).copied().unwrap_or(0.0);
                    if cur > max + 0.01 {
                        self.desk.scrolls.insert(s.slot, max);
                        clamped = true;
                    }
                }
            }
            if clamped && rounds < 2 {
                rounds += 1;
                continue;
            }
            let wanted: Vec<String> = self.desk.st.wanted.borrow_mut().drain().collect();
            if wanted.is_empty() || rounds >= 5 {
                return Ok(layers);
            }
            for key in wanted {
                let pixels = crate::icons::load(&key, None).map(|p| smooth_compose::Bitmap::new(p.w, p.h, p.bgra));
                self.desk.st.icons.borrow_mut().insert(key, pixels);
            }
            rounds += 1;
        }
    }

    fn compose_now(&mut self, now: Instant, mode: Motion) {
        let Some(layers) = self.layers.as_ref() else { return };
        let gfx = self.desk.gfx.clone();
        self.engine.compose_full(&gfx, &self.desk.st, mode, layers, &mut self.buffer, now, self.caret_on);
    }

    fn settle_layers(&mut self, now: Instant) {
        self.animating = false;
        let Some(layers) = self.layers.as_ref() else { return };
        self.active = (layers.w, layers.h);
        self.caret_on = true;
        self.next_caret = now + CARET_BLINK;
        self.next_wave = now + WAVE_FRAME;
        self.next_frame = now + FRAME;
        let mode = motion(&self.desk.st);
        let gfx = self.desk.gfx.clone();
        self.engine.compose_full(&gfx, &self.desk.st, mode, layers, &mut self.buffer, now, self.caret_on);
    }

    fn render_scene(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let prev_layers = self.layers.take();
        let initial = prev_layers.is_none();
        self.refresh_top_processes();
        let rendered = self.paint_layers(prev_layers.as_ref())?;
        self.render_scale = rendered.scale;
        self.active = (rendered.w, rendered.h);
        let now = Instant::now();
        let mode = motion(&self.desk.st);
        let start_open = self.desk.open.as_ref().is_some_and(|w| *w == What::Start);
        if initial {
            self.engine.initial_build(&self.desk.st, &rendered, mode, self.render_scale, now, start_open);
        } else {
            self.engine.sync(&self.desk.st, prev_layers.as_ref(), &rendered, false, self.desk.open.is_some(), start_open, now, mode, self.render_scale);
        }
        self.layers = Some(rendered);
        if !initial && self.engine.active(now) {
            self.animating = true;
            let layers = self.layers.as_ref().unwrap();
            let gfx = self.desk.gfx.clone();
            self.engine.compose_full(&gfx, &self.desk.st, mode, layers, &mut self.buffer, now, self.caret_on);
            self.next_frame = now + FRAME;
        } else {
            self.settle_layers(now);
        }
        self.sync_pointer_hover(now, true);
        self.needs_present = true;
        Ok(())
    }

    fn hit_at(&self, p: (f32, f32)) -> Option<surfaces::Hit> {
        self.layers.as_ref().and_then(|l| self.engine.hit_test(&self.desk.st, &self.desk.gfx.shared, l, self.screen_ui(), p.0, p.1))
    }

    fn update_tooltip_due(&mut self, now: Instant) {
        let st = &self.desk.st;
        if self.desk.menu.is_some() || self.desk.tip_due.is_some() {
            return;
        }
        if self.pointer.is_none() {
            return;
        }
        let Some(p) = self.pointer else { return };
        let Some(hit) = self.hit_at(p) else { return };
        let Some(spot) = self.hit_spot(&hit) else { return };
        if spot.tip.as_ref().is_some_and(|t| !t.trim().is_empty()) {
            let own = self.desk.open.as_ref().and_then(|w| arrange::grows_from(st, w));
            let on_other_bar_island = matches!(hit.slot, arrange::Slot::Bar(i) if Some(i) != own) && self.desk.open.is_some() && !self.desk.soft;
            if !on_other_bar_island {
                self.desk.tip_due = Some(now + Duration::from_millis(450));
            }
        }
    }

    fn hit_spot(&self, hit: &surfaces::Hit) -> Option<crate::ui::Spot> {
        self.layers.as_ref().and_then(|l| self.engine.spot_at(l, hit))
    }

    fn sync_pointer_hover(&mut self, now: Instant, recompute_tip: bool) {
        let mode = motion(&self.desk.st);
        if let Some(layers) = self.layers.as_ref() {
            self.engine.pointer_moved(&self.desk.st, &self.desk.gfx.shared, layers, self.screen_ui(), self.pointer, mode, self.render_scale, now);
        }
        if recompute_tip {
            self.desk.tip = None;
            self.desk.tip_due = None;
            self.update_tooltip_due(now);
        }
    }

    fn redraw(&mut self) {
        if self.dirty {
            self.dirty = false;
            if let Err(e) = self.render_scene() {
                eprintln!("render failed: {e}");
            }
        }
        let now = Instant::now();
        let mode = motion(&self.desk.st);
        let mut dynamic = false;
        let engine_active = self.engine.active(now);
        if engine_active {
            self.animating = true;
            if now >= self.next_frame || self.needs_present || self.recompose {
                self.compose_now(now, mode);
                self.next_frame = now + FRAME;
                dynamic = true;
            }
        } else if self.animating {
            self.settle_layers(now);
            dynamic = true;
        } else {
            let has_caret = self.layers.as_ref().is_some_and(|l| l.surfaces.iter().any(|s| s.caret.is_some()));
            if has_caret && now >= self.next_caret {
                self.caret_on = !self.caret_on;
                self.next_caret = now + CARET_BLINK;
                dynamic = true;
            } else if !has_caret {
                self.caret_on = true;
            }
            let has_wave = self.layers.as_ref().is_some_and(|l| l.surfaces.iter().any(|s| s.wave.is_some())) && !mode.reduced;
            if has_wave && now >= self.next_wave {
                self.next_wave = now + WAVE_FRAME;
                dynamic = true;
            } else if !has_wave {
                self.next_wave = now + Duration::from_secs(3600);
            }
            if dynamic || self.recompose {
                self.compose_now(now, mode);
            }
        }
        if self.needs_present || dynamic {
            self.needs_present = false;
            self.recompose = false;
            self.present();
        }
    }

    fn next_deadline(&self, now: Instant) -> Option<Instant> {
        let mut next: Option<Instant> = None;
        let mut add = |t: Instant| next = Some(next.map_or(t, |n| n.min(t)));
        if self.animating {
            add(self.next_frame.max(now));
        }
        if self.layers.as_ref().is_some_and(|l| l.surfaces.iter().any(|s| s.caret.is_some())) {
            add(self.next_caret);
        }
        if self.layers.as_ref().is_some_and(|l| l.surfaces.iter().any(|s| s.wave.is_some())) && !motion(&self.desk.st).reduced {
            add(self.next_wave);
        }
        if let Some(d) = self.desk.tip_due {
            add(d);
        }
        if self.drag_slide.is_some() {
            add(self.next_frame.max(now));
        }
        next
    }

    fn present(&mut self) {
        let (pw, ph) = self.active;
        if pw == 0 || ph == 0 || self.buffer.len() != (pw as usize) * (ph as usize) * 4 {
            return;
        }
        let Some(window) = self.window.clone() else { return };
        let origin = self.window_origin(pw, ph);
        let geometry = (pw, ph, origin.0, origin.1);
        if self.applied != Some(geometry) {
            let size = PhysicalSize::new(pw, ph);
            if window.inner_size() != size {
                let _ = window.request_inner_size(size);
            }
            let target = PhysicalPosition::new(origin.0, origin.1);
            if window.outer_position().ok() != Some(target) {
                window.set_outer_position(target);
            }
            self.applied = Some(geometry);
        }
        if let Some(presenter) = self.presenter.as_mut() {
            if let Err(e) = presenter.present(&self.buffer, pw, ph, self.scale) {
                eprintln!("present failed: {e}");
            }
        }
        self.update_interactive_regions();
    }

    fn update_interactive_regions(&mut self) {
        let (Some(layers), Some(presenter)) = (self.layers.as_ref(), self.presenter.as_ref()) else { return };
        if self.hidden_fullscreen {
            if !self.last_hit_rects.is_empty() {
                presenter.set_interactive_rects(Vec::new());
                self.last_hit_rects.clear();
            }
            return;
        }
        let ui_rects = self.engine.interactive_rects(&self.desk.st, &self.desk.gfx.shared, layers, self.screen_ui());
        let f = size_factor(&self.desk.st);
        let (wx, wy) = (self.work.x as f32, self.work.y as f32);
        let rects: Vec<[f32; 4]> = ui_rects.iter().map(|r| [wx + r.x * f, wy + r.y * f, r.w * f, r.h * f]).collect();
        if rects != self.last_hit_rects {
            presenter.set_interactive_rects(rects.clone());
            self.last_hit_rects = rects;
        }
    }

    fn refresh_top_processes(&mut self) -> bool {
        let by = match &self.desk.open {
            Some(What::Widget(Island::Cpu)) => Some(smooth_core::stats::By::Cpu),
            Some(What::Widget(Island::Memory)) => Some(smooth_core::stats::By::Memory),
            Some(What::Widget(Island::Gpu)) => Some(smooth_core::stats::By::Gpu),
            _ => None,
        };
        let Some(by) = by else { return false };
        let windows: HashSet<u32> = self.desk.st.wins.iter().map(|w| w.pid).collect();
        let top = self.sampler.top(6, by, &windows);
        if top != self.desk.st.top {
            self.desk.st.top = top;
            return true;
        }
        false
    }

    fn sample_stats(&mut self) -> bool {
        let ask = os::stats::Ask { disks: true, disk_activity: true, adapter: String::new(), gpu: true, card: String::new(), celsius: false, top: None };
        let stats = self.sampler.sample(&ask);
        let seconds = self.desk.st.cfg.status.seconds;
        let st = &mut self.desk.st;
        let before = st.stats.clone();
        let before_now = st.now;
        let before_day = st.day;
        st.cpu.push_back(stats.cpu);
        st.traffic.push_back((stats.down as f32, stats.up as f32));
        st.gpu.next(stats.gpus.iter().map(|g| (g.id, g.load)), 60);
        while st.cpu.len() > 60 {
            st.cpu.pop_front();
        }
        while st.traffic.len() > 60 {
            st.traffic.pop_front();
        }
        st.stats = stats;
        let now = os::util::local_now();
        if st.now != now {
            st.now = now;
            st.day = Date::of(now);
        }
        if seconds {
            return st.now != before_now;
        }
        st.stats != before || smooth_core::date::minutes(st.now) != smooth_core::date::minutes(before_now) || st.day != before_day
    }

    fn tick(&mut self) {
        let now = Instant::now();
        let panel_open = self.desk.open.is_some() || self.desk.menu.is_some();
        let live = live_panel(&self.desk.open);
        self.next_tick = now + if live { LIVE_TICK } else { TICK };
        let boost_widget = matches!(self.desk.open, Some(What::Widget(Island::Boost)));
        let mut dirty = false;
        if now >= self.next_windows {
            self.next_windows = now + WINDOW_REFRESH;
            if refresh_windows(&mut self.desk.st, &self.lister) {
                dirty = true;
            }
        }
        let before_minute = smooth_core::date::minutes(self.desk.st.now);
        let before_now = self.desk.st.now;
        let now_seconds = os::util::local_now();
        if self.desk.st.now != now_seconds {
            self.desk.st.now = now_seconds;
            self.desk.st.day = Date::of(now_seconds);
        }
        let clock_changed = if self.desk.st.cfg.status.seconds { self.desk.st.now != before_now } else { smooth_core::date::minutes(self.desk.st.now) != before_minute };
        if clock_changed && !panel_open {
            dirty = true;
        }
        if live || now >= self.next_stats {
            self.next_stats = now + if live { LIVE_TICK } else { IDLE_STATS };
            let stats_changed = self.sample_stats();
            if (live && stats_changed) || self.desk.open.as_ref().is_some_and(|w| matches!(w, What::Widget(Island::Cpu | Island::Memory | Island::Disk | Island::Network))) {
                dirty = true;
            }
        }
        let snapshot = crate::boost::snapshot();
        if snapshot != self.desk.st.boost {
            self.desk.st.boost = snapshot;
            if boost_widget {
                dirty = true;
            }
        }
        if self.refresh_top_processes() {
            dirty = true;
        }
        if dirty {
            self.mark_dirty();
        }
    }

    fn outside_click(&mut self, x_global: f32, y_global: f32, _right: bool, now: Instant) {
        let (wx, wy) = (self.work.x as f32, self.work.y as f32);
        if x_global < wx || x_global >= wx + self.work.w as f32 || y_global < wy || y_global >= wy + self.work.h as f32 {
            return;
        }
        let mut changed = false;
        let p = Some(((x_global - wx) / size_factor(&self.desk.st), (y_global - wy) / size_factor(&self.desk.st)));
        self.pointer = p;
        if self.desk.open.as_ref().is_some_and(|w| *w == What::Switcher || (!self.desk.soft && !arrange::in_the_middle(w))) {
            self.desk.close();
            changed = true;
        } else {
            if self.desk.menu.is_some() {
                self.desk.close_menu();
                changed = true;
            }
            if matches!(self.desk.open, Some(What::Settings(_) | What::Welcome(_))) {
                self.desk.st.field = None;
            }
        }
        self.desk.tip = None;
        self.desk.tip_due = None;
        self.engine.clear_hover(motion(&self.desk.st), now);
        if changed {
            self.mark_dirty();
        } else {
            self.request_present();
        }
    }

    fn pointer_down(&mut self, button: MouseButton) {
        let now = Instant::now();
        let p = self.pointer.unwrap_or((-1.0, -1.0));
        self.desk.tip = None;
        self.desk.tip_due = None;
        self.consume_release = false;
        if button != MouseButton::Left {
            return;
        }
        let hit = self.hit_at(p);
        if self.desk.menu.is_some() && !matches!(hit, Some(ref h) if h.slot == arrange::Slot::Menu) {
            self.desk.close_menu();
            self.consume_release = true;
            self.mark_dirty();
            return;
        }
        if self.desk.menu.is_none() && self.desk.st.start_folder.is_some() && !matches!(hit, Some(ref h) if h.slot == arrange::Slot::Sheet) {
            self.desk.show_folder(None);
            self.consume_release = true;
            self.mark_dirty();
            return;
        }
        if self.desk.open.is_some() {
            if let Some((origin, when)) = self.desk.opened {
                let empty_glass = hit.as_ref().is_some_and(|h| h.index.is_none());
                if clicked_again(origin, p, when.elapsed(), empty_glass) && !self.desk.soft {
                    self.desk.close();
                    self.consume_release = true;
                    self.mark_dirty();
                    return;
                }
            }
        }
        if let Some(h) = hit {
            let mode = motion(&self.desk.st);
            self.engine.press_down(&self.desk.st, self.layers.as_ref().unwrap(), &h, p, mode, self.render_scale, now);
            if let Some(spot) = self.hit_spot(&h) {
                if let Act::Slide(ref s) = spot.act {
                    self.drag_slide = Some((s.clone(), spot.r));
                    self.desk.slide(s, spot.r, p.0);
                }
                if let Act::Field(f) = spot.act {
                    self.desk.st.field = Some(f);
                    self.desk.st.drafts.entry(f).or_default();
                }
            }
            self.mark_dirty();
        }
    }

    fn pointer_up(&mut self, button: MouseButton) {
        let now = Instant::now();
        if button == MouseButton::Left {
            self.engine.press_up(motion(&self.desk.st), now);
        }
        if let Some((s, _)) = self.drag_slide.take() {
            if matches!(s, Slide::Seek) {
                if let (Some(t), Some(tx)) = (&self.desk.st.track, &self.desk.media_tx) {
                    let _ = tx.send(os::media::Cmd::Seek(t.position));
                }
            }
            self.mark_dirty();
            return;
        }
        if self.consume_release {
            self.consume_release = false;
            self.needs_present = true;
            self.request_present();
            return;
        }
        let p = self.pointer.unwrap_or((-1.0, -1.0));
        let hit = self.hit_at(p);
        let Some(h) = hit else {
            if button == MouseButton::Left {
                if self.desk.menu.is_some() {
                    self.desk.close_menu();
                    self.mark_dirty();
                } else if self.desk.open.as_ref().is_some_and(|w| !arrange::in_the_middle(w)) {
                    self.desk.close();
                    self.mark_dirty();
                }
            }
            self.request_present();
            return;
        };
        let spot = self.hit_spot(&h);
        let slot = h.slot;
        let from = spot.as_ref().map_or(Rect::default(), |s| s.r);
        let island_rect = layers_island_rect(self.layers.as_ref(), slot, p);
        let at = super::desk::At { slot, from, x: p.0, y: p.1, island_rect };
        match button {
            MouseButton::Left => {
                if let Some(spot) = spot {
                    let opens = matches!(spot.act, Act::Toggle(_));
                    if !matches!(spot.act, Act::Field(_) | Act::Slide(_)) {
                        self.desk.apply_at(spot.act.clone(), at);
                    }
                    self.desk.opened = opens.then(|| (p, Instant::now()));
                }
            }
            MouseButton::Right => {
                let alt = spot.as_ref().map(|s| s.alt.clone()).filter(|a| !matches!(a, Act::None));
                match alt {
                    Some(a) => self.desk.apply_at(a, at),
                    None => {
                        let is_island = matches!(slot, arrange::Slot::Bar(_));
                        if is_island || matches!(slot, arrange::Slot::Pop | arrange::Slot::Sheet | arrange::Slot::Menu) {
                            self.desk.open_menu(What::Menu(Menu::Bar), p.0, p.1);
                        }
                    }
                }
            }
            MouseButton::Middle => {
                if let Some(spot) = spot {
                    if let Act::App(id) = spot.act {
                        self.desk.apply_at(Act::App(id), at);
                    }
                }
            }
            _ => {}
        }
        self.update_tooltip_due(now);
        self.mark_dirty();
    }

    fn key(&mut self, event: &winit::event::KeyEvent) {
        if event.state != ElementState::Pressed {
            return;
        }
        let command = self.modifiers.control_key() || self.modifiers.super_key();
        match &event.logical_key {
            Key::Named(NamedKey::Escape) => {
                if self.desk.escape() {
                    self.mark_dirty();
                }
            }
            Key::Named(NamedKey::Enter) => {
                if let Some(field) = self.desk.st.field {
                    self.desk.apply(Act::Submit(field));
                    self.mark_dirty();
                }
            }
            Key::Named(NamedKey::Backspace) => {
                self.desk.backspace();
                self.mark_dirty();
            }
            Key::Character(c) if command && c.eq_ignore_ascii_case("q") => {
                self.desk.quit = true;
            }
            Key::Named(NamedKey::Space) if !command => {
                if self.desk.st.field.is_some() {
                    self.desk.type_text(" ");
                    self.mark_dirty();
                }
            }
            _ => {
                if command {
                    return;
                }
                if let Some(text) = &event.text {
                    if text.chars().all(|c| !c.is_control()) && self.desk.st.field.is_some() {
                        self.desk.type_text(text);
                        self.mark_dirty();
                    }
                }
            }
        }
    }

    fn wheel(&mut self, delta: &MouseScrollDelta) {
        let p = self.pointer.unwrap_or((-1.0, -1.0));
        let hit = self.hit_at(p);
        let slot = match hit {
            Some(h) => h.slot,
            None => return,
        };
        let extent = self.layers.as_ref().and_then(|l| l.surfaces.iter().find(|s| s.slot == slot)).and_then(|s| s.scroll_extent);
        let Some((visible, total)) = extent else { return };
        let max = (total - visible).max(0.0);
        let dy = match delta {
            MouseScrollDelta::LineDelta(_, y) => *y * 36.0,
            MouseScrollDelta::PixelDelta(p) => (p.y as f32) / size_factor(&self.desk.st),
        };
        let cur = self.desk.scrolls.get(&slot).copied().unwrap_or(0.0);
        let next = (cur - dy).clamp(0.0, max);
        if (next - cur).abs() > 0.01 {
            self.desk.scrolls.insert(slot, next);
            if self.desk.main_slot() == Some(slot) {
                self.desk.scroll = next;
            }
            self.mark_dirty();
        }
    }

    fn pointer_moved(&mut self, x: f64, y: f64) {
        let rs = self.render_scale;
        self.pointer = Some((x as f32 / rs, y as f32 / rs));
        let now = Instant::now();
        if let Some((s, r)) = self.drag_slide.clone() {
            self.desk.slide(&s, r, self.pointer.unwrap_or((0.0, 0.0)).0);
            self.mark_dirty();
            return;
        }
        if self.desk.tip.is_some() {
            self.desk.tip = None;
        }
        self.desk.tip_due = None;
        self.update_tooltip_due(now);
        let mode = motion(&self.desk.st);
        let screen_ui = self.screen_ui();
        let changed = if let Some(l) = self.layers.as_ref() { self.engine.pointer_moved(&self.desk.st, &self.desk.gfx.shared, l, screen_ui, self.pointer, mode, rs, now) } else { false };
        if changed {
            self.next_frame = now;
        }
        self.needs_present = true;
        self.request_present();
    }

    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        if self.layers.is_none() {
            if let Err(e) = self.render_scene() {
                eprintln!("render failed: {e}");
                event_loop.exit();
                return;
            }
        }
        let (pw, ph) = self.active;
        let (x, y) = self.window_origin(pw, ph);
        let mut attrs = Window::default_attributes()
            .with_title(TITLE)
            .with_decorations(false)
            .with_resizable(false)
            .with_transparent(true)
            .with_inner_size(LogicalSize::new(pw as f64 / self.scale as f64, ph as f64 / self.scale as f64))
            .with_position(LogicalPosition::new(x as f64 / self.scale as f64, y as f64 / self.scale as f64))
            .with_visible(false)
            .with_window_level(WindowLevel::AlwaysOnTop);
        #[cfg(target_os = "macos")]
        {
            use winit::platform::macos::WindowAttributesExtMacOS;
            attrs = attrs.with_accepts_first_mouse(true);
        }
        let window = match event_loop.create_window(attrs) {
            Ok(window) => Arc::new(window),
            Err(e) => {
                eprintln!("could not create window: {e}");
                event_loop.exit();
                return;
            }
        };
        #[cfg(target_os = "macos")]
        {
            use winit::platform::macos::WindowExtMacOS;
            window.set_has_shadow(false);
        }
        self.window_id = Some(window.id());
        self.window = Some(window.clone());
        match present::create(&window) {
            Ok(presenter) => self.presenter = Some(presenter),
            Err(e) => {
                eprintln!("could not create the window presenter: {e}");
                event_loop.exit();
                return;
            }
        }
        window.set_visible(true);
        let _ = window.request_inner_size(PhysicalSize::new(pw, ph));
        window.set_outer_position(PhysicalPosition::new(x, y));
        self.applied = Some((pw, ph, x, y));
        self.needs_present = false;
        self.dirty = false;
        self.present();
    }

    fn window_event(&mut self, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => self.desk.quit = true,
            WindowEvent::RedrawRequested => self.redraw(),
            WindowEvent::Resized(_) => self.request_present(),
            WindowEvent::CursorMoved { position, .. } => self.pointer_moved(position.x, position.y),
            WindowEvent::CursorLeft { .. } => {
                self.pointer = None;
                self.desk.tip = None;
                self.desk.tip_due = None;
                let now = Instant::now();
                self.engine.clear_hover(motion(&self.desk.st), now);
                if !self.animating {
                    self.compose_now(now, motion(&self.desk.st));
                    self.request_present();
                }
            }
            WindowEvent::MouseInput { state, button, .. } => match state {
                ElementState::Pressed => self.pointer_down(button),
                ElementState::Released => self.pointer_up(button),
            },
            WindowEvent::MouseWheel { delta, .. } => self.wheel(&delta),
            WindowEvent::KeyboardInput { event, .. } => self.key(&event),
            WindowEvent::ModifiersChanged(modifiers) => self.modifiers = modifiers.state(),
            _ => {}
        }
    }

    fn wake_at(&self, now: Instant) -> Instant {
        let mut wake = self.next_tick.min(self.next_windows).min(self.next_fullscreen);
        if let Some(deadline) = self.next_deadline(now) {
            wake = wake.min(deadline);
        }
        wake
    }

    fn check_fullscreen(&mut self, now: Instant) {
        self.next_fullscreen = now + Duration::from_millis(600);
        let covered = os::util::fullscreen_covering(&self.monitor);
        if covered == self.hidden_fullscreen {
            return;
        }
        self.hidden_fullscreen = covered;
        if let Some(window) = &self.window {
            window.set_visible(!covered);
        }
        self.update_interactive_regions();
        if !covered {
            self.request_present();
        }
    }

    fn poll(&mut self, now: Instant) {
        if now >= self.next_fullscreen {
            self.check_fullscreen(now);
        }
        if now >= self.next_tick {
            self.tick();
        }
        if self.desk.tip_due.is_some_and(|d| now >= d) {
            self.desk.tip_due = None;
            if self.desk.menu.is_none() {
                if let Some(p) = self.pointer {
                    if let Some(h) = self.hit_at(p) {
                        if let Some(spot) = self.hit_spot(&h) {
                            if let Some(t) = spot.tip.filter(|t| !t.trim().is_empty()) {
                                self.desk.tip = Some((t, spot.r));
                                self.mark_dirty();
                            }
                        }
                    }
                }
            }
        }
        if self.desk.quit {
            return;
        }
        if self.animating || self.dirty || self.needs_present || self.recompose || self.next_deadline(now).is_some_and(|d| now >= d) {
            self.redraw();
        }
    }
}

fn layers_island_rect(layers: Option<&Layers>, slot: arrange::Slot, _pointer: (f32, f32)) -> Option<Rect> {
    let ls = layers?;
    match slot {
        arrange::Slot::Bar(_) => ls.surfaces.iter().find(|l| l.slot == slot).map(|l| l.rect),
        _ => None,
    }
}

fn active_bar_monitors(monitors: &[os::util::Monitor], bars: &[isize]) -> Vec<os::util::Monitor> {
    monitors.iter().filter(|m| bars.contains(&m.id)).cloned().collect()
}

struct App {
    screens: Vec<Screen>,
    sound_q: Arc<std::sync::Mutex<Vec<os::audio::Sound>>>,
    track_q: Arc<std::sync::Mutex<Vec<Option<os::media::Track>>>>,
    players_q: Arc<std::sync::Mutex<Vec<Vec<os::media::Player>>>>,
}

impl App {
    fn new(try_mode: bool) -> Result<Self, Box<dyn std::error::Error>> {
        let gfx = Gfx::new()?;
        let mut monitors = os::util::monitors();
        if monitors.is_empty() {
            monitors.push(fallback_monitor());
        }
        let primary = monitors.iter().find(|m| m.primary).or_else(|| monitors.first()).map_or(1, |m| m.id);
        let names = os::util::monitor_names();
        let displays = Display::list(&monitors, &names);
        let keys: Vec<&str> = displays.iter().map(|d| d.key.as_str()).collect();
        let cfg = Config::load(&os::util::data_dir().join("config.toml"));
        let bars: Vec<isize> = cfg.bar.bars(&keys).into_iter().filter_map(|i| displays.get(i).map(|d| d.monitor)).collect();
        let bars = if bars.is_empty() { displays.first().map(|d| vec![d.monitor]).unwrap_or_else(|| vec![primary]) } else { bars };
        let active = active_bar_monitors(&monitors, &bars);

        let sound_q: Arc<std::sync::Mutex<Vec<os::audio::Sound>>> = Arc::new(std::sync::Mutex::new(Vec::new()));
        let audio_tx = {
            let q = sound_q.clone();
            os::audio::start(Arc::new(move |s| q.lock().unwrap_or_else(|e| e.into_inner()).push(s)))
        };
        let track_q: Arc<std::sync::Mutex<Vec<Option<os::media::Track>>>> = Arc::new(std::sync::Mutex::new(Vec::new()));
        let players_q: Arc<std::sync::Mutex<Vec<Vec<os::media::Player>>>> = Arc::new(std::sync::Mutex::new(Vec::new()));
        let media_tx = {
            let qt = track_q.clone();
            let qp = players_q.clone();
            os::media::start(Arc::new(move |t| qt.lock().unwrap_or_else(|e| e.into_inner()).push(t)), Arc::new(move |p| qp.lock().unwrap_or_else(|e| e.into_inner()).push(p)))
        };
        let light_tx = os::power::brightness(Arc::new(|_| {}));

        let mut screens = Vec::new();
        for monitor in &active {
            let mut s = Screen::new(Rc::clone(&gfx), try_mode, monitor, primary, &displays, &bars)?;
            s.desk.audio_tx = Some(audio_tx.clone());
            s.desk.media_tx = Some(media_tx.clone());
            s.desk.light_tx = Some(light_tx.clone());
            screens.push(s);
        }
        if screens.is_empty() {
            return Err("no screen has a bar".into());
        }
        Ok(Self { screens, sound_q, track_q, players_q })
    }

    fn drain_platform(&mut self) {
        let sounds: Vec<os::audio::Sound> = std::mem::take(&mut *self.sound_q.lock().unwrap_or_else(|e| e.into_inner()));
        let tracks: Vec<Option<os::media::Track>> = std::mem::take(&mut *self.track_q.lock().unwrap_or_else(|e| e.into_inner()));
        let players: Vec<Vec<os::media::Player>> = std::mem::take(&mut *self.players_q.lock().unwrap_or_else(|e| e.into_inner()));
        if sounds.is_empty() && tracks.is_empty() && players.is_empty() {
            return;
        }
        let last_sound = sounds.last().cloned();
        let last_track = tracks.last().cloned();
        let last_players = players.last().cloned();
        for screen in &mut self.screens {
            let mut dirty = false;
            if let Some(s) = &last_sound {
                screen.desk.st.sound = s.clone();
                dirty = true;
            }
            if let Some(t_opt) = &last_track {
                match t_opt {
                    Some(t) => {
                        match t.cover.as_ref() {
                            Some(p) if screen.desk.st.cover.as_ref().is_some_and(|c| Arc::ptr_eq(&c.0, p)) => {}
                            Some(p) => {
                                let tint = smooth_core::color::accent(&p.rgba());
                                screen.desk.st.cover = Some((p.clone(), smooth_compose::Bitmap::new(p.w, p.h, p.bgra.clone()), tint));
                            }
                            None => screen.desk.st.cover = None,
                        }
                        if let Some(d) = screen.desk.st.song_news(Some(t)).filter(|_| screen.desk.st.keys.is_none()) {
                            screen.desk.st.song_until = Some(Instant::now() + d);
                        }
                        screen.desk.st.track = Some(t.clone());
                    }
                    None => {
                        screen.desk.st.cover = None;
                        screen.desk.st.track = None;
                    }
                }
                dirty = true;
            }
            if let Some(p) = &last_players {
                screen.desk.st.players = p.clone();
                dirty = true;
            }
            if dirty {
                screen.mark_dirty();
            }
        }
    }
}

impl ApplicationHandler<()> for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        for screen in &mut self.screens {
            screen.resumed(event_loop);
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, window_id: WindowId, event: WindowEvent) {
        let Some(screen) = self.screens.iter_mut().find(|s| s.window_id == Some(window_id)) else { return };
        screen.window_event(event);
        if screen.desk.quit {
            event_loop.exit();
        } else if screen.dirty || screen.needs_present {
            screen.redraw();
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let now = Instant::now();
        self.drain_platform();
        let clicks = present::take_outside_clicks();
        for screen in &mut self.screens {
            for (x, y, right) in &clicks {
                screen.outside_click(*x, *y, *right, now);
            }
        }
        let mut wake: Option<Instant> = None;
        for screen in &mut self.screens {
            screen.poll(now);
            if screen.desk.quit {
                event_loop.exit();
                return;
            }
            let w = screen.wake_at(now);
            wake = Some(wake.map_or(w, |x| x.min(w)));
        }
        if let Some(wake) = wake {
            event_loop.set_control_flow(ControlFlow::WaitUntil(wake));
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use smooth_core::rect;

    #[test]
    fn hover_overlay_blends_premultiplied_alpha() {
        let mut clear = vec![0u8; 4];
        compose::fill_solid(&mut clear, 1, 1, rect(0.0, 0.0, 1.0, 1.0), 0.0, 1.0, [1.0, 1.0, 1.0, 0.16]);
        assert!(clear[3] > 30 && clear[3] < 50);
        assert_eq!(clear[0], clear[3]);
        let mut solid = vec![10u8, 20, 30, 255];
        compose::fill_solid(&mut solid, 1, 1, rect(0.0, 0.0, 1.0, 1.0), 0.0, 1.0, [1.0, 1.0, 1.0, 0.16]);
        assert_eq!(solid[3], 255);
        assert!(solid[0] > 10 && solid[1] > 20 && solid[2] > 30);
    }

    #[test]
    fn window_origin_sits_on_the_chosen_edge() {
        let work = WorkArea { x: 10, y: 20, w: 1000, h: 800 };
        assert_eq!(window_origin_for(work, 1.0, Edge::Bottom, 500, 120), (10, 700));
        assert_eq!(window_origin_for(work, 1.0, Edge::Top, 500, 120), (10, 20));
        assert_eq!(window_origin_for(work, 1.0, Edge::Left, 120, 500), (10, 20));
        assert_eq!(window_origin_for(work, 1.0, Edge::Right, 120, 500), (890, 20));
        assert_eq!(window_origin_for(work, 2.0, Edge::Bottom, 1000, 240), (20, 1400));
    }

    #[test]
    fn second_click_closes_what_grew_over_the_button() {
        let from = (500.0, 300.0);
        assert!(clicked_again(from, (502.0, 299.0), Duration::from_millis(200), false));
        assert!(!clicked_again(from, (502.0, 299.0), Duration::from_secs(3), false));
        assert!(clicked_again(from, (502.0, 299.0), Duration::from_secs(3), true));
        assert!(!clicked_again(from, (510.0, 300.0), Duration::from_millis(200), true));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn visible_work_area_matches_each_screen_and_uses_quartz_coordinates() {
        let screens: serde_json::Value =
            serde_json::from_str(r#"[{"fx":0,"fy":0,"fw":1800,"fh":1169,"vx":0,"vy":52,"vw":1800,"vh":1078},{"fx":-1920,"fy":89,"fw":1920,"fh":1080,"vx":-1920,"vy":89,"vw":1920,"vh":1080}]"#)
                .unwrap();
        let main = os::util::Monitor { id: 1, name: "main".into(), x: 0, y: 0, w: 1800, h: 1169, scale: 1.0, primary: true };
        assert_eq!(parse_visible_work_area(&main, &screens), Some(WorkArea { x: 0, y: 39, w: 1800, h: 1078 }));
        let secondary = os::util::Monitor { id: 2, name: "side".into(), x: -1920, y: 0, w: 1920, h: 1080, scale: 1.0, primary: false };
        assert_eq!(parse_visible_work_area(&secondary, &screens), Some(WorkArea { x: -1920, y: 0, w: 1920, h: 1080 }));
        let absent = os::util::Monitor { id: 3, name: "gone".into(), x: 4000, y: 0, w: 1920, h: 1080, scale: 1.0, primary: false };
        assert_eq!(parse_visible_work_area(&absent, &screens), None);
    }

    #[test]
    fn bars_are_created_only_for_the_configured_screens() {
        let monitors = vec![
            os::util::Monitor { id: 10, name: "main".into(), x: 0, y: 0, w: 1800, h: 1169, scale: 1.0, primary: true },
            os::util::Monitor { id: 20, name: "side".into(), x: -1920, y: 0, w: 1920, h: 1080, scale: 1.0, primary: false },
            os::util::Monitor { id: 30, name: "off".into(), x: 1800, y: 0, w: 1920, h: 1080, scale: 1.0, primary: false },
        ];
        let ids = |v: Vec<os::util::Monitor>| v.into_iter().map(|m| m.id).collect::<Vec<_>>();
        assert_eq!(ids(active_bar_monitors(&monitors, &[10, 20])), vec![10, 20]);
        assert_eq!(ids(active_bar_monitors(&monitors, &[30])), vec![30]);
        assert_eq!(ids(active_bar_monitors(&monitors, &[])), Vec::<isize>::new());
    }

    #[test]
    fn fade_curve_matches_smooth_cubic_bezier() {
        assert_eq!(compose::ease_bezier(0.0), 0.0);
        assert!((compose::ease_bezier(1.0) - 1.0).abs() < 1e-3);
        assert!(compose::ease_bezier(0.25) > 0.5);
        assert!(compose::ease_bezier(0.5) < compose::ease_bezier(0.75));
    }

    #[test]
    fn motion_follows_config_and_reduced_motion() {
        let mut st = State::new(smooth_core::config::Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        st.look.animations = true;
        st.cfg.look.animations = smooth_core::config::Animations::On;
        st.cfg.look.saving = smooth_core::config::Saving::Never;
        assert!(!motion(&st).reduced);
        st.cfg.look.animations = smooth_core::config::Animations::Off;
        assert!(motion(&st).reduced);
    }
}
