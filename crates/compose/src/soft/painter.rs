use crate::gfx::{Gfx, Result, Surface};
use crate::reading::{reads_rtl, shown, starts_rtl};
use cosmic_text::{
    Align as TextAlign, Attrs, Buffer, Color as TextColor, Cursor, Ellipsize, EllipsizeHeightLimit, Fallback, Family, FeatureTag, FontFeatures, FontSystem, Metrics, PlatformFallback, Shaping,
    SwashCache, Weight, Wrap,
};
use fontdb::Database;
use smooth_shapes::color::Color;
use smooth_shapes::{rect, Rect};
use std::borrow::Cow;
use std::cell::{Cell, OnceCell, RefCell};
use std::collections::{BTreeSet, HashMap};
use std::rc::Rc;
use tiny_skia::{
    FillRule as SkFillRule, FilterQuality, GradientStop, LinearGradient, Mask, Paint, Path, PathBuilder, Pattern, Pixmap, Point as SkPoint, Shader, SpreadMode, Stroke, Transform as SkTransform,
};
use unicode_script::Script;

const LINE_HEIGHT: f32 = 1.25;
const KAPPA: f32 = 0.552_284_8;
const CACHE_LIMIT: usize = 2048;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Align {
    #[default]
    Left,
    Center,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextStyle {
    pub size: f32,
    pub weight: u16,
    pub align: Align,
    pub color: Color,
    pub wrap: bool,
}

type WidthKey = (String, u32, u16, char, Option<u32>, u64);
type Widths = HashMap<WidthKey, (f32, f32)>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct EllipsizeKey(u8, u64);

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct ShapeKey {
    text: String,
    size: u32,
    weight: u16,
    display: bool,
    width: Option<u32>,
    wrap: u8,
    ellipsize: EllipsizeKey,
    align: u8,
    epoch: u64,
}

fn wrap_key(wrap: Wrap) -> u8 {
    match wrap {
        Wrap::None => 0,
        Wrap::Glyph => 1,
        Wrap::Word => 2,
        Wrap::WordOrGlyph => 3,
    }
}

fn ellipsize_key(ellipsize: Ellipsize) -> EllipsizeKey {
    let limit = |limit: EllipsizeHeightLimit| match limit {
        EllipsizeHeightLimit::Lines(lines) => lines as u64,
        EllipsizeHeightLimit::Height(height) => height.to_bits() as u64,
    };
    match ellipsize {
        Ellipsize::None => EllipsizeKey(0, 0),
        Ellipsize::Start(limit_value) => EllipsizeKey(1, limit(limit_value)),
        Ellipsize::Middle(limit_value) => EllipsizeKey(2, limit(limit_value)),
        Ellipsize::End(limit_value) => EllipsizeKey(3, limit(limit_value)),
    }
}

fn align_key(align: Option<TextAlign>) -> u8 {
    match align {
        None => 0,
        Some(TextAlign::Left) => 1,
        Some(TextAlign::Right) => 2,
        Some(TextAlign::Center) => 3,
        Some(TextAlign::Justified) => 4,
        Some(TextAlign::End) => 5,
    }
}

fn locale_key(tag: &str) -> (String, bool) {
    let lower = tag.to_ascii_lowercase().replace('_', "-");
    let primary = lower.split('-').next().unwrap_or("").to_string();
    let hant = primary == "zh" && (lower.contains("tw") || lower.contains("hk") || lower.contains("mo") || lower.contains("hant"));
    (primary, hant)
}

struct SoftFallback;

impl Fallback for SoftFallback {
    fn common_fallback(&self) -> &'static [&'static str] {
        #[cfg(target_os = "macos")]
        {
            &[".SF NS", "SF Pro Text", "Helvetica Neue", "Helvetica", "Menlo", "PingFang SC", "Hiragino Sans GB", "Apple Symbols", "Apple Color Emoji", "Arial Unicode MS"]
        }
        #[cfg(not(target_os = "macos"))]
        {
            &[
                "Noto Sans",
                "DejaVu Sans",
                "Liberation Sans",
                "FreeSans",
                "Noto Sans CJK SC",
                "Noto Sans CJK TC",
                "Noto Sans CJK JP",
                "Noto Sans CJK KR",
                "WenQuanYi Micro Hei",
                "WenQuanYi Zen Hei",
                "Noto Sans Symbols",
                "Noto Sans Symbols2",
                "DejaVu Sans Mono",
                "Noto Color Emoji",
            ]
        }
    }

    fn forbidden_fallback(&self) -> &'static [&'static str] {
        &[".LastResort"]
    }

    fn script_fallback(&self, script: Script, locale: &str) -> &'static [&'static str] {
        match script {
            Script::Han => han_fallback(locale),
            Script::Hiragana | Script::Katakana => &["Hiragino Sans", "Hiragino Kaku Gothic ProN", "Noto Sans CJK JP", "Noto Sans CJK SC", "Noto Sans JP"],
            Script::Hangul => &["Apple SD Gothic Neo", "Noto Sans CJK KR", "Noto Sans CJK SC", "Malgun Gothic"],
            Script::Arabic => &["Geeza Pro", "Noto Sans Arabic", "Noto Naskh Arabic", "DejaVu Sans"],
            Script::Hebrew => &["Arial Hebrew", "Noto Sans Hebrew", "DejaVu Sans"],
            _ => PlatformFallback.script_fallback(script, locale),
        }
    }
}

fn han_fallback(locale: &str) -> &'static [&'static str] {
    let lower = locale.to_ascii_lowercase();
    if lower.starts_with("ja") {
        &["Hiragino Sans", "Hiragino Kaku Gothic ProN", "Noto Sans CJK JP", "Noto Sans JP"]
    } else if lower.starts_with("ko") {
        &["Apple SD Gothic Neo", "Noto Sans CJK KR", "Noto Sans KR", "Malgun Gothic"]
    } else if lower.starts_with("zh") && (lower.contains("tw") || lower.contains("hk") || lower.contains("mo") || lower.contains("hant")) {
        &["PingFang TC", "PingFang HK", "Noto Sans CJK TC", "Noto Sans TC", "WenQuanYi Zen Hei", "Arial Unicode MS"]
    } else {
        &["PingFang SC", "Hiragino Sans GB", "Noto Sans CJK SC", "Noto Sans SC", "WenQuanYi Micro Hei", "WenQuanYi Zen Hei", "Arial Unicode MS"]
    }
}

fn family_exists(db: &Database, name: &str) -> bool {
    let wanted = name.to_lowercase();
    db.faces().any(|face| face.families.iter().any(|(family, _)| family.to_lowercase() == wanted))
}

fn first_family(db: &Database, names: &[&str]) -> Option<String> {
    names.iter().find(|name| family_exists(db, name)).map(|name| (*name).to_string())
}

#[cfg(target_os = "macos")]
fn preferred_default(db: &Database) -> (String, String) {
    let text = first_family(db, &["SF Pro Text", ".SF NS", "Helvetica Neue", "Helvetica", "Arial"]).unwrap_or_else(|| "sans-serif".to_string());
    let display = first_family(db, &["SF Pro Display", "SF Pro Text", ".SF NS", "Helvetica Neue", "Helvetica"]).unwrap_or_else(|| text.clone());
    (text, display)
}

#[cfg(not(target_os = "macos"))]
fn preferred_default(db: &Database) -> (String, String) {
    let text = first_family(db, &["Noto Sans", "DejaVu Sans", "Liberation Sans", "FreeSans", "Cantarell"]).unwrap_or_else(|| "sans-serif".to_string());
    let display = first_family(db, &["Noto Sans Display", "Noto Sans", "DejaVu Sans", "Liberation Sans", "FreeSans"]).unwrap_or_else(|| text.clone());
    (text, display)
}

fn preferred_mono(db: &Database) -> String {
    first_family(db, &["SF Mono", "Menlo", "Monaco", "Noto Sans Mono", "DejaVu Sans Mono", "Liberation Mono", "FreeMono"]).unwrap_or_else(|| "monospace".to_string())
}

fn direction_mark(text: &str, rtl: bool) -> Option<char> {
    if text.is_empty() {
        return None;
    }
    let natural_rtl = starts_rtl(text);
    if rtl && !natural_rtl {
        Some('\u{200f}')
    } else if !rtl && natural_rtl {
        Some('\u{200e}')
    } else {
        None
    }
}

fn directed(text: &str, rtl: bool) -> Cow<'_, str> {
    let Some(mark) = direction_mark(text, rtl) else {
        return Cow::Borrowed(text);
    };
    let mut out = String::with_capacity(text.len() + mark.len_utf8());
    out.push(mark);
    out.push_str(text);
    Cow::Owned(out)
}

fn direction_shift(text: &str, rtl: bool) -> usize {
    direction_mark(text, rtl).map_or(0, char::len_utf8)
}

struct LayoutBounds {
    width: f32,
    height: f32,
    baseline: f32,
    line_height: f32,
}

fn layout_bounds(buffer: &Buffer) -> LayoutBounds {
    let mut out = LayoutBounds { width: 0.0, height: 0.0, baseline: 0.0, line_height: buffer.metrics().line_height };
    let mut first = true;
    for run in buffer.layout_runs() {
        out.width = out.width.max(run.line_w);
        for glyph in run.glyphs {
            out.width = out.width.max(glyph.x + glyph.w);
        }
        out.height = out.height.max(run.line_top + run.line_height);
        if first {
            out.baseline = run.line_y - run.line_height / 2.0;
            out.line_height = run.line_height;
            first = false;
        }
    }
    if first {
        out.height = buffer.metrics().line_height;
    }
    out
}

pub struct Shared {
    fonts: RefCell<FontSystem>,
    cache: RefCell<SwashCache>,
    defaults: (String, String),
    family: RefCell<(String, String)>,
    locale: RefCell<String>,
    zero: Cell<char>,
    widths: RefCell<Widths>,
    shapes: RefCell<HashMap<ShapeKey, Rc<Buffer>>>,
    epoch: Cell<u64>,
    cut: RefCell<Option<BTreeSet<String>>>,
}

impl Shared {
    pub(crate) fn new() -> Result<Self> {
        let (locale, mut db) = FontSystem::new().into_locale_and_db();
        let defaults = preferred_default(&db);
        let mono = preferred_mono(&db);
        db.set_sans_serif_family(defaults.0.as_str());
        db.set_monospace_family(mono.as_str());
        let fonts = FontSystem::new_with_locale_and_db_and_fallback(locale.clone(), db, SoftFallback);
        Ok(Self {
            fonts: RefCell::new(fonts),
            cache: RefCell::new(SwashCache::new()),
            family: RefCell::new(defaults.clone()),
            defaults,
            locale: RefCell::new(locale),
            zero: Cell::new('0'),
            widths: RefCell::new(HashMap::new()),
            shapes: RefCell::new(HashMap::new()),
            epoch: Cell::new(0),
            cut: RefCell::new(None),
        })
    }

