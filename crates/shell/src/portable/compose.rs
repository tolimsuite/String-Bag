use smooth_core::Rect;

#[allow(clippy::too_many_arguments)]
pub fn blit_over(dst: &mut [u8], dw: u32, dh: u32, src: &[u8], sw: u32, sh: u32, ox: i32, oy: i32) {
    if dw == 0 || dh == 0 || sw == 0 || sh == 0 {
        return;
    }
    debug_assert_eq!(dst.len(), (dw * dh * 4) as usize);
    debug_assert_eq!(src.len(), (sw * sh * 4) as usize);
    let x0 = ox.max(0);
    let y0 = oy.max(0);
    let x1 = (ox + sw as i32).min(dw as i32);
    let y1 = (oy + sh as i32).min(dh as i32);
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let width = (x1 - x0) as usize;
    for y in y0..y1 {
        let sy = (y - oy) as usize;
        let dy = y as usize;
        let sx = (x0 - ox) as usize;
        let si = (sy * sw as usize + sx) * 4;
        let di = (dy * dw as usize + x0 as usize) * 4;
        let srow = &src[si..si + width * 4];
        let drow = &mut dst[di..di + width * 4];
        for (s, d) in srow.as_chunks::<4>().0.iter().zip(drow.as_chunks_mut::<4>().0.iter_mut()) {
            let a = s[3] as u32;
            if a == 0 {
                continue;
            }
            if a == 255 {
                d.copy_from_slice(s);
                continue;
            }
            let inv = 255 - a;
            for c in 0..4 {
                d[c] = (s[c] as u32 + (d[c] as u32 * inv + 127) / 255).min(255) as u8;
            }
        }
    }
}

pub fn clear(pixels: &mut [u8]) {
    pixels.fill(0);
}

pub fn copy_rect(dst: &mut [u8], dw: u32, dh: u32, src: &[u8], r: Rect, scale: f32) -> bool {
    if dw == 0 || dh == 0 || dst.len() != (dw * dh * 4) as usize || src.len() != dst.len() {
        return false;
    }
    let x0 = (r.x * scale).floor().max(0.0) as i32;
    let y0 = (r.y * scale).floor().max(0.0) as i32;
    let x1 = ((r.x + r.w) * scale).ceil().clamp(0.0, dw as f32) as i32;
    let y1 = ((r.y + r.h) * scale).ceil().clamp(0.0, dh as f32) as i32;
    if x1 <= x0 || y1 <= y0 {
        return false;
    }
    let len = (x1 - x0) as usize * 4;
    for y in y0..y1 {
        let di = ((y as u32 * dw + x0 as u32) * 4) as usize;
        dst[di..di + len].copy_from_slice(&src[di..di + len]);
    }
    true
}

pub fn blend_hover(pixels: &mut [u8], w: u32, h: u32, r: Rect, radius: f32, scale: f32, alpha: f32) {
    if alpha <= 0.0 || w == 0 || h == 0 {
        return;
    }
    fill_solid(pixels, w, h, r, radius, scale, [1.0, 1.0, 1.0, alpha]);
}

