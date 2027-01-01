use crate::{Error, Result};
use std::io::Cursor;
use std::path::Path;

#[derive(Clone, PartialEq)]
pub struct Pixels {
    pub w: u32,
    pub h: u32,
    pub bgra: Vec<u8>,
}

impl std::fmt::Debug for Pixels {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}x{}", self.w, self.h)
    }
}

impl Pixels {
    pub fn rgba(&self) -> Vec<u8> {
        self.bgra.as_chunks::<4>().0.iter().flat_map(|p| [p[2], p[1], p[0], p[3]]).collect()
    }

    pub fn shrink(&self, w: u32, h: u32) -> Pixels {
        let (w, h) = (w.clamp(1, self.w.max(1)), h.clamp(1, self.h.max(1)));
        let mut out = Vec::with_capacity((w * h * 4) as usize);
        for y in 0..h {
            let (y0, y1) = (y * self.h / h, ((y + 1) * self.h / h).max(y * self.h / h + 1));
            for x in 0..w {
                let (x0, x1) = (x * self.w / w, ((x + 1) * self.w / w).max(x * self.w / w + 1));
                let mut s = [0u32; 4];
                for yy in y0..y1 {
                    for p in self.bgra[((yy * self.w + x0) * 4) as usize..((yy * self.w + x1) * 4) as usize].as_chunks::<4>().0 {
                        for i in 0..4 {
                            s[i] += p[i] as u32;
                        }
                    }
                }
                let n = (y1 - y0) * (x1 - x0);
                out.extend(s.map(|v| (v / n) as u8));
            }
        }
        Pixels { w, h, bgra: out }
    }

    pub fn blur(&mut self, radius: usize) {
        let (w, h) = (self.w as usize, self.h as usize);
        if w == 0 || h == 0 || radius == 0 {
            return;
        }
        let mut tmp = vec![0u8; self.bgra.len()];
        let pass = |src: &[u8], dst: &mut [u8], n: usize, lines: usize, step: usize, line: usize| {
            for l in 0..lines {
                let at = |i: isize| l * line + (i.clamp(0, n as isize - 1) as usize) * step;
                for c in 0..4 {
                    let r = radius as isize;
                    let mut sum: u32 = (-r..=r).map(|i| src[at(i) + c] as u32).sum();
                    for i in 0..n as isize {
                        dst[at(i) + c] = (sum / (2 * r as u32 + 1)) as u8;
                        sum = sum + src[at(i + r + 1) + c] as u32 - src[at(i - r) + c] as u32;
                    }
                }
            }
        };
        for _ in 0..3 {
            pass(&self.bgra, &mut tmp, w, h, 4, w * 4);
            pass(&tmp, &mut self.bgra, h, w, w * 4, 4);
        }
    }
}

pub(crate) const MOST_PIXELS: usize = 128 << 20;
const MOST_BYTES: u64 = 128 << 20;

fn from_rgba(w: u32, h: u32, rgba: &[u8]) -> Result<Pixels> {
    if w == 0 || h == 0 {
        return Err(Error::new("image has no pixels"));
    }
    let count = w as usize * h as usize;
    if count > MOST_PIXELS || rgba.len() != count * 4 {
        return Err(Error::new("image is too large"));
    }
    let mut bgra = Vec::with_capacity(count * 4);
    for p in rgba.as_chunks::<4>().0 {
        let a = p[3] as u32;
        bgra.extend([((p[2] as u32 * a + 127) / 255) as u8, ((p[1] as u32 * a + 127) / 255) as u8, ((p[0] as u32 * a + 127) / 255) as u8, p[3]]);
    }
    Ok(Pixels { w, h, bgra })
}

fn to_rgba(p: &Pixels) -> Result<Vec<u8>> {
    let count = p.w as usize * p.h as usize;
    if count == 0 || count > MOST_PIXELS || p.bgra.len() != count * 4 {
        return Err(Error::new("invalid pixel buffer"));
    }
    let mut rgba = Vec::with_capacity(count * 4);
    for q in p.bgra.as_chunks::<4>().0 {
        let a = q[3] as u32;
        let straight = |c: u8| (u32::from(c) * 255 + a / 2).checked_div(a).map_or(0, |v| v.min(255) as u8);
        rgba.extend([straight(q[2]), straight(q[1]), straight(q[0]), q[3]]);
    }
    Ok(rgba)
}