    pub fn set_family(&self, name: &str) {
        let sys = name.is_empty() || !self.has_family(name);
        *self.family.borrow_mut() = if sys { self.defaults.clone() } else { (name.to_string(), name.to_string()) };
        self.epoch.set(self.epoch.get().wrapping_add(1));
        self.widths.borrow_mut().clear();
        self.shapes.borrow_mut().clear();
    }

    pub fn cut(&self) -> Vec<String> {
        self.cut.replace(Some(Default::default())).into_iter().flatten().collect()
    }

    pub fn set_locale(&self, tag: &str, zero: char) -> bool {
        let old_locale = self.locale.borrow().clone();
        let old_zero = self.zero.replace(zero);
        let zero_changed = old_zero != zero;
        let locale_changed = locale_key(&old_locale) != locale_key(tag);
        if locale_changed {
            let db = self.fonts.borrow().db().clone();
            let rebuilt = FontSystem::new_with_locale_and_db_and_fallback(tag.to_string(), db, SoftFallback);
            *self.fonts.borrow_mut() = rebuilt;
            *self.cache.borrow_mut() = SwashCache::new();
        }
        if locale_changed || old_locale != tag {
            *self.locale.borrow_mut() = tag.to_string();
        }
        let changed = zero_changed || locale_changed;
        if changed {
            self.epoch.set(self.epoch.get().wrapping_add(1));
            self.widths.borrow_mut().clear();
            self.shapes.borrow_mut().clear();
        }
        changed
    }

    pub fn families(&self) -> Vec<String> {
        let fonts = self.fonts.borrow();
        let mut all: Vec<String> = fonts.db().faces().flat_map(|face| face.families.iter().map(|(name, _)| name.clone())).filter(|name| !name.is_empty() && !name.starts_with('.')).collect();
        all.sort_by_cached_key(|name| name.to_lowercase());
        all.dedup_by(|a, b| a.to_lowercase() == b.to_lowercase());
        all
    }

    pub fn has_family(&self, name: &str) -> bool {
        family_exists(self.fonts.borrow().db(), name)
    }

    #[allow(clippy::too_many_arguments)]
    fn build_buffer(&self, text: &str, size: f32, weight: u16, display: bool, width: Option<f32>, wrap: Wrap, ellipsize: Ellipsize, align: Option<TextAlign>) -> Rc<Buffer> {
        let key = ShapeKey {
            text: text.to_string(),
            size: size.to_bits(),
            weight,
            display,
            width: width.map(f32::to_bits),
            wrap: wrap_key(wrap),
            ellipsize: ellipsize_key(ellipsize),
            align: align_key(align),
            epoch: self.epoch.get(),
        };
        let cached = self.shapes.borrow().get(&key).cloned();
        if let Some(buffer) = cached {
            return buffer;
        }
        let name = {
            let family = self.family.borrow();
            if display {
                family.1.clone()
            } else {
                family.0.clone()
            }
        };
        let buffer = {
            let mut fonts = self.fonts.borrow_mut();
            let mut buffer = Buffer::new(&mut fonts, Metrics::new(size, size * LINE_HEIGHT));
            let mut features = FontFeatures::new();
            features.enable(FeatureTag::new(b"tnum"));
            let family = if name == "sans-serif" { Family::SansSerif } else { Family::Name(name.as_str()) };
            let attrs = Attrs::new().family(family).weight(Weight(weight)).font_features(features);
            buffer.set_size(width, None);
            buffer.set_wrap(wrap);
            buffer.set_ellipsize(ellipsize);
            buffer.set_text(text, &attrs, Shaping::Advanced, align);
            buffer.shape_until_scroll(&mut fonts, false);
            Rc::new(buffer)
        };
        let mut shapes = self.shapes.borrow_mut();
        if shapes.len() >= CACHE_LIMIT {
            shapes.clear();
        }
        shapes.insert(key, Rc::clone(&buffer));
        buffer
    }

    pub fn measure(&self, text: &str, size: f32, weight: u16, wrap: Option<f32>) -> (f32, f32) {
        self.measured(text, size, weight, wrap, self.zero.get())
    }

    fn measured(&self, text: &str, size: f32, weight: u16, wrap: Option<f32>, zero: char) -> (f32, f32) {
        let key = (text.to_string(), (size * 100.0) as u32, weight, zero, wrap.map(f32::to_bits), self.epoch.get());
        let cached = self.widths.borrow().get(&key).copied();
        if let Some(m) = cached {
            return m;
        }
        if size <= 0.0 {
            return (0.0, 0.0);
        }
        let digits = shown(text, zero, false);
        let layout_text = directed(&digits, false);
        let mode = if wrap.is_some() { Wrap::Word } else { Wrap::None };
        let buffer = self.build_buffer(&layout_text, size, weight, size >= 18.0, wrap, mode, Ellipsize::None, None);
        let bounds = layout_bounds(&buffer);
        let out = (bounds.width, bounds.height);
        let mut widths = self.widths.borrow_mut();
        if widths.len() >= CACHE_LIMIT {
            widths.clear();
        }
        widths.insert(key, out);
        out
    }

    pub fn baseline(&self, text: &str, size: f32, weight: u16) -> f32 {
        if size <= 0.0 {
            return 0.0;
        }
        let buffer = self.build_buffer(text, size, weight, size >= 18.0, None, Wrap::None, Ellipsize::None, None);
        layout_bounds(&buffer).baseline
    }

    pub(crate) fn line_buffer(&self, text: &str, size: f32, weight: u16, display: bool, rtl: bool) -> Option<Rc<Buffer>> {
        if size <= 0.0 {
            return None;
        }
        let layout_text = directed(text, rtl);
        Some(self.build_buffer(&layout_text, size, weight, display, None, Wrap::None, Ellipsize::None, None))
    }

    pub fn typed(&self, text: &str, size: f32, weight: u16, rtl: bool) -> f32 {
        if text.is_empty() || size <= 0.0 {
            return 0.0;
        }
        let Some(buffer) = self.line_buffer(text, size, weight, size >= 18.0, rtl) else {
            return 0.0;
        };
        layout_bounds(&buffer).width
    }

    pub fn caret_at(&self, text: &str, size: f32, weight: u16, at: usize, rtl: bool) -> f32 {
        if size <= 0.0 {
            return 0.0;
        }
        let Some(buffer) = self.line_buffer(text, size, weight, size >= 18.0, rtl) else {
            return 0.0;
        };
        let width = layout_bounds(&buffer).width;
        let count = text.chars().count();
        if at == 0 || at >= count {
            return if (at == 0) == rtl { width } else { 0.0 };
        }
        let shift = direction_shift(text, rtl);
        let byte = shift + text.chars().take(at).map(char::len_utf8).sum::<usize>();
        buffer.cursor_position(&Cursor::new(0, byte)).map_or(0.0, |(x, _)| x)
    }

    pub fn pieces(&self, text: &str, size: f32, weight: u16, (from, to): (usize, usize), rtl: bool) -> Vec<(f32, f32)> {
        if size <= 0.0 || from >= to {
            return vec![];
        }
        let count = text.chars().count();
        let (from, to) = (from.min(count), to.min(count));
        if from >= to {
            return vec![];
        }
        let Some(buffer) = self.line_buffer(text, size, weight, size >= 18.0, rtl) else {
            return vec![];
        };
        let shift = direction_shift(text, rtl);
        let from_byte = shift + text.chars().take(from).map(char::len_utf8).sum::<usize>();
        let to_byte = shift + text.chars().take(to).map(char::len_utf8).sum::<usize>();
        let mut spans: Vec<(f32, f32)> = Vec::new();
        if let Some(run) = buffer.layout_runs().next() {
            for glyph in run.glyphs {
                if glyph.end > from_byte && glyph.start < to_byte {
                    spans.push((glyph.x, glyph.x + glyph.w));
                }
            }
        }
        spans.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut merged: Vec<(f32, f32)> = Vec::new();
        for (left, right) in spans {
            if let Some(last) = merged.last_mut() {
                if left <= last.1 + 0.5 {
                    last.1 = last.1.max(right);
                    continue;
                }
            }
            merged.push((left, right));
        }
        merged
    }

    pub fn char_at(&self, text: &str, size: f32, weight: u16, x: f32, rtl: bool) -> usize {
        if size <= 0.0 {
            return 0;
        }
        let Some(buffer) = self.line_buffer(text, size, weight, size >= 18.0, rtl) else {
            return 0;
        };
        let bounds = layout_bounds(&buffer);
        let count = text.chars().count();
        if rtl && (x <= 0.0 || x >= bounds.width) {
            return if x <= 0.0 { count } else { 0 };
        }
        let y = bounds.line_height.max(1.0) * 0.5;
        let Some(cursor) = buffer.hit(x, y) else {
            return 0;
        };
        let index = cursor.index.saturating_sub(direction_shift(text, rtl));
        text.char_indices().take_while(|(at, _)| *at < index).count()
    }

