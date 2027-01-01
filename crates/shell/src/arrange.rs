use crate::layout;
use crate::state::*;
use crate::ui::Ctx;
use crate::views;
use smooth_compose::painter::Shared;
use smooth_core::config::{Island, StartAt, SwitcherAt};
use smooth_core::layout::Seat;
use smooth_core::Rect;

#[derive(Clone, Debug, PartialEq)]
pub struct Panel {
    pub what: What,
    pub monitor: isize,
    pub from: Rect,
}

pub fn grows_from(st: &State, w: &What) -> Option<Island> {
    panel_owner(w).filter(|_| !floats(st, w))
}

pub fn floats(st: &State, w: &What) -> bool {
    panel_owner(w).is_some() && (st.cfg.bar.floats() || *w == What::Start && st.cfg.search.start_at != StartAt::Pill)
}

pub fn panel_owner(w: &What) -> Option<Island> {
    match w {
        What::Home | What::Player | What::Start | What::Code | What::Clips | What::Shot | What::Update => Some(Island::Pill),
        What::Quick(_) => Some(Island::Status),
        _ => layout::widget_owner(w),
    }
}

pub fn arrange(st: &State, sh: &Shared, ctx: &mut Ctx, open: Option<&Panel>, grown: Option<(Island, (f32, f32))>) -> Vec<(Island, Rect)> {
    if st.no_place.get() == Some(ctx.monitor) {
        st.no_place.set(None);
    }
    let places = layout::islands(st, sh, ctx, grown);
    let pill = places.iter().find(|p| p.0 == Island::Pill && st.pill_lies(ctx.monitor)).map(|p| p.1);
    let Some((p, b)) = open.zip(pill) else { return places };
    let a = place_of(st, sh, *ctx, &Panel { from: layout::anchored(&p.what, p.from, &places), ..p.clone() }, None);
    if a.x >= b.right() || b.x >= a.right() || a.y >= b.bottom() || b.y >= a.bottom() {
        return places;
    }
    st.no_place.set(Some(ctx.monitor));
    layout::islands(st, sh, ctx, grown)
}

pub fn place_of(st: &State, sh: &Shared, ctx: Ctx, p: &Panel, apps: Option<Rect>) -> Rect {
    let s = views::size(st, sh, ctx, &p.what);
    match &p.what {
        What::Settings(_) => layout::aside(ctx, s, st.settings_at).0,
        What::Switcher if st.cfg.switcher.place == SwitcherAt::Bar => {
            let (edge, screen) = (st.cfg.bar.edge, (ctx.w, ctx.h));
            let middle = Seat { at: edge.turn(screen).0 / 2.0, ..Default::default() };
            layout::above(st, ctx, edge.place(screen, middle), s, 10.0)
        }
        w if in_the_middle(w) => layout::middle(ctx, s),
        w if centred(st, w) => views::start::middle(st, ctx, s),
        What::StartFolder(_) => p.from.center(s.0, s.1),
        What::Note => p.from,
        What::Menu(_) => layout::at(st, ctx, p.from.x, p.from.y, s),
        What::Tip(_) => layout::above(st, ctx, p.from, s, if apps.is_some_and(|a| a.contains(p.from.cx(), p.from.cy())) { 19.0 } else { 9.0 }),
        w if floats(st, w) => layout::popover(st, ctx, p.from, s),
        _ => layout::above(st, ctx, p.from, s, 10.0),
    }
}

pub fn centred(st: &State, w: &What) -> bool {
    *w == What::Start && st.cfg.search.start_at == StartAt::Middle
}

pub fn in_the_middle(w: &What) -> bool {
    matches!(w, What::Settings(_) | What::Welcome(_) | What::Switcher)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Slot {
    Bar(Island),
    Pop,
    Sheet,
    Menu,
    Note,
    Tip,
}

#[derive(Clone, Debug)]
pub struct SurfaceTarget {
    pub slot: Slot,
    pub what: What,
    pub rect: Rect,
    pub anchor: (f32, f32),
    pub pop_from: (f32, f32),
    pub unfold_from: Option<(Rect, f32)>,
    pub radius: f32,
}

pub struct SceneInput<'a> {
    pub panel: Option<&'a Panel>,
    pub menu: Option<&'a Panel>,
    pub tip: Option<&'a Panel>,
    pub folder_icon: Option<Rect>,
    pub prev_islands: &'a [(Island, Rect)],
    pub status_quick_x: Option<f32>,
}

