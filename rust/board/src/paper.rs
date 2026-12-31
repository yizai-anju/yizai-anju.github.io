//! 白板那張紙：找四個角、攤平、切出手寫的字
use crate::*;

pub struct Pic { pub d: Vec<u8>, pub w: usize, pub h: usize }
/// 照片的像素；s 是縮小的比例
pub struct Pix<'a> { pub d: &'a [u8], pub w: usize, pub h: usize, pub s: f64 }
fn u8c(v: f64) -> u8 { v.round_ties_even() as u8 }

/// 把紙的一塊（0～1 座標）攤平成 ow × oh 的圖
pub fn warp(p: &Pix, q: &Quad, b: [f64; 4], ow: usize, oh: usize) -> Pic {
    let [x0, y0, x1, y1] = b; let (d, w, h) = (p.d, p.w, p.h); let m = scale(q, p.s); let [a, b, _, e, f, _, g, k] = h8(&m); let mut o = vec![255u8; ow * oh * 4]; let (wx, hx) = (w as f64 - 1.0, h as f64 - 1.0);
    for j in 0..oh { let v = y0 + (y1 - y0) * (j as f64 + 0.5) / oh as f64; for i in 0..ow {
        let u = x0 + (x1 - x0) * (i as f64 + 0.5) / ow as f64; let z = g * u + k * v + 1.0; let (x, y) = ((a * u + b * v + m[0][0]) / z - 0.5, (e * u + f * v + m[0][1]) / z - 0.5); if x < 0.0 || y < 0.0 || x >= wx || y >= hx { continue }
        let (xi, yi) = (x as usize, y as usize); let (fx, fy) = (x - xi as f64, y - yi as f64); let n = (yi * w + xi) * 4; let r = n + w * 4; let q = (j * ow + i) * 4; let c = |i: usize| d.get(i).map_or(f64::NAN, |v| f64::from(*v));
        for t in 0..3 { o[q + t] = u8c((c(n + t) * (1.0 - fx) + c(n + 4 + t) * fx) * (1.0 - fy) + (c(r + t) * (1.0 - fx) + c(r + 4 + t) * fx) * fy) }
    } }
    Pic { d: o, w: ow, h: oh }
}
/// 切一格、只留筆跡，改成白底黑字；傳回筆跡多寡
pub fn ink(p: &mut Pic, blue: bool, val: bool) -> f64 {
    let (ow, h, d) = (p.w, p.h, &mut p.d); let n = ow * h; let b: Vec<f32> = d.chunks_exact(4).map(|c| f32::from(c[2]) - f32::from(c[0])).collect(); let l: Vec<f32> = d.chunks_exact(4).map(|c| (f64::from(u32::from(c[0]) * 2 + u32::from(c[1])) / 3.0) as f32).collect();
    let mut s: Vec<f32> = b.iter().step_by(7).copied().collect(); s.sort_by(f32::total_cmp); let pb = f64::from(s[(s.len() as f64 * 0.5).floor() as usize]); let ml = box_mean(&l, ow, h, round(h as f64 / 4.0) as usize);
    // 藍筆看偏藍的程度（印刷的黑字會被扣掉），黑筆看比周圍暗多少；保留濃淡，筆畫才不會糊成一團
    let v: Vec<f32> = (0..n).map(|i| { let m = f64::from(ml[i]); let (dk, bl) = ((m - f64::from(l[i])) / (m + 10.0), (f64::from(b[i]) - pb) / (m + 10.0)); (if blue { (bl * 1.15 + dk.min(0.5) * if val { 0.4 } else { 0.55 } - if val { 0.12 } else { 0.15 }).max(0.0).min(if val { 9.0 } else { 0.2 }) } else { (dk - 0.1).max(0.0) }) as f32 }).collect();
    let v = box_mean(&v, ow, h, 1); let mut t: Vec<f32> = v.iter().copied().filter(|&v| f64::from(v) > 0.04).collect(); t.sort_by(f32::total_cmp); let q = t.get((t.len() as f64 * if val { 0.84 } else { 0.68 }).floor() as usize).map_or(1.0, |v| f64::from(*v)); let top = if val || !blue { 0.22f64 } else { 0.12 }.max(q); let mut k = 0usize;
    for i in 0..n { let mut z = ((f64::from(v[i]) / top - 0.26) / 0.56).max(0.0).min(1.0); z = z * z * (3.0 - 2.0 * z); if z > 0.6 { k += 1 } let c = (255.0 - round(z * 240.0)) as u8; d[i * 4..i * 4 + 4].copy_from_slice(&[c, c, c, 255]) }
    k as f64 / n as f64
}
/// 白（或陰影下偏藍）的紙裡最大的長方形，和它的四個角、方向
pub struct Paper { pub q: Quad, pub rot: f64, pub sure: f64, pub fit: f64, pub asp: f64 }
pub fn paper(i: &Pix, full: &Pix) -> Option<Paper> {
    let (w, h) = (i.w, i.h); let n = w * h; let m0: Vec<u8> = i.d.chunks_exact(4).map(|p| { let (r, g, b) = (i32::from(p[0]), i32::from(p[1]), i32::from(p[2])); let (mx, mn) = (r.max(g).max(b), r.min(g).min(b)); u8::from(b >= r + 8 && b >= g && mn > 95 && mx > 150 && mx - mn < 85 || mn > 205 && mx - mn < 40) }).collect();
    let m0 = boxf(&boxf(&m0, w, h, 5, true), w, h, 5, false); struct Top { sc: f64, r: Rect, f: f64, asp: f64, n: u32 } let mut best: Option<(Top, Vec<u32>)> = None;
    for k in [9, 15, 23] {
        let m = boxf(&boxf(&m0, w, h, k, false), w, h, k, true); let mut l = vec![0u32; n]; let mut id = 0; let mut top: Option<Top> = None;
        for i0 in 0..n {
            if m[i0] == 0 || l[i0] != 0 { continue } id += 1; let (a, p) = flood(&m, &mut l, i0, id, w, h); let a = a as f64; if a < n as f64 * 0.02 { continue } let r = min_rect(&hull(p)); let f = a / r.a; let asp = (r.u1 - r.u0) / (r.v1 - r.v0); let sc = a * f * f * f * if asp > 1.1 && asp < 1.9 { 1.0 } else { 0.3 }; if top.as_ref().is_none_or(|t| sc > t.sc) { top = Some(Top { sc, r, f, asp, n: id }) }
        }
        if let Some(t) = top { if best.as_ref().is_none_or(|b| t.f > b.0.f + 0.05) { best = Some((t, l)) } } if best.as_ref().is_some_and(|b| b.0.f > 0.84) { break }
    }
    let (b, l) = best?; if b.f < 0.6 { return None }
    let r = b.r; let (c, s) = (Math::cos(r.t), Math::sin(r.t)); let (rw, rh) = (r.u1 - r.u0, r.v1 - r.v0); let g = edges(&l, b.n, w, &r, c, s).map(|p| fit_line(&p)); let x = |h: P2, v: P2| { let y = (h[0] * v[1] + h[1]) / (1.0 - h[0] * v[0]); [v[0] * y + v[1], y] };
    let q0 = [x(g[0], g[2]), x(g[0], g[3]), x(g[1], g[3]), x(g[1], g[2])]; let e = [[0.0, 0.0], [rw, 0.0], [rw, rh], [0.0, rh]];
    let mut q: Quad = std::array::from_fn(|j| { let (p, e) = (q0[j], e[j]); let p = if p[0].is_finite() && p[1].is_finite() && (p[0] - e[0]).abs() < rw * 0.16 && (p[1] - e[1]).abs() < rh * 0.2 { p } else { e }; let (u, v) = (p[0] + r.u0, p[1] + r.v0); [(u * c - v * s) / i.s, (u * s + v * c) / i.s] });
    // 上下顛倒？表頭右半邊幾乎沒有字，表格下半部有字：比較對角兩塊的墨水量
    let o = warp(full, &q, [0.0, 0.0, 1.0, 1.0], 420, 300).d; let g = |i: usize| i32::from(o[i]); let ink = |x0: f64, y0: f64, x1: f64, y1: f64| { let (mut n, mut t) = (0f64, 0f64); let mut y = round(y0 * 300.0); while y < y1 * 300.0 { let mut x = round(x0 * 420.0); while x < x1 * 420.0 { let a = (y as usize * 420 + x as usize) * 4; let z = g(a) + g(a + 1) + g(a + 2); let e = f64::from(g(a - 16) + g(a - 15) + g(a - 14) + g(a + 16) + g(a + 17) + g(a + 18)) / 2.0; t += 1.0; if e - f64::from(z) > 36.0 { n += 1.0 } x += 1.0 } y += 1.0 } n / t };
    let (a, d) = (ink(0.52, 0.13, 0.93, 0.28), ink(0.07, 0.72, 0.48, 0.87)); if a > d { q = [q[2], q[3], q[0], q[1]] } let fi = Math::atan2(q[1][1] - q[0][1], q[1][0] - q[0][0]) * 180.0 / std::f64::consts::PI;
    Some(Paper { q, rot: ((round(-fi / 90.0) * 90.0) % 360.0 + 360.0) % 360.0, sure: (a - d).abs() / (a + d + 0.001), fit: b.f, asp: b.asp })
}