pub fn load(path: &str, max: u32) -> Result<Pixels> {
    let meta = std::fs::metadata(path).map_err(|e| Error::new(format!("cannot read {path}: {e}")))?;
    if meta.len() > MOST_BYTES {
        return Err(Error::new("image file is too large"));
    }
    let bytes = std::fs::read(path).map_err(|e| Error::new(format!("cannot read {path}: {e}")))?;
    decode(&bytes, max)
}

pub fn decode(bytes: &[u8], max: u32) -> Result<Pixels> {
    let format = image::guess_format(bytes).map_err(|e| Error::new(format!("unsupported image: {e}")))?;
    let reader = image::ImageReader::with_format(Cursor::new(bytes), format);
    let (w, h) = reader.into_dimensions().map_err(|e| Error::new(format!("unsupported image: {e}")))?;
    if w == 0 || h == 0 || w as u64 * h as u64 > MOST_PIXELS as u64 {
        return Err(Error::new("image is too large"));
    }
    let decoded = image::load_from_memory(bytes).map_err(|e| Error::new(format!("cannot decode image: {e}")))?;
    let resized = if max > 0 && decoded.width().max(decoded.height()) > max { decoded.thumbnail(max, max) } else { decoded };
    let rgba = resized.to_rgba8();
    from_rgba(rgba.width(), rgba.height(), rgba.as_raw())
}

pub fn save_png(path: &Path, p: &Pixels) -> Result<()> {
    let bytes = png(p)?;
    std::fs::write(path, bytes)?;
    Ok(())
}

pub fn png(p: &Pixels) -> Result<Vec<u8>> {
    let rgba = to_rgba(p)?;
    let image = image::RgbaImage::from_raw(p.w, p.h, rgba).ok_or_else(|| Error::new("invalid pixel buffer"))?;
    let mut out = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(image).write_to(&mut out, image::ImageFormat::Png).map_err(|e| Error::new(format!("cannot encode PNG: {e}")))?;
    Ok(out.into_inner())
}

#[derive(Clone, Copy, Debug, Default)]
pub struct HBITMAP(pub isize);

#[derive(Clone, Copy, Debug, Default)]
pub struct HICON(pub isize);

pub fn from_hbitmap(_b: HBITMAP) -> Option<Pixels> {
    None
}

pub fn from_hicon(_icon: HICON) -> Option<Pixels> {
    None
}

fn exchange(p: &Pixels) -> Pixels {
    let mut out = p.clone();
    for q in out.bgra.as_chunks_mut::<4>().0 {
        let (most, least) = (q[0].max(q[1]).max(q[2]) as i32, q[0].min(q[1]).min(q[2]) as i32);
        let a = (q[3] as i32).max(most);
        for c in &mut q[..3] {
            *c = (*c as i32 + a - most - least) as u8;
        }
    }
    out
}

pub fn for_dark(p: &Pixels) -> Option<Pixels> {
    let (mut all, mut dark, mut light, mut seen) = (0u32, 0, 0, 0);
    for q in p.bgra.as_chunks::<4>().0 {
        let (a, most, least) = (q[3] as u32, q[0].max(q[1]).max(q[2]) as u32, q[0].min(q[1]).min(q[2]) as u32);
        all += a;
        dark += if most * 3 < a { a } else { 0 };
        light += if least * 5 > a * 3 { a } else { 0 };
        seen += if most * 5 > a * 2 { a } else { 0 };
    }
    let tile = all / 255 * 10 > p.w * p.h * 7 && seen * 20 > all;
    if dark * 2 < all || light * 10 > all || tile || all == 0 {
        return None;
    }
    Some(exchange(p))
}

pub fn for_light(p: &Pixels) -> Option<Pixels> {
    let (mut all, mut dark, mut light, mut colored) = (0u32, 0, 0, 0);
    for q in p.bgra.as_chunks::<4>().0 {
        let (a, most, least) = (q[3] as u32, q[0].max(q[1]).max(q[2]) as u32, q[0].min(q[1]).min(q[2]) as u32);
        all += a;
        dark += if most * 3 < a { a } else { 0 };
        light += if least * 5 > a * 3 { a } else { 0 };
        colored += if (most - least) * 6 > a { a } else { 0 };
    }
    let tile = all / 255 * 10 > p.w * p.h * 7 && (dark + colored) * 20 > all;
    if light * 2 < all || dark * 10 > all || colored * 5 > all * 2 || tile || all == 0 {
        return None;
    }
    Some(exchange(p))
}