pub fn fill_solid(pixels: &mut [u8], w: u32, h: u32, r: Rect, radius: f32, scale: f32, rgba: [f32; 4]) {
    if rgba[3] <= 0.0 || w == 0 || h == 0 || r.w <= 0.0 || r.h <= 0.0 {
        return;
    }
    let x0 = (r.x * scale).floor().max(0.0) as i64;
    let y0 = (r.y * scale).floor().max(0.0) as i64;
    let x1 = ((r.x + r.w) * scale).ceil().clamp(0.0, w as f32) as i64;
    let y1 = ((r.y + r.h) * scale).ceil().clamp(0.0, h as f32) as i64;
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let (left, top) = (r.x * scale, r.y * scale);
    let (rw, rh) = (r.w * scale, r.h * scale);
    let (hw, hh) = (rw / 2.0, rh / 2.0);
    let rr = (radius * scale).clamp(0.0, hw.min(hh));
    let (cx, cy) = (left + hw, top + hh);
    let premul = [rgba[0] * rgba[3] * 255.0, rgba[1] * rgba[3] * 255.0, rgba[2] * rgba[3] * 255.0];
    for py in y0..y1 {
        for px in x0..x1 {
            let (fx, fy) = (px as f32 + 0.5, py as f32 + 0.5);
            let qx = (fx - cx).abs() - (hw - rr);
            let qy = (fy - cy).abs() - (hh - rr);
            let sd = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() + qx.max(qy).min(0.0) - rr;
            let coverage = (0.5 - sd).clamp(0.0, 1.0);
            if coverage <= 0.0 {
                continue;
            }
            let a = coverage * rgba[3];
            let keep = 1.0 - a;
            let at = ((py as u32 * w + px as u32) * 4) as usize;
            for c in 0..3 {
                let under = pixels[at + c] as f32;
                pixels[at + c] = (premul[c] * coverage + under * keep).round().clamp(0.0, 255.0) as u8;
            }
            let under = pixels[at + 3] as f32;
            pixels[at + 3] = (255.0 * a + under * keep).round().clamp(0.0, 255.0) as u8;
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn stroke_round_rect(pixels: &mut [u8], w: u32, h: u32, r: Rect, radius: f32, width: f32, scale: f32, rgba: [f32; 4]) {
    if rgba[3] <= 0.0 || width <= 0.0 || w == 0 || h == 0 || r.w <= 0.0 || r.h <= 0.0 {
        return;
    }
    let pad = width + 2.0;
    let x0 = ((r.x - pad) * scale).floor().max(0.0) as i64;
    let y0 = ((r.y - pad) * scale).floor().max(0.0) as i64;
    let x1 = ((r.right() + pad) * scale).ceil().clamp(0.0, w as f32) as i64;
    let y1 = ((r.bottom() + pad) * scale).ceil().clamp(0.0, h as f32) as i64;
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let (cx, cy) = (r.cx() * scale, r.cy() * scale);
    let (hw, hh) = (r.w * scale * 0.5, r.h * scale * 0.5);
    let rr = (radius * scale).clamp(0.0, hw.min(hh));
    let half = width * scale * 0.5;
    let premul = [rgba[0] * rgba[3] * 255.0, rgba[1] * rgba[3] * 255.0, rgba[2] * rgba[3] * 255.0];
    for py in y0..y1 {
        for px in x0..x1 {
            let qx = (px as f32 + 0.5 - cx).abs() - (hw - rr);
            let qy = (py as f32 + 0.5 - cy).abs() - (hh - rr);
            let sd = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() + qx.max(qy).min(0.0) - rr;
            let coverage = (0.5 - (sd.abs() - half)).clamp(0.0, 1.0);
            if coverage <= 0.0 {
                continue;
            }
            let a = coverage * rgba[3];
            let keep = 1.0 - a;
            let at = ((py as u32 * w + px as u32) * 4) as usize;
            for c in 0..3 {
                let under = pixels[at + c] as f32;
                pixels[at + c] = (premul[c] * coverage + under * keep).round().clamp(0.0, 255.0) as u8;
            }
            let under = pixels[at + 3] as f32;
            pixels[at + 3] = (255.0 * a + under * keep).round().clamp(0.0, 255.0) as u8;
        }
    }
}

pub fn ease_bezier(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t <= 0.0 {
        return 0.0;
    }
    if t >= 1.0 {
        return 1.0;
    }
    let (mut lo, mut hi) = (0.0f32, 1.0f32);
    let mut u = t;
    for _ in 0..12 {
        u = (lo + hi) * 0.5;
        let x = 3.0 * (1.0 - u).powi(2) * u * 0.16 + 3.0 * (1.0 - u) * u * u * 0.3 + u * u * u;
        if x < t {
            lo = u;
        } else {
            hi = u;
        }
    }
    1.0 - (1.0 - u).powi(3)
}

#[derive(Clone, Copy)]
struct XSample {
    ia: usize,
    ib: usize,
    wa: u32,
    wb: u32,
    valid: bool,
}

fn xsamples(bx0: i32, bx1: i32, scale_x: f32, off_x: f32, sw: u32) -> Vec<XSample> {
    let mut out = Vec::with_capacity((bx1 - bx0) as usize);
    for px in bx0..bx1 {
        let su = (px as f32 + 0.5 - off_x) / scale_x - 0.5;
        if su < -1.0 || su > sw as f32 {
            out.push(XSample { ia: 0, ib: 0, wa: 0, wb: 0, valid: false });
            continue;
        }
        let x0 = su.floor() as i32;
        let fx = su - x0 as f32;
        let wa = if x0 < 0 || x0 >= sw as i32 { 0 } else { ((1.0 - fx) * 256.0).round() as u32 };
        let wb = if x0 + 1 < 0 || x0 + 1 >= sw as i32 { 0 } else { (fx * 256.0).round() as u32 };
        if wa + wb == 0 {
            out.push(XSample { ia: 0, ib: 0, wa: 0, wb: 0, valid: false });
            continue;
        }
        let xa = x0.clamp(0, sw as i32 - 1) as usize;
        let xb = (x0 + 1).clamp(0, sw as i32 - 1) as usize;
        out.push(XSample { ia: xa * 4, ib: xb * 4, wa, wb, valid: true });
    }
    out
}

struct RowClip {
    xlo: i32,
    xhi: i32,
    full: bool,
    cx: f32,
    hw: f32,
    half: f32,
    vy: f32,
}

impl RowClip {
    fn coverage(&self, px_f: f32) -> f32 {
        if self.full {
            1.0
        } else {
            (self.half - (px_f - self.cx).abs() + 0.5).clamp(0.0, 1.0).min(self.vy)
        }
    }
}

fn row_clip(clip: Option<(Rect, f32)>, pyf: f32, bx0: i32, bx1: i32) -> RowClip {
    let Some((c, r)) = clip else {
        return RowClip { xlo: bx0, xhi: bx1, full: true, cx: 0.0, hw: 0.0, half: 0.0, vy: 1.0 };
    };
    let cx = c.x + c.w * 0.5;
    let cy = c.y + c.h * 0.5;
    let hw = c.w * 0.5;
    let hh = c.h * 0.5;
    let rr = r.clamp(0.0, hw.min(hh));
    let ay = (pyf - cy).abs();
    if ay >= hh + 0.5 {
        return RowClip { xlo: bx0, xhi: bx0, full: false, cx, hw, half: hw, vy: 0.0 };
    }
    let qy = ay - (hh - rr);
    let half = if qy <= 0.0 { hw } else { hw - rr + (rr * rr - qy * qy).max(0.0).sqrt() };
    let vy = if hh - rr >= ay { 1.0 } else { (hh - ay + 0.5).clamp(0.0, 1.0) };
    let xlo = bx0.max((cx - half - 0.5).floor() as i32);
    let xhi = bx1.min((cx + half + 0.5).ceil() as i32);
    let full_lo = (cx - half + 0.5).ceil() as i32;
    let full_hi = (cx + half - 0.5).floor() as i32 + 1;
    let full = vy >= 0.999 && xlo >= full_lo && xhi <= full_hi;
    RowClip { xlo, xhi, full, cx, hw, half, vy }
}

#[allow(clippy::too_many_arguments)]
pub fn blit_affine(dst: &mut [u8], dw: u32, dh: u32, src: &[u8], sw: u32, sh: u32, factor: (f32, f32), offset: (f32, f32), alpha: f32, clip: Option<(Rect, f32)>, inner_clip: Option<Rect>) {
    if dw == 0 || dh == 0 || sw == 0 || sh == 0 || alpha <= 0.0005 || factor.0 <= 0.0001 || factor.1 <= 0.0001 {
        return;
    }
    if dst.len() != (dw * dh * 4) as usize || src.len() != (sw * sh * 4) as usize {
        return;
    }
    let (cleft, ctop, cright, cbottom) = if let Some((c, _)) = clip {
        let (x0, y0) = (c.x.max(0.0), c.y.max(0.0));
        let x1 = c.right().min(dw as f32);
        let y1 = c.bottom().min(dh as f32);
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        (x0, y0, x1, y1)
    } else {
        (0.0, 0.0, dw as f32, dh as f32)
    };
    let integral = (factor.0 - 1.0).abs() < 0.002 && (factor.1 - 1.0).abs() < 0.002;
    let (bx0, by0, bx1, by1) = if integral {
        let ox = offset.0.round();
        let oy = offset.1.round();
        (
            (ox.max(cleft - 1.0)).max(0.0) as i32,
            (oy.max(ctop - 1.0)).max(0.0) as i32,
            ((ox + sw as f32).min(cright + 1.0)).min(dw as f32) as i32,
            ((oy + sh as f32).min(cbottom + 1.0)).min(dh as f32) as i32,
        )
    } else {
        (
            (offset.0.max(cleft - 1.0)).max(0.0) as i32,
            (offset.1.max(ctop - 1.0)).max(0.0) as i32,
            ((offset.0 + sw as f32 * factor.0).min(cright + 1.0)).min(dw as f32).ceil() as i32,
            ((offset.1 + sh as f32 * factor.1).min(cbottom + 1.0)).min(dh as f32).ceil() as i32,
        )
    };
    if bx1 <= bx0 || by1 <= by0 {
        return;
    }
    let (ic_l, ic_t, ic_r, ic_b) = inner_clip.map_or((0.0, 0.0, dw as f32, dh as f32), |r| (r.x, r.y, r.right(), r.bottom()));
    let sw_usize = sw as usize;

    if integral {
        let ox = offset.0.round() as i32;
        let oy = offset.1.round() as i32;
        let alpha8 = (alpha * 256.0).round().min(256.0) as u32;
        for py in by0..by1 {
            let sy = py - oy;
            if sy < 0 || sy >= sh as i32 {
                continue;
            }
            let pyf = py as f32 + 0.5;
            if pyf < ic_t || pyf >= ic_b {
                continue;
            }
            let row_src = sy as usize * sw_usize * 4;
            let row_dst = py as usize * dw as usize * 4;
            let rc = row_clip(clip, py as f32 + 0.5, bx0, bx1);
            if rc.xhi <= rc.xlo {
                continue;
            }
            for px in rc.xlo..rc.xhi {
                let px_f = px as f32 + 0.5;
                if px_f < ic_l || px_f >= ic_r {
                    continue;
                }
                let sx = px - ox;
                if sx < 0 || sx >= sw as i32 {
                    continue;
                }
                let si = row_src + sx as usize * 4;
                let sa = src[si + 3] as u32;
                if sa == 0 {
                    continue;
                }
                let cov = rc.coverage(px_f);
                if cov <= 0.0 {
                    continue;
                }
                let di = row_dst + px as usize * 4;
                if alpha8 >= 256 && (cov - 1.0).abs() < 0.001 {
                    if sa == 255 {
                        dst[di..di + 4].copy_from_slice(&src[si..si + 4]);
                    } else {
                        let keep = 256 - sa;
                        for c in 0..3 {
                            dst[di + c] = (src[si + c] as u32 + (dst[di + c] as u32 * keep + 127) / 255).min(255) as u8;
                        }
                        dst[di + 3] = (sa + (dst[di + 3] as u32 * keep + 127) / 255).min(255) as u8;
                    }
                    continue;
                }
                let m8 = ((alpha * cov).min(1.0) * 256.0).round() as u32;
                let keep = 256 - ((sa * m8) >> 8);
                for c in 0..3 {
                    dst[di + c] = (((src[si + c] as u32 * m8) >> 8) + ((dst[di + c] as u32 * keep + 127) >> 8)).min(255) as u8;
                }
                dst[di + 3] = (((sa * m8) >> 8) + ((dst[di + 3] as u32 * keep + 127) >> 8)).min(255) as u8;
            }
        }
        return;
    }

    let xs = xsamples(bx0, bx1, factor.0, offset.0, sw);
    for py in by0..by1 {
        let pyf = py as f32 + 0.5;
        if pyf < ic_t || pyf >= ic_b {
            continue;
        }
        let rc = row_clip(clip, pyf, bx0, bx1);
        if rc.xhi <= rc.xlo {
            continue;
        }
        let sy_f = (pyf - offset.1) / factor.1 - 0.5;
        if sy_f < -1.0 || sy_f > sh as f32 {
            continue;
        }
        let y0i = sy_f.floor() as i32;
        let fy = sy_f - y0i as f32;
        let ya = y0i.clamp(0, sh as i32 - 1) as usize;
        let yb = (y0i + 1).clamp(0, sh as i32 - 1) as usize;
        let wya = if y0i < 0 || y0i >= sh as i32 { 0 } else { ((1.0 - fy) * 256.0).round() as u32 };
        let wyb = if y0i + 1 < 0 || y0i + 1 >= sh as i32 { 0 } else { (fy * 256.0).round() as u32 };
        if wya == 0 && wyb == 0 {
            continue;
        }
        let row_a = ya * sw_usize * 4;
        let row_b = yb * sw_usize * 4;
        let row_dst = py as usize * dw as usize * 4;
        for px in rc.xlo..rc.xhi {
            let px_f = px as f32 + 0.5;
            if px_f < ic_l || px_f >= ic_r {
                continue;
            }
            let xm = &xs[(px - bx0) as usize];
            if !xm.valid {
                continue;
            }
            let i00 = row_a + xm.ia;
            let i10 = row_a + xm.ib;
            let i01 = row_b + xm.ia;
            let i11 = row_b + xm.ib;
            let s00 = src[i00 + 3];
            let s10 = src[i10 + 3];
            let s01 = src[i01 + 3];
            let s11 = src[i11 + 3];
            if (s00 | s10 | s01 | s11) == 0 {
                continue;
            }
            let cov = rc.coverage(px_f);
            if cov <= 0.0 {
                continue;
            }
            let w00 = (xm.wa * wya) >> 8;
            let w10 = (xm.wb * wya) >> 8;
            let w01 = (xm.wa * wyb) >> 8;
            let w11 = (xm.wb * wyb) >> 8;
            let sa = (s00 as u32 * w00 + s10 as u32 * w10 + s01 as u32 * w01 + s11 as u32 * w11) >> 8;
            if sa == 0 {
                continue;
            }
            let m8 = ((alpha * cov).min(1.0) * 256.0).round() as u32;
            let keep = 256 - ((sa * m8) >> 8);
            let di = row_dst + px as usize * 4;
            for c in 0..3 {
                let sc = (src[i00 + c] as u32 * w00 + src[i10 + c] as u32 * w10 + src[i01 + c] as u32 * w01 + src[i11 + c] as u32 * w11) >> 8;
                dst[di + c] = (((sc * m8) >> 8) + ((dst[di + c] as u32 * keep + 127) >> 8)).min(255) as u8;
            }
            dst[di + 3] = (((sa * m8) >> 8) + ((dst[di + 3] as u32 * keep + 127) >> 8)).min(255) as u8;
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn draw_sprite_affine(dst: &mut [u8], dw: u32, dh: u32, src: &[u8], sw: u32, sh: u32, cx: f32, cy: f32, tw: f32, th: f32, deg: f32, alpha: f32) {
    if sw == 0 || sh == 0 || tw <= 0.01 || th <= 0.01 || alpha <= 0.0005 || dst.len() != (dw * dh * 4) as usize || src.len() != (sw * sh * 4) as usize {
        return;
    }
    if deg.abs() < 0.05 {
        blit_affine(dst, dw, dh, src, sw, sh, (tw / sw as f32, th / sh as f32), (cx - tw * 0.5, cy - th * 0.5), alpha, None, None);
        return;
    }
    let rad = deg.to_radians();
    let (cos, sin) = (rad.cos(), rad.sin());
    let corners = [(-tw * 0.5, -th * 0.5), (tw * 0.5, -th * 0.5), (-tw * 0.5, th * 0.5), (tw * 0.5, th * 0.5)];
    let mut x0 = f32::INFINITY;
    let mut y0 = f32::INFINITY;
    let mut x1 = f32::NEG_INFINITY;
    let mut y1 = f32::NEG_INFINITY;
    for (dx, dy) in corners {
        let rx = cx + dx * cos - dy * sin;
        let ry = cy + dx * sin + dy * cos;
        x0 = x0.min(rx);
        y0 = y0.min(ry);
        x1 = x1.max(rx);
        y1 = y1.max(ry);
    }
    let bx0 = (x0.floor() as i32).max(0);
    let by0 = (y0.floor() as i32).max(0);
    let bx1 = (x1.ceil() as i32).min(dw as i32);
    let by1 = (y1.ceil() as i32).min(dh as i32);
    for py in by0..by1 {
        for px in bx0..bx1 {
            let dx = px as f32 + 0.5 - cx;
            let dy = py as f32 + 0.5 - cy;
            let ux = dx * cos + dy * sin;
            let uy = -dx * sin + dy * cos;
            if ux.abs() > tw * 0.5 + 0.5 || uy.abs() > th * 0.5 + 0.5 {
                continue;
            }
            let sx = ux / tw * sw as f32 + sw as f32 * 0.5 - 0.5;
            let sy = uy / th * sh as f32 + sh as f32 * 0.5 - 0.5;
            if sx < -0.5 || sy < -0.5 || sx > sw as f32 - 0.5 || sy > sh as f32 - 0.5 {
                continue;
            }
            let x0i = sx.floor() as i32;
            let y0i = sy.floor() as i32;
            let fx = sx - x0i as f32;
            let fy = sy - y0i as f32;
            let mut sc = [0u32; 4];
            let wsum = [((1.0 - fx) * (1.0 - fy) * 256.0) as u32, (fx * (1.0 - fy) * 256.0) as u32, ((1.0 - fx) * fy * 256.0) as u32, (fx * fy * 256.0) as u32];
            let pts = [
                (x0i.clamp(0, sw as i32 - 1) as usize, y0i.clamp(0, sh as i32 - 1) as usize),
                ((x0i + 1).clamp(0, sw as i32 - 1) as usize, y0i.clamp(0, sh as i32 - 1) as usize),
                (x0i.clamp(0, sw as i32 - 1) as usize, (y0i + 1).clamp(0, sh as i32 - 1) as usize),
                ((x0i + 1).clamp(0, sw as i32 - 1) as usize, (y0i + 1).clamp(0, sh as i32 - 1) as usize),
            ];
            let in_x = [x0i >= 0 && x0i < sw as i32, x0i + 1 >= 0 && x0i + 1 < sw as i32, x0i >= 0 && x0i < sw as i32, x0i + 1 >= 0 && x0i + 1 < sw as i32];
            let in_y = [y0i >= 0 && y0i < sh as i32, y0i >= 0 && y0i < sh as i32, y0i + 1 >= 0 && y0i + 1 < sh as i32, y0i + 1 >= 0 && y0i + 1 < sh as i32];
            for i in 0..4 {
                let w = if in_x[i] && in_y[i] { wsum[i] } else { 0 };
                let si = (pts[i].1 * sw as usize + pts[i].0) * 4;
                for c in 0..4 {
                    sc[c] += src[si + c] as u32 * w;
                }
            }
            let sa = (sc[3] >> 8) as u8;
            if sa == 0 {
                continue;
            }
            let m8 = (alpha * 256.0).round() as u32;
            let keep = 256 - ((sa as u32 * m8) >> 8);
            let di = ((py as u32 * dw + px as u32) * 4) as usize;
            for c in 0..4 {
                let v = (((sc[c] >> 8) * m8) >> 8) + ((dst[di + c] as u32 * keep) >> 8);
                dst[di + c] = v.min(255) as u8;
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn draw_bloom(dst: &mut [u8], dw: u32, dh: u32, r: Rect, radius: f32, at: (f32, f32), col: [f32; 4], t: f32) {
    if t >= 1.0 || t < 0.0 || r.w <= 0.0 || r.h <= 0.0 {
        return;
    }
    let shine_keys = [(0.0f32, 0.7f32), (0.15, 1.0), (0.4, 0.75), (1.0, 0.0)];
    let shine = {
        let mut v = 0.0;
        for w in shine_keys.windows(2) {
            if t >= w[0].0 && t <= w[1].0 {
                let f = (t - w[0].0) / (w[1].0 - w[0].0).max(1e-6);
                v = w[0].1 + (w[1].1 - w[0].1) * f;
                break;
            }
        }
        v
    };
    let zoom = 0.12 + 0.88 * ease_bezier(t);
    let reach = (at.0 - r.x).max(r.right() - at.0).max(at.1 - r.y).max(r.bottom() - at.1).max(1.0) * 1.35;
    let scaled_reach = (reach * zoom).max(1.0);
    let q = radius.min(r.w * 0.5).min(r.h * 0.5);
    let cx = r.x + r.w * 0.5;
    let cy = r.y + r.h * 0.5;
    let x0 = (r.x.floor() as i32).max(0);
    let y0 = (r.y.floor() as i32).max(0);
    let x1 = (r.right().ceil() as i32).min(dw as i32);
    let y1 = (r.bottom().ceil() as i32).min(dh as i32);
    for py in y0..y1 {
        for px in x0..x1 {
            let fx = px as f32 + 0.5;
            let fy = py as f32 + 0.5;
            let qx = (fx - cx).abs() - (r.w * 0.5 - q);
            let qy = (fy - cy).abs() - (r.h * 0.5 - q);
            let sd = qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - q;
            let cov = (0.5 - sd).clamp(0.0, 1.0);
            if cov <= 0.0 {
                continue;
            }
            let u = ((fx - at.0).powi(2) + (fy - at.1).powi(2)).sqrt() / scaled_reach;
            let radial = if u >= 1.0 {
                0.0
            } else if u < 0.35 {
                1.0 + (0.62 - 1.0) * (u / 0.35)
            } else if u < 0.7 {
                0.62 + (0.18 - 0.62) * ((u - 0.35) / 0.35)
            } else {
                0.18 * (1.0 - (u - 0.7) / 0.3)
            };
            let a = col[3] * radial * shine;
            if a <= 0.001 {
                continue;
            }
            let m = (a * cov).min(1.0);
            let di = ((py as u32 * dw + px as u32) * 4) as usize;
            let prem = [col[0] * m * 255.0, col[1] * m * 255.0, col[2] * m * 255.0];
            for c in 0..3 {
                dst[di + c] = (prem[c] + dst[di + c] as f32 * (1.0 - m)).round().clamp(0.0, 255.0) as u8;
            }
            let aa = m * 255.0 + dst[di + 3] as f32 * (1.0 - m);
            dst[di + 3] = aa.round().clamp(0.0, 255.0) as u8;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_core::rect;

    #[test]
    fn blit_over_handles_transparency_and_clipping() {
        let mut dst = vec![0u8; 2 * 2 * 4];
        let src = vec![10, 20, 30, 255, 0, 0, 0, 0, 40, 50, 60, 128, 0, 0, 0, 0];
        blit_over(&mut dst, 2, 2, &src, 2, 2, 1, 0);
        assert_eq!(&dst[0..4], &[0, 0, 0, 0]);
        assert_eq!(&dst[4..8], &[10, 20, 30, 255]);
        let at = 3 * 4;
        assert_eq!(&dst[at..at + 4], &[40, 50, 60, 128]);
    }

    #[test]
    fn hover_only_changes_the_requested_rect_and_is_premultiplied() {
        let mut pixels = vec![0u8; 4 * 4 * 4];
        blend_hover(&mut pixels, 4, 4, rect(1.0, 1.0, 2.0, 2.0), 0.0, 1.0, 0.16);
        assert_eq!(&pixels[0..4], &[0, 0, 0, 0]);
        let at = (4 + 1) * 4;
        assert!(pixels[at] > 30 && pixels[at] < 50);
        assert_eq!(pixels[at], pixels[at + 3]);
    }

    #[test]
    fn stroke_draws_only_the_ring_band() {
        let mut pixels = vec![0u8; 20 * 20 * 4];
        stroke_round_rect(&mut pixels, 20, 20, rect(4.0, 4.0, 12.0, 12.0), 3.0, 2.0, 1.0, [1.0, 1.0, 1.0, 1.0]);
        let center = (10 * 20 + 10) * 4;
        assert_eq!(pixels[center + 3], 0);
        let edge = (4 * 20 + 10) * 4;
        assert!(pixels[edge + 3] > 100);
    }

    #[test]
    fn copy_rect_restores_only_the_dirty_region() {
        let src = vec![7u8; 4 * 4 * 4];
        let mut dst = vec![0u8; 4 * 4 * 4];
        assert!(copy_rect(&mut dst, 4, 4, &src, rect(1.0, 2.0, 2.0, 1.0), 1.0));
        let inside = (2 * 4 + 1) * 4;
        assert_eq!(dst[inside], 7);
        let outside = 0;
        assert_eq!(dst[outside], 0);
    }

    #[test]
    fn affine_blit_keeps_integral_pixels_and_fades_alpha() {
        let src = [50u8, 60, 70, 255].repeat(4);
        let mut dst = vec![0u8; 16];
        blit_affine(&mut dst, 2, 2, &src, 2, 2, (1.0, 1.0), (0.0, 0.0), 1.0, None, None);
        assert_eq!(dst, src);
        let mut faded = vec![0u8; 16];
        blit_affine(&mut faded, 2, 2, &src, 2, 2, (1.0, 1.0), (0.0, 0.0), 0.5, None, None);
        assert!(faded[0] > 20 && faded[0] < 30 && faded[3] > 120 && faded[3] < 140, "{faded:?}");
    }

    #[test]
    fn bloom_lights_around_the_click_point_and_fades_to_zero() {
        let mut early = vec![0u8; 40 * 40 * 4];
        draw_bloom(&mut early, 40, 40, rect(2.0, 2.0, 36.0, 36.0), 8.0, (20.0, 20.0), [1.0, 1.0, 1.0, 0.5], 0.1);
        assert!(early[(20 * 40 + 20) * 4 + 3] > 0);
        let mut late = vec![0u8; 40 * 40 * 4];
        draw_bloom(&mut late, 40, 40, rect(2.0, 2.0, 36.0, 36.0), 8.0, (20.0, 20.0), [1.0, 1.0, 1.0, 0.5], 0.99);
        let mid_alpha = early[(20 * 40 + 20) * 4 + 3];
        assert!(late[(20 * 40 + 20) * 4 + 3] < mid_alpha);
    }
}