/// 手寫的一塊：彩色、黑白、灰階三種
pub struct Hand { pub rgb: Pic, pub bin: Pic, pub gray: Pic, pub n: usize }
pub struct Row { pub lap: Option<Hand>, pub ldh: Option<Hand>, pub lap0: bool, pub ldh0: bool }
struct Blob { p: Vec<usize>, x0: f64, x1: f64, y0: f64, y1: f64, cx: f64, cy: f64, h: f64, n: usize }
/// 搭接、Ldh 是簽字筆手寫：在攤平的那一列只留又粗又黑的筆畫
pub fn hand_row(s: &Pic) -> Row {
    let (w, h, d) = (s.w, s.h, &s.d); let n = w * h; let w1 = w + 1; let z: Vec<f32> = d.chunks_exact(4).map(|p| (f64::from(u32::from(p[0]) + u32::from(p[1]) + u32::from(p[2])) / 3.0) as f32).collect(); let mut int = vec![0f64; w1 * (h + 1)];
    for y in 0..h { let mut a = 0f64; for x in 0..w { a += f64::from(z[y * w + x]); int[(y + 1) * w1 + x + 1] = int[y * w1 + x + 1] + a } }
    let bx = |x: usize, y: usize, r: usize| { let (x0, y0, x1, y1) = (x.saturating_sub(r), y.saturating_sub(r), w.min(x + r + 1), h.min(y + r + 1)); (int[y1 * w1 + x1] - int[y0 * w1 + x1] - int[y1 * w1 + x0] + int[y0 * w1 + x0]) / ((x1 - x0) * (y1 - y0)) as f64 };
    let (mut v, mut ink) = (vec![0f32; n], vec![0u8; n]); for y in 0..h { for x in 0..w { let i = y * w + x; let far = bx(x, y, 95); v[i] = (bx(x, y, 2) / far) as f32; if bx(x, y, 3) < far * 0.72 { ink[i] = 1 } } }
    let (wf, hf) = (w as f64, h as f64); let mut c: Vec<Blob> = vec![];
    for i in 0..n {
        if ink[i] != 1 { continue } let (mut st, mut p, mut x0, mut x1, mut y0, mut y1) = (vec![i], vec![], w, 0, h, 0); ink[i] = 2;
        while let Some(q) = st.pop() { let x = q % w; let y = (q - x) / w; p.push(q); x0 = x0.min(x); x1 = x1.max(x); y0 = y0.min(y); y1 = y1.max(y); let mut go = |m: usize| if ink[m] == 1 { ink[m] = 2; st.push(m) }; if x + 1 < w { go(q + 1) } if x > 0 { go(q - 1) } if y + 1 < h { go(q + w) } if y > 0 { go(q - w) } }
        let (x0, x1, y0, y1) = (x0 as f64, x1 as f64, y0 as f64, y1 as f64); if p.len() > 300 && x1 < wf - 4.0 && x0 > 3.0 && x1 - x0 < wf * 0.42 && y1 - y0 < hf * 0.8 { c.push(Blob { n: p.len(), p, x0, x1, y0, y1, cx: (x0 + x1) / 2.0, cy: (y0 + y1) / 2.0, h: y1 - y0 }) }
    }
    // 先找最大的筆畫（搭接在左、Ldh 在右），再把旁邊的筆畫接上；印刷字比較矮，不會被接進來
    let most = |f: &dyn Fn(&Blob) -> bool| { let mut b: Option<usize> = None; for (i, x) in c.iter().enumerate() { if x.h > 72.0 && x.n > 1300 && f(x) && b.is_none_or(|b| x.n > c[b].n) { b = Some(i) } } b };
    let lb = most(&|c| c.cx > wf * 0.1 && c.cx < wf * 0.6); let row = lb.map_or(hf * 0.44, |i| c[i].cy); let rb = most(&|c| c.cx > wf * 0.62 && c.cx < wf * 0.93 && (c.cy - row).abs() < hf * 0.22);
    let grow = |s: Option<usize>, lo: f64, hi: f64, mh: f64| -> Vec<usize> { let Some(s) = s else { return vec![] }; let mut a = vec![s]; let (mut l, mut r, mut t, mut b) = (c[s].x0, c[s].x1, c[s].y0, c[s].y1); let mut on = true; while on { on = false; for (i, x) in c.iter().enumerate() { if a.contains(&i) || x.cx < lo || x.cx > hi || x.cy < t - 12.0 || x.cy > b - 14.0 || x.x0 > r + 70.0 || x.x1 < l - 70.0 || x.h < mh { continue } a.push(i); l = l.min(x.x0); r = r.max(x.x1); t = t.min(x.y0); b = b.max(x.y1); on = true } } a };
    let cut = |a: &[usize]| {
        let (mut x0, mut x1, mut y0, mut y1) = (wf, 0f64, hf, 0f64); let mut m = vec![0u8; n]; for &i in a { let c = &c[i]; x0 = x0.min(c.x0); x1 = x1.max(c.x1); y0 = y0.min(c.y0); y1 = y1.max(c.y1); for &p in &c.p { m[p] = 1 } } let m = boxf(&m, w, h, 9, true);
        let (x0, y0, x1, y1) = ((x0 - 30.0).max(0.0) as usize, (y0 - 30.0).max(0.0) as usize, (x1 + 30.0).min(wf) as usize, (y1 + 30.0).min(hf) as usize); let (cw, ch) = (x1 - x0, y1 - y0);
        let mk = |lo: f64, k: f64| { let mut o = Vec::with_capacity(cw * ch * 4); for y in y0..y1 { for x in x0..x1 { let p = y * w + x; let e = if m[p] != 0 { u8c(((f64::from(v[p]) - lo) / k * 255.0).min(255.0).max(0.0)) } else { 255 }; o.extend([e, e, e, 255]) } } Pic { d: o, w: cw, h: ch } };
        let rgb = Pic { d: (y0..y1).flat_map(|y| d[(y * w + x0) * 4..(y * w + x1) * 4].iter().copied()).collect(), w: cw, h: ch }; Hand { rgb, bin: mk(0.66, 0.14), gray: mk(0.42, 0.5), n: a.iter().map(|&i| c[i].n).sum() }
    };
    let (l, r) = (grow(lb, wf * 0.06, wf * 0.62, 58.0), grow(rb, wf * 0.6, wf * 0.95, 34.0)); let sum = |a: &[usize]| a.iter().map(|&i| c[i].n).sum::<usize>(); let dim = |lo: f64, hi: f64| c.iter().any(|c| c.h > 58.0 && c.n > 900 && c.cx > lo && c.cx < hi && (c.cy - row).abs() < hf * 0.22);
    Row { lap: (sum(&l) > 4500).then(|| cut(&l)), ldh: (sum(&r) > 1600).then(|| cut(&r)), lap0: lb.is_none() && !dim(wf * 0.1, wf * 0.58), ldh0: rb.is_none() && !dim(wf * 0.62, wf * 0.93) }
}
/// 手寫字給模型看之前：亮度除以附近的亮度，陰影、底色都不影響；縮成 64 高。傳回 (資料, 寬)
pub fn hand_in(d: &[u8], w: usize, h: usize) -> (Vec<f32>, usize) {
    let n = w * h; let l: Vec<f32> = d.chunks_exact(4).map(|p| (f64::from(2 * u32::from(p[0]) + u32::from(p[1])) / 3.0) as f32).collect(); let w1 = w + 1; let mut int = vec![0f64; w1 * (h + 1)]; let r = round(h as f64 * 0.5) as usize; let mut v = vec![0f32; n];
    for y in 0..h { let mut a = 0f64; for x in 0..w { a += f64::from(l[y * w + x]); int[(y + 1) * w1 + x + 1] = int[y * w1 + x + 1] + a } }
    for y in 0..h { let (y0, y1) = (y.saturating_sub(r), h.min(y + r + 1)); for x in 0..w { let (x0, x1) = (x.saturating_sub(r), w.min(x + r + 1)); let m = (int[y1 * w1 + x1] - int[y0 * w1 + x1] - int[y1 * w1 + x0] + int[y0 * w1 + x0]) / ((y1 - y0) * (x1 - x0)) as f64; v[y * w + x] = (1.0 - ((f64::from(l[y * w + x]) / (m + 1.0) - 0.4) / 0.6).min(1.0).max(0.0)) as f32 } }
    let hh = 64usize; let ww = round(64.0 * w as f64 / h as f64).min(320.0).max(24.0) as usize; let t = (ww + 8).div_ceil(4) * 4; let mut o = vec![0f32; hh * t]; let (fx, fy) = (w as f64 / ww as f64, h as f64 / hh as f64);
    for y in 0..hh { let a0 = y as f64 * fy; let a1 = (a0 + 1.0).max((y as f64 + 1.0) * fy); for x in 0..ww { let b0 = x as f64 * fx; let b1 = (b0 + 1.0).max((x as f64 + 1.0) * fx); let (mut s, mut k) = (0f64, 0f64); let mut j = a0.floor(); while j < a1 && j < h as f64 { let wy = (j + 1.0).min(a1) - j.max(a0); let mut i = b0.floor(); while i < b1 && i < w as f64 { let q = wy * ((i + 1.0).min(b1) - i.max(b0)); s += f64::from(v[j as usize * w + i as usize]) * q; k += q; i += 1.0 } j += 1.0 } o[y * t + x] = if k != 0.0 { (s / k) as f32 } else { 0.0 } } }
    (o, t)
}
/// 印刷字給模型看之前：三個顏色各一層，寬至少 320
pub fn text_in(d: &[u8], w: usize) -> (Vec<f32>, usize) { let h = 48; let ww = w.max(320); let n = ww * h; let mut x = vec![0f32; n * 3]; for j in 0..h { for i in 0..w { for k in 0..3 { x[k * n + j * ww + i] = (f64::from(d[(j * w + i) * 4 + 2 - k]) / 127.5 - 1.0) as f32 } } } (x, ww) }