pub fn layout_scene(st: &State, sh: &Shared, ctx: &mut Ctx, input: &SceneInput) -> Vec<SurfaceTarget> {
    let edge = st.cfg.bar.edge;
    let grow = edge.anchor();
    let foot = |r: Rect| (r.x + r.w * grow.0, r.y + r.h * grow.1);
    let popover_at = |from: Rect, r: Rect, anchor: (f32, f32), w: &What| -> (f32, f32) {
        match w {
            What::Menu(_) => (from.x, from.y),
            _ if anchor == (0.5, 0.5) => (r.cx(), r.cy()),
            What::Switcher => foot(r),
            _ => edge.turn((edge.turn(from.center_point()).0, edge.turn(foot(r)).1)),
        }
    };
    let on_bar = |i: Island| st.islands_on(ctx.monitor).any(|x| x == i);
    let owner = |w: &What| grows_from(st, w).filter(|i| on_bar(*i));
    let source = |w: &What, bar: &[(Island, Rect)]| -> Option<Rect> {
        let i = panel_owner(w).filter(|i| edge.upright() && *w != What::Start && bar.iter().any(|b| b.0 == *i))?;
        bar.iter().find(|b| b.0 == i).map(|b| b.1)
    };
    let open_panel = input.panel.map(|p| Panel { from: layout::anchored(&p.what, p.from, &layout::islands(st, sh, &mut Ctx { ..*ctx }, None)), ..p.clone() });
    let grown = open_panel.as_ref().and_then(|p| Some((owner(&p.what)?, views::size(st, sh, *ctx, &p.what))));
    let mut places = arrange(st, sh, ctx, open_panel.as_ref(), grown);
    if let (Some(what @ What::Quick(crate::state::Quick::Tray | crate::state::Quick::Main)), Some(x)) = (open_panel.as_ref().map(|p| &p.what), input.status_quick_x) {
        if open_panel.as_ref().is_some_and(|p| &p.what == what) {
            layout::hold(st, *ctx, &mut places, Island::Status, x);
        }
    }
    if st.cfg.bar.backing == smooth_core::config::Backing::Always {
        let (dx, dy) = edge.inward(-layout::sink(st));
        for (_, r) in places.iter_mut().filter(|p| edge.upright() || p.1.h <= views::bar::PILL_H) {
            *r = r.offset(dx, dy);
        }
    }
    let apps = places.iter().find(|i| i.0 == Island::Apps && st.cfg.bar.magnify).map(|i| i.1);
    let make_float = |slot: Slot, p: &Panel, anchor: (f32, f32), unfold: Option<(Rect, f32)>| -> SurfaceTarget {
        let place_from = Panel { from: layout::anchored(&p.what, p.from, &places), ..p.clone() };
        let r = place_of(st, sh, *ctx, &place_from, apps);
        let pop_from = popover_at(p.from, r, anchor, &p.what);
        SurfaceTarget { slot, what: p.what.clone(), rect: r, radius: views::radius(st, &p.what, (r.w, r.h)), anchor, pop_from, unfold_from: unfold }
    };
    let mut out = Vec::with_capacity(places.len() + 5);
    for (i, r) in &places {
        let what = open_panel.as_ref().map(|p| &p.what).filter(|_| grown.is_some_and(|(o, _)| o == *i)).cloned().unwrap_or(What::Island(*i));
        let pop_from = if *i == Island::Pill { foot(*r) } else { r.center_point() };
        out.push(SurfaceTarget { slot: Slot::Bar(*i), what: what.clone(), rect: *r, radius: views::radius(st, &what, (r.w, r.h)), anchor: grow, pop_from, unfold_from: None });
    }
    if let Some(p) = &open_panel {
        if grown.is_none() && !in_the_middle(&p.what) {
            let anchor = if centred(st, &p.what) { (0.5, 0.5) } else { grow };
            let unfold = source(&p.what, input.prev_islands).map(|r| (r, views::radius(st, &p.what, (r.w, r.h))));
            out.push(make_float(Slot::Pop, p, anchor, unfold));
        }
    }
    let at_bar = st.cfg.switcher.place == SwitcherAt::Bar && open_panel.as_ref().is_some_and(|p| p.what == What::Switcher);
    if let Some(p) = &open_panel {
        if grown.is_none() && in_the_middle(&p.what) {
            let anchor = if at_bar { grow } else { (0.5, 0.5) };
            out.push(make_float(Slot::Sheet, p, anchor, None));
        }
    }
    if let Some(p) = open_panel.as_ref().filter(|p| p.what == What::Start) {
        if let Some(f) = st.start_folder() {
            let from = grown.and_then(|(i, _)| places.iter().find(|pl| pl.0 == i).map(|pl| pl.1)).unwrap_or_else(|| place_of(st, sh, *ctx, p, apps));
            let fp = Panel { what: What::StartFolder(f.id), monitor: p.monitor, from };
            let icon = input.folder_icon.map(|r| (r, views::start::FOLDER_RADIUS));
            out.push(make_float(Slot::Sheet, &fp, (0.5, 0.5), icon));
        }
    }
    if let Some(m) = input.menu {
        out.push(make_float(Slot::Menu, m, (st.rtl as u8 as f32, 0.0), None));
    }
    if let Some(c) = st.card(ctx.monitor) {
        let size = views::size(st, sh, *ctx, &What::Note);
        let r = layout::corner(st, *ctx, c, size);
        out.push(SurfaceTarget {
            slot: Slot::Note,
            what: What::Note,
            rect: r,
            radius: views::radius(st, &What::Note, (r.w, r.h)),
            anchor: (0.5, 0.5),
            pop_from: popover_at(r, r, (0.5, 0.5), &What::Note),
            unfold_from: None,
        });
    }
    if let Some(t) = input.tip {
        out.push(make_float(Slot::Tip, t, grow, None));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_core::config::Edge;

    fn look() -> smooth_platform::util::SystemLook {
        smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None }
    }

    #[test]
    fn every_island_panel_grows_from_its_own_capsule_by_default() {
        let gfx = smooth_compose::Gfx::fonts().unwrap();
        let mut st = State::new(Default::default(), look());
        st.cfg.bar.floating_panels = false;
        st.cfg.bar.edge = Edge::Bottom;
        st.cfg.bar.order = vec![Island::Disk, Island::Memory, Island::Cpu, Island::Gpu, Island::Network, Island::Status, Island::Pill, Island::Apps, Island::Boost];
        let owners = [
            (What::Home, Island::Pill),
            (What::Start, Island::Pill),
            (What::Player, Island::Pill),
            (What::Clips, Island::Pill),
            (What::Quick(crate::state::Quick::Main), Island::Status),
            (What::Quick(crate::state::Quick::Wifi), Island::Status),
            (What::Weather, Island::Status),
            (What::Calendar, Island::Status),
            (What::Widget(Island::Disk), Island::Disk),
            (What::Widget(Island::Memory), Island::Memory),
            (What::Widget(Island::Cpu), Island::Cpu),
            (What::Widget(Island::Gpu), Island::Gpu),
            (What::Widget(Island::Network), Island::Network),
            (What::Widget(Island::Boost), Island::Boost),
        ];
        for (what, owner) in owners {
            let mut ctx = Ctx { apps: 10, monitor: 1, w: 1600.0, h: 900.0 };
            let island_rect = layout::islands(&st, &gfx, &mut ctx, None).into_iter().find(|p| p.0 == owner).map(|p| p.1).unwrap();
            st.monitor = 1;
            let panel = Panel { what: what.clone(), monitor: 1, from: island_rect };
            let targets = layout_scene(&st, &gfx, &mut ctx, &SceneInput { panel: Some(&panel), menu: None, tip: None, folder_icon: None, prev_islands: &[], status_quick_x: None });
            let grown = targets.iter().find(|t| t.slot == Slot::Bar(owner)).expect("owner stays in bar");
            assert_eq!(grown.what, what, "{what:?} must replace its owner island capsule");
            assert!(targets.iter().all(|t| t.slot != Slot::Pop), "{what:?} should not open as a floating popover");
            assert!((grown.rect.bottom() - island_rect.bottom()).abs() < 0.01, "{what:?} grows from bottom anchor: {:?} vs {island_rect:?}", grown.rect);
        }
    }

    #[test]
    fn menu_sheet_and_tip_keep_their_own_slots_and_placement() {
        let gfx = smooth_compose::Gfx::fonts().unwrap();
        let mut st = State::new(Default::default(), look());
        st.cfg.bar.edge = Edge::Bottom;
        let mut ctx = Ctx { apps: 10, monitor: 1, w: 1600.0, h: 900.0 };
        let panel = Panel { what: What::Home, monitor: 1, from: smooth_core::rect(800.0, 840.0, 120.0, 46.0) };
        let menu = Panel { what: What::Menu(crate::state::Menu::Bar), monitor: 1, from: smooth_core::rect(640.0, 780.0, 0.0, 0.0) };
        let tip_spot = smooth_core::rect(500.0, 845.0, 60.0, 30.0);
        let tip = Panel { what: What::Tip("hint".into()), monitor: 1, from: tip_spot };
        let targets = layout_scene(&st, &gfx, &mut ctx, &SceneInput { panel: Some(&panel), menu: Some(&menu), tip: Some(&tip), folder_icon: None, prev_islands: &[], status_quick_x: None });
        let home = targets.iter().find(|t| t.slot == Slot::Bar(Island::Pill)).unwrap();
        assert_eq!(home.what, What::Home);
        let m = targets.iter().find(|t| t.slot == Slot::Menu).unwrap();
        assert_eq!(m.rect.x, 640.0);
        assert!((m.rect.y - 780.0).abs() < 0.01 || (m.rect.bottom() - 780.0).abs() < 0.01, "menu at click point: {:?}", m.rect);
        let t = targets.iter().find(|t| t.slot == Slot::Tip).unwrap();
        assert!(t.rect.bottom() <= tip_spot.y + 0.01, "tip above spot: {:?} vs {tip_spot:?}", t.rect);
        assert!(targets.iter().any(|t| t.slot == Slot::Bar(Island::Pill)));
    }
}
