//! 在照片裡找自檢板：印刷字的分布固定，拿縮小的樣板去對，得到四角、方向、是哪一種表。
//! 運算順序照原本的 JavaScript 寫，結果要一位不差。
use js_sys::Math;
pub mod ctc;
pub mod paper;
use std::{cell::OnceCell, cmp::Ordering, collections::{BTreeMap, HashMap, HashSet}, rc::Rc};

pub const TW: usize = 144;
pub const TH: usize = 102;
const ECAP: f64 = 0.24;
const SCAN: usize = 500;
const LAD: [usize; 10] = [200, 250, 310, 385, 480, 600, 750, 930, 1150, 1400];
const SMIN: f64 = 0.0001;
pub type P2 = [f64; 2];
pub type Quad = [P2; 4];
type Hom = [f64; 8];

fn round(x: f64) -> f64 { let r = x.floor(); if x - r >= 0.5 { r + 1.0 } else { r } }
fn hyp(a: P2, b: P2) -> f64 { Math::hypot(a[0] - b[0], a[1] - b[1]) }
fn down(a: f64, b: f64) -> Ordering { b.partial_cmp(&a).unwrap_or(Ordering::Equal) }

/// 縮到 1400 以內的照片；w0、h0 是原本的大小
pub struct Photo<'a> { pub d: &'a [u8], pub w: usize, pub h: usize, pub w0: f64, pub h0: f64 }
struct Px { d: Vec<u8>, w: usize, h: usize, s: f64 }
fn px_of(im: &Photo, max: f64) -> Px {
    let (w0, h0) = (im.w as f64, im.h as f64); let s0 = im.w0 / w0; let k = (max / w0.max(h0)).min(1.0); let (w, h) = (round(w0 * k), round(h0 * k));
    if k >= 0.999 { return Px { d: im.d.to_vec(), w: im.w, h: im.h, s: 1.0 / s0 } }
    let (w, h, fx, fy) = (w as usize, h as usize, w0 / w, h0 / h); let mut o = vec![0u8; w * h * 4];
    for y in 0..h {
        let y0 = (y as f64 * fy).floor() as usize; let y1 = (y0 + 1).max(im.h.min(round((y as f64 + 1.0) * fy) as usize));
        for x in 0..w {
            let x0 = (x as f64 * fx).floor() as usize; let x1 = (x0 + 1).max(im.w.min(round((x as f64 + 1.0) * fx) as usize)); let mut s = [0u32; 3]; let mut n = 0u32;
            for j in y0..y1 { for p in im.d[(j * im.w + x0) * 4..(j * im.w + x1) * 4].chunks_exact(4) { s[0] += u32::from(p[0]); s[1] += u32::from(p[1]); s[2] += u32::from(p[2]); n += 1 } }
            let p = (y * w + x) * 4; for c in 0..3 { o[p + c] = (f64::from(s[c]) / f64::from(n)).round_ties_even() as u8 } o[p + 3] = 255;
        }
    }
    Px { d: o, w, h, s: w as f64 / im.w0 }
}
/// 每一點換成周圍 r 格的平均
fn box_mean(a: &[f32], w: usize, h: usize, r: usize) -> Vec<f32> {
    let (mut o, mut t) = (vec![0f32; w * h], vec![0f32; w * h]); let rx = r.min(w - 1); let x1 = w.saturating_sub(r);
    let k: Vec<f64> = (0..w).map(|x| 1.0 / ((w - 1).min(x + r) as f64 - x.saturating_sub(r) as f64 + 1.0)).collect();
    for y in 0..h {
        let (a, t) = (&a[y * w..(y + 1) * w], &mut t[y * w..(y + 1) * w]); let mut s = 0f64; for v in &a[..=rx] { s += f64::from(*v) } t[0] = (s * k[0]) as f32;
        if w > 2 * r + 2 {
            for x in 1..=r { s += f64::from(a[x + r]); t[x] = (s * k[x]) as f32 }
            for x in r + 1..x1 { s += f64::from(a[x + r]) - f64::from(a[x - r - 1]); t[x] = (s * k[x]) as f32 }
            for x in x1.max(r + 1)..w { s -= f64::from(a[x - r - 1]); t[x] = (s * k[x]) as f32 }
        } else { for x in 1..w { if x + r < w { s += f64::from(a[x + r]) } if x > r { s -= f64::from(a[x - r - 1]) } t[x] = (s * k[x]) as f32 } }
    }
    let mut c = vec![0f64; w]; for y in 0..(r + 1).min(h) { for x in 0..w { c[x] += f64::from(t[y * w + x]) } }
    for y in 0..h {
        if y > 0 { if y + r < h { let b = &t[(y + r) * w..(y + r + 1) * w]; for x in 0..w { c[x] += f64::from(b[x]) } } if y > r { let b = &t[(y - r - 1) * w..(y - r) * w]; for x in 0..w { c[x] -= f64::from(b[x]) } } }
        let s = 1.0 / ((h - 1).min(y + r) as f64 - y.saturating_sub(r) as f64 + 1.0); for x in 0..w { o[y * w + x] = (c[x] * s) as f32 }
    }
    o
}
/// 墨跡圖：比周圍暗多少；手寫的藍筆字不算
struct Ink { e: Vec<f32>, w: usize, h: usize, s: f64 }
fn ink_map(im: &Photo, max: usize) -> Ink {
    let i = px_of(im, max as f64); let n = i.w * i.h; let (mut g, mut b) = (vec![0f32; n], vec![0f32; n]);
    for (j, p) in i.d.chunks_exact(4).enumerate() { g[j] = (f64::from(u32::from(p[0]) + u32::from(p[1]) + u32::from(p[2])) / 3.0) as f32; b[j] = f32::from(p[2]) - f32::from(p[0]) }
    let r = round(max as f64 / 70.0).max(4.0) as usize; let (m, q) = (box_mean(&g, i.w, i.h, r), box_mean(&b, i.w, i.h, r * 2));
    let e = (0..n).map(|j| { let v = (f64::from(m[j]) - f64::from(g[j])) / (f64::from(m[j]) + 8.0); if v <= 0.02 || f64::from(b[j]) - f64::from(q[j]) > 22.0 { 0.0 } else { v.min(ECAP) as f32 } }).collect();
    Ink { e, w: i.w, h: i.h, s: i.s }
}
fn blur(e: &[f32], w: usize, h: usize, r: usize) -> Vec<f32> { box_mean(&box_mean(e, w, h, r), w, h, r) }