pub fn round_off(mut p: Pixels) -> Pixels {
    let (w, h) = (p.w as usize, p.h as usize);
    let full = |x: usize, y: usize| p.bgra.get((y * w + x) * 4 + 3).is_some_and(|a| *a > 250);
    if w == 0 || h == 0 || ![(0, 0), (w - 1, 0), (0, h - 1), (w - 1, h - 1)].iter().all(|c| full(c.0, c.1)) {
        return p;
    }
    let r = w.min(h) as f32 * 0.22;
    for (i, q) in p.bgra.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let deep = |at: usize, size: usize| r - (at as f32 + 0.5).min(size as f32 - at as f32 - 0.5);
        let (x, y) = (deep(i % w, w), deep(i / w, h));
        if x > 0.0 && y > 0.0 {
            let part = (r - x.hypot(y) + 0.5).clamp(0.0, 1.0);
            q.iter_mut().for_each(|v| *v = (*v as f32 * part).round() as u8);
        }
    }
    p
}

pub fn trim(p: Pixels) -> Pixels {
    let (w, h) = (p.w as usize, p.h as usize);
    let on = |x: usize, y: usize| p.bgra[(y * w + x) * 4 + 3] > 12;
    let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
    for y in 0..h {
        for x in 0..w {
            if on(x, y) {
                (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1));
            }
        }
    }
    if x1 <= x0 {
        return p;
    }
    let s = (x1 - x0).max(y1 - y0);
    if s * 100 >= w.max(h) * 92 {
        return p;
    }
    let (cx, cy) = (x0 + x1, y0 + y1);
    let mut out = vec![0u8; s * s * 4];
    for y in 0..s {
        for x in 0..s {
            let (sx, sy) = ((cx + 2 * x) as isize - s as isize, (cy + 2 * y) as isize - s as isize);
            let (sx, sy) = (sx / 2, sy / 2);
            if sx >= 0 && sy >= 0 && (sx as usize) < w && (sy as usize) < h {
                let i = (sy as usize * w + sx as usize) * 4;
                out[(y * s + x) * 4..][..4].copy_from_slice(&p.bgra[i..i + 4]);
            }
        }
    }
    Pixels { w: s as u32, h: s as u32, bgra: out }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn png_round_trip_keeps_translucent_pixels() {
        let p = Pixels { w: 2, h: 1, bgra: vec![0, 0, 255, 255, 100, 50, 25, 128] };
        let bytes = png(&p).unwrap();
        let back = decode(&bytes, 0).unwrap();
        assert_eq!((back.w, back.h), (2, 1));
        assert_eq!(&back.bgra[..4], &[0, 0, 255, 255]);
        assert!((back.bgra[4] as i32 - 100).abs() <= 1);
        assert!((back.bgra[5] as i32 - 50).abs() <= 1);
        assert!((back.bgra[6] as i32 - 25).abs() <= 1);
        assert_eq!(back.bgra[7], 128);
    }

    #[test]
    fn shrink_and_trim_keep_expected_dimensions() {
        let p = Pixels { w: 4, h: 4, bgra: vec![255; 4 * 4 * 4] };
        let small = p.shrink(2, 2);
        assert_eq!((small.w, small.h, small.bgra.len()), (2, 2, 16));
        assert_eq!(small.bgra, vec![255; 16]);
        let mut p = Pixels { w: 32, h: 32, bgra: vec![0; 32 * 32 * 4] };
        for y in 12..20 {
            for x in 8..24 {
                p.bgra[(y * 32 + x) * 4 + 3] = 255;
            }
        }
        let t = trim(p);
        assert_eq!((t.w, t.h), (16, 16));
    }

    #[test]
    fn rejects_invalid_pixel_buffers() {
        assert!(png(&Pixels { w: 2, h: 2, bgra: vec![0; 4] }).is_err());
        assert!(decode(b"not an image", 0).is_err());
    }
}
