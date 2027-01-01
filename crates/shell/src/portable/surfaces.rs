use crate::arrange::{self, Slot};
use crate::render::{Layer, Layers, SpriteLayer, SurfaceLayer};
use crate::state::{State, What};
use crate::views;
use smooth_compose::painter::Shared;
use smooth_compose::Gfx;
use smooth_core::color::Color;
use smooth_core::config::{Edge, Island};
use smooth_core::{rect, Rect};
use smooth_motion::{Animated, Motion, Spring};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::{Duration, Instant};

pub fn px_rect(r: Rect, k: f32) -> Rect {
    let (x, y) = ((r.x * k).round(), (r.y * k).round());
    rect(x, y, (r.right() * k).round() - x, (r.bottom() * k).round() - y)
}

fn rgba(c: Color, alpha: f32) -> [f32; 4] {
    [c.r, c.g, c.b, c.a * alpha]
}

fn hover_neighbors(a: Rect, r: Rect) -> bool {
    let dx = (a.cx() - r.cx()).abs();
    let dy = (a.cy() - r.cy()).abs();
    (a.w - r.w).abs() <= 1.0 && dx.min(dy) < 1.0 && dx.hypot(dy) < r.w.max(r.h) * 1.6
}

pub fn to_the_edge(st: &State, sh: &Shared, i: Island, r: Rect, screen: (f32, f32)) -> Rect {
    let edge = st.cfg.bar.edge;
    let margin = st.cfg.bar.distance + 1.0;
    let s = edge.seat(screen, r);
    let whole = edge.turn(screen).0;
    let (mut from, mut to, mut deep) = (s.at, s.end(), s.off + s.deep * 0.5);
    if i == Island::Pill && edge.upright() {
        let half = views::bar::pill_slot(st, sh) * 0.5;
        from = from.min(s.middle() - half);
        to = to.max(s.middle() + half);
        deep = s.off.min(st.cfg.bar.distance) + views::bar::PILL_H;
    }
    if from < margin {
        from = 0.0;
    }
    if to > whole - margin {
        to = whole;
    }
    edge.place(screen, smooth_core::layout::Seat { at: from, len: to - from, off: 0.0, deep })
}

fn source_rect(st: &State, w: &What, layers: &Layers) -> Option<(Island, Rect)> {
    let edge = st.cfg.bar.edge;
    let i = arrange::panel_owner(w).filter(|i| edge.upright() && *w != What::Start && layers.surfaces.iter().any(|l| l.slot == Slot::Bar(*i)))?;
    layers.surfaces.iter().find(|l| l.slot == Slot::Bar(i)).map(|l| (i, l.rect))
}

struct Track {
    from: f32,
    to: f32,
    start: Instant,
    dur: Duration,
    delay: Duration,
    linear: bool,
}

impl Track {
    fn new(from: f32, to: f32, dur: Duration, delay: Duration, linear: bool, now: Instant) -> Self {
        Self { from, to, start: now, dur, delay, linear }
    }

    fn value(&self, now: Instant) -> f32 {
        if self.dur.is_zero() {
            return self.to;
        }
        let el = now.saturating_duration_since(self.start);
        if el <= self.delay {
            return self.from;
        }
        let t = el.saturating_sub(self.delay).as_secs_f32() / self.dur.as_secs_f32();
        let e = if self.linear { t.clamp(0.0, 1.0) } else { super::compose::ease_bezier(t) };
        self.from + (self.to - self.from) * e
    }