    pub(crate) fn icon_buffer(&self, symbol: char, px_size: f32, width: f32) -> Option<Rc<Buffer>> {
        if px_size <= 0.0 || width <= 0.0 {
            return None;
        }
        let text = symbol.to_string();
        let buffer = self.build_buffer(&text, px_size, 400, false, Some(width), Wrap::None, Ellipsize::None, Some(TextAlign::Center));
        let supported = buffer.layout_runs().any(|run| run.glyphs.iter().any(|glyph| glyph.glyph_id != 0));
        supported.then_some(buffer)
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn draw_buffer(&self, buffer: &Buffer, surface: &mut Surface, origin: (f32, f32), color: Color, opacity: f32, clip: Option<(f32, f32, f32, f32)>, mask: Option<&Mask>) {
        let factor = color.a.clamp(0.0, 1.0) * opacity.clamp(0.0, 1.0);
        if factor <= 0.0 {
            return;
        }
        let channel = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        let base = TextColor::rgb(channel(color.r), channel(color.g), channel(color.b));
        let mut fonts = self.fonts.borrow_mut();
        let mut cache = self.cache.borrow_mut();
        for run in buffer.layout_runs() {
            for glyph in run.glyphs {
                let physical = glyph.physical((origin.0, origin.1 + run.line_y), 1.0);
                cache.with_pixels(&mut fonts, physical.cache_key, base, |x, y, pixel| {
                    let alpha = pixel.a() as f32 / 255.0 * factor;
                    if alpha <= 0.0 {
                        return;
                    }
                    blend_pixel(&mut surface.pixmap, physical.x + x, physical.y + y, pixel.r(), pixel.g(), pixel.b(), alpha, clip, mask);
                });
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn blend_pixel(pixmap: &mut Pixmap, x: i32, y: i32, r: u8, g: u8, b: u8, alpha: f32, clip: Option<(f32, f32, f32, f32)>, mask: Option<&Mask>) {
    if x < 0 || y < 0 {
        return;
    }
    let (width, height) = (pixmap.width() as i32, pixmap.height() as i32);
    if x >= width || y >= height {
        return;
    }
    if let Some((x0, y0, x1, y1)) = clip {
        let (xf, yf) = (x as f32, y as f32);
        if xf + 1.0 <= x0 || xf >= x1 || yf + 1.0 <= y0 || yf >= y1 {
            return;
        }
    }
    let index = (y as u32 * width as u32 + x as u32) as usize;
    let mut alpha = alpha;
    if let Some(mask) = mask {
        alpha *= mask.data().get(index).copied().unwrap_or(0) as f32 / 255.0;
    }
    if alpha <= 0.0 {
        return;
    }
    let inv = 1.0 - alpha;
    let data = pixmap.data_mut();
    let at = index * 4;
    let (dr, dg, db, da) = (data[at] as f32, data[at + 1] as f32, data[at + 2] as f32, data[at + 3] as f32);
    data[at] = ((r as f32 * alpha) + dr * inv).round().clamp(0.0, 255.0) as u8;
    data[at + 1] = ((g as f32 * alpha) + dg * inv).round().clamp(0.0, 255.0) as u8;
    data[at + 2] = ((b as f32 * alpha) + db * inv).round().clamp(0.0, 255.0) as u8;
    data[at + 3] = (alpha * 255.0 + da * inv).round().clamp(0.0, 255.0) as u8;
}

pub struct Bitmap {
    pub w: u32,
    pub h: u32,
    pub bgra: Vec<u8>,
    rgba: OnceCell<Option<Pixmap>>,
}

impl Bitmap {
    pub fn new(w: u32, h: u32, bgra: Vec<u8>) -> Rc<Bitmap> {
        assert_eq!(bgra.len(), (w * h * 4) as usize);
        Rc::new(Bitmap { w, h, bgra, rgba: OnceCell::new() })
    }

    fn pixmap(&self) -> Option<&Pixmap> {
        self.rgba
            .get_or_init(|| {
                let mut pixmap = Pixmap::new(self.w, self.h)?;
                for (dst, src) in pixmap.data_mut().as_chunks_mut::<4>().0.iter_mut().zip(self.bgra.as_chunks::<4>().0.iter()) {
                    dst[0] = src[2];
                    dst[1] = src[1];
                    dst[2] = src[0];
                    dst[3] = src[3];
                }
                Some(pixmap)
            })
            .as_ref()
    }
}

struct ClipState {
    seen: Rect,
    mask: Option<Rc<Mask>>,
    clip_px: Option<(f32, f32, f32, f32)>,
}

pub struct Painter<'a> {
    target: Rc<RefCell<Surface>>,
    gfx: &'a Gfx,
    origin: (f32, f32),
    pub scale: f32,
    pub size: (f32, f32),
    seen: Rect,
    clips: Vec<ClipState>,
    mask: Option<Rc<Mask>>,
    clip_px: Option<(f32, f32, f32, f32)>,
    mirrored: bool,
    verbatim: Cell<bool>,
}

impl<'a> Painter<'a> {
    pub(crate) fn new(target: Rc<RefCell<Surface>>, gfx: &'a Gfx, origin: (f32, f32), scale: f32, size: (f32, f32)) -> Self {
        Self { target, gfx, origin, scale, size, seen: rect(0.0, 0.0, size.0, size.1), clips: Vec::new(), mask: None, clip_px: None, mirrored: false, verbatim: Cell::new(false) }
    }

    #[allow(clippy::too_many_arguments)]
    fn child(&self, target: Rc<RefCell<Surface>>, origin: (f32, f32), size: (f32, f32), seen: Rect, mask: Option<Rc<Mask>>, clip_px: Option<(f32, f32, f32, f32)>) -> Self {
        Self { target, gfx: self.gfx, origin, scale: self.scale, size, seen, clips: Vec::new(), mask, clip_px, mirrored: self.mirrored, verbatim: Cell::new(false) }
    }

    pub fn mirror(&mut self, on: bool) {
        self.mirrored = on;
    }

    pub fn mirrored(&self) -> bool {
        self.mirrored
    }

    pub fn verbatim(&self, draw: impl FnOnce()) {
        let before = self.verbatim.replace(true);
        draw();
        self.verbatim.set(before);
    }

    fn zero(&self) -> char {
        if self.verbatim.get() {
            '0'
        } else {
            self.gfx.shared.zero.get()
        }
    }

    fn at(&self, a: Rect) -> Rect {
        if self.mirrored {
            a.mirror(self.size.0)
        } else {
            a
        }
    }

    fn at_x(&self, x: f32) -> f32 {
        if self.mirrored {
            self.size.0 - x
        } else {
            x
        }
    }

    pub fn shared(&self) -> &'a Shared {
        &self.gfx.shared
    }

    pub fn area(&self) -> Rect {
        rect(0.0, 0.0, self.size.0, self.size.1)
    }

    pub fn sees(&self, a: Rect) -> bool {
        let a = self.at(a);
        a.x < self.seen.right() && a.right() > self.seen.x && a.y < self.seen.bottom() && a.bottom() > self.seen.y
    }

    fn physical(&self, a: Rect) -> (f32, f32, f32, f32) {
        (self.origin.0 + a.x * self.scale, self.origin.1 + a.y * self.scale, a.w * self.scale, a.h * self.scale)
    }

    fn point(&self, x: f32, y: f32) -> SkPoint {
        SkPoint::from_xy(self.origin.0 + x * self.scale, self.origin.1 + y * self.scale)
    }

    fn fill_path(&self, path: &Path, paint: &Paint, rule: SkFillRule) {
        let mut target = self.target.borrow_mut();
        target.pixmap.fill_path(path, paint, rule, SkTransform::identity(), self.mask.as_deref());
    }

    fn stroke_path(&self, path: &Path, paint: &Paint, stroke: &Stroke) {
        let mut target = self.target.borrow_mut();
        target.pixmap.stroke_path(path, paint, stroke, SkTransform::identity(), self.mask.as_deref());
    }

    fn clip_mask_for(&self, clip: (f32, f32, f32, f32)) -> Option<Rc<Mask>> {
        let (width, height) = {
            let target = self.target.borrow();
            (target.pixmap.width(), target.pixmap.height())
        };
        let mut mask = Mask::new(width, height)?;
        let (x0, y0, x1, y1) = clip;
        if x1 > x0 && y1 > y0 {
            if let Some(rect) = tiny_skia::Rect::from_xywh(x0, y0, x1 - x0, y1 - y0) {
                let path = PathBuilder::from_rect(rect);
                mask.fill_path(&path, SkFillRule::Winding, false, SkTransform::identity());
            }
        }
        Some(Rc::new(mask))
    }

    pub fn glass_shadow(&self, r: Rect, strength: f32, corners_pct: f32, drop_dir: (f32, f32)) {
        if strength <= 0.0 || r.w <= 0.0 || r.h <= 0.0 {
            return;
        }
        let (x, y, w, h) = self.physical(self.at(r));
        let reach = (34.0 * self.scale).round().max(1.0);
        let corner = (22.0 * self.scale * (corners_pct / 100.0).clamp(0.0, 1.0)).round().max(0.0);
        let drop_px = reach * 0.18;
        let scx = x + w * 0.5 + drop_dir.0 * drop_px;
        let scy = y + h * 0.5 + drop_dir.1 * drop_px;
        let hw = w * 0.5;
        let hh = h * 0.5;
        let rr = corner.min(hw).min(hh);
        let ix = hw - rr;
        let iy = hh - rr;
        let pad = reach + 2.0;
        let Some((pw, ph)) = (|| {
            let target = self.target.try_borrow().ok()?;
            Some((target.pixmap.width() as i32, target.pixmap.height() as i32))
        })() else {
            return;
        };
        let mut x0 = ((scx - hw - pad).floor() as i32).max(0);
        let mut y0 = ((scy - hh - pad).floor() as i32).max(0);
        let mut x1 = ((scx + hw + pad).ceil() as i32).min(pw);
        let mut y1 = ((scy + hh + pad).ceil() as i32).min(ph);
        if let Some((cx0, cy0, cx1, cy1)) = self.clip_px {
            x0 = x0.max(cx0.floor() as i32).max(0);
            y0 = y0.max(cy0.floor() as i32).max(0);
            x1 = x1.min(cx1.ceil() as i32).min(pw);
            y1 = y1.min(cy1.ceil() as i32).min(ph);
        }
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        let lut: Vec<u8> = (0..1024)
            .map(|i| {
                let d = i as f32 * 0.25;
                if d > reach {
                    return 0;
                }
                let soft = (1.0 - (d / reach + 0.12).clamp(0.0, 1.0)).powi(3) * 0.62;
                let tight = (1.0 - (d / (reach * 0.22)).clamp(0.0, 1.0)).powi(2) * 0.30;
                (((soft + tight) * strength).clamp(0.0, 1.0) * 255.0).round() as u8
            })
            .collect();
        let alpha_at = |sd: f32| -> u8 {
            if sd < 0.0 {
                lut[0]
            } else {
                lut[((sd * 4.0) as usize).min(1023)]
            }
        };
        let stride = pw as usize * 4;
        let mut target = self.target.borrow_mut();
        let data = target.pixmap.data_mut();
        for py in y0..y1 {
            let qy = (py as f32 + 0.5 - scy).abs() - iy;
            let row = py as usize * stride;
            if qy <= 0.0 {
                for px in x0..x1 {
                    let qx = (px as f32 + 0.5 - scx).abs() - ix;
                    let sd = qx.max(qy) - rr;
                    shade(data, row + px as usize * 4, alpha_at(sd));
                }
            } else {
                for px in x0..x1 {
                    let qx = (px as f32 + 0.5 - scx).abs() - ix;
                    let sd = qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - rr;
                    shade(data, row + px as usize * 4, alpha_at(sd));
                }
            }
        }
    }

    pub fn glass_rim(&self, a: Rect, radius: f32, width_px: f32, stops: &[(f32, Color)]) {
        if stops.is_empty() || width_px <= 0.0 || a.w <= 0.0 || a.h <= 0.0 {
            return;
        }
        let (x, y, w, h) = self.physical(self.at(a));
        let Some((tw, th)) = (|| {
            let target = self.target.try_borrow().ok()?;
            Some((target.pixmap.width() as i32, target.pixmap.height() as i32))
        })() else {
            return;
        };
        let mut x0 = (x.floor() as i32).max(0);
        let mut y0 = (y.floor() as i32).max(0);
        let mut x1 = ((x + w).ceil() as i32).min(tw);
        let mut y1 = ((y + h).ceil() as i32).min(th);
        if let Some((cx0, cy0, cx1, cy1)) = self.clip_px {
            x0 = x0.max(cx0.floor() as i32).max(0);
            y0 = y0.max(cy0.floor() as i32).max(0);
            x1 = x1.min(cx1.ceil() as i32).min(tw);
            y1 = y1.min(cy1.ceil() as i32).min(th);
        }
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        let half = width_px * 0.5;
        let cx = x + w * 0.5;
        let cy = y + h * 0.5;
        let hw = (w * 0.5 - half).max(0.0);
        let hh = (h * 0.5 - half).max(0.0);
        let rr = (radius * self.scale - half).clamp(0.0, hw.min(hh));
        let ix = hw - rr;
        let iy = hh - rr;
        let stride = tw as usize * 4;
        let mut target = self.target.borrow_mut();
        let data = target.pixmap.data_mut();
        for py in y0..y1 {
            let qy = (py as f32 + 0.5 - cy).abs() - iy;
            let c = gradient_premul(stops, ((py as f32 + 0.5) - y) / h.max(1e-6));
            let row = py as usize * stride;
            for px in x0..x1 {
                let qx = (px as f32 + 0.5 - cx).abs() - ix;
                let sd = if qy <= 0.0 { qx.max(qy) - rr } else { qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - rr };
                let cov = (half + 0.5 - sd.abs()).clamp(0.0, 1.0);
                if cov <= 0.0 {
                    continue;
                }
                let cov8 = (cov * 256.0).round() as u32;
                let sa = (c[3] as u32 * cov8) >> 8;
                let keep = 256 - sa;
                let at = row + px as usize * 4;
                for ch in 0..3 {
                    data[at + ch] = (((c[ch] as u32 * cov8) >> 8) + ((data[at + ch] as u32 * keep + 127) >> 8)).min(255) as u8;
                }
                data[at + 3] = (sa + ((data[at + 3] as u32 * keep + 127) >> 8)).min(255) as u8;
            }
        }
    }

    pub fn fill(&self, a: Rect, radius: f32, col: Color) {
        if col.a <= 0.0 || a.w <= 0.0 || a.h <= 0.0 || !self.sees(a) {
            return;
        }
        let a = self.at(a);
        let Some(paint) = solid_paint(col, 1.0) else {
            return;
        };
        let q = radius.min(a.w / 2.0).min(a.h / 2.0).max(0.0);
        let (x, y, w, h) = self.physical(a);
        let Some(path) = rounded_rect_path(x, y, w, h, q * self.scale) else {
            return;
        };
        self.fill_path(&path, &paint, SkFillRule::Winding);
    }

    pub fn fill_gradient(&self, a: Rect, radius: f32, stops: &[(f32, Color)], horizontal: bool) {
        if a.w <= 0.0 || a.h <= 0.0 || !self.sees(a) {
            return;
        }
        if stops.is_empty() {
            return;
        }
        if !self.mirrored && self.mask.is_none() {
            let qr = radius.min(a.w / 2.0).min(a.h / 2.0).max(0.0);
            let (px0, py0, pw, ph) = self.physical(a);
            let Some((tw, th)) = (|| {
                let target = self.target.try_borrow().ok()?;
                Some((target.pixmap.width() as i32, target.pixmap.height() as i32))
            })() else {
                return;
            };
            let cx = px0 + pw * 0.5;
            let cy = py0 + ph * 0.5;
            let hw = pw * 0.5;
            let hh = ph * 0.5;
            let rr = (qr * self.scale).clamp(0.0, hw.min(hh));
            let mut x0 = px0.floor() as i32;
            let mut y0 = py0.floor() as i32;
            let mut x1 = (px0 + pw).ceil() as i32;
            let mut y1 = (py0 + ph).ceil() as i32;
            if let Some((cx0, cy0, cx1, cy1)) = self.clip_px {
                x0 = x0.max(cx0.floor() as i32);
                y0 = y0.max(cy0.floor() as i32);
                x1 = x1.min(cx1.ceil() as i32);
                y1 = y1.min(cy1.ceil() as i32);
            }
            x0 = x0.max(0);
            y0 = y0.max(0);
            x1 = x1.min(tw);
            y1 = y1.min(th);
            if x1 <= x0 || y1 <= y0 {
                return;
            }
            let columns: Option<Vec<[u8; 4]>> = horizontal.then(|| (x0..x1).map(|px| gradient_premul(stops, ((px as f32 + 0.5) - px0) / pw.max(1e-6))).collect());
            let mut target = self.target.borrow_mut();
            let data = target.pixmap.data_mut();
            let stride = tw as usize * 4;
            for py in y0..y1 {
                let ay = (py as f32 + 0.5 - cy).abs();
                if ay >= hh + 0.5 {
                    continue;
                }
                let qy = ay - (hh - rr);
                let half = if qy <= 0.0 { hw } else { hw - rr + (rr * rr - qy * qy).max(0.0).sqrt() };
                let vy = if hh - rr >= ay { 1.0 } else { (hh - ay + 0.5).clamp(0.0, 1.0) };
                let lo = x0.max((cx - half - 0.5).floor() as i32);
                let hi = x1.min((cx + half + 0.5).ceil() as i32);
                if hi <= lo {
                    continue;
                }
                let row_color = if horizontal { [0; 4] } else { gradient_premul(stops, ((py as f32 + 0.5) - py0) / ph.max(1e-6)) };
                let full_lo = (cx - half + 0.5).ceil() as i32;
                let full_hi = (cx + half - 0.5).floor() as i32 + 1;
                let row = py as usize * stride;
                for px in lo..hi {
                    let c = if horizontal { columns.as_ref().unwrap()[(px - x0) as usize] } else { row_color };
                    let a8 = c[3] as u32;
                    if a8 == 0 && c[0] == 0 && c[1] == 0 && c[2] == 0 {
                        continue;
                    }
                    let cov = if vy >= 0.999 && px >= full_lo && px < full_hi {
                        1.0
                    } else {
                        let dx = (px as f32 + 0.5 - cx).abs();
                        let edge = (half - dx + 0.5).clamp(0.0, 1.0);
                        edge.min(vy)
                    };
                    if cov <= 0.0 {
                        continue;
                    }
                    let at = row + px as usize * 4;
                    if cov >= 0.999 {
                        let keep = 256 - a8;
                        let d = &mut data[at..at + 4];
                        if a8 >= 255 {
                            d[0] = c[0];
                            d[1] = c[1];
                            d[2] = c[2];
                            d[3] = c[3];
                        } else {
                            d[0] = (c[0] as u32 + ((d[0] as u32 * keep + 127) >> 8)).min(255) as u8;
                            d[1] = (c[1] as u32 + ((d[1] as u32 * keep + 127) >> 8)).min(255) as u8;
                            d[2] = (c[2] as u32 + ((d[2] as u32 * keep + 127) >> 8)).min(255) as u8;
                            d[3] = (a8 + ((d[3] as u32 * keep + 127) >> 8)).min(255) as u8;
                        }
                    } else {
                        let cov8 = (cov * 256.0).round() as u32;
                        let sa = (a8 * cov8 + 127) >> 8;
                        let keep = 256 - sa;
                        let d = &mut data[at..at + 4];
                        for ch in 0..3 {
                            let prem = (c[ch] as u32 * cov8 + 127) >> 8;
                            d[ch] = (prem + ((d[ch] as u32 * keep + 127) >> 8)).min(255) as u8;
                        }
                        d[3] = (sa + ((d[3] as u32 * keep + 127) >> 8)).min(255) as u8;
                    }
                }
            }
            return;
        }
        let stops: Vec<GradientStop> = stops.iter().filter_map(|(at, col)| sk_color(*col, 1.0).map(|c| GradientStop::new(*at, c))).collect();
        if stops.is_empty() {
            return;
        }
        let q = radius.min(a.w / 2.0).min(a.h / 2.0).max(0.0);
        let start = (self.at_x(a.x), a.y);
        let end = if horizontal { (self.at_x(a.right()), a.y) } else { (start.0, a.bottom()) };
        let a = self.at(a);
        let shader = LinearGradient::new(self.point(start.0, start.1), self.point(end.0, end.1), stops, SpreadMode::Pad, SkTransform::identity());
        let Some(shader) = shader else {
            return;
        };
        let paint = Paint { shader, anti_alias: true, ..Default::default() };
        let (x, y, w, h) = self.physical(a);
        let Some(path) = rounded_rect_path(x, y, w, h, q * self.scale) else {
            return;
        };
        self.fill_path(&path, &paint, SkFillRule::Winding);
    }

    pub fn stroke(&self, a: Rect, radius: f32, width: f32, col: Color) {
        if col.a <= 0.0 || width <= 0.0 || a.w <= 0.0 || a.h <= 0.0 {
            return;
        }
        let Some(paint) = solid_paint(col, 1.0) else {
            return;
        };
        let a = self.at(a).inset(width / 2.0, width / 2.0);
        let q = (radius - width / 2.0).max(0.0).min(a.w / 2.0).min(a.h / 2.0);
        let (x, y, w, h) = self.physical(a);
        let Some(path) = rounded_rect_path(x, y, w, h, q * self.scale) else {
            return;
        };
        let stroke = Stroke { width: width * self.scale, ..Default::default() };
        self.stroke_path(&path, &paint, &stroke);
    }

    pub fn circle(&self, x: f32, y: f32, radius: f32, col: Color) {
        if col.a <= 0.0 || radius <= 0.0 {
            return;
        }
        let Some(paint) = solid_paint(col, 1.0) else {
            return;
        };
        let center = self.point(self.at_x(x), y);
        let Some(path) = PathBuilder::from_circle(center.x, center.y, radius * self.scale) else {
            return;
        };
        self.fill_path(&path, &paint, SkFillRule::Winding);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn arc(&self, x: f32, y: f32, radius: f32, width: f32, from: f32, to: f32, col: Color) {
        let len = (to - from).clamp(0.0, 1.0);
        if len <= 0.002 || col.a <= 0.0 || width <= 0.0 || radius <= 0.0 {
            return;
        }
        let Some(paint) = solid_paint(col, 1.0) else {
            return;
        };
        let center = self.point(self.at_x(x), y);
        let r = radius * self.scale;
        let path = if len >= 0.999 { PathBuilder::from_circle(center.x, center.y, r) } else { arc_path(center.x, center.y, r, from, len) };
        let Some(path) = path else {
            return;
        };
        let stroke = Stroke { width: width * self.scale, line_cap: tiny_skia::LineCap::Round, line_join: tiny_skia::LineJoin::Round, ..Default::default() };
        self.stroke_path(&path, &paint, &stroke);
    }

    pub fn contours(&self, all: &[Vec<(f32, f32)>], a: Rect, col: Color) {
        if col.a <= 0.0 {
            return;
        }
        let Some(paint) = solid_paint(col, 1.0) else {
            return;
        };
        let a = self.at(a);
        let mut builder = PathBuilder::new();
        for outline in all {
            let Some((first, rest)) = outline.split_first() else {
                continue;
            };
            let first = self.point(a.x + first.0, a.y + first.1);
            builder.move_to(first.x, first.y);
            for p in rest {
                let q = self.point(a.x + p.0, a.y + p.1);
                builder.line_to(q.x, q.y);
            }
            builder.close();
        }
        let Some(path) = builder.finish() else {
            return;
        };
        self.fill_path(&path, &paint, SkFillRule::EvenOdd);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn ring(&self, x: f32, y: f32, radius: f32, width: f32, value: f32, col: Color, track: Color) {
        self.arc(x, y, radius, width, 0.0, 1.0, track);
        self.arc(x, y, radius, width, 0.0, value.clamp(0.0, 1.0), col);
    }

    pub fn chart(&self, a: Rect, values: &[f32], width: f32, col: Color, fill: bool) {
        if values.len() < 2 || col.a <= 0.0 {
            return;
        }
        let step = a.w / (values.len() - 1) as f32;
        let p = |i: usize| (self.at_x(a.x + i as f32 * step), a.bottom() - values[i].clamp(0.0, 1.0) * a.h);
        if fill {
            let mut builder = PathBuilder::new();
            let start = self.point(p(0).0, a.bottom());
            builder.move_to(start.x, start.y);
            let first = self.point(p(0).0, p(0).1);
            builder.line_to(first.x, first.y);
            for i in 1..values.len() {
                let (q0, q1) = (p(i - 1), p(i));
                let mx = (q0.0 + q1.0) / 2.0;
                let (q1p, cp0, cp1) = (self.point(q1.0, q1.1), self.point(mx, q0.1), self.point(mx, q1.1));
                builder.cubic_to(cp0.x, cp0.y, cp1.x, cp1.y, q1p.x, q1p.y);
            }
            let last = p(values.len() - 1);
            let end = self.point(last.0, a.bottom());
            builder.line_to(end.x, end.y);
            builder.close();
            if let (Some(path), Some(c1), Some(c2)) = (builder.finish(), sk_color(col.alpha(col.a * 0.35), 1.0), sk_color(col.alpha(0.0), 1.0)) {
                let stops = vec![GradientStop::new(0.0, c1), GradientStop::new(1.0, c2)];
                if let Some(shader) = LinearGradient::new(self.point(a.x, a.y), self.point(a.x, a.bottom()), stops, SpreadMode::Pad, SkTransform::identity()) {
                    let paint = Paint { shader, anti_alias: true, ..Default::default() };
                    self.fill_path(&path, &paint, SkFillRule::Winding);
                }
            }
        }
        let mut stroke_path = PathBuilder::new();
        let first = self.point(p(0).0, p(0).1);
        stroke_path.move_to(first.x, first.y);
        for i in 1..values.len() {
            let (q0, q1) = (p(i - 1), p(i));
            let mx = (q0.0 + q1.0) / 2.0;
            let (q1p, cp0, cp1) = (self.point(q1.0, q1.1), self.point(mx, q0.1), self.point(mx, q1.1));
            stroke_path.cubic_to(cp0.x, cp0.y, cp1.x, cp1.y, q1p.x, q1p.y);
        }
        if let (Some(path), Some(paint)) = (stroke_path.finish(), solid_paint(col, 1.0)) {
            let stroke = Stroke { width: width * self.scale, line_cap: tiny_skia::LineCap::Round, line_join: tiny_skia::LineJoin::Round, ..Default::default() };
            self.stroke_path(&path, &paint, &stroke);
        }
    }

    pub fn text(&self, s: &str, a: Rect, t: TextStyle) {
        if let Some(cut) = self.gfx.shared.cut.borrow_mut().as_mut() {
            let (w, h) = self.gfx.shared.measured(s, t.size, t.weight, t.wrap.then_some(a.w), self.zero());
            if a.w > 0.0 && if t.wrap { h > a.h + 0.5 } else { w > a.w + 0.05 } {
                cut.insert(s.to_string());
            }
        }
        if s.is_empty() || a.w <= 0.0 || a.h <= 0.0 || t.size <= 0.0 || !self.sees(a) {
            return;
        }
        let rtl = self.mirrored && reads_rtl(s);
        let digits = shown(s, self.zero(), rtl);
        let layout_text = directed(&digits, rtl);
        let align = match t.align {
            Align::Left if self.mirrored != rtl => Align::Right,
            Align::Right if self.mirrored != rtl => Align::Left,
            other => other,
        };
        let a = self.at(a);
        let (px, py, pw, ph) = self.physical(a);
        if pw <= 0.0 || ph <= 0.0 {
            return;
        }
        let wrap = if t.wrap { Wrap::Word } else { Wrap::None };
        let ellipsize = if t.wrap { Ellipsize::None } else { Ellipsize::End(EllipsizeHeightLimit::Lines(1)) };
        let buffer = self.gfx.shared.build_buffer(&layout_text, t.size * self.scale, t.weight, t.size >= 18.0, Some(pw), wrap, ellipsize, Some(cosmic_align(align)));
        let bounds = layout_bounds(&buffer);
        let yoff = if t.wrap { 0.0 } else { (ph - bounds.height) / 2.0 };
        let clip = if !t.wrap && rtl { None } else { Some((px, py, px + pw, py + ph)) };
        let mut target = self.target.borrow_mut();
        self.gfx.shared.draw_buffer(&buffer, &mut target, (px, py + yoff), t.color, 1.0, clip, self.mask.as_deref());
    }

    pub fn typed(&self, s: &str, a: Rect, size: f32, weight: u16, col: Color, rtl: bool) {
        if s.is_empty() || size <= 0.0 || col.a <= 0.0 {
            return;
        }
        let w = self.gfx.shared.typed(s, size, weight, rtl);
        if w <= 0.0 {
            return;
        }
        let Some(buffer) = self.gfx.shared.line_buffer(s, size * self.scale, weight, size >= 18.0, rtl) else {
            return;
        };
        let at = self.at(rect(a.x, a.y, w, a.h));
        let (px, py, pw, ph) = self.physical(at);
        if pw <= 0.0 || ph <= 0.0 {
            return;
        }
        let clip = Some((px, py, px + pw, py + ph));
        let mut target = self.target.borrow_mut();
        self.gfx.shared.draw_buffer(&buffer, &mut target, (px, py), col, 1.0, clip, self.mask.as_deref());
    }

    pub fn measure(&self, s: &str, size: f32, weight: u16) -> f32 {
        self.gfx.shared.measured(s, size, weight, None, self.zero()).0
    }

    pub fn height(&self, s: &str, size: f32, weight: u16, w: f32) -> f32 {
        self.gfx.shared.measured(s, size, weight, Some(w), self.zero()).1
    }

    pub fn icon(&self, glyph: char, a: Rect, size: f32, col: Color) {
        if size <= 0.0 || col.a <= 0.0 || !self.sees(a) {
            return;
        }
        let glyph = if self.mirrored { turned(glyph) } else { glyph };
        if let Some(symbol) = icon_symbol(glyph) {
            if let Some(buffer) = self.gfx.shared.icon_buffer(symbol, size * self.scale, a.w * self.scale) {
                let bounds = layout_bounds(&buffer);
                let a = self.at(a);
                let (px, py, pw, ph) = self.physical(a);
                if pw > 0.0 && ph > 0.0 {
                    let origin = (px, py + (ph - bounds.height) / 2.0);
                    let mut target = self.target.borrow_mut();
                    self.gfx.shared.draw_buffer(&buffer, &mut target, origin, col, 1.0, None, self.mask.as_deref());
                    return;
                }
            }
        }
        self.fallback_icon(a, size, col);
    }

    fn fallback_icon(&self, a: Rect, size: f32, col: Color) {
        let Some(paint) = solid_paint(col, 1.0) else {
            return;
        };
        let a = self.at(a);
        let center = self.point(a.cx(), a.cy());
        let radius = (a.w.min(a.h) * 0.28 * self.scale).max(1.0);
        let Some(path) = PathBuilder::from_circle(center.x, center.y, radius) else {
            return;
        };
        let stroke = Stroke { width: (size * 0.12 * self.scale).max(1.0), ..Default::default() };
        self.stroke_path(&path, &paint, &stroke);
    }

    fn draw_image(&self, b: &Bitmap, a: Rect, radius: f32, opacity: f32, fit: bool) {
        if opacity <= 0.0 || a.w <= 0.0 || a.h <= 0.0 || b.w == 0 || b.h == 0 || !self.sees(a) {
            return;
        }
        let Some(source) = b.pixmap() else {
            return;
        };
        let a = self.at(a);
        let (k, dest) = if fit {
            let k = (a.w / b.w as f32).min(a.h / b.h as f32);
            (k, a.center(b.w as f32 * k, b.h as f32 * k))
        } else {
            let k = (a.w / b.w as f32).max(a.h / b.h as f32);
            (k, rect(a.cx() - b.w as f32 * k / 2.0, a.cy() - b.h as f32 * k / 2.0, b.w as f32 * k, b.h as f32 * k))
        };
        if k <= 0.0 || dest.w <= 0.0 || dest.h <= 0.0 {
            return;
        }
        let ratio = k * self.scale;
        let tx = self.origin.0 + dest.x * self.scale;
        let ty = self.origin.1 + dest.y * self.scale;
        let transform = SkTransform::from_row(ratio, 0.0, 0.0, ratio, tx, ty);
        let shader = Pattern::new(source.as_ref(), SpreadMode::Pad, FilterQuality::Bicubic, opacity.clamp(0.0, 1.0), transform);
        let paint = Paint { shader, anti_alias: true, ..Default::default() };
        let Some(path) = (if fit {
            tiny_skia::Rect::from_xywh(tx, ty, dest.w * self.scale, dest.h * self.scale).map(PathBuilder::from_rect)
        } else {
            let (x, y, w, h) = self.physical(a);
            let q = radius.max(0.0).min(a.w / 2.0).min(a.h / 2.0) * self.scale;
            rounded_rect_path(x, y, w, h, q)
        }) else {
            return;
        };
        self.fill_path(&path, &paint, SkFillRule::Winding);
    }

    pub fn image(&self, b: &Bitmap, a: Rect, radius: f32, opacity: f32) {
        self.draw_image(b, a, radius, opacity, false);
    }

    pub fn image_fit(&self, b: &Bitmap, a: Rect, opacity: f32) {
        self.draw_image(b, a, 0.0, opacity, true);
    }

    pub fn inner(&mut self, r: Rect, draw: impl FnOnce(&mut Painter)) {
        let r = self.at(r);
        let origin = (self.origin.0 + r.x * self.scale, self.origin.1 + r.y * self.scale);
        let mut p = self.child(self.target.clone(), origin, (r.w, r.h), self.seen.offset(-r.x, -r.y), self.mask.clone(), self.clip_px);
        draw(&mut p);
    }

    pub fn clip(&mut self, a: Rect) {
        let a = self.at(a);
        let (x, y, w, h) = self.physical(a);
        let new_clip = (x, y, x + w, y + h);
        let clip_px = match self.clip_px {
            Some((x0, y0, x1, y1)) => (x0.max(new_clip.0), y0.max(new_clip.1), x1.min(new_clip.2), y1.min(new_clip.3)),
            None => new_clip,
        };
        self.clips.push(ClipState { seen: self.seen, mask: self.mask.clone(), clip_px: self.clip_px });
        self.mask = self.clip_mask_for(clip_px);
        self.clip_px = Some(clip_px);
        let s = self.seen;
        let (cx, cy) = (s.x.max(a.x), s.y.max(a.y));
        self.seen = rect(cx, cy, (s.right().min(a.right()) - cx).max(0.0), (s.bottom().min(a.bottom()) - cy).max(0.0));
    }

    pub fn unclip(&mut self) {
        if let Some(state) = self.clips.pop() {
            self.seen = state.seen;
            self.mask = state.mask;
            self.clip_px = state.clip_px;
        }
    }
}

fn cosmic_align(align: Align) -> TextAlign {
    match align {
        Align::Left => TextAlign::Left,
        Align::Center => TextAlign::Center,
        Align::Right => TextAlign::Right,
    }
}

#[inline(always)]
fn shade(data: &mut [u8], at: usize, a: u8) {
    if a == 0 {
        return;
    }
    let keep = 256 - a as u32;
    let d = &mut data[at..at + 4];
    for v in d.iter_mut().take(3) {
        *v = ((*v as u32 * keep) >> 8) as u8;
    }
    d[3] = (a as u32 + (d[3] as u32 * keep) / 256).min(255) as u8;
}

fn gradient_premul(stops: &[(f32, Color)], t: f32) -> [u8; 4] {
    if stops.is_empty() {
        return [0; 4];
    }
    let t = t.clamp(0.0, 1.0);
    let mut col = stops[0].1;
    if t >= stops[stops.len() - 1].0 {
        col = stops[stops.len() - 1].1;
    } else if t > stops[0].0 {
        for w in stops.windows(2) {
            let (a, b) = (w[0], w[1]);
            if t <= b.0 {
                let span = (b.0 - a.0).max(1e-6);
                let f = ((t - a.0) / span).clamp(0.0, 1.0);
                col = Color { r: a.1.r + (b.1.r - a.1.r) * f, g: a.1.g + (b.1.g - a.1.g) * f, b: a.1.b + (b.1.b - a.1.b) * f, a: a.1.a + (b.1.a - a.1.a) * f };
                break;
            }
        }
    }
    let a = col.a.clamp(0.0, 1.0);
    [(col.r.clamp(0.0, 1.0) * a * 255.0).round() as u8, (col.g.clamp(0.0, 1.0) * a * 255.0).round() as u8, (col.b.clamp(0.0, 1.0) * a * 255.0).round() as u8, (a * 255.0).round() as u8]
}

fn sk_color(col: Color, opacity: f32) -> Option<tiny_skia::Color> {
    tiny_skia::Color::from_rgba(col.r.clamp(0.0, 1.0), col.g.clamp(0.0, 1.0), col.b.clamp(0.0, 1.0), (col.a * opacity).clamp(0.0, 1.0))
}

fn solid_paint(col: Color, opacity: f32) -> Option<Paint<'static>> {
    if col.a <= 0.0 || opacity <= 0.0 {
        return None;
    }
    let color = sk_color(col, opacity)?;
    Some(Paint { shader: Shader::SolidColor(color), anti_alias: true, ..Default::default() })
}

fn rounded_rect_path(x: f32, y: f32, w: f32, h: f32, radius: f32) -> Option<Path> {
    if w <= 0.0 || h <= 0.0 {
        return None;
    }
    let r = radius.max(0.0).min(w / 2.0).min(h / 2.0);
    if r <= 0.0001 {
        return tiny_skia::Rect::from_xywh(x, y, w, h).map(PathBuilder::from_rect);
    }
    let (k, right, bottom) = (KAPPA * r, x + w, y + h);
    let mut b = PathBuilder::new();
    b.move_to(x + r, y);
    b.line_to(right - r, y);
    b.cubic_to(right - r + k, y, right, y + r - k, right, y + r);
    b.line_to(right, bottom - r);
    b.cubic_to(right, bottom - r + k, right - r + k, bottom, right - r, bottom);
    b.line_to(x + r, bottom);
    b.cubic_to(x + r - k, bottom, x, bottom - r + k, x, bottom - r);
    b.line_to(x, y + r);
    b.cubic_to(x, y + r - k, x + r - k, y, x + r, y);
    b.close();
    b.finish()
}

fn arc_path(cx: f32, cy: f32, radius: f32, from: f32, len: f32) -> Option<Path> {
    let start = from * std::f32::consts::TAU;
    let sweep = len * std::f32::consts::TAU;
    let steps = (sweep / std::f32::consts::FRAC_PI_2).ceil().max(1.0) as usize;
    let step = sweep / steps as f32;
    let on = |t: f32| (cx + radius * t.sin(), cy - radius * t.cos());
    let delta = |t: f32| (radius * t.cos(), radius * t.sin());
    let k = 4.0 / 3.0 * (step / 4.0).tan();
    let mut b = PathBuilder::new();
    let first = on(start);
    b.move_to(first.0, first.1);
    for i in 0..steps {
        let (t0, t1) = (start + step * i as f32, start + step * (i + 1) as f32);
        let (p0, p3) = (on(t0), on(t1));
        let (d0, d1) = (delta(t0), delta(t1));
        b.cubic_to(p0.0 + k * d0.0, p0.1 + k * d0.1, p3.0 - k * d1.0, p3.1 - k * d1.1, p3.0, p3.1);
    }
    b.finish()
}

fn turned(glyph: char) -> char {
    match u32::from(glyph) {
        0xE76B => char::from_u32(0xE76C).unwrap_or(glyph),
        0xE76C => char::from_u32(0xE76B).unwrap_or(glyph),
        0xE72B => char::from_u32(0xE72A).unwrap_or(glyph),
        0xE72A => char::from_u32(0xE72B).unwrap_or(glyph),
        _ => glyph,
    }
}

fn icon_symbol(glyph: char) -> Option<char> {
    match u32::from(glyph) {
        0xE713 => Some('⚙'),
        0xE721 => Some('🔍'),
        0xE72C | 0xE777 => Some('↻'),
        0xEB5E => Some('▁'),
        0xE872 => Some('▃'),
        0xE873 => Some('▅'),
        0xE874 => Some('▇'),
        0xE701 => Some('█'),
        0xE839 | 0xE968 => Some('⇅'),
        0xF384 => Some('⊘'),
        0xE702 => Some('ᛒ'),
        0xE992 => Some('♪'),
        0xE993 => Some('♫'),
        0xE994 => Some('♬'),
        0xE995 => Some('♩'),
        0xE74F => Some('×'),
        0xE7E8 => Some('⏻'),
        0xE72E | 0xE8D7 | 0xE776 => Some('⚿'),
        0xE708 | 0xE917 | 0xF08C => Some('☾'),
        0xF3B1 => Some('⇥'),
        0xF5B0 => Some('▶'),
        0xF8AE => Some('‖'),
        0xF8AD => Some('⏭'),
        0xF8AC => Some('⏮'),
        0xEA8F => Some('🔔'),
        0xE787 | 0xE950 | 0xE7C4 | 0xED14 => Some('▦'),
        0xE710 => Some('＋'),
        0xE896 => Some('⬇'),
        0xE74D | 0xE711 => Some('✕'),
        0xE718 => Some('⚑'),
        0xE77A => Some('⚐'),
        0xE73E => Some('✓'),
        0xE76C => Some('›'),
        0xE76B => Some('‹'),
        0xE70D => Some('▾'),
        0xE70E => Some('▴'),
        0xE72B => Some('↩'),
        0xE72A => Some('↪'),
        0xE8B7 | 0xEEA0 => Some('▤'),
        0xE8A5 => Some('▯'),
        0xE774 => Some('◎'),
        0xE8EF => Some('±'),
        0xE8C8 => Some('⧉'),
        0xE77F => Some('⎘'),
        0xE722 | 0xE7B3 | 0xE7F1 => Some('◉'),
        0xE720 | 0xEC54 => Some('🎤'),
        0xE706 => Some('☀'),
        0xE916 | 0xE823 => Some('◷'),
        0xEDA2 | 0xEC15 => Some('◫'),
        0xE88E => Some('⊔'),
        0xE88A => Some('◎'),
        0xE705 => Some('⊞'),
        0xE709 => Some('✈'),
        0xE793 => Some('◐'),
        0xE9E9 => Some('☰'),
        0xE7F6 | 0xE7F5 => Some('♫'),
        0xE765 => Some('⌨'),
        0xE962 => Some('▭'),
        0xE7FC => Some('✥'),
        0xE8EA => Some('✆'),
        0xE77B => Some('●'),
        0xE771 | 0xE70F => Some('✎'),
        0xE71D => Some('⊞'),
        0xE90E => Some('▬'),
        0xF246 => Some('◆'),
        0xE946 => Some('ⓘ'),
        0xE71B => Some('⇲'),
        0xEA18 => Some('⛨'),
        0xE8B9 => Some('▣'),
        0xE8D2 => Some('T'),
        0xE712 => Some('⋯'),
        0xEC0A => Some('❧'),
        0xEC4A | 0xE945 => Some('⚡'),
        0xE943 => Some('⌘'),
        0xE80F => Some('⌂'),
        0xED1A => Some('◌'),
        0xE8A7 | 0xE7F4 => Some('▭'),
        0xF272 | 0xE707 | 0xEF3C => Some('⌖'),
        0xE9D5 => Some('☑'),
        0xF0E3 => Some('✉'),
        0xE71A => Some('■'),
        0xE850..=0xE859 | 0xE83F => Some('▮'),
        0xE863..=0xE86B | 0xEA94 | 0xEA95 => Some('▮'),
        0xE85A..=0xE862 | 0xE83E | 0xEA93 => Some('⚡'),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_shapes::color::rgb;

    fn pixel(data: &[u8], width: u32, x: u32, y: u32) -> [u8; 4] {
        let at = ((y * width + x) * 4) as usize;
        [data[at], data[at + 1], data[at + 2], data[at + 3]]
    }

    fn has_ink(data: &[u8]) -> bool {
        data.as_chunks::<4>().0.iter().any(|pixel| pixel[3] > 0)
    }

    fn glyph(code: u32) -> char {
        char::from_u32(code).unwrap()
    }

    #[test]
    fn fill_paints_its_centre_and_leaves_rounded_corners_empty() {
        let gfx = Gfx::new().unwrap();
        let out = gfx.offscreen(40, 40, 1.0, |p| p.fill(rect(0.0, 0.0, 40.0, 40.0), 12.0, rgb(0xff0000))).unwrap();
        assert_eq!(pixel(&out, 40, 20, 20), [0, 0, 255, 255]);
        assert_eq!(pixel(&out, 40, 0, 0)[3], 0);
    }

    #[test]
    fn glass_shadow_is_strongest_at_the_edge_and_falls_off_outward() {
        let gfx = Gfx::new().unwrap();
        let r = rect(60.0, 40.0, 120.0, 40.0);
        let out = gfx.offscreen(240, 140, 1.0, |p| p.glass_shadow(r, 0.55, 100.0, (0.0, 1.0))).unwrap();
        assert_eq!(pixel(&out, 240, 120, 116)[3], 0);
        let below = pixel(&out, 240, 120, 83)[3];
        let above = pixel(&out, 240, 120, 37)[3];
        let near = pixel(&out, 240, 120, 84)[3];
        let far = pixel(&out, 240, 120, 104)[3];
        assert!(below > 20 && below > above, "below={below} above={above}");
        assert!(near > far, "near={near} far={far}");
        let side_near = pixel(&out, 240, 62, 60)[3];
        let side_far = pixel(&out, 240, 26, 60)[3];
        assert!(side_near > 10 && side_far == 0, "horizontal shadow falloff near={side_near} far={side_far}");
    }

    #[test]
    fn glass_rim_draws_a_gradient_border_inside_the_bounds() {
        let gfx = Gfx::new().unwrap();
        let r = rect(10.0, 10.0, 40.0, 40.0);
        let stops = [(0.0, Color::WHITE.alpha(0.8)), (1.0, Color::WHITE.alpha(0.2))];
        let out = gfx.offscreen(60, 60, 1.0, |p| p.glass_rim(r, 8.0, 1.0, &stops)).unwrap();
        assert!(pixel(&out, 60, 30, 10)[3] > pixel(&out, 60, 30, 49)[3]);
        assert_eq!(pixel(&out, 60, 30, 30)[3], 0);
    }

    #[test]
    fn a_vertical_gradient_moves_from_its_first_to_its_last_stop() {
        let gfx = Gfx::new().unwrap();
        let stops = [(0.0, rgb(0xff0000)), (1.0, rgb(0x0000ff))];
        let out = gfx.offscreen(20, 40, 1.0, |p| p.fill_gradient(rect(0.0, 0.0, 20.0, 40.0), 0.0, &stops, false)).unwrap();
        let top = pixel(&out, 20, 10, 1);
        let bottom = pixel(&out, 20, 10, 38);
        assert!(top[2] > 200 && top[0] < 50, "{top:?}");
        assert!(bottom[0] > 200 && bottom[2] < 50, "{bottom:?}");
    }

    #[test]
    fn a_horizontal_gradient_moves_across_the_box() {
        let gfx = Gfx::new().unwrap();
        let stops = [(0.0, rgb(0xff0000)), (1.0, rgb(0x0000ff))];
        let out = gfx.offscreen(40, 20, 1.0, |p| p.fill_gradient(rect(0.0, 0.0, 40.0, 20.0), 0.0, &stops, true)).unwrap();
        assert!(pixel(&out, 40, 1, 10)[2] > 200);
        assert!(pixel(&out, 40, 38, 10)[0] > 200);
    }

    #[test]
    fn stroke_and_circle_draw_outlines_and_discs() {
        let gfx = Gfx::new().unwrap();
        let out = gfx.offscreen(30, 30, 1.0, |p| p.stroke(rect(2.0, 2.0, 26.0, 26.0), 4.0, 2.0, Color::WHITE)).unwrap();
        assert!(pixel(&out, 30, 15, 2)[3] > 0);
        assert_eq!(pixel(&out, 30, 15, 15)[3], 0);
        let out = gfx.offscreen(20, 20, 1.0, |p| p.circle(10.0, 10.0, 5.0, Color::WHITE)).unwrap();
        assert_eq!(pixel(&out, 20, 10, 10), [255, 255, 255, 255]);
        assert_eq!(pixel(&out, 20, 0, 0)[3], 0);
    }

    #[test]
    fn arcs_and_rings_leave_ink_only_on_their_sweep() {
        let gfx = Gfx::new().unwrap();
        let out = gfx.offscreen(40, 40, 1.0, |p| p.arc(20.0, 20.0, 12.0, 4.0, 0.0, 0.25, Color::WHITE)).unwrap();
        assert!(pixel(&out, 40, 20, 6)[3] > 0);
        assert_eq!(pixel(&out, 40, 20, 34)[3], 0);
        let out = gfx.offscreen(40, 40, 1.0, |p| p.ring(20.0, 20.0, 12.0, 4.0, 0.5, Color::WHITE, Color::BLACK)).unwrap();
        assert_eq!(pixel(&out, 40, 20, 6)[3], 255);
        assert_eq!(pixel(&out, 40, 20, 33)[3], 255);
    }

    #[test]
    fn contours_leave_an_inner_outline_as_a_hole() {
        let gfx = Gfx::new().unwrap();
        let outer = vec![(0.0, 0.0), (20.0, 0.0), (20.0, 20.0), (0.0, 20.0)];
        let inner = vec![(6.0, 6.0), (14.0, 6.0), (14.0, 14.0), (6.0, 14.0)];
        let out = gfx.offscreen(20, 20, 1.0, |p| p.contours(&[outer, inner], rect(0.0, 0.0, 20.0, 20.0), Color::WHITE)).unwrap();
        assert_eq!(pixel(&out, 20, 3, 10)[3], 255);
        assert_eq!(pixel(&out, 20, 10, 10)[3], 0);
    }

    #[test]
    fn a_chart_draws_its_curve_and_fill() {
        let gfx = Gfx::new().unwrap();
        let out = gfx.offscreen(60, 30, 1.0, |p| p.chart(rect(0.0, 0.0, 60.0, 30.0), &[0.2, 0.8, 0.4, 0.9], 2.0, Color::WHITE, true)).unwrap();
        assert!(has_ink(&out));
    }

    #[test]
    fn text_measures_and_draws_in_its_colour() {
        let fonts = Gfx::fonts().unwrap();
        let (width, height) = fonts.measure("Hello, world", 16.0, 400, None);
        assert!(width > 20.0, "{width}");
        assert!(height >= 16.0, "{height}");
        let gfx = Gfx::new().unwrap();
        let style = TextStyle { size: 24.0, weight: 600, align: Align::Center, color: Color::WHITE, wrap: false };
        let out = gfx.offscreen(160, 48, 1.0, |p| p.text("Hello", rect(0.0, 0.0, 160.0, 48.0), style)).unwrap();
        assert!(has_ink(&out));
    }

    #[test]
    fn wrapped_text_is_taller_and_an_overflowing_line_is_reported_as_cut() {
        let gfx = Gfx::new().unwrap();
        let sh = &gfx.shared;
        let sentence = "wrap this sentence into several lines";
        let (_, one) = sh.measure(sentence, 14.0, 400, None);
        let (wrapped_width, many) = sh.measure(sentence, 14.0, 400, Some(60.0));
        assert!(many > one * 1.5, "{one} vs {many}");
        assert!(wrapped_width <= 60.5, "{wrapped_width}");
        let _ = sh.cut();
        let style = TextStyle { size: 14.0, weight: 400, align: Align::Left, color: Color::WHITE, wrap: true };
        let _ = gfx.offscreen(60, 16, 1.0, |p| p.text(sentence, rect(0.0, 0.0, 60.0, 16.0), style)).unwrap();
        assert!(sh.cut().contains(&sentence.to_string()));
        let _ = sh.cut();
        let fitted = TextStyle { size: 14.0, weight: 400, align: Align::Left, color: Color::WHITE, wrap: false };
        let _ = gfx.offscreen(200, 40, 1.0, |p| p.text("short", rect(0.0, 0.0, 200.0, 40.0), fitted)).unwrap();
        assert!(sh.cut().is_empty());
    }

    #[test]
    fn locale_changes_are_reported_once_and_digits_are_localised() {
        let sh = Gfx::fonts().unwrap();
        assert!(sh.set_locale("ar-EG", '٠'));
        let local = sh.measure("123", 16.0, 400, None);
        assert!(local.0 > 0.0);
        assert!(!sh.set_locale("ar-EG", '٠'));
        assert!(sh.set_locale("ar-EG", '0'));
        let (ascii, _) = sh.measure("123", 16.0, 400, None);
        let (localized, _) = sh.measure("١٢٣", 16.0, 400, None);
        assert!(ascii > 0.0 && localized > 0.0);
    }

    #[test]
    fn typed_queries_round_trip_caret_positions_and_find_selection_pieces() {
        let sh = Gfx::fonts().unwrap();
        let (size, weight) = (13.0, 400);
        let text = "lunch 13:00";
        let width = sh.typed(text, size, weight, false);
        assert!(width > 0.0);
        for i in 0..=text.chars().count() {
            let x = sh.caret_at(text, size, weight, i, false);
            assert_eq!(sh.char_at(text, size, weight, x, false), i, "at {i}");
        }
        assert_eq!(sh.pieces(text, size, weight, (0, 5), false).len(), 1);
        assert_eq!(sh.pieces(text, size, weight, (2, 2), false), Vec::new());
        let rtl = "مرحبا";
        assert!(sh.typed(rtl, size, weight, true) > 0.0);
        for i in 0..=rtl.chars().count() {
            let x = sh.caret_at(rtl, size, weight, i, true);
            assert_eq!(sh.char_at(rtl, size, weight, x, true), i, "rtl at {i}");
        }
        assert!(sh.pieces("هذا Smooth هنا", size, weight, (2, 6), true).len() > 1);
    }

    #[test]
    fn typed_lines_clamp_at_their_ends_and_draw_their_glyphs() {
        let gfx = Gfx::new().unwrap();
        let sh = &gfx.shared;
        let width = sh.typed("abc", 13.0, 400, false);
        assert_eq!(sh.caret_at("abc", 13.0, 400, 0, false), 0.0);
        assert!((sh.caret_at("abc", 13.0, 400, 3, false) - width).abs() < 0.01);
        assert!((sh.caret_at("abc", 13.0, 400, 0, true) - width).abs() < 0.01);
        assert_eq!(sh.caret_at("abc", 13.0, 400, 3, true), 0.0);
        let out = gfx.offscreen(80, 24, 1.0, |p| p.typed("hello", rect(4.0, 4.0, 60.0, 16.0), 13.0, 400, Color::WHITE, false)).unwrap();
        assert!(has_ink(&out));
    }

    #[test]
    fn an_image_covers_its_box_with_rounded_corners_and_opacity() {
        let gfx = Gfx::new().unwrap();
        let red = Bitmap::new(2, 2, [0, 0, 255, 255].repeat(4));
        let out = gfx.offscreen(20, 20, 1.0, |p| p.image(&red, rect(0.0, 0.0, 20.0, 20.0), 8.0, 1.0)).unwrap();
        assert_eq!(pixel(&out, 20, 10, 10), [0, 0, 255, 255]);
        assert_eq!(pixel(&out, 20, 0, 0)[3], 0);
        let half = gfx.offscreen(20, 20, 1.0, |p| p.image(&red, rect(0.0, 0.0, 20.0, 20.0), 0.0, 0.5)).unwrap();
        let alpha = pixel(&half, 20, 10, 10)[3];
        assert!((120..=136).contains(&alpha), "{alpha}");
    }

    #[test]
    fn image_fit_preserves_the_aspect_ratio_inside_the_box() {
        let gfx = Gfx::new().unwrap();
        let wide = Bitmap::new(4, 2, [255, 255, 255, 255].repeat(8));
        let out = gfx.offscreen(20, 20, 1.0, |p| p.image_fit(&wide, rect(0.0, 0.0, 20.0, 20.0), 1.0)).unwrap();
        assert_eq!(pixel(&out, 20, 10, 2)[3], 0);
        assert_eq!(pixel(&out, 20, 10, 10)[3], 255);
        assert_eq!(pixel(&out, 20, 10, 18)[3], 0);
    }

    #[test]
    fn icons_draw_known_and_unknown_glyphs_without_tofu() {
        let gfx = Gfx::new().unwrap();
        for code in [0xE713, 0xE721, 0xE74D, 0xE769] {
            let glyph = glyph(code);
            let out = gfx.offscreen(32, 32, 1.0, |p| p.icon(glyph, rect(0.0, 0.0, 32.0, 32.0), 16.0, Color::WHITE)).unwrap();
            assert!(has_ink(&out), "glyph {code:#x}");
        }
    }

    #[test]
    fn clip_inner_and_mirror_place_painting_in_device_pixels() {
        let gfx = Gfx::new().unwrap();
        let out = gfx
            .offscreen(40, 40, 1.0, |p| {
                p.clip(rect(10.0, 10.0, 20.0, 20.0));
                p.fill(rect(0.0, 0.0, 40.0, 40.0), 0.0, Color::WHITE);
                p.unclip();
                p.fill(rect(30.0, 30.0, 10.0, 10.0), 0.0, Color::WHITE);
                p.inner(rect(0.0, 0.0, 5.0, 5.0), |q| q.fill(q.area(), 0.0, Color::WHITE));
                p.mirror(true);
                p.fill(rect(0.0, 10.0, 10.0, 10.0), 0.0, Color::WHITE);
            })
            .unwrap();
        assert_eq!(pixel(&out, 40, 5, 5)[3], 0);
        assert_eq!(pixel(&out, 40, 20, 20)[3], 255);
        assert_eq!(pixel(&out, 40, 35, 35)[3], 255);
        assert_eq!(pixel(&out, 40, 2, 2)[3], 255);
        assert_eq!(pixel(&out, 40, 5, 15)[3], 0);
        assert_eq!(pixel(&out, 40, 35, 15)[3], 255);
    }

    #[test]
    fn painting_at_a_scale_uses_physical_pixels() {
        let gfx = Gfx::new().unwrap();
        let out = gfx.offscreen(40, 40, 2.0, |p| p.fill(rect(0.0, 0.0, 20.0, 20.0), 0.0, Color::WHITE)).unwrap();
        assert_eq!(pixel(&out, 40, 35, 35)[3], 255);
        assert_eq!(pixel(&out, 40, 5, 5)[3], 255);
    }

    #[test]
    fn families_are_listed_and_a_family_can_be_chosen_and_reset() {
        let sh = Gfx::fonts().unwrap();
        let all = sh.families();
        assert!(!all.is_empty());
        assert!(!sh.has_family("smooth-compose-missing-family"));
        sh.set_family(&all[0]);
        assert!(sh.measure("Smooth", 15.0, 400, None).0 > 0.0);
        sh.set_family("");
        assert!(sh.measure("Smooth", 15.0, 400, None).0 > 0.0);
    }

    #[test]
    fn a_baseline_stands_inside_its_line_and_an_oversized_line_ellipsizes_to_its_width() {
        let sh = Gfx::fonts().unwrap();
        let baseline = sh.baseline("Hg", 20.0, 400);
        assert!(baseline > 0.0 && baseline < 20.0, "{baseline}");
        let buffer = sh.build_buffer("a line that does not fit", 16.0, 400, false, Some(40.0), Wrap::None, Ellipsize::End(EllipsizeHeightLimit::Lines(1)), Some(TextAlign::Left));
        let bounds = layout_bounds(&buffer);
        assert!(bounds.width <= 40.5, "{}", bounds.width);
        assert!(buffer.layout_runs().next().is_some_and(|run| !run.glyphs.is_empty()));
    }

    #[test]
    fn repeated_shaping_reuses_cached_layout_and_draws_identically() {
        let gfx = Gfx::new().unwrap();
        let sh = &gfx.shared;
        let first = sh.build_buffer("Hello 123", 16.0, 400, false, None, Wrap::None, Ellipsize::None, None);
        let second = sh.build_buffer("Hello 123", 16.0, 400, false, None, Wrap::None, Ellipsize::None, None);
        assert!(Rc::ptr_eq(&first, &second));
        let glyphs = |buffer: &Buffer| buffer.layout_runs().flat_map(|run| run.glyphs.iter().map(|glyph| (glyph.glyph_id, glyph.x.to_bits(), glyph.w.to_bits()))).collect::<Vec<_>>();
        let layout = glyphs(first.as_ref());
        assert!(!layout.is_empty());
        assert_eq!(layout, glyphs(second.as_ref()));
        let style = TextStyle { size: 16.0, weight: 400, align: Align::Left, color: Color::WHITE, wrap: false };
        let draw = |p: &mut Painter| p.text("Hello 123", rect(0.0, 0.0, 160.0, 40.0), style);
        let a = gfx.offscreen(160, 40, 1.0, draw).unwrap();
        let b = gfx.offscreen(160, 40, 1.0, draw).unwrap();
        assert!(has_ink(&a));
        assert_eq!(a, b);
    }

    #[test]
    fn changing_family_invalidates_cached_shaping() {
        let sh = Gfx::fonts().unwrap();
        let buffer = sh.build_buffer("Smooth", 15.0, 400, false, None, Wrap::None, Ellipsize::None, None);
        assert!(!sh.shapes.borrow().is_empty());
        let epoch = sh.epoch.get();
        let all = sh.families();
        let next = all.iter().find(|name| !sh.family.borrow().0.eq_ignore_ascii_case(name)).cloned().unwrap_or_default();
        sh.set_family(&next);
        assert!(sh.epoch.get() > epoch);
        assert!(sh.shapes.borrow().is_empty());
        assert!(sh.widths.borrow().is_empty());
        assert!(sh.measure("Smooth", 15.0, 400, None).0 > 0.0);
        let again = sh.build_buffer("Smooth", 15.0, 400, false, None, Wrap::None, Ellipsize::None, None);
        assert!(!Rc::ptr_eq(&buffer, &again));
    }

    #[test]
    fn equivalent_locale_tags_skip_rebuilding_and_real_changes_apply() {
        let sh = Gfx::fonts().unwrap();
        sh.set_locale("en-US", '0');
        let width = sh.measure("Smooth", 16.0, 400, None).0;
        let buffer = sh.build_buffer("Smooth", 16.0, 400, false, None, Wrap::None, Ellipsize::None, None);
        let count = sh.shapes.borrow().len();
        let epoch = sh.epoch.get();
        assert!(!sh.set_locale("en", '0'));
        assert_eq!(sh.epoch.get(), epoch);
        assert_eq!(sh.shapes.borrow().len(), count);
        assert!(Rc::ptr_eq(&buffer, &sh.build_buffer("Smooth", 16.0, 400, false, None, Wrap::None, Ellipsize::None, None)));
        assert_eq!(sh.measure("Smooth", 16.0, 400, None).0, width);
        assert!(sh.set_locale("ja-JP", '0'));
        assert!(sh.epoch.get() > epoch);
        assert!(sh.shapes.borrow().is_empty());
        assert!(sh.measure("Smooth", 16.0, 400, None).0 > 0.0);
        let rebuilt = sh.epoch.get();
        assert!(!sh.set_locale("ja", '0'));
        assert_eq!(sh.epoch.get(), rebuilt);
        assert!(sh.set_locale("ja", '٠'));
        assert!(sh.epoch.get() > rebuilt);
        assert!(sh.measure("١٢٣", 16.0, 400, None).0 > 0.0);
    }

    #[test]
    fn cached_shaping_handles_rtl_and_localised_digits_without_panicking() {
        let gfx = Gfx::new().unwrap();
        let sh = &gfx.shared;
        assert!(sh.set_locale("ar-EG", '٠'));
        let text = "مرحبا ١٢٣";
        let first = sh.line_buffer(text, 15.0, 400, false, true).unwrap();
        let second = sh.line_buffer(text, 15.0, 400, false, true).unwrap();
        assert!(Rc::ptr_eq(&first, &second));
        let width = layout_bounds(&first).width;
        assert!(width > 0.0);
        assert!(sh.typed(text, 15.0, 400, true) > 0.0);
        assert!(sh.caret_at(text, 15.0, 400, 2, true) >= 0.0);
        assert!(!sh.pieces(text, 15.0, 400, (0, 5), true).is_empty());
        let _ = sh.char_at(text, 15.0, 400, width / 2.0, true);
        let style = TextStyle { size: 15.0, weight: 400, align: Align::Right, color: Color::WHITE, wrap: false };
        let draw = |p: &mut Painter| {
            p.mirror(true);
            p.text(text, rect(0.0, 0.0, 200.0, 40.0), style);
        };
        let a = gfx.offscreen(200, 40, 1.0, draw).unwrap();
        let b = gfx.offscreen(200, 40, 1.0, draw).unwrap();
        assert!(has_ink(&a));
        assert_eq!(a, b);
    }
}