/// 四角換成投影矩陣
fn h8(p: &Quad) -> Hom {
    let (dx1, dx2, dx3) = (p[1][0] - p[2][0], p[3][0] - p[2][0], p[0][0] - p[1][0] + p[2][0] - p[3][0]); let (dy1, dy2, dy3) = (p[1][1] - p[2][1], p[3][1] - p[2][1], p[0][1] - p[1][1] + p[2][1] - p[3][1]);
    let de = dx1 * dy2 - dx2 * dy1; let (g, k) = ((dx3 * dy2 - dx2 * dy3) / de, (dx1 * dy3 - dx3 * dy1) / de);
    [p[1][0] - p[0][0] + g * p[1][0], p[3][0] - p[0][0] + k * p[3][0], p[0][0], p[1][1] - p[0][1] + g * p[1][1], p[3][1] - p[0][1] + k * p[3][1], p[0][1], g, k]
}
fn h_quad(h: &Hom, s: f64) -> Quad { [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]].map(|[u, v]: P2| { let z = h[6] * u + h[7] * v + 1.0; [(h[0] * u + h[1] * v + h[2]) / z / s, (h[3] * u + h[4] * v + h[5]) / z / s] }) }
fn scale(q: &Quad, s: f64) -> Quad { q.map(|p| [p[0] * s, p[1] * s]) }
fn solve8(a: &mut [f64; 64], b: &mut [f64; 8]) -> Option<[f64; 8]> {
    let n = 8;
    for i in 0..n {
        let mut p = i; for j in i + 1..n { if a[j * n + i].abs() > a[p * n + i].abs() { p = j } } if a[p * n + i].abs() < 1e-12 { return None }
        if p != i { for k in 0..n { a.swap(i * n + k, p * n + k) } b.swap(i, p) }
        for j in i + 1..n { let f = a[j * n + i] / a[i * n + i]; if f == 0.0 || f.is_nan() { continue } for k in i..n { a[j * n + k] -= f * a[i * n + k] } b[j] -= f * b[i] }
    }
    let mut x = [0f64; 8]; for i in (0..n).rev() { let mut s = b[i]; for k in i + 1..n { s -= a[i * n + k] * x[k] } x[i] = s / a[i * n + i] } Some(x)
}
/// 樣板和三種模糊程度
pub struct Tpl { m: Option<Vec<bool>>, b1: Vec<f32>, b3: Vec<f32>, b6: Vec<f32>, seeds: Vec<Turned> }
struct Turned { t: f64, p: Vec<[f64; 3]> }
struct Map { ink: Ink, e: [OnceCell<Vec<f32>>; 3] }
impl Map { fn s(&self) -> f64 { self.ink.s } fn at(&self, i: usize) -> &[f32] { self.e[i].get_or_init(|| blur(&self.ink.e, self.ink.w, self.ink.h, [3, 1, 6][i])) } }
struct Fit { c: f64, h: Hom, s: f64 }
impl Tpl {
    /// 夾子的位置每次不同，又是整張最黑的地方，不拿來比
    pub fn new(t: &[f32], clip: bool) -> Tpl {
        let m = clip.then(|| { let mut m = vec![true; TW * TH]; let (x0, x1) = (round(TW as f64 * 0.24) as usize, TW as f64 * 0.76); for y in 0..TH { if y as f64 >= TH as f64 * 0.1 { break } for x in x0..TW { if x as f64 >= x1 { break } m[y * TW + x] = false } } m });
        let (b1, b3, b6) = (blur(t, TW, TH, 1), blur(t, TW, TH, 2), blur(t, TW, TH, 5)); let (w, h) = (24usize, 17usize); let mut p = vec![];
        for y in 0..h { for x in 0..w { let (mut s, mut n) = (0f64, 0f64); for j in 0..6 { for i in 0..6 { s += f64::from(b3[(y * 6 + j) * TW + x * 6 + i]); n += 1.0 } } if m.as_ref().is_some_and(|m| !m[(y * 6 + 3) * TW + x * 6 + 3]) { continue } p.push([x as f64 - (w as f64 - 1.0) / 2.0, y as f64 - (h as f64 - 1.0) / 2.0, s / n]) } }
        let mut seeds = vec![]; for o in [0.0, 90.0, 180.0, 270.0] { for a in [-9.0, 0.0, 9.0] { let t = (o + a) * std::f64::consts::PI / 180.0; let (c, q) = (Math::cos(t), Math::sin(t)); seeds.push(Turned { t, p: p.iter().map(|p| [p[0] * c - p[1] * q, p[0] * q + p[1] * c, p[2]]).collect() }) } }
        Tpl { m, b1, b3, b6, seeds }
    }
}
/// 樣板對影像的相似度；it > 0 時邊對邊微調投影
fn reg(t: &[f32], mask: &Option<Vec<bool>>, e: &[f32], w: usize, h: usize, h0: &Hom, step: usize, it: usize, lam: f64) -> Fit {
    let (mut best, mut bh, mut bs, mut cur, mut fail) = (-1f64, *h0, 0f64, *h0, 0); let mut pts: Vec<[f64; 7]> = vec![]; let mut at: Vec<usize> = vec![]; let (wx, hx) = (w as f64 - 2.0, h as f64 - 2.0); let g = |i: usize| f64::from(e[i]);
    for k in 0..=it {
        let (mut n, mut si, mut sii, mut st, mut stt, mut sit, mut out, mut tot) = (0f64, 0f64, 0f64, 0f64, 0f64, 0f64, 0f64, 0f64); pts.clear(); at.clear();
        for y in (step >> 1..TH).step_by(step) { for x in (step >> 1..TW).step_by(step) {
            let j = y * TW + x; if mask.as_ref().is_some_and(|m| !m[j]) { continue } tot += 1.0;
            let (u, v) = ((x as f64 + 0.5) / TW as f64, (y as f64 + 0.5) / TH as f64); let z = cur[6] * u + cur[7] * v + 1.0; let (px, py) = ((cur[0] * u + cur[1] * v + cur[2]) / z - 0.5, (cur[3] * u + cur[4] * v + cur[5]) / z - 0.5);
            if !(px >= 1.0 && py >= 1.0 && px < wx && py < hx) { out += 1.0; continue }
            let (xi, yi) = (px as usize, py as usize); let (fx, fy) = (px - xi as f64, py - yi as f64); let a = yi * w + xi; let i = (g(a) * (1.0 - fx) + g(a + 1) * fx) * (1.0 - fy) + (g(a + w) * (1.0 - fx) + g(a + w + 1) * fx) * fy; let t = f64::from(t[j]);
            n += 1.0; si += i; sii += i * i; st += t; stt += t * t; sit += i * t; if k < it { pts.push([u, v, z, px, py, i, t]); at.push(a) }
        } }
        if n < tot * 0.45 { return Fit { c: -1.0, h: bh, s: 0.0 } }
        let (vi, vt) = (sii - si * si / n, stt - st * st / n); let c = (sit - si * st / n) / (vi * vt + 1e-9).sqrt() * (1.0 - 0.6 * out / tot);
        if c > best { best = c; bh = cur; bs = (vi.max(0.0) / n).sqrt(); fail = 0 } else { fail += 1; if fail > 4 { break } } if k == it { break }
        let mut gn = (sit - si * st / n) / (vt + 1e-9); let of = (si - gn * st) / n; let (mut aa, mut b) = ([0f64; 64], [0f64; 8]); if gn <= 0.0 { gn = (vi / (vt + 1e-9)).sqrt() * 0.3 }
        for (p, &a) in pts.iter().zip(&at) {
            let [u, v, z, px, py, i0, t] = *p; let (fx, fy) = (px - px.floor(), py - py.floor());
            let gx = ((g(a + 1) - g(a - 1)) * (1.0 - fx) + (g(a + 2) - g(a)) * fx) * (1.0 - fy) + ((g(a + w + 1) - g(a + w - 1)) * (1.0 - fx) + (g(a + w + 2) - g(a + w)) * fx) * fy;
            let gy = ((g(a + w) - g(a - w)) * (1.0 - fy) + (g(a + 2 * w) - g(a)) * fy) * (1.0 - fx) + ((g(a + w + 1) - g(a - w + 1)) * (1.0 - fy) + (g(a + 2 * w + 1) - g(a + 1)) * fy) * fx; let (gx, gy) = (gx / 2.0, gy / 2.0);
            let (x, y) = (px + 0.5, py + 0.5); let r = gn * t + of - i0; let iz = 1.0 / z; let gg = -(gx * x + gy * y) * iz; let j = [gx * u * iz, gx * v * iz, gx * iz, gy * u * iz, gy * v * iz, gy * iz, gg * u, gg * v];
            for i in 0..8 { b[i] += j[i] * r; for q in i..8 { aa[i * 8 + q] += j[i] * j[q] } }
        }
        for i in 0..8 { for j in 0..i { aa[i * 8 + j] = aa[j * 8 + i] } aa[i * 8 + i] *= 1.0 + lam }
        let Some(d) = solve8(&mut aa, &mut b) else { break }; for i in 0..8 { cur[i] += d[i] }
    }
    Fit { c: best, h: bh, s: bs }
}