    fn done(&self, now: Instant) -> bool {
        self.dur.is_zero() || now >= self.start + self.delay + self.dur
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ShapePhys {
    pub px: f32,
    pub py: f32,
    pub w: f32,
    pub h: f32,
    pub r: f32,
}

impl ShapePhys {
    fn from_logical(r: Rect, radius: f32, scale: f32, anchor: (f32, f32)) -> Self {
        let p = px_rect(r, scale);
        Self { px: p.x + p.w * anchor.0, py: p.y + p.h * anchor.1, w: p.w, h: p.h, r: radius * scale }
    }

    fn rect(&self, anchor: (f32, f32)) -> Rect {
        rect(self.px - self.w * anchor.0, self.py - self.h * anchor.1, self.w, self.h)
    }
}

#[derive(Clone, Copy)]
pub struct GlassShape {
    v: [Animated; 5],
    pub anchor: (f32, f32),
}

impl GlassShape {
    fn new(t: ShapePhys, anchor: (f32, f32)) -> Self {
        Self { v: [Animated::new(t.px), Animated::new(t.py), Animated::new(t.w), Animated::new(t.h), Animated::new(t.r)], anchor }
    }

    fn target_shape(&self) -> ShapePhys {
        ShapePhys { px: self.v[0].target(), py: self.v[1].target(), w: self.v[2].target(), h: self.v[3].target(), r: self.v[4].target() }
    }

    pub fn shape(&self, now: Instant) -> ShapePhys {
        ShapePhys { px: self.v[0].value(now), py: self.v[1].value(now), w: self.v[2].value(now), h: self.v[3].value(now), r: self.v[4].value(now) }
    }

    fn set(&mut self, t: ShapePhys) {
        for (a, v) in self.v.iter_mut().zip([t.px, t.py, t.w, t.h, t.r]) {
            a.set(v);
        }
    }

    fn move_to(&mut self, t: ShapePhys, spring: Option<Spring>, now: Instant) {
        let target = [t.px, t.py, t.w, t.h, t.r];
        for (a, to) in self.v.iter_mut().zip(target) {
            if a.target() == to && (spring.is_some() || a.settled(now)) {
                continue;
            }
            a.go(now, to, spring);
        }
    }

    fn left(&self, now: Instant) -> Duration {
        self.v.iter().map(|a| a.left(now, 1.0)).max().unwrap_or_default()
    }

    fn settled(&self, now: Instant) -> bool {
        self.v.iter().all(|a| a.settled(now))
    }
}

struct FrameAnim {
    x: Animated,
    y: Animated,
    w: Animated,
    h: Animated,
    radius: f32,
    line: f32,
    alpha: Track,
    target_rect: Option<Rect>,
    hiding_until: Option<Instant>,
}

impl FrameAnim {
    fn new(line: f32, now: Instant) -> Self {
        Self {
            x: Animated::new(0.0),
            y: Animated::new(0.0),
            w: Animated::new(0.0),
            h: Animated::new(0.0),
            radius: 0.0,
            line,
            alpha: Track::new(0.0, 0.0, Duration::ZERO, Duration::ZERO, false, now),
            target_rect: None,
            hiding_until: None,
        }
    }

    fn shown_rect(&self) -> Option<Rect> {
        self.target_rect.filter(|_| self.hiding_until.is_none())
    }

    fn seen(&self, now: Instant) -> Option<Rect> {
        if self.hiding_until.is_none_or(|end| now < end) {
            self.target_rect
        } else {
            None
        }
    }

    fn go(&mut self, r: Rect, radius: f32, on: Option<Spring>, time: Duration, now: Instant) {
        let was = self.seen(now);
        let shown = self.shown_rect().is_some();
        self.target_rect = Some(r);
        self.hiding_until = None;
        if !shown {
            self.alpha = Track::new(self.alpha.value(now), 1.0, time, Duration::ZERO, false, now);
        }
        if was == Some(r) {
            return;
        }
        let i = self.line * 0.5;
        let a = r.inset(i, i);
        self.radius = (radius - i).max(0.0).min(a.w * 0.5).min(a.h * 0.5);
        let vals = [a.x, a.y, a.w, a.h];
        for (v, to) in [&mut self.x, &mut self.y, &mut self.w, &mut self.h].into_iter().zip(vals) {
            if on.is_some() && was.is_some() {
                v.go(now, to, on);
            } else {
                v.set(to);
            }
        }
    }

    fn squeeze(&mut self, by: f32, on: Option<Spring>, now: Instant) {
        if let Some(r) = self.shown_rect() {
            let i = self.line * 0.5 + by;
            let a = r.inset(i, i);
            for (v, to) in [&mut self.x, &mut self.y, &mut self.w, &mut self.h].into_iter().zip([a.x, a.y, a.w, a.h]) {
                v.go(now, to, on);
            }
        }
    }

    fn hide_after(&mut self, time: Duration, wait: Duration, now: Instant) {
        let Some(r) = self.target_rect else { return };
        let gone = now + wait + time;
        if self.hiding_until.is_some_and(|t| t <= gone) {
            return;
        }
        self.hiding_until = Some(gone);
        self.target_rect = Some(r);
        self.alpha = Track::new(self.alpha.value(now), 0.0, time, wait, false, now);
    }

    fn clear_if_done(&mut self, now: Instant) {
        if self.hiding_until.is_some_and(|t| now >= t) && self.alpha.done(now) {
            self.target_rect = None;
            self.hiding_until = None;
        }
    }

    fn rect(&self, now: Instant) -> Rect {
        rect(self.x.value(now), self.y.value(now), self.w.value(now), self.h.value(now))
    }

    fn active(&self, now: Instant) -> bool {
        !self.alpha.done(now) || !self.x.settled(now) || !self.y.settled(now) || !self.w.settled(now) || !self.h.settled(now)
    }
}

struct PopAnim {
    alpha: Track,
    zoom: Track,
}

struct PageEnter {
    alpha: Track,
    zoom: Track,
    until: Instant,
}

struct OldSprite {
    layer: Layer,
    cx: f32,
    cy: f32,
    w: f32,
    h: f32,
    deg: f32,
}

struct OldPage {
    layer: Layer,
    off_x: f32,
    off_y: f32,
    page_size: (f32, f32),
    alpha: Track,
    sprites: Vec<OldSprite>,
}

struct OldBody {
    layer: Layer,
    alpha: Track,
    off_x: f32,
    off_y: f32,
    vp: Rect,
}

struct OldLiveSprites {
    items: Vec<OldSprite>,
    alpha: Track,
    scale: Track,
}

struct LiveSprite {
    x: Animated,
    y: Animated,
    poke: Animated,
    enter_alpha: Option<Track>,
    enter_scale: Option<Animated>,
    turn: Option<Animated>,
}

struct BloomFx {
    slot: Slot,
    r: Rect,
    radius: f32,
    at: (f32, f32),
    col: [f32; 4],
    start: Instant,
    dur: Duration,
}

pub struct SurfaceState {
    pub what: What,
    key: views::Key,
    pub shape: GlassShape,
    prev_rect: Rect,
    pub root_center: (f32, f32),
    pop: Option<PopAnim>,
    glass_alpha: Option<Track>,
    enter: Option<PageEnter>,
    body_alpha: Option<Track>,
    old: Vec<OldPage>,
    old_bodies: Vec<OldBody>,
    old_sprites: Vec<OldLiveSprites>,
    press: Animated,
    lift: [Animated; 2],
    sprites: HashMap<String, LiveSprite>,
    ring: FrameAnim,
    dots: HashMap<String, (FrameAnim, [f32; 3])>,
}

impl SurfaceState {
    #[allow(clippy::too_many_arguments)]
    fn new(what: What, key: views::Key, rect_logical: Rect, radius: f32, scale: f32, anchor: (f32, f32), pop_from: (f32, f32), now: Instant) -> Self {
        let target = ShapePhys::from_logical(rect_logical, radius, scale, anchor);
        Self {
            what,
            key,
            shape: GlassShape::new(target, anchor),
            prev_rect: rect_logical,
            root_center: (pop_from.0 * scale, pop_from.1 * scale),
            pop: None,
            glass_alpha: None,
            enter: None,
            body_alpha: None,
            old: Vec::new(),
            old_bodies: Vec::new(),
            old_sprites: Vec::new(),
            press: Animated::new(1.0),
            lift: [Animated::new(0.0), Animated::new(0.0)],
            sprites: HashMap::new(),
            ring: FrameAnim::new(2.0 * scale, now),
            dots: HashMap::new(),
        }
    }

    fn is_island(&self) -> bool {
        matches!(self.what, What::Island(_))
    }

    fn full_static(&self, now: Instant) -> bool {
        self.shape.settled(now)
            && self.pop.is_none()
            && self.enter.is_none()
            && self.glass_alpha.is_none()
            && self.old.is_empty()
            && self.old_bodies.is_empty()
            && (self.press.value(now) - 1.0).abs() < 0.001
            && self.lift[0].value(now).abs() < 0.01
            && self.lift[1].value(now).abs() < 0.01
    }
}

struct FoldLeave {
    shape: GlassShape,
    layer: Layer,
    off_x: f32,
    off_y: f32,
    page_size: (f32, f32),
    sprites: Vec<OldSprite>,
    content_alpha: Track,
    glass_alpha: Track,
}

struct PopOutLeave {
    layer: Layer,
    base_off_x: f32,
    base_off_y: f32,
    base_scale: f32,
    alpha: Track,
    factor: Track,
    center: (f32, f32),
}

enum LeaveKind {
    PopOut(Box<PopOutLeave>),
    Fold(Box<FoldLeave>),
}

struct LeavingSurface {
    slot: Slot,
    kind: LeaveKind,
    until: Instant,
}

pub struct Hit {
    pub slot: Slot,
    pub index: Option<usize>,
}

pub struct Engine {
    pub states: HashMap<Slot, SurfaceState>,
    leaving: Vec<LeavingSurface>,
    hovers: HashMap<Slot, FrameAnim>,
    hovered_spot: Option<(Slot, usize, String)>,
    blooms: Vec<BloomFx>,
    pressed: Option<(Slot, Option<String>)>,
    lens_along: f32,
    lens_k: Track,
    lens_active: bool,
    started: Instant,
}

fn merge_layers(a: &Layer, b: Option<&Layer>) -> Layer {
    let mut pixels = a.pixels.clone();
    if let Some(b) = b {
        super::compose::blit_over(&mut pixels, a.w, a.h, &b.pixels, b.w, b.h, 0, 0);
    }
    Layer { px: a.px, py: a.py, w: a.w, h: a.h, pixels, spots: Vec::new() }
}

fn page_enter(motion: Motion, now: Instant) -> Option<PageEnter> {
    let into = motion.content_in();
    if into.is_zero() || motion.reduced {
        return None;
    }
    let delay = motion.content_out() / 2;
    let alpha = Track::new(0.0, 1.0, into, delay, false, now);
    let zoom = Track::new(0.95, 1.0, into * 3, Duration::ZERO, false, now);
    Some(PageEnter { alpha, zoom, until: (now + delay + into).max(now + into * 3) })
}

#[allow(clippy::too_many_arguments)]
fn sprite_pose(s: &SpriteLayer, live: &LiveSprite, edge: Edge, lens_k: f32, lens_along: f32, grows: f32, scale: f32, now: Instant) -> (f32, f32, f32, f32, f32) {
    let base_w = s.rect.w * scale;
    let base_h = s.rect.h * scale;
    let down = edge.upright();
    let lens = if s.magnify && lens_k > 0.0001 {
        let center = if down { live.y.value(now) + base_h * 0.5 } else { live.x.value(now) + base_w * 0.5 };
        let near = (1.0 - (center - lens_along).abs() / (92.0 * scale)).max(0.0);
        let smooth = near * near * (3.0 - 2.0 * near);
        1.0 + lens_k * (grows - 1.0) * smooth
    } else {
        1.0
    };
    let inner_scale = live.poke.value(now) * live.enter_scale.as_ref().map_or(1.0, |a| a.value(now));
    let g1p = if s.turns { (0.5, 0.5) } else { edge.anchor() };
    let g2p = edge.anchor();
    let g1 = (base_w * g1p.0, base_h * g1p.1);
    let g2 = (base_w * g2p.0, base_h * g2p.1);
    let deg = live.turn.as_ref().map_or(0.0, |t| t.value(now));
    let rad = deg.to_radians();
    let (cos, sin) = (rad.cos(), rad.sin());
    let dx = (base_w * 0.5 - g1.0) * inner_scale;
    let dy = (base_h * 0.5 - g1.1) * inner_scale;
    let c1 = (g1.0 + dx * cos - dy * sin, g1.1 + dx * sin + dy * cos);
    let c2 = (g2.0 + (c1.0 - g2.0) * lens, g2.1 + (c1.1 - g2.1) * lens);
    (live.x.value(now) + c2.0, live.y.value(now) + c2.1, base_w * inner_scale * lens, base_h * inner_scale * lens, deg)
}

fn sprite_alpha(live: &LiveSprite, now: Instant) -> f32 {
    live.enter_alpha.as_ref().map_or(1.0, |t| t.value(now))
}

struct FrameMap {
    pin_x: f32,
    pin_y: f32,
    gx: f32,
    gy: f32,
    z: f32,
    s_root: f32,
    cx: f32,
    cy: f32,
    lift_x: f32,
    lift_y: f32,
    page_alpha: f32,
    root_alpha: f32,
    glass_root: Rect,
    glass_r_root: f32,
}

impl FrameMap {
    #[allow(clippy::too_many_arguments)]
    fn new(cur: ShapePhys, page_w: f32, page_h: f32, z: f32, s_root: f32, root_center: (f32, f32), lift: (f32, f32), page_alpha: f32, root_alpha: f32, anchor: (f32, f32)) -> Self {
        Self {
            pin_x: cur.px - page_w * anchor.0,
            pin_y: cur.py - page_h * anchor.1,
            gx: cur.px,
            gy: cur.py,
            z,
            s_root,
            cx: root_center.0,
            cy: root_center.1,
            lift_x: lift.0,
            lift_y: lift.1,
            page_alpha,
            root_alpha,
            glass_root: cur.rect(anchor),
            glass_r_root: cur.r,
        }
    }

    fn from_state(state: &SurfaceState, layer: &SurfaceLayer, now: Instant, scale: f32) -> Self {
        let cur = state.shape.shape(now);
        let p = px_rect(layer.rect, scale);
        Self::new(
            cur,
            p.w,
            p.h,
            state.enter.as_ref().map_or(1.0, |e| e.zoom.value(now)),
            state.press.value(now) * state.pop.as_ref().map_or(1.0, |p| p.zoom.value(now)),
            state.root_center,
            (state.lift[0].value(now), state.lift[1].value(now)),
            state.enter.as_ref().map_or(1.0, |e| e.alpha.value(now)),
            state.glass_alpha.as_ref().map_or(1.0, |t| t.value(now)) * state.pop.as_ref().map_or(1.0, |p| p.alpha.value(now)),
            state.shape.anchor,
        )
    }

    fn for_old(state: &SurfaceState, size: (f32, f32), page_alpha: f32, now: Instant) -> Self {
        Self::new(
            state.shape.shape(now),
            size.0,
            size.1,
            1.0,
            state.press.value(now),
            state.root_center,
            (state.lift[0].value(now), state.lift[1].value(now)),
            page_alpha,
            state.glass_alpha.as_ref().map_or(1.0, |t| t.value(now)) * state.pop.as_ref().map_or(1.0, |p| p.alpha.value(now)),
            state.shape.anchor,
        )
    }

    fn pt(&self, x: f32, y: f32) -> (f32, f32) {
        let zx = self.gx + (self.pin_x + x - self.gx) * self.z;
        let zy = self.gy + (self.pin_y + y - self.gy) * self.z;
        (self.cx + (zx - self.cx) * self.s_root + self.lift_x, self.cy + (zy - self.cy) * self.s_root + self.lift_y)
    }

    fn root_pt(&self, rx: f32, ry: f32) -> (f32, f32) {
        (self.cx + (rx - self.cx) * self.s_root + self.lift_x, self.cy + (ry - self.cy) * self.s_root + self.lift_y)
    }

    fn rect(&self, r: Rect) -> Rect {
        let a = self.pt(r.x, r.y);
        let b = self.pt(r.right(), r.bottom());
        rect(a.0.min(b.0), a.1.min(b.1), (b.0 - a.0).abs(), (b.1 - a.1).abs())
    }

    fn factor(&self) -> f32 {
        self.z * self.s_root
    }

    fn glass_clip(&self) -> Option<(Rect, f32)> {
        let a = self.root_pt(self.glass_root.x, self.glass_root.y);
        let b = self.root_pt(self.glass_root.right(), self.glass_root.bottom());
        Some((rect(a.0.min(b.0), a.1.min(b.1), (b.0 - a.0).abs(), (b.1 - a.1).abs()), self.glass_r_root * self.s_root))
    }
}

impl Engine {
    pub fn new(now: Instant) -> Self {
        Self {
            states: HashMap::new(),
            leaving: Vec::new(),
            hovers: HashMap::new(),
            hovered_spot: None,
            blooms: Vec::new(),
            pressed: None,
            lens_along: 0.0,
            lens_k: Track::new(0.0, 0.0, Duration::ZERO, Duration::ZERO, true, now),
            lens_active: false,
            started: now,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn initial_build(&mut self, st: &State, layers: &Layers, mode: Motion, scale: f32, now: Instant, start_open: bool) {
        self.states.clear();
        self.leaving.clear();
        self.hovers.clear();
        self.hovered_spot = None;
        for layer in &layers.surfaces {
            let mut state = SurfaceState::new(layer.what.clone(), layer.key.clone(), layer.rect, layer.radius, scale, layer.anchor, layer.pop_from, now);
            self.sync_sprites(&mut state, layer, None, st, scale, now, mode, true, start_open);
            self.sync_ring_and_dots(&mut state, layer, mode, scale, now, true);
            self.states.insert(layer.slot, state);
        }
    }

    fn snapshot_old_sprites(&self, state: &SurfaceState, layer: &SurfaceLayer, st: &State, scale: f32, now: Instant) -> Vec<OldSprite> {
        let edge = st.cfg.bar.edge;
        let grows = st.cfg.bar.grows();
        let lk = self.lens_k.value(now);
        layer
            .sprites
            .iter()
            .filter_map(|s| {
                let live = state.sprites.get(&s.key)?;
                let (cx, cy, w, h, deg) = sprite_pose(s, live, edge, lk, self.lens_along, grows, scale, now);
                Some(OldSprite { layer: s.layer.clone(), cx, cy, w, h, deg })
            })
            .collect()
    }

    #[allow(clippy::too_many_arguments)]
    fn sync_sprites(&self, state: &mut SurfaceState, layer: &SurfaceLayer, prev_layer: Option<&SurfaceLayer>, st: &State, scale: f32, now: Instant, mode: Motion, fresh_page: bool, start_open: bool) {
        let first = state.sprites.is_empty();
        let mut old_map = std::mem::take(&mut state.sprites);
        for s in &layer.sprites {
            let rx = s.rect.x * scale;
            let ry = s.rect.y * scale;
            if let Some(mut live) = old_map.remove(&s.key) {
                if mode.reduced {
                    live.x.set(rx);
                    live.y.set(ry);
                } else {
                    live.x.go(now, rx, mode.follow());
                    live.y.go(now, ry, mode.follow());
                }
                if let Some(turn) = live.turn.as_mut() {
                    turn.go(now, if start_open { 90.0 } else { 0.0 }, if mode.reduced { None } else { mode.panel() });
                }
                state.sprites.insert(s.key.clone(), live);
            } else {
                let mut live = LiveSprite {
                    x: Animated::new(rx),
                    y: Animated::new(ry),
                    poke: Animated::new(1.0),
                    enter_alpha: None,
                    enter_scale: None,
                    turn: if s.turns { Some(Animated::new(if start_open { 90.0 } else { 0.0 })) } else { None },
                };
                live.x.set(rx);
                live.y.set(ry);
                if !first && !fresh_page && !mode.reduced {
                    live.enter_alpha = Some(Track::new(0.0, 1.0, mode.content_in(), Duration::ZERO, false, now));
                    let mut sc = Animated::new(0.35);
                    sc.go(now, 1.0, mode.bounce());
                    live.enter_scale = Some(sc);
                }
                state.sprites.insert(s.key.clone(), live);
            }
        }
        if !mode.reduced {
            let mut old_items = Vec::new();
            for (key, l) in &old_map {
                if let Some(prev_l) = prev_layer {
                    if let Some(sprite_layer) = prev_l.sprites.iter().find(|s| &s.key == key) {
                        let (cx, cy, w, h, deg) = sprite_pose(sprite_layer, l, st.cfg.bar.edge, self.lens_k.value(now), self.lens_along, st.cfg.bar.grows(), scale, now);
                        old_items.push(OldSprite { layer: sprite_layer.layer.clone(), cx, cy, w, h, deg });
                    }
                }
            }
            if !old_items.is_empty() {
                state.old_sprites.push(OldLiveSprites {
                    items: old_items,
                    alpha: Track::new(1.0, 0.0, mode.popover(), Duration::ZERO, false, now),
                    scale: Track::new(1.0, 0.4, mode.popover(), Duration::ZERO, false, now),
                });
            }
        }
    }

    fn sync_ring_and_dots(&self, state: &mut SurfaceState, layer: &SurfaceLayer, mode: Motion, scale: f32, now: Instant, instant: bool) {
        if let Some((r, q)) = layer.ring {
            let local = rect(r.x - layer.rect.x, r.y - layer.rect.y, r.w, r.h);
            let phys = px_rect(local, scale);
            state.ring.go(phys, q * scale, if instant || mode.reduced { None } else { mode.follow() }, Duration::ZERO, now);
        } else if state.ring.shown_rect().is_some() {
            state.ring.hide_after(Duration::ZERO, Duration::ZERO, now);
        }
        let mut seen: HashSet<String> = HashSet::new();
        for d in &layer.dots {
            seen.insert(d.key.clone());
            let local = rect(d.rect.x - layer.rect.x, d.rect.y - layer.rect.y, d.rect.w, d.rect.h);
            let r = px_rect(local, scale);
            let spring = if instant || mode.reduced { None } else { mode.follow() };
            let time = if instant || mode.reduced { Duration::ZERO } else { mode.content_in() };
            state.dots.entry(d.key.clone()).or_insert_with(|| (FrameAnim::new(0.0, now), [d.color.r, d.color.g, d.color.b])).0.go(r, r.h * 0.5, spring, time, now);
            if let Some(entry) = state.dots.get_mut(&d.key) {
                entry.1 = [d.color.r, d.color.g, d.color.b];
            }
        }
        for (k, (f, _)) in state.dots.iter_mut() {
            if !seen.contains(k) {
                f.hide_after(mode.popover(), Duration::ZERO, now);
            }
        }
    }
}

impl Engine {
    #[allow(clippy::too_many_arguments)]
    fn snapshot_full(&self, layer: &SurfaceLayer, state: &SurfaceState, st: &State, scale: f32, now: Instant) -> (Layer, (f32, f32), f32) {
        let map = FrameMap::from_state(state, layer, now, scale);
        let target_p = px_rect(layer.rect, scale);
        let off_x = layer.full.px as f32 - target_p.x;
        let off_y = layer.full.py as f32 - target_p.y;
        let mut pixels = layer.full.pixels.clone();
        for s in &layer.sprites {
            if let Some(live) = state.sprites.get(&s.key) {
                let (cx, cy, w, h, deg) = sprite_pose(s, live, st.cfg.bar.edge, self.lens_k.value(now), self.lens_along, st.cfg.bar.grows(), scale, now);
                super::compose::draw_sprite_affine(&mut pixels, layer.full.w, layer.full.h, &s.layer.pixels, s.layer.w, s.layer.h, cx - off_x, cy - off_y, w, h, deg, sprite_alpha(live, now));
            }
        }
        let bmp = Layer { px: 0, py: 0, w: layer.full.w, h: layer.full.h, pixels, spots: Vec::new() };
        (bmp, map.pt(off_x, off_y), map.factor())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn sync(&mut self, st: &State, prev_layers: Option<&Layers>, new_layers: &Layers, initial: bool, has_open_panel: bool, start_open: bool, now: Instant, mode: Motion, scale: f32) {
        let mut prev_states = std::mem::take(&mut self.states);
        let prev_leaving = std::mem::take(&mut self.leaving);
        let present: HashSet<Slot> = new_layers.surfaces.iter().map(|l| l.slot).collect();
        let mut leaving: Vec<LeavingSurface> = prev_leaving.into_iter().filter(|l| !present.contains(&l.slot) && now < l.until).collect();
        let mut next: HashMap<Slot, SurfaceState> = HashMap::with_capacity(new_layers.surfaces.len());

        for layer in &new_layers.surfaces {
            let slot = layer.slot;
            let prev_layer = prev_layers.and_then(|pl| pl.surfaces.iter().find(|l| l.slot == slot));
            if let Some(mut state) = prev_states.remove(&slot) {
                if initial {
                    state.shape.anchor = layer.anchor;
                    state.shape.set(ShapePhys::from_logical(layer.rect, layer.radius, scale, layer.anchor));
                    state.old.clear();
                    state.old_bodies.clear();
                    state.old_sprites.clear();
                    state.enter = None;
                    state.pop = None;
                    state.glass_alpha = None;
                    state.body_alpha = None;
                    state.prev_rect = layer.rect;
                    state.what = layer.what.clone();
                    state.key = layer.key.clone();
                    state.sprites.clear();
                    self.sync_sprites(&mut state, layer, prev_layer, st, scale, now, mode, true, start_open);
                    self.sync_ring_and_dots(&mut state, layer, mode, scale, now, true);
                    next.insert(slot, state);
                    continue;
                }

                let target_shape = ShapePhys::from_logical(layer.rect, layer.radius, scale, state.shape.anchor);
                let mut change = views::change(&state.key, &layer.key);
                let other = state.what != layer.what;
                let stays = matches!(layer.what, What::Tip(_)) && (state.prev_rect.cx() - layer.rect.cx()).abs() < 1.0 && state.prev_rect.y == layer.rect.y;
                if change == views::Change::InPlace && other && !stays && !views::flows(&state.what, &layer.what) {
                    change = views::Change::Page;
                }

                let spring = if mode.reduced {
                    None
                } else {
                    match slot {
                        Slot::Bar(_) => {
                            let shrink = layer.rect.w <= state.prev_rect.w && layer.rect.h <= state.prev_rect.h;
                            if !has_open_panel && shrink {
                                mode.retreat()
                            } else {
                                mode.panel()
                            }
                        }
                        _ => {
                            let jump = matches!(layer.what, What::Menu(_)) && state.what != layer.what;
                            let quick = state.what == layer.what || matches!((&state.what, &layer.what), (What::Windows(_), What::Windows(_)));
                            if jump {
                                None
                            } else if quick {
                                mode.follow().or_else(|| mode.panel())
                            } else {
                                mode.panel()
                            }
                        }
                    }
                };

                if !mode.reduced {
                    match change {
                        views::Change::Page => {
                            if let Some(pl) = prev_layer {
                                let composite = merge_layers(&pl.chrome, pl.body.as_ref());
                                let old_p = px_rect(pl.rect, scale);
                                let alpha_now = state.enter.as_ref().map_or(1.0, |e| e.alpha.value(now));
                                let sprites = self.snapshot_old_sprites(&state, pl, st, scale, now);
                                state.old.push(OldPage {
                                    layer: composite,
                                    off_x: pl.chrome.px as f32 - old_p.x,
                                    off_y: pl.chrome.py as f32 - old_p.y,
                                    page_size: (old_p.w, old_p.h),
                                    alpha: Track::new(alpha_now, 0.0, mode.content_out(), Duration::ZERO, false, now),
                                    sprites,
                                });
                            }
                            state.enter = page_enter(mode, now);
                            state.body_alpha = None;
                            state.sprites.clear();
                            self.sync_sprites(&mut state, layer, prev_layer, st, scale, now, mode, true, start_open);
                            self.sync_ring_and_dots(&mut state, layer, mode, scale, now, false);
                        }
                        views::Change::Content => {
                            if matches!(layer.what, What::Island(_)) {
                                if let Some(pl) = prev_layer {
                                    let composite = merge_layers(&pl.chrome, pl.body.as_ref());
                                    let old_p = px_rect(pl.rect, scale);
                                    let time = mode.content_in();
                                    let alpha_now = state.enter.as_ref().map_or(1.0, |e| e.alpha.value(now));
                                    state.old.push(OldPage {
                                        layer: composite,
                                        off_x: pl.chrome.px as f32 - old_p.x,
                                        off_y: pl.chrome.py as f32 - old_p.y,
                                        page_size: (old_p.w, old_p.h),
                                        alpha: Track::new(alpha_now, 0.0, time, time.mul_f32(0.5), false, now),
                                        sprites: self.snapshot_old_sprites(&state, pl, st, scale, now),
                                    });
                                }
                                let into = mode.content_in();
                                state.enter = if into.is_zero() {
                                    None
                                } else {
                                    Some(PageEnter {
                                        alpha: Track::new(0.0, 1.0, into, Duration::ZERO, false, now),
                                        zoom: Track::new(1.0, 1.0, Duration::ZERO, Duration::ZERO, false, now),
                                        until: now + into,
                                    })
                                };
                            } else {
                                if let Some(pl) = prev_layer {
                                    if let Some(b) = &pl.body {
                                        let old_p = px_rect(pl.rect, scale);
                                        state.old_bodies.push(OldBody {
                                            layer: b.clone(),
                                            alpha: Track::new(1.0, 0.0, mode.content_out(), Duration::ZERO, false, now),
                                            off_x: b.px as f32 - old_p.x,
                                            off_y: b.py as f32 - old_p.y,
                                            vp: pl.body_viewport.map_or(Rect::default(), |r| px_rect(r, scale)),
                                        });
                                    }
                                }
                                let into = mode.content_in();
                                state.body_alpha = if into.is_zero() { None } else { Some(Track::new(0.0, 1.0, into, Duration::ZERO, false, now)) };
                            }
                            self.sync_sprites(&mut state, layer, prev_layer, st, scale, now, mode, false, start_open);
                            self.sync_ring_and_dots(&mut state, layer, mode, scale, now, false);
                        }
                        views::Change::InPlace => {
                            self.sync_sprites(&mut state, layer, prev_layer, st, scale, now, mode, false, start_open);
                            self.sync_ring_and_dots(&mut state, layer, mode, scale, now, false);
                        }
                    }
                } else {
                    state.old.clear();
                    state.old_bodies.clear();
                    state.old_sprites.clear();
                    state.enter = None;
                    state.body_alpha = None;
                    state.sprites.clear();
                    self.sync_sprites(&mut state, layer, prev_layer, st, scale, now, mode, true, start_open);
                    self.sync_ring_and_dots(&mut state, layer, mode, scale, now, true);
                }

                state.prev_rect = layer.rect;
                state.what = layer.what.clone();
                state.key = layer.key.clone();
                state.shape.anchor = layer.anchor;
                state.shape.move_to(target_shape, spring, now);
                state.old.retain(|o| !o.alpha.done(now));
                state.old_bodies.retain(|o| !o.alpha.done(now));
                state.old_sprites.retain(|o| !o.alpha.done(now) || !o.scale.done(now));
                next.insert(slot, state);
            } else {
                let mut state = SurfaceState::new(layer.what.clone(), layer.key.clone(), layer.rect, layer.radius, scale, layer.anchor, layer.pop_from, now);
                self.sync_sprites(&mut state, layer, None, st, scale, now, mode, true, start_open);
                self.sync_ring_and_dots(&mut state, layer, mode, scale, now, true);
                if !initial && !mode.reduced {
                    let target_shape = ShapePhys::from_logical(layer.rect, layer.radius, scale, layer.anchor);
                    if let Some((ur, urad)) = layer.unfold_from {
                        state.shape.set(ShapePhys::from_logical(ur, urad, scale, layer.anchor));
                        state.shape.move_to(target_shape, mode.panel(), now);
                        state.enter = page_enter(mode, now);
                        state.glass_alpha = Some(Track::new(0.0, 1.0, mode.content_in(), Duration::ZERO, false, now));
                    } else {
                        let t = if matches!(layer.what, What::Switcher) && !matches!(slot, Slot::Bar(_)) { mode.popover().mul_f32(0.4) } else { mode.popover() };
                        if !t.is_zero() {
                            state.root_center = (layer.pop_from.0 * scale, layer.pop_from.1 * scale);
                            state.pop = Some(PopAnim { alpha: Track::new(0.0, 1.0, t, Duration::ZERO, false, now), zoom: Track::new(0.93, 1.0, t, Duration::ZERO, false, now) });
                        }
                    }
                }
                next.insert(slot, state);
            }
        }

        for (slot, state) in prev_states {
            if initial || mode.reduced {
                continue;
            }
            let page_alpha_now = state.enter.as_ref().map_or(1.0, |e| e.alpha.value(now));
            let glass_root_alpha = state.glass_alpha.as_ref().map_or(1.0, |t| t.value(now)) * state.pop.as_ref().map_or(1.0, |p| p.alpha.value(now));
            if matches!(slot, Slot::Bar(_)) {
                let t = mode.popover();
                if t.is_zero() {
                    continue;
                }
                if let Some(pl) = prev_layers.and_then(|pl| pl.surfaces.iter().find(|l| l.slot == slot)) {
                    let (layer, base_off, base_scale) = self.snapshot_full(pl, &state, st, scale, now);
                    leaving.push(LeavingSurface {
                        slot,
                        kind: LeaveKind::PopOut(Box::new(PopOutLeave {
                            layer,
                            base_off_x: base_off.0,
                            base_off_y: base_off.1,
                            base_scale,
                            alpha: Track::new(glass_root_alpha * page_alpha_now, 0.0, t, Duration::ZERO, false, now),
                            factor: Track::new(1.0, 0.96, t, Duration::ZERO, false, now),
                            center: state.root_center,
                        })),
                        until: now + t,
                    });
                }
                continue;
            }
            if let Some((owner_island, owner_rect)) = source_rect(st, &state.what, new_layers) {
                let icon_shape = ShapePhys::from_logical(owner_rect, views::radius(st, &What::Island(owner_island), (owner_rect.w, owner_rect.h)), scale, state.shape.anchor);
                let mut fold_shape = state.shape;
                fold_shape.move_to(icon_shape, mode.retreat(), now);
                let left = fold_shape.left(now);
                let out = mode.content_out();
                if let Some(pl) = prev_layers.and_then(|pl| pl.surfaces.iter().find(|l| l.slot == slot)) {
                    let composite = merge_layers(&pl.chrome, pl.body.as_ref());
                    let old_p = px_rect(pl.rect, scale);
                    let sprites = self.snapshot_old_sprites(&state, pl, st, scale, now);
                    leaving.push(LeavingSurface {
                        slot,
                        kind: LeaveKind::Fold(Box::new(FoldLeave {
                            shape: fold_shape,
                            layer: composite,
                            off_x: pl.chrome.px as f32 - old_p.x,
                            off_y: pl.chrome.py as f32 - old_p.y,
                            page_size: (old_p.w, old_p.h),
                            sprites,
                            content_alpha: Track::new(page_alpha_now, 0.0, out, Duration::ZERO, false, now),
                            glass_alpha: Track::new(glass_root_alpha, 0.0, left, Duration::ZERO, false, now),
                        })),
                        until: now + left.max(out),
                    });
                }
            } else {
                let t = mode.popover() * 4 / 5;
                if t.is_zero() {
                    continue;
                }
                if let Some(pl) = prev_layers.and_then(|pl| pl.surfaces.iter().find(|l| l.slot == slot)) {
                    let (layer, base_off, base_scale) = self.snapshot_full(pl, &state, st, scale, now);
                    let cur_root_scale = state.pop.as_ref().map_or(1.0, |p| p.zoom.value(now)) * state.press.value(now);
                    leaving.push(LeavingSurface {
                        slot,
                        kind: LeaveKind::PopOut(Box::new(PopOutLeave {
                            layer,
                            base_off_x: base_off.0,
                            base_off_y: base_off.1,
                            base_scale,
                            alpha: Track::new(glass_root_alpha, 0.0, t, Duration::ZERO, false, now),
                            factor: Track::new(cur_root_scale, 0.96, t, Duration::ZERO, false, now),
                            center: state.root_center,
                        })),
                        until: now + t,
                    });
                }
            }
        }

        self.states = next;
        self.leaving = leaving;
    }

    pub fn active(&mut self, now: Instant) -> bool {
        self.blooms.retain(|b| now < b.start + b.dur);
        self.leaving.retain(|l| now < l.until);
        for f in self.hovers.values_mut() {
            f.clear_if_done(now);
        }
        self.hovers.retain(|_, f| f.target_rect.is_some() || f.active(now));
        let mut active = !self.blooms.is_empty() || !self.leaving.is_empty() || self.hovers.values().any(|f| f.active(now)) || !self.lens_k.done(now);
        for state in self.states.values_mut() {
            state.old.retain(|o| !o.alpha.done(now));
            state.old_bodies.retain(|o| !o.alpha.done(now));
            state.old_sprites.retain(|o| !o.alpha.done(now) || !o.scale.done(now));
            if state.pop.as_ref().is_some_and(|p| p.alpha.done(now) && p.zoom.done(now)) {
                state.pop = None;
            }
            if state.enter.as_ref().is_some_and(|e| now >= e.until) {
                state.enter = None;
            }
            if state.glass_alpha.as_ref().is_some_and(|t| t.done(now)) {
                state.glass_alpha = None;
            }
            if state.body_alpha.as_ref().is_some_and(|t| t.done(now)) {
                state.body_alpha = None;
            }
            for f in state.dots.values_mut() {
                f.0.clear_if_done(now);
            }
            state.dots.retain(|_, (f, _)| f.target_rect.is_some() || f.active(now));
            if !state.old.is_empty() || !state.old_bodies.is_empty() || !state.old_sprites.is_empty() {
                active = true;
            }
            if state.pop.is_some() || state.enter.is_some() || state.glass_alpha.is_some() || state.body_alpha.is_some() {
                active = true;
            }
            if !state.shape.settled(now) || !state.press.settled(now) || !state.lift[0].settled(now) || !state.lift[1].settled(now) {
                active = true;
            }
            if state.ring.active(now) || state.dots.values().any(|(f, _)| f.active(now)) {
                active = true;
            }
            for l in state.sprites.values() {
                if !l.x.settled(now)
                    || !l.y.settled(now)
                    || !l.poke.settled(now)
                    || l.enter_alpha.as_ref().is_some_and(|t| !t.done(now))
                    || l.enter_scale.as_ref().is_some_and(|a| !a.settled(now))
                    || l.turn.as_ref().is_some_and(|a| !a.settled(now))
                {
                    active = true;
                    break;
                }
            }
        }
        active
    }
}

impl Engine {
    #[allow(clippy::too_many_arguments)]
    pub fn hit_test(&self, st: &State, sh: &Shared, layers: &Layers, screen: (f32, f32), x: f32, y: f32) -> Option<Hit> {
        let edge = st.cfg.bar.edge;
        let mut slots: Vec<Slot> = vec![Slot::Menu, Slot::Sheet, Slot::Pop, Slot::Note];
        slots.extend(layers.surfaces.iter().filter(|l| matches!(l.slot, Slot::Bar(_)) && !matches!(l.what, What::Island(_))).map(|l| l.slot));
        slots.extend(layers.surfaces.iter().filter(|l| matches!(l.slot, Slot::Bar(_)) && matches!(l.what, What::Island(_))).map(|l| l.slot));
        for slot in slots {
            let Some(layer) = layers.surfaces.iter().find(|l| l.slot == slot) else { continue };
            let f = layer.rect;
            let (lx, ly) = if f.contains(x, y) {
                (x - f.x, y - f.y)
            } else if let What::Island(i) = layer.what {
                if !to_the_edge(st, sh, i, f, screen).contains(x, y) {
                    continue;
                }
                let ((at, _), (len, deep)) = (edge.turn((x - f.x, y - f.y)), edge.turn((f.w, f.h)));
                let inside = if edge.upright() { deep.min(views::bar::PILL_H) } else { deep } * 0.5;
                let at = if (0.0..len).contains(&at) { at } else { at.clamp(inside, (len - inside).max(inside)) };
                let local_r = edge.place((f.w, f.h), smooth_core::layout::Seat { at, off: inside, ..Default::default() });
                (local_r.x, local_r.y)
            } else {
                continue;
            };
            let index = layer.spots.iter().rposition(|s| s.r.contains(f.x + lx, f.y + ly));
            return Some(Hit { slot, index });
        }
        None
    }

    pub fn spot_at(&self, layers: &Layers, hit: &Hit) -> Option<crate::ui::Spot> {
        let layer = layers.surfaces.iter().find(|l| l.slot == hit.slot)?;
        hit.index.and_then(|i| layer.spots.get(i)).cloned()
    }

    pub fn interactive_rects(&self, st: &State, sh: &Shared, layers: &Layers, screen: (f32, f32)) -> Vec<Rect> {
        let mut out = Vec::new();
        if st.cfg.bar.backing == smooth_core::config::Backing::Always {
            out.push(st.cfg.bar.edge.place(screen, smooth_core::layout::Seat { at: -4.0, len: screen.0 + 8.0, off: -4.0, deep: crate::layout::strip(st) + 4.0 }));
        }
        for layer in &layers.surfaces {
            match layer.slot {
                Slot::Tip => continue,
                Slot::Bar(i) if matches!(layer.what, What::Island(_)) => {
                    out.push(to_the_edge(st, sh, i, layer.rect, screen));
                    out.push(layer.rect);
                }
                Slot::Bar(_) | Slot::Pop | Slot::Sheet | Slot::Note | Slot::Menu => {
                    out.push(layer.rect);
                }
            }
        }
        out
    }

    #[allow(clippy::too_many_arguments)]
    pub fn pointer_moved(&mut self, st: &State, sh: &Shared, layers: &Layers, screen: (f32, f32), pointer: Option<(f32, f32)>, mode: Motion, scale: f32, now: Instant) -> bool {
        let hit = pointer.and_then(|(x, y)| self.hit_test(st, sh, layers, screen, x, y));
        let apps = layers.surfaces.iter().find(|l| l.slot == Slot::Bar(Island::Apps));
        let lens_on = pointer.is_some()
            && st.cfg.bar.magnify
            && st.moves()
            && !st.saving()
            && apps.is_some_and(|a| matches!(a.what, What::Island(Island::Apps)))
            && hit.as_ref().is_some_and(|h| h.slot == Slot::Bar(Island::Apps));
        if lens_on {
            if let (Some((x, y)), Some(apps)) = (pointer, apps) {
                self.lens_along = st.cfg.bar.edge.turn((x - apps.rect.x, y - apps.rect.y)).0 * scale;
            }
        }
        self.lens_active = lens_on;
        let lens_target = if lens_on { 1.0 } else { 0.0 };
        if (self.lens_k.to - lens_target).abs() > 0.001 {
            self.lens_k = Track::new(self.lens_k.value(now), lens_target, mode.popover(), Duration::ZERO, true, now);
        }

        let glow = hit.as_ref().and_then(|h| {
            let layer = layers.surfaces.iter().find(|l| l.slot == h.slot)?;
            let idx = h.index?;
            let spot = layer.spots.get(idx)?;
            let q = spot.glow?;
            Some((h.slot, idx, spot.label.clone(), spot.r, q))
        });
        let new_key = glow.as_ref().map(|(slot, idx, label, _, _)| (*slot, *idx, label.clone()));
        if new_key != self.hovered_spot {
            let time = mode.content_in() * 3 / 5;
            if let Some((old_slot, _, _)) = self.hovered_spot.take() {
                let same_slot_with_glow = glow.as_ref().is_some_and(|(s, _, _, _, _)| *s == old_slot);
                if !same_slot_with_glow {
                    if let Some(f) = self.hovers.get_mut(&old_slot) {
                        f.hide_after(time, time.mul_f32(0.5), now);
                    }
                }
            }
            if let Some((slot, idx, label, r, q)) = glow {
                let rp = px_rect(r, scale);
                let near = self.hovers.get(&slot).and_then(|f| f.seen(now)).filter(|prev| hover_neighbors(*prev, rp)).and_then(|_| if mode.reduced { None } else { mode.feedback() });
                self.hovers.entry(slot).or_insert_with(|| FrameAnim::new(0.0, now)).go(rp, q * scale, near, time, now);
                self.hovered_spot = Some((slot, idx, label));
            }
        }
        self.lens_active || !self.lens_k.done(now)
    }

    pub fn clear_hover(&mut self, mode: Motion, now: Instant) {
        let time = mode.content_in() * 3 / 5;
        if let Some((slot, _, _)) = self.hovered_spot.take() {
            if let Some(f) = self.hovers.get_mut(&slot) {
                f.hide_after(time, time.mul_f32(0.5), now);
            }
        }
        self.lens_active = false;
        self.lens_k = Track::new(self.lens_k.value(now), 0.0, mode.popover(), Duration::ZERO, true, now);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn press_down(&mut self, st: &State, layers: &Layers, hit: &Hit, pointer: (f32, f32), mode: Motion, scale: f32, now: Instant) {
        let spot = self.spot_at(layers, hit);
        self.pressed = Some((hit.slot, spot.as_ref().and_then(|s| s.pic.clone())));
        if let Some(state) = self.states.get_mut(&hit.slot) {
            if matches!(hit.slot, Slot::Bar(i) if i != Island::Apps) && state.is_island() {
                let target = state.shape.target_shape().rect(state.shape.anchor);
                state.root_center = (target.cx(), target.cy());
                state.press.go(now, 0.955, if mode.reduced { None } else { mode.feedback() });
            }
            if let Some(pic) = spot.as_ref().and_then(|s| s.pic.as_ref()) {
                if let Some(live) = state.sprites.get_mut(pic) {
                    live.poke.go(now, 0.8, if mode.reduced { None } else { mode.feedback() });
                }
            }
        }
        if let Some(f) = self.hovers.get_mut(&hit.slot) {
            f.squeeze(2.0 * scale, if mode.reduced { None } else { mode.feedback() }, now);
        }
        let bloom_time = mode.bloom();
        if !mode.reduced && !bloom_time.is_zero() {
            if let Some(sp) = &spot {
                if let Some(q) = sp.glow {
                    let c = st.pal.glow;
                    let a = (c.a * 3.2).min(0.5);
                    self.blooms.push(BloomFx {
                        slot: hit.slot,
                        r: px_rect(sp.r, scale),
                        radius: q * scale,
                        at: (pointer.0 * scale, pointer.1 * scale),
                        col: [c.r, c.g, c.b, a],
                        start: now,
                        dur: bloom_time,
                    });
                }
            }
        }
    }

    pub fn press_up(&mut self, mode: Motion, now: Instant) {
        if let Some((slot, pic)) = self.pressed.take() {
            if let Some(state) = self.states.get_mut(&slot) {
                state.press.go(now, 1.0, if mode.reduced { None } else { mode.bounce() });
                if let Some(pic) = pic {
                    if let Some(live) = state.sprites.get_mut(&pic) {
                        live.poke.go(now, 1.0, if mode.reduced { None } else { mode.bounce() });
                    }
                }
            }
        }
        for f in self.hovers.values_mut() {
            f.squeeze(0.0, if mode.reduced { None } else { mode.bounce() }, now);
        }
    }

    pub fn lens_k_value(&self, now: Instant) -> f32 {
        self.lens_k.value(now)
    }
}

fn page_phys(canvas_r: Rect, layer_r: Rect, scale: f32) -> Rect {
    rect((canvas_r.x - layer_r.x) * scale, (canvas_r.y - layer_r.y) * scale, canvas_r.w * scale, canvas_r.h * scale)
}

#[allow(clippy::too_many_arguments)]
fn draw_blit(buf: &mut [u8], bw: u32, bh: u32, layer: &Layer, off_x: f32, off_y: f32, map: &FrameMap, alpha: f32, clip: Option<(Rect, f32)>, inner: Option<Rect>) {
    let f = map.factor();
    super::compose::blit_affine(buf, bw, bh, &layer.pixels, layer.w, layer.h, (f, f), map.pt(off_x, off_y), alpha, clip, inner);
}

#[allow(clippy::too_many_arguments)]
fn blit_glass(gfx: &Rc<Gfx>, st: &State, buf: &mut [u8], bw: u32, bh: u32, scale: f32, layer_glass: &Layer, target_p: Rect, target_r_root: f32, map: &FrameMap) {
    let cur = map.glass_root;
    if (cur.w - target_p.w).abs() < 0.5 && (cur.h - target_p.h).abs() < 0.5 && (map.glass_r_root - target_r_root).abs() < 0.2 {
        let off_root_x = cur.x + (layer_glass.px as f32 - target_p.x);
        let off_root_y = cur.y + (layer_glass.py as f32 - target_p.y);
        let off = map.root_pt(off_root_x, off_root_y);
        let f = map.s_root;
        super::compose::blit_affine(buf, bw, bh, &layer_glass.pixels, layer_glass.w, layer_glass.h, (f, f), off, map.root_alpha, None, None);
        return;
    }
    let r_log = rect(cur.x / scale, cur.y / scale, cur.w / scale, cur.h / scale);
    let rad_log = map.glass_r_root / scale;
    let pad = 34.0 * scale;
    let x0 = (cur.x - pad).floor().clamp(0.0, bw as f32) as i32;
    let y0 = (cur.y - pad).floor().clamp(0.0, bh as f32) as i32;
    let x1 = (cur.right() + pad).ceil().clamp(0.0, bw as f32) as i32;
    let y1 = (cur.bottom() + pad).ceil().clamp(0.0, bh as f32) as i32;
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let (gw, gh) = ((x1 - x0) as u32, (y1 - y0) as u32);
    let scene = (bw as f32 / scale, bh as f32 / scale);
    if let Ok(pixels) = crate::render::glass_bitmap(gfx, st, scale, scene, (x0, y0, gw, gh), r_log, rad_log) {
        let f = map.s_root;
        super::compose::blit_affine(buf, bw, bh, &pixels, gw, gh, (f, f), map.root_pt(x0 as f32, y0 as f32), map.root_alpha, None, None);
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_live_sprites(buf: &mut [u8], bw: u32, bh: u32, sprites: &[SpriteLayer], state: &SurfaceState, map: &FrameMap, edge: Edge, lk: f32, lens_along: f32, grows: f32, scale: f32, now: Instant) {
    for s in sprites {
        let Some(live) = state.sprites.get(&s.key) else { continue };
        let (cx, cy, w, h, deg) = sprite_pose(s, live, edge, lk, lens_along, grows, scale, now);
        let p = map.pt(cx, cy);
        let f = map.factor();
        super::compose::draw_sprite_affine(buf, bw, bh, &s.layer.pixels, s.layer.w, s.layer.h, p.0, p.1, w * f, h * f, deg, sprite_alpha(live, now) * map.page_alpha * map.root_alpha);
    }
}

impl Engine {
    #[allow(clippy::too_many_arguments)]
    fn draw_after_chrome(&self, st: &State, layer: &SurfaceLayer, map: &FrameMap, buf: &mut [u8], layers: &Layers, now: Instant) {
        if let Some(hf) = self.hovers.get(&layer.slot) {
            if hf.seen(now).is_some() {
                let a = hf.alpha.value(now) * map.page_alpha * map.root_alpha;
                if a > 0.001 {
                    let sr = map.rect(hf.rect(now));
                    let rad = hf.radius * map.factor();
                    if st.pal.edge.is_some() {
                        super::compose::stroke_round_rect(buf, layers.w, layers.h, sr, rad, 2.0, 1.0, rgba(st.pal.accent, a));
                    } else {
                        super::compose::fill_solid(buf, layers.w, layers.h, sr, rad, 1.0, rgba(st.pal.glow, a));
                    }
                }
            }
        }
        let target_p = px_rect(layer.rect, layers.scale);
        for b in self.blooms.iter().filter(|b| b.slot == layer.slot) {
            let t = now.saturating_duration_since(b.start).as_secs_f32() / b.dur.as_secs_f32();
            if !(0.0..1.0).contains(&t) {
                continue;
            }
            let r_page = rect(b.r.x - target_p.x, b.r.y - target_p.y, b.r.w, b.r.h);
            let sr = map.rect(r_page);
            let at_s = map.pt(b.at.0 - target_p.x, b.at.1 - target_p.y);
            let m = map.page_alpha * map.root_alpha;
            super::compose::draw_bloom(buf, layers.w, layers.h, sr, b.radius * map.factor(), at_s, [b.col[0], b.col[1], b.col[2], b.col[3] * m], t);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_after_body(&self, st: &State, layer: &SurfaceLayer, state: &SurfaceState, map: &FrameMap, buf: &mut [u8], layers: &Layers, now: Instant, mode: Motion, caret_on: bool) {
        if state.ring.seen(now).is_some() {
            let a = state.ring.alpha.value(now) * map.page_alpha * map.root_alpha;
            if a > 0.001 {
                let sr = map.rect(state.ring.rect(now));
                super::compose::stroke_round_rect(buf, layers.w, layers.h, sr, state.ring.radius * map.factor(), state.ring.line * map.factor(), 1.0, rgba(st.pal.accent, a));
            }
        }
        let alpha = map.page_alpha * map.root_alpha;
        if caret_on {
            if let Some(c) = layer.caret {
                let sr = map.rect(page_phys(c, layer.rect, layers.scale));
                super::compose::fill_solid(buf, layers.w, layers.h, sr, (sr.w.min(sr.h) * 0.5).max(0.5), 1.0, rgba(st.pal.accent, alpha));
            }
        }
        if let Some((wr, col)) = layer.wave {
            let sr = map.rect(page_phys(wr, layer.rect, layers.scale));
            let reduced = mode.reduced;
            let pattern = [0.45, 0.8, 1.0, 0.6, 0.3];
            let t = now.saturating_duration_since(self.started).as_secs_f32();
            for (i, base) in pattern.iter().enumerate() {
                let factor = if reduced { 1.0 } else { 0.72 + 0.28 * (t * 6.0 + i as f32 * 1.15).sin().abs() };
                let h = sr.h * base * factor;
                let bar = rect(sr.x + i as f32 * (sr.w * 0.2), sr.y + sr.h * 0.5 - h * 0.5, (sr.w * 0.12).max(2.0), h);
                super::compose::fill_solid(buf, layers.w, layers.h, bar, bar.w * 0.5, 1.0, rgba(col, alpha));
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_above(&self, state: &SurfaceState, layer: &SurfaceLayer, map: &FrameMap, buf: &mut [u8], layers: &Layers, st: &State, now: Instant) {
        let scale = layers.scale;
        let lk = self.lens_k.value(now);
        let grows = st.cfg.bar.grows();
        let edge = st.cfg.bar.edge;
        for o in &state.old_sprites {
            let sc = o.scale.value(now);
            let a = o.alpha.value(now) * map.page_alpha * map.root_alpha;
            for s in &o.items {
                let p = map.pt(s.cx, s.cy);
                let f = map.factor() * sc;
                super::compose::draw_sprite_affine(buf, layers.w, layers.h, &s.layer.pixels, s.layer.w, s.layer.h, p.0, p.1, s.w * f, s.h * f, s.deg, a);
            }
        }
        draw_live_sprites(buf, layers.w, layers.h, &layer.sprites, state, map, edge, lk, self.lens_along, grows, scale, now);
        for (f, col) in state.dots.values() {
            if f.seen(now).is_none() {
                continue;
            }
            let a = f.alpha.value(now) * map.page_alpha * map.root_alpha;
            if a <= 0.001 {
                continue;
            }
            let sr = map.rect(f.rect(now));
            super::compose::fill_solid(buf, layers.w, layers.h, sr, (sr.w.min(sr.h) * 0.5).max(0.5), 1.0, [col[0], col[1], col[2], a]);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_surface(&self, gfx: &Rc<Gfx>, st: &State, layer: &SurfaceLayer, state: &SurfaceState, buf: &mut [u8], layers: &Layers, now: Instant, mode: Motion, caret_on: bool) {
        if state.full_static(now) {
            super::compose::blit_over(buf, layers.w, layers.h, &layer.full.pixels, layer.full.w, layer.full.h, layer.full.px, layer.full.py);
            let map = FrameMap::from_state(state, layer, now, layers.scale);
            self.draw_after_chrome(st, layer, &map, buf, layers, now);
            self.draw_after_body(st, layer, state, &map, buf, layers, now, mode, caret_on);
            self.draw_above(state, layer, &map, buf, layers, st, now);
            return;
        }
        let scale = layers.scale;
        let map = FrameMap::from_state(state, layer, now, scale);
        let target_p = px_rect(layer.rect, scale);
        let clip = map.glass_clip();
        if !layer.flat {
            blit_glass(gfx, st, buf, layers.w, layers.h, scale, &layer.glass, target_p, layer.radius * scale, &map);
        }
        for old in &state.old {
            let old_map = FrameMap::new(
                state.shape.shape(now),
                old.page_size.0,
                old.page_size.1,
                1.0,
                state.press.value(now) * state.pop.as_ref().map_or(1.0, |p| p.zoom.value(now)),
                state.root_center,
                (state.lift[0].value(now), state.lift[1].value(now)),
                old.alpha.value(now),
                map.root_alpha,
                state.shape.anchor,
            );
            draw_blit(buf, layers.w, layers.h, &old.layer, old.off_x, old.off_y, &old_map, old.alpha.value(now) * map.root_alpha, clip, None);
            for s in &old.sprites {
                let p = old_map.pt(s.cx, s.cy);
                let f = old_map.factor();
                super::compose::draw_sprite_affine(buf, layers.w, layers.h, &s.layer.pixels, s.layer.w, s.layer.h, p.0, p.1, s.w * f, s.h * f, s.deg, old.alpha.value(now) * map.root_alpha);
            }
        }
        let alpha = map.page_alpha * map.root_alpha;
        draw_blit(buf, layers.w, layers.h, &layer.chrome, layer.chrome.px as f32 - target_p.x, layer.chrome.py as f32 - target_p.y, &map, alpha, clip, None);
        self.draw_after_chrome(st, layer, &map, buf, layers, now);
        for ob in &state.old_bodies {
            draw_blit(buf, layers.w, layers.h, &ob.layer, ob.off_x, ob.off_y, &map, ob.alpha.value(now) * map.root_alpha, clip, Some(map.rect(ob.vp)));
        }
        if let (Some(body), Some(bv)) = (&layer.body, &layer.body_viewport) {
            let ba = state.body_alpha.as_ref().map_or(1.0, |t| t.value(now));
            let inner = map.rect(px_rect(*bv, scale));
            draw_blit(buf, layers.w, layers.h, body, body.px as f32 - target_p.x, body.py as f32 - target_p.y, &map, ba * alpha, clip, Some(inner));
        }
        self.draw_after_body(st, layer, state, &map, buf, layers, now, mode, caret_on);
        self.draw_above(state, layer, &map, buf, layers, st, now);
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_leaving(&self, gfx: &Rc<Gfx>, st: &State, l: &LeavingSurface, buf: &mut [u8], layers: &Layers, now: Instant) {
        let scale = layers.scale;
        match &l.kind {
            LeaveKind::PopOut(po) => {
                let f = po.factor.value(now);
                let scale_t = po.base_scale * f;
                let off = (po.center.0 + (po.base_off_x - po.center.0) * f, po.center.1 + (po.base_off_y - po.center.1) * f);
                super::compose::blit_affine(buf, layers.w, layers.h, &po.layer.pixels, po.layer.w, po.layer.h, (scale_t, scale_t), off, po.alpha.value(now), None, None);
            }
            LeaveKind::Fold(fo) => {
                let map = FrameMap::new(fo.shape.shape(now), fo.page_size.0, fo.page_size.1, 1.0, 1.0, (0.0, 0.0), (0.0, 0.0), fo.content_alpha.value(now), fo.glass_alpha.value(now), fo.shape.anchor);
                blit_glass(gfx, st, buf, layers.w, layers.h, scale, &fo.layer, Rect::default(), -1.0, &map);
                draw_blit(buf, layers.w, layers.h, &fo.layer, fo.off_x, fo.off_y, &map, fo.content_alpha.value(now) * fo.glass_alpha.value(now), map.glass_clip(), None);
                for s in &fo.sprites {
                    let p = map.pt(s.cx, s.cy);
                    let a = fo.content_alpha.value(now) * fo.glass_alpha.value(now);
                    super::compose::draw_sprite_affine(buf, layers.w, layers.h, &s.layer.pixels, s.layer.w, s.layer.h, p.0, p.1, s.w, s.h, s.deg, a);
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn compose_full(&self, gfx: &Rc<Gfx>, st: &State, mode: Motion, layers: &Layers, buf: &mut Vec<u8>, now: Instant, caret_on: bool) {
        let len = (layers.w as usize) * (layers.h as usize) * 4;
        buf.clear();
        buf.resize(len, 0);
        if let Some(back) = &layers.bar_backing {
            super::compose::blit_over(buf, layers.w, layers.h, &back.pixels, back.w, back.h, back.px, back.py);
        }
        for layer in &layers.surfaces {
            if let Some(state) = self.states.get(&layer.slot) {
                self.draw_surface(gfx, st, layer, state, buf, layers, now, mode, caret_on);
            }
        }
        for l in &self.leaving {
            self.draw_leaving(gfx, st, l, buf, layers, now);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mode() -> Motion {
        Motion { style: smooth_motion::Style::Springy, speed: smooth_motion::Speed::Normal, reduced: false }
    }

    #[test]
    fn pill_to_panel_spring_grows_intermediately_and_settles_on_target() {
        let now = Instant::now();
        let anchor = (0.5, 1.0);
        let pill = ShapePhys::from_logical(rect(800.0, 840.0, 120.0, 46.0), 23.0, 2.0, anchor);
        let panel = ShapePhys::from_logical(rect(680.0, 300.0, 460.0, 586.0), 28.0, 2.0, anchor);
        let mut shape = GlassShape::new(pill, anchor);
        shape.move_to(panel, mode().panel(), now);
        assert!(!shape.settled(now));
        let mid = shape.shape(now + Duration::from_millis(60)).rect(anchor);
        assert!(mid.w > 240.0 && mid.w < 920.0, "width interpolates physically: {}", mid.w);
        let bottom_mid = mid.bottom();
        assert!((bottom_mid - (840.0 + 46.0) * 2.0).abs() < 0.01, "bottom anchor stays pinned: {bottom_mid}");
        assert!(shape.settled(now + Duration::from_secs(3)));
        let done = shape.shape(now + Duration::from_secs(3)).rect(anchor);
        assert!((done.w - 920.0).abs() < 0.001 && (done.h - 1172.0).abs() < 0.001);
    }

    #[test]
    fn retreat_shrinking_never_overshoots_the_capsule() {
        let now = Instant::now();
        let anchor = (0.5, 1.0);
        let panel = ShapePhys::from_logical(rect(680.0, 300.0, 460.0, 586.0), 28.0, 2.0, anchor);
        let pill = ShapePhys::from_logical(rect(800.0, 840.0, 120.0, 46.0), 23.0, 2.0, anchor);
        let mut shape = GlassShape::new(panel, anchor);
        shape.move_to(pill, mode().retreat(), now);
        let target_w = pill.w;
        for step in 1..=120 {
            let t = now + Duration::from_millis(step * 10);
            assert!(shape.shape(t).w >= target_w - 0.01, "no overshoot below pill width at {step}");
        }
        assert!(shape.settled(now + Duration::from_secs(3)));
    }

    #[test]
    fn frame_map_at_rest_places_layers_at_their_bitmap_offsets() {
        let cur = ShapePhys::from_logical(rect(100.0, 700.0, 300.0, 46.0), 23.0, 2.0, (0.5, 1.0));
        let map = FrameMap::new(cur, 600.0, 92.0, 1.0, 1.0, (0.0, 0.0), (0.0, 0.0), 1.0, 1.0, (0.5, 1.0));
        let p = px_rect(rect(100.0, 700.0, 300.0, 46.0), 2.0);
        let pos = map.pt(p.x - p.x, p.y - p.y);
        assert!((pos.0 - 200.0).abs() < 0.01 && (pos.1 - 1400.0).abs() < 0.01, "{pos:?}");
    }
}