/* 候選外框：用多種亮度門檻找接近長方形的亮塊 */
fn boxf(m: &[u8], w: usize, h: usize, k: usize, mx: bool) -> Vec<u8> {
    let r = (k >> 1) as isize; let (mut o, mut t) = (vec![0u8; w * h], vec![0u8; w * h]);
    for p in 0..2 {
        let (n, q, st, ln) = if p == 1 { (h, w, w, 1) } else { (w, h, 1, w) }; let n = n as isize; let (a, b): (&[u8], &mut Vec<u8>) = if p == 1 { (&t, &mut o) } else { (m, &mut t) };
        for y in 0..q { let mut c = 0i32; for i in -r..n { if i + r < n { c += i32::from(a[y * ln + (i + r) as usize * st]) } if i - r > 0 { c -= i32::from(a[y * ln + (i - r - 1) as usize * st]) } if i >= 0 { let len = ((n - 1).min(i + r) - 0.max(i - r) + 1) as i32; b[y * ln + i as usize * st] = u8::from(if mx { c > 0 } else { c == len }) } } }
    }
    o
}
fn hull(mut p: Vec<P2>) -> Vec<P2> {
    p.sort_by(|a, b| a[0].partial_cmp(&b[0]).unwrap().then(a[1].partial_cmp(&b[1]).unwrap())); let cr = |o: P2, a: P2, b: P2| (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]); let mut h: Vec<P2> = vec![];
    for q in &p { while h.len() >= 2 && cr(h[h.len() - 2], h[h.len() - 1], *q) <= 0.0 { h.pop(); } h.push(*q) } let t = h.len() + 1; for q in p[..p.len() - 1].iter().rev() { while h.len() >= t && cr(h[h.len() - 2], h[h.len() - 1], *q) <= 0.0 { h.pop(); } h.push(*q) } h.pop(); h
}
#[derive(Clone, Copy)] struct Rect { a: f64, t: f64, u0: f64, u1: f64, v0: f64, v1: f64 }
fn min_rect(h: &[P2]) -> Rect {
    let mut best: Option<Rect> = None;
    for i in 0..h.len() { let (a, b) = (h[i], h[(i + 1) % h.len()]); let t = Math::atan2(b[1] - a[1], b[0] - a[0]); let (c, s) = (Math::cos(t), Math::sin(t)); let (mut u0, mut u1, mut v0, mut v1) = (1e9f64, -1e9f64, 1e9f64, -1e9f64); for p in h { let (u, v) = (p[0] * c + p[1] * s, -p[0] * s + p[1] * c); if u < u0 { u0 = u } if u > u1 { u1 = u } if v < v0 { v0 = v } if v > v1 { v1 = v } } let ar = (u1 - u0) * (v1 - v0); if best.is_none_or(|b| ar < b.a) { best = Some(Rect { a: ar, t, u0, u1, v0, v1 }) } }
    let b = best.unwrap(); if b.u1 - b.u0 < b.v1 - b.v0 { Rect { a: b.a, t: b.t + std::f64::consts::PI / 2.0, u0: b.v0, u1: b.v1, v0: -b.u1, v1: -b.u0 } } else { b }
}
fn fit_line(p: &[P2]) -> P2 {
    let mut w = vec![1f64; p.len()]; let (mut a, mut b) = (0f64, 0f64);
    for _ in 0..12 { let (mut s, mut x, mut y, mut xx, mut xy) = (0f64, 0f64, 0f64, 0f64, 0f64); for (p, &q) in p.iter().zip(&w) { s += q; x += q * p[0]; y += q * p[1]; xx += q * p[0] * p[0]; xy += q * p[0] * p[1] } let mut d = s * xx - x * x; if d == 0.0 || d.is_nan() { d = 1.0 } a = (s * xy - x * y) / d; b = (y - a * x) / s; let e: Vec<f64> = p.iter().map(|p| (p[1] - a * p[0] - b).abs()).collect(); let mut f = e.clone(); f.sort_by(|x, y| x.partial_cmp(y).unwrap_or(Ordering::Equal)); let m = f.get(f.len() >> 1).map_or(f64::NAN, |m| m.max(0.4)); w = e.iter().map(|x| { let z = x / (1.5 * m); 1.0 / ((1.0 + z * z) * (1.0 + z * z)) }).collect() }
    [a, b]
}
/// 塗滿一塊，傳回大小和外框的點
fn flood(m: &[u8], l: &mut [u32], i0: usize, id: u32, w: usize, h: usize) -> (usize, Vec<P2>) {
    let mut st = vec![i0]; let mut a = 0usize; let mut row: BTreeMap<usize, (usize, usize)> = BTreeMap::new(); l[i0] = id;
    while let Some(z) = st.pop() { let x = z % w; let y = (z - x) / w; a += 1; let r = row.entry(y).or_insert((x, x)); if x < r.0 { r.0 = x } if x > r.1 { r.1 = x } let mut push = |z: usize| if m[z] != 0 && l[z] == 0 { l[z] = id; st.push(z) }; if x > 0 { push(z - 1) } if x < w - 1 { push(z + 1) } if y > 0 { push(z - w) } if y < h - 1 { push(z + w) } }
    (a, row.iter().flat_map(|(&y, &(x0, x1))| { let (y, x0, x1) = (y as f64, x0 as f64, x1 as f64 + 1.0); [[x0, y], [x1, y], [x0, y + 1.0], [x1, y + 1.0]] }).collect())
}
/// 上下左右四條邊上的點
fn edges(l: &[u32], id: u32, w: usize, r: &Rect, c0: f64, s0: f64) -> [Vec<P2>; 4] {
    let (rw, rh) = (r.u1 - r.u0, r.v1 - r.v0); let mut e: [BTreeMap<i64, f64>; 4] = Default::default();
    for (i2, &v) in l.iter().enumerate() { if v != id { continue } let xi = i2 % w; let (x, y) = (xi as f64 + 0.5, ((i2 - xi) / w) as f64 + 0.5); let (uu, vv) = (x * c0 + y * s0 - r.u0, -x * s0 + y * c0 - r.v0); let (ui, vi) = (round(uu) as i64, round(vv) as i64); let mut put = |j: usize, k: i64, v: f64, less: bool| { let q = e[j].entry(k).or_insert(v); if if less { v < *q } else { v > *q } { *q = v } }; put(0, ui, vv, true); put(1, ui, vv, false); put(2, vi, uu, true); put(3, vi, uu, false) }
    let pts = |j: usize, n: f64| e[j].iter().filter(|(&k, _)| k as f64 > n * 0.06 && (k as f64) < n * 0.94).map(|(&k, &v)| [k as f64, v]).collect(); [pts(0, rw), pts(1, rw), pts(2, rh), pts(3, rh)]
}
struct Cand { q: Quad, f: f64, a: f64 }
fn quads_of(im: &Photo) -> Vec<Cand> {
    let i = px_of(im, 320.0); let (w, h) = (i.w, i.h); let n = w * h; let mn: Vec<f32> = i.d.chunks_exact(4).map(|p| f32::from(p[0].min(p[1]).min(p[2]))).collect(); let loc = box_mean(&mn, w, h, 40); let mut c: Vec<Cand> = vec![];
    let mut sets: Vec<Vec<u8>> = [75.0, 95.0, 115.0, 135.0, 155.0, 175.0, 195.0, 215.0].iter().map(|&t: &f32| mn.iter().map(|&v| u8::from(v > t)).collect()).collect();
    for t in [1.12, 1.3] { sets.push((0..n).map(|j| u8::from(f64::from(mn[j]) > f64::from(loc[j]) * t && mn[j] > 60.0)).collect()) }
    sets.push(i.d.chunks_exact(4).map(|p| { let (r, g, b) = (i32::from(p[0]), i32::from(p[1]), i32::from(p[2])); let (mx, m) = (r.max(g).max(b), r.min(g).min(b)); u8::from(b >= r + 8 && b >= g && m > 95 && mx > 150 && mx - m < 85 || m > 205 && mx - m < 40) }).collect());
    for m0 in &sets { for k in [[5, 3], [7, 9]] {
        let m = boxf(&boxf(m0, w, h, k[0], true), w, h, k[0], false); let m = boxf(&boxf(&m, w, h, k[1], false), w, h, k[1], true); let mut l = vec![0u32; n]; let mut id = 0u32;
        for i0 in 0..n {
            if m[i0] == 0 || l[i0] != 0 { continue } id += 1; let (a, p) = flood(&m, &mut l, i0, id, w, h);
            let ar = a as f64; if ar < n as f64 * 0.012 || ar > n as f64 * 0.62 { continue }
            let r = min_rect(&hull(p)); let f = ar / r.a; let (rw, rh) = (r.u1 - r.u0, r.v1 - r.v0); let asp = rw / rh; if f < 0.62 || asp > 3.0 { continue }
            let (c0, s0) = (Math::cos(r.t), Math::sin(r.t));
            let add = |c: &mut Vec<Cand>, u0: f64, u1: f64, v0: f64, v1: f64, k: f64| c.push(Cand { q: [[u0, v0], [u1, v0], [u1, v1], [u0, v1]].map(|p| [(p[0] * c0 - p[1] * s0) / i.s, (p[0] * s0 + p[1] * c0) / i.s]), f: f * k, a: ar });
            add(&mut c, r.u0, r.u1, r.v0, r.v1, 1.0);
            // 四邊各擬合一條線，處理斜拍的透視
            let a4 = edges(&l, id, w, &r, c0, s0);
            if a4.iter().all(|z| z.len() > 5) {
                let g: Vec<P2> = a4.iter().map(|p| fit_line(p)).collect(); let x = |h: P2, v: P2| { let y = (h[0] * v[1] + h[1]) / (1.0 - h[0] * v[0]); [v[0] * y + v[1], y] }; let qq = [x(g[0], g[2]), x(g[0], g[3]), x(g[1], g[3]), x(g[1], g[2])]; let ee = [[0.0, 0.0], [rw, 0.0], [rw, rh], [0.0, rh]];
                if qq.iter().zip(&ee).all(|(p, e)| p[0].is_finite() && p[1].is_finite() && (p[0] - e[0]).abs() < rw * 0.25 && (p[1] - e[1]).abs() < rh * 0.3) { c.push(Cand { q: qq.map(|p| { let (u, v) = (p[0] + r.u0, p[1] + r.v0); [(u * c0 - v * s0) / i.s, (u * s0 + v * c0) / i.s] }), f: f * 1.05, a: ar }) }
            }
            if asp > 1.52 { let hh = rw / 1.41; add(&mut c, r.u0, r.u1, r.v1 - hh, r.v1, 0.9); add(&mut c, r.u0, r.u1, r.v0, r.v0 + hh, 0.9) }
            else if asp < 1.28 { let mut ww = rh * 1.41; add(&mut c, r.u0, r.u0 + ww, r.v0, r.v1, 0.9); add(&mut c, r.u1 - ww, r.u1, r.v0, r.v1, 0.9); ww = rw / 1.41; add(&mut c, r.u0, r.u1, r.v1 - ww, r.v1, 0.7); add(&mut c, r.u0, r.u1, r.v0, r.v0 + ww, 0.7); let v = rw * 1.41; add(&mut c, r.u0 - (v - rw) / 2.0, r.u1 + (v - rw) / 2.0, r.v0, r.v1, 0.8) }
        }
    } }
    // 去掉幾乎相同的
    c.sort_by(|a, b| down(a.f * Math::pow(a.a, 0.12), b.f * Math::pow(b.a, 0.12))); let mut k: Vec<Cand> = vec![];
    for x in c { let l = hyp(x.q[1], x.q[0]); if k.len() < 36 && !k.iter().any(|k| [0, 2].iter().any(|o| (0..4).all(|j| hyp(x.q[j], k.q[(j + o) % 4]) < l * 0.035))) { k.push(x) } } k
}
struct Seed { c: f64, q: Quad }
fn scan(im: &Photo, t: &Tpl, maps: &mut HashMap<usize, Ink>, up: bool) -> Vec<Quad> {
    struct Hit { c: f64, cx: usize, cy: usize, m: usize, r: usize, s: f64 } let mut best: Vec<Hit> = vec![]; let rs: Vec<(usize, &Turned)> = t.seeds.iter().enumerate().filter(|(_, r)| (Math::cos(r.t) > 0.9) == up).collect(); let mut m = 176usize;
    while m <= 860 {
        let e = maps.entry(m).or_insert_with(|| ink_map(im, m)); let b = box_mean(&e.e, e.w, e.h, 2); let (w, h) = (e.w / 6, e.h / 6); let mut sm = vec![0f32; w * h];
        for y in 0..h { for x in 0..w { let mut s = 0f64; for j in [1, 3, 5] { for i in [1, 3, 5] { s += f64::from(b[(y * 6 + j) * e.w + x * 6 + i]) } } sm[y * w + x] = (s / 9.0) as f32 } }
        for (ri, r) in &rs {
            let n0 = r.p.len(); let (mut rx, mut ry) = (0f64, 0f64); for p in &r.p { rx = rx.max(p[0]); ry = ry.max(p[1]) } let (cs, ct) = ((rx * 0.45).ceil() as usize, (ry * 0.45).ceil() as usize); let off: Vec<(isize, isize, f64)> = r.p.iter().map(|p| (round(p[0]) as isize, round(p[1]) as isize, p[2])).collect();
            for cy in ct..h.saturating_sub(ct) { for cx in cs..w.saturating_sub(cs) {
                let (mut n, mut a, mut aa, mut t, mut tt, mut at) = (0f64, 0f64, 0f64, 0f64, 0f64, 0f64);
                for o in off[(cx + cy) & 1..].iter().step_by(2) { let (x, y) = (cx as isize + o.0, cy as isize + o.1); if x < 0 || y < 0 || x >= w as isize || y >= h as isize { continue } let (v, u) = (f64::from(sm[y as usize * w + x as usize]), o.2); n += 1.0; a += v; aa += v * v; t += u; tt += u * u; at += v * u }
                let n0 = n0 as f64; if n < n0 * 0.33 { continue } let c = (at - a * t / n) / ((aa - a * a / n) * (tt - t * t / n) + 1e-12).sqrt() * (0.55 + 0.45 * n / (n0 / 2.0)); if c > 0.3 { best.push(Hit { c, cx, cy, m, r: *ri, s: e.s }) }
            } }
        }
        m = round(m as f64 * 1.19) as usize
    }
    best.sort_by(|a, b| down(a.c, b.c)); let mut out = vec![]; let mut hit: HashSet<(usize, usize, i64, i64)> = HashSet::new();
    for b in &best {
        if out.len() >= SCAN { break } let u = 6.0 / b.s; let (x, y, l) = ((b.cx as f64 + 0.5) * u, (b.cy as f64 + 0.5) * u, 24.0 * u); let g = l * 0.09; let (x0, y0) = (round(x / g) as i64, round(y / g) as i64); if (-1..2).any(|i| (-1..2).any(|j| hit.contains(&(b.m, b.r, x0 + i, y0 + j)))) { continue } hit.insert((b.m, b.r, x0, y0));
        let t = t.seeds[b.r].t; let (c, s) = (Math::cos(t), Math::sin(t)); let (w, h) = (l / 2.0, l * 17.0 / 48.0); out.push([[-w, -h], [w, -h], [w, h], [-w, h]].map(|p| [x + p[0] * c - p[1] * s, y + p[0] * s + p[1] * c]))
    }
    out
}
/// 四角像不像一張拍歪的 A4 橫式：角度、對邊比例、長寬比
fn ok_quad(q: &Quad) -> bool {
    let l: [f64; 4] = std::array::from_fn(|i| hyp(q[(i + 1) % 4], q[i])); let r = |a: f64, b: f64| if a > b { a / b } else { b / a }; let asp = (l[0] + l[2]) / (l[1] + l[3]); if !(r(l[0], l[2]) < 1.45 && r(l[1], l[3]) < 1.45 && asp > 1.05 && asp < 2.0) { return false }
    (0..4).all(|i| { let (p, a, b) = (q[i], q[(i + 3) % 4], q[(i + 1) % 4]); let (u, v) = ([a[0] - p[0], a[1] - p[1]], [b[0] - p[0], b[1] - p[1]]); let c = (u[0] * v[0] + u[1] * v[1]) / (Math::hypot(u[0], u[1]) * Math::hypot(v[0], v[1])); c.abs() < 0.42 && u[0] * v[1] - u[1] * v[0] < 0.0 })
}
#[derive(Clone)] struct Try { k: usize, m: Rc<Map>, h: Hom, c: f64, s: f64, hop: bool, done: bool }
/// 找到的板子：k 哪一種、q 四角（影像座標，左上起順時針）、c 分數、c2 第二像的分數、rot 要轉幾度
pub struct Found { pub k: usize, pub q: Quad, pub c: f64, pub s: f64, pub c2: f64, pub rot: f64 }
struct Finder<'a> { im: &'a Photo<'a>, t: &'a [Tpl], px: f64, raw: HashMap<usize, Ink>, maps: HashMap<usize, Rc<Map>>, l: Vec<Try>, seeds: Vec<Vec<Seed>>, scans: HashMap<(usize, bool), Vec<Quad>>, done: bool, quads: bool }
impl Finder<'_> {
    fn map_of(&mut self, q: &Quad) -> Rc<Map> {
        let len = hyp(q[1], q[0]).max(hyp(q[2], q[3])); let w0 = TW as f64 * 1.35 / len * self.px; let d = |m: usize| Math::log(m as f64 / w0).abs(); let m = LAD.into_iter().reduce(|a, b| if d(b) < d(a) { b } else { a }).unwrap();
        let im = self.im; self.maps.entry(m).or_insert_with(|| { Rc::new(Map { ink: ink_map(im, m), e: Default::default() }) }).clone()
    }
    fn reg(&self, k: usize, lv: usize, m: &Map, h: &Hom, step: usize, it: usize, lam: f64) -> Fit { let t = &self.t[k]; let (a, e) = match lv { 6 => (&t.b6, 2), 3 => (&t.b3, 0), _ => (&t.b1, 1) }; reg(a, &t.m, m.at(e), m.ink.w, m.ink.h, h, step, it, lam) }
    fn go(&mut self, k: usize, q: &Quad, raw: bool) { let m = self.map_of(q); let mut h = h8(&scale(q, m.s())); if !raw { h = self.reg(k, 6, &m, &h, 4, 9, 0.05).h } let r = self.reg(k, 3, &m, &h, 3, 8, 0.03); if r.c > 0.1 && ok_quad(&h_quad(&r.h, m.s())) { self.l.push(Try { k, m, h: r.h, c: r.c * (r.s / SMIN).min(1.0), s: 0.0, hop: false, done: false }) } }
    fn fine(&mut self) {
        self.l.sort_by(|a, b| down(a.c, b.c)); let mut top: Vec<usize> = vec![]; for (i, x) in self.l.iter().enumerate() { if !x.done && top.len() < 7 && !top.iter().any(|&t| self.l[t].k == x.k && (self.l[t].c - x.c).abs() < 0.002) { top.push(i) } }
        for i in top { let x = self.l[i].clone(); let h = if x.hop { x.h } else { self.reg(x.k, 3, &x.m, &x.h, 2, 14, 0.01).h }; let r = self.reg(x.k, 1, &x.m, &h, 2, 16, 0.005); let y = &mut self.l[i]; y.h = r.h; y.c = if ok_quad(&h_quad(&r.h, x.m.s())) { r.c * (r.s / SMIN).min(1.0) } else { 0.0 }; y.s = r.s; y.done = true }
        self.l.retain(|x| x.done); self.l.sort_by(|a, b| down(a.c, b.c))
    }
    /// 差一兩行就卡住的，在附近挪一挪再試
    fn hop(&mut self) {
        for k in 0..self.t.len() {
            let mut s: Vec<Quad> = vec![]; for z in &self.seeds[k] { let l = hyp(z.q[1], z.q[0]); if s.len() < 5 && !s.iter().any(|u| (0..4).all(|i| hyp(u[i], z.q[i]) < l * 0.12)) { s.push(z.q) } } let mut out: Vec<Seed> = vec![];
            for q in s {
                let (cx, cy) = ((q[0][0] + q[1][0] + q[2][0] + q[3][0]) / 4.0, (q[0][1] + q[1][1] + q[2][1] + q[3][1]) / 4.0); let (ux, uy) = ((q[1][0] - q[0][0] + q[2][0] - q[3][0]) / 2.0, (q[1][1] - q[0][1] + q[2][1] - q[3][1]) / 2.0); let (mut vx, mut vy) = ((q[3][0] - q[0][0] + q[2][0] - q[1][0]) / 2.0, (q[3][1] - q[0][1] + q[2][1] - q[1][1]) / 2.0); let ul = Math::hypot(ux, uy); let (vl, wl) = (ul / 1.41, Math::hypot(vx, vy)); vx *= vl / wl; vy *= vl / wl;
                for f in [0.82, 0.95, 1.1] { for a in [-0.24, -0.12, 0.0, 0.12, 0.24] { for b in [-0.36, -0.24, -0.12, 0.0, 0.12, 0.24, 0.36] {
                    let n: Quad = [[-0.5, -0.5], [0.5, -0.5], [0.5, 0.5], [-0.5, 0.5]].map(|p: P2| { let (u, v) = (p[0] * f + a, p[1] * f + b); [cx + u * ux + v * vx, cy + u * uy + v * vy] }); let m = self.map_of(&n); let r = self.reg(k, 3, &m, &h8(&scale(&n, m.s())), 5, 8, 0.03); if r.c < 0.33 { continue } let r = self.reg(k, 1, &m, &r.h, 4, 5, 0.02); let w = h_quad(&r.h, m.s()); if ok_quad(&w) { out.push(Seed { c: r.c, q: w }) }
                } } }
            }
            out.sort_by(|a, b| down(a.c, b.c)); let mut u: Vec<Quad> = vec![]; for z in out { let l = hyp(z.q[1], z.q[0]); if u.len() < 8 && !u.iter().any(|u| (0..4).all(|i| hyp(u[i], z.q[i]) < l * 0.04)) { u.push(z.q); let m = self.map_of(&z.q); let h = h8(&scale(&z.q, m.s())); self.l.push(Try { k, m, h, c: 1.0 + z.c, s: 0.0, hop: true, done: false }) } }
        }
        self.fine()
    }
    /// 最像的幾十個先試，對得很準就不用把五百個全試完
    fn seek(&mut self, up: bool, lo: usize, hi: usize) {
        for k in 0..self.t.len() {
            if !self.scans.contains_key(&(k, up)) { let v = scan(self.im, &self.t[k], &mut self.raw, up); self.scans.insert((k, up), v); } let l = &self.scans[&(k, up)]; let l: Vec<Quad> = l[lo.min(l.len())..hi.min(l.len())].to_vec(); let mut z: Vec<Seed> = vec![];
            for c in &l { let m = self.map_of(c); let r = self.reg(k, 6, &m, &h8(&scale(c, m.s())), 6, 7, 0.05); if r.c < 0.4 { continue } let q = h_quad(&r.h, m.s()); if ok_quad(&q) { z.push(Seed { c: r.c, q }) } }
            z.sort_by(|a, b| down(a.c, b.c)); let mut u: Vec<Seed> = vec![]; for z in z { let l = hyp(z.q[1], z.q[0]); if u.len() < 10 && !u.iter().any(|u| (0..4).all(|i| hyp(u.q[i], z.q[i]) < l * 0.06)) { u.push(z) } }
            for (i, z) in u.iter().enumerate() { if i == 3 && self.t.len() < 2 { self.fine(); if self.sure(0.8) { self.done = true } } if !self.done { self.go(k, &z.q, false) } } self.seeds[k].extend(u); self.seeds[k].sort_by(|a, b| down(a.c, b.c))
        }
        self.fine()
    }
    fn sure(&self, c: f64) -> bool { self.l.first().is_some_and(|x| x.c >= c) }
    fn frames(&mut self) { if self.quads { return } self.quads = true; for c in quads_of(self.im) { for k in 0..self.t.len() { for o in [0, 2] { let q = std::array::from_fn(|j| c.q[(j + o) % 4]); self.go(k, &q, false); self.go(k, &q, true) } } } self.fine() }
}
pub fn find(im: &Photo, t: &[Tpl]) -> Option<Found> {
    let mut f = Finder { im, t, px: im.w0.max(im.h0), raw: HashMap::new(), maps: HashMap::new(), l: vec![], seeds: t.iter().map(|_| vec![]).collect(), scans: HashMap::new(), done: false, quads: false };
    // 照片大多是正的：先只試正的，有把握就不用再試倒的
    f.seek(true, 0, 40); let c1 = f.l.first().map_or(0.0, |x| x.c); let mut ok = c1 >= 0.78;
    // 有點像但不夠準：先用紙的外框再對一次，沒有更準就是它了；都不像才把五百個位置試完
    if !ok && c1 >= 0.6 { f.frames(); ok = f.sure(0.72) || f.sure(0.64) && f.l[0].c - c1 < 0.01 }
    if !ok { f.seek(true, 40, SCAN); if !f.sure(0.68) { f.seek(false, 0, 40); if !f.sure(0.72) { f.seek(false, 40, SCAN) } } if !f.sure(0.6) { f.hop() } if !f.sure(0.72) { f.frames() } }
    let b = f.l.first()?; let c2 = f.l.iter().find(|x| x.k != b.k).map_or(0.0, |x| x.c); let q = h_quad(&b.h, b.m.s()); let fi = Math::atan2(q[1][1] - q[0][1], q[1][0] - q[0][0]) * 180.0 / std::f64::consts::PI;
    Some(Found { k: b.k, q, c: b.c, s: b.s, c2, rot: ((round(-fi / 90.0) * 90.0) % 360.0 + 360.0) % 360.0 })
}
/// 只列出候選外框（測試用）
pub fn frames(im: &Photo) -> Vec<f64> { quads_of(im).into_iter().flat_map(|c| c.q.into_iter().flatten().chain([c.f, c.a])).collect() }
