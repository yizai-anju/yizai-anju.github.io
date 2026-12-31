//! 梁配筋施工圖：只讀設計部分，26 欄
use crate::draw::*;

struct St { lo: f64, hi: f64, x: f64, y: f64, s: String }
struct Bar { n: f64, b: String, web: bool, x: f64, y: f64 }
#[derive(Default)]
struct T { x: f64, y: f64, fl: String, n: String, top: f64, lo: f64, hi: f64, mid: f64, st: Vec<St>, bars: Vec<Bar>, cut: Vec<(f64, f64, f64)>, warn: Vec<String>, z: &'static str, big: bool }
pub struct Row { pub n: String, pub x: f64, pub fl: String, pub z: String, pub big: bool, pub other: bool, pub warn: Vec<String>, pub v: Vec<Cell> }
pub struct Rebar { pub rows: Vec<Row>, pub floor: String }

fn lv(t: &str) -> Option<i64> { let r = t.strip_prefix('R'); let d = r.unwrap_or(t).strip_suffix('F')?; if d.is_empty() || !d.bytes().all(|c| c.is_ascii_digit()) { return None } Some(d.parse::<i64>().ok()? + if r.is_some() { 100 } else { 0 }) }
fn out(t: &T, x: f64) -> f64 { if x < t.lo { t.lo - x } else if x > t.hi { x - t.hi } else { 0.0 } }
fn row(ts: &[T], x: f64, y: f64, reach: f64, low: f64) -> Vec<usize> { (0..ts.len()).filter(|&i| { let t = &ts[i]; y > t.y + low && y < t.top && (x - t.x).abs() < reach }).collect() }
fn own(ts: &[T], x: f64, y: f64, low: f64) -> Option<usize> {
    let mut c: Vec<usize> = row(ts, x, y, 900.0, low).into_iter().filter(|&i| !ts[i].st.is_empty() && out(&ts[i], x) <= 60.0).collect();
    c.sort_by(|&a, &b| ford(out(&ts[a], x), out(&ts[b], x)).then(ford((ts[a].x - x).abs(), (ts[b].x - x).abs()))); c.first().copied()
}
fn max(i: impl Iterator<Item = f64>) -> f64 { i.fold(f64::NEG_INFINITY, f64::max) }
fn min(i: impl Iterator<Item = f64>) -> f64 { i.fold(f64::INFINITY, f64::min) }

pub fn read(db: &Db) -> Rebar {
    let tr = re(r"^(.*?)\s*(C?[BGbg]\d+[a-z]?(?:-\d+)?) ?\((\d+)[xX](\d+)\)");
    let mut ts: Vec<T> = db.on("TITLE").iter().filter_map(|o| tr.captures(&o.t).map(|m| T { x: o.x, y: o.y, fl: g(&m, 1).into(), n: g(&m, 2).into(), ..T::default() })).collect();
    // 上下兩支畫得很近時，上緣到上面那支的圖名為止
    for i in 0..ts.len() { let (x, y) = (ts[i].x, ts[i].y); ts[i].top = min(ts.iter().filter(|u| u.y > y + 100.0 && (u.x - x).abs() < 600.0).map(|u| u.y + 15.0)).min(y + 320.0) }
    // 梁跨由自己的箍筋標註決定
    let hr = re(r"(?:^|-)(\d*#\d+@\d+)");
    for d in db.dims.iter().filter(|d| d.layer == "NBAR") {
        let Some(m) = hr.captures(&d.t) else { continue };
        if let Some(i) = near(d.x, &row(&ts, d.x, d.y, 700.0, 30.0), |i| ts[i].x) { ts[i].st.push(St { lo: d.lo, hi: d.hi, x: d.x, y: d.y, s: g(&m, 1).into() }) }
    }
    for t in ts.iter_mut().filter(|t| !t.st.is_empty()) { t.lo = min(t.st.iter().map(|d| d.lo)); t.hi = max(t.st.iter().map(|d| d.hi)); t.mid = t.st.iter().map(|d| d.y).sum::<f64>() / t.st.len() as f64 }
    let br = re(r"(?i)^(\d+)-(#\d+)( ?\(?E\.?F\.?\)?)?$");
    for o in db.on("NBAR") { let Some(m) = br.captures(&o.t) else { continue }; if let Some(i) = own(&ts, o.x, o.y, 30.0) { ts[i].bars.push(Bar { n: f(g(&m, 1)), b: g(&m, 2).into(), web: m.get(3).is_some(), x: o.x, y: o.y }) } }
    for d in db.dims.iter().filter(|d| d.layer == "DIMS" && d.v >= 20.0) { if let Some(i) = own(&ts, d.x, d.y, 15.0) { ts[i].cut.push((d.x, d.y, d.v)) } }
    let mut rl: Vec<(f64, f64, f64)> = vec![];
    for p in &db.polys { for w in p.windows(2) { if (w[1][1] - w[0][1]).abs() < 1.0 && (w[1][0] - w[0][0]).abs() > 20.0 { rl.push((w[0][0].min(w[1][0]), w[0][0].max(w[1][0]), w[1][1])) } } }
    let gr = re(r"^[XY]?\d+'?$"); let grid: Vec<&Text> = db.on("S-GRID-IDEN").into_iter().filter(|o| gr.is_match(&o.t)).collect();
    let ok: Vec<&Text> = db.texts.iter().filter(|o| o.t == "OK").collect();
    // A／B 棟：x 方向的大空隙分兩群，有 B7-0 或 G0-1 這種小號的是 B 棟
    let mut xs: Vec<f64> = ts.iter().map(|t| t.x).collect(); xs.sort_by(|a, b| ford(*a, *b));
    let (mut cut, mut gap) = (None, 8000.0); for w in xs.windows(2) { if w[1] - w[0] > gap { gap = w[1] - w[0]; cut = Some((w[1] + w[0]) / 2.0) } }
    if let Some(c) = cut { let b = re(r"^C?(B\d+-\d|G\d-\d+)$"); let n = |l: bool| ts.iter().filter(|t| (if l { t.x < c } else { t.x > c }) && b.is_match(&t.n)).count(); let left = n(true) >= n(false); for t in &mut ts { t.z = if (t.x < c) == left { "B棟" } else { "A棟" } } }
    // 梁串與 OK：OK 在圖框左下，離第一支梁約 (2800, 1500)；1 對 1，由近到遠；整張沒有 OK 就用大小寫分大小梁
    let kr = re(r"^C?([A-Za-z]+\d+)"); let key = |t: &T| kr.captures(&t.n).map_or(String::new(), |m| g(&m, 1).to_string());
    let mut od: Vec<usize> = (0..ts.len()).collect(); od.sort_by(|&a, &b| ford(ts[a].x, ts[b].x));
    let mut ch: Vec<Vec<usize>> = vec![];
    for i in od { let t = &ts[i]; match ch.iter_mut().find(|c| { let l = &ts[*c.last().unwrap()]; (l.y - t.y).abs() <= 60.0 && t.x - l.x <= 1000.0 && key(l) == key(t) }) { Some(c) => c.push(i), None => ch.push(vec![i]) } }
    let mut pr = vec![]; for (i, o) in ok.iter().enumerate() { for (j, c) in ch.iter().enumerate() { let d = (ts[c[0]].x - o.x - 2800.0).hypot(ts[c[0]].y - o.y - 1500.0); if d < 1300.0 { pr.push((d, i, j)) } } }
    pr.sort_by(|a, b| ford(a.0, b.0)); let (mut uo, mut uc) = (vec![false; ok.len()], vec![false; ch.len()]);
    for (_, i, j) in pr { if !uo[i] && !uc[j] { uo[i] = true; uc[j] = true } }
    let any = uc.contains(&true); for (j, c) in ch.iter().enumerate() { for &i in c { ts[i].big = if any { uc[j] } else { ts[i].n.trim_start_matches('C').starts_with(['B', 'G']) } } }
    // 圖名前面的樓層：最多的單一樓層就是這張圖的樓層；其他如 2F-13F、3F,6F,9F,12F 要包含它才算
    let mut cnt: Vec<(String, usize)> = vec![]; for t in ts.iter().filter(|t| lv(&t.fl).is_some()) { match cnt.iter_mut().find(|c| c.0 == t.fl) { Some(c) => c.1 += 1, None => cnt.push((t.fl.clone(), 1)) } }
    cnt.sort_by(|a, b| b.1.cmp(&a.1)); let floor = cnt.first().map_or(String::new(), |c| c.0.clone()); let fv = lv(&floor);
    let has = |t: &str, f: i64| { let p: Vec<Vec<Option<i64>>> = t.split(|c: char| c.is_whitespace() || c == ',' || c == '、').filter(|q| !q.is_empty()).map(|q| q.split(['-', '~', '～']).map(lv).collect()).collect(); p.is_empty() || p.iter().any(|q| q.contains(&None)) || p.iter().any(|q| Some(f) >= q[0] && Some(f) <= q[q.len() - 1]) };
    let rows = ts.into_iter().map(|mut t| { let v = beam(&mut t, &rl, &grid); Row { other: fv.is_some_and(|f| !has(&t.fl, f)), n: t.n, x: t.x, fl: t.fl, z: t.z.into(), big: t.big, warn: t.warn, v } }).collect();
    Rebar { rows, floor }
}

fn beam(t: &mut T, rl: &[(f64, f64, f64)], grid: &[&Text]) -> Vec<Cell> {
    let mut v = vec![s(&t.n)];
    if t.st.is_empty() { t.warn.push("找不到箍筋標註，整支沒有讀".into()); v.resize(26, s("")); return v }
    let (lo, hi, mid, w, c) = (t.lo, t.hi, t.mid, t.hi - t.lo, (t.lo + t.hi) / 2.0);
    let side = |x: f64| { let f = (x - lo) / w; if f < 1.0 / 3.0 { 0 } else if f > 2.0 / 3.0 { 2 } else { 1 } };
    let or = |a: &str, b: &str| if a.is_empty() { b.to_string() } else { a.to_string() };
    let mut warn = vec![];
    let mut bar = |up: bool, name: &str| {
        let l: Vec<&Bar> = t.bars.iter().filter(|b| !b.web && (b.y > mid) == up).collect();
        let q: Vec<String> = (0..3).map(|k| { let mut p: Vec<&&Bar> = l.iter().filter(|b| side(b.x) == k).collect(); p.sort_by(|a, b| ford(b.y, a.y)); p.iter().map(|b| num(b.n)).collect::<Vec<_>>().join("+") }).collect();
        let mut nb: Vec<&str> = vec![]; for b in &l { if !nb.contains(&b.b.as_str()) { nb.push(&b.b) } }
        if l.is_empty() { warn.push(format!("{name}沒讀到")) } else if q[1].is_empty() { warn.push(format!("{name}中間沒讀到")) }
        if nb.len() > 1 { warn.push(format!("{name}有兩種號數 {}", nb.join("、"))) }
        let r = [s(nb.first().unwrap_or(&"")), s(&or(&q[0], &q[1])), s(&q[1]), s(&or(&q[2], &q[1]))]; (q, r)
    };
    let (_, u) = bar(true, "上層主筋"); let (dq, d) = bar(false, "下層主筋");
    let mut h: [String; 3] = Default::default(); for d in &t.st { h[side(d.x)] = d.s.clone() }
    if t.st.len() == 1 { h.fill(t.st[0].s.clone()) } else { if h[1].is_empty() { warn.push("箍筋中間沒讀到".into()) } h[0] = or(&h[0], &h[1]); h[2] = or(&h[2], &h[1]) }
    let half = |x: f64| if x < c { 0 } else { 1 }; let (mut cu, mut cd) = ([s(""), s("")], [s(""), s("")]);
    let top = max(t.cut.iter().filter(|d| d.1 > mid).map(|d| d.1));
    for d in &t.cut { if d.1 > mid { if top - d.1 < 10.0 { cu[half(d.0)] = Cell::N(round(d.2)) } } else if d.1 < mid { cd[half(d.0)] = Cell::N(round(d.2)) } }
    // 下層斷筋沒有標尺寸時，量下層鋼筋線
    let rb: Vec<_> = rl.iter().filter(|l| l.2 < mid && l.2 > t.y + 30.0 && l.1 > lo - 60.0 && l.0 < hi + 60.0).collect(); let low = min(rb.iter().map(|l| l.2));
    for k in 0..2 {
        if cd[k] != s("") || dq[k * 2].is_empty() || dq[1].is_empty() { continue }
        let m = max(rb.iter().filter(|l| l.2 - low < 3.0 && !(l.0 < c && l.1 > c) && l.1 - l.0 <= 0.6 * w && half((l.0 + l.1) / 2.0) == k).map(|l| l.1 - l.0)); if m.is_finite() { cd[k] = Cell::N(round(m)) }
    }
    // 位置：梁號有一個方向，另一個方向看梁下方的軸線
    let gl: Vec<usize> = (0..grid.len()).filter(|&i| grid[i].y < t.y && grid[i].y > t.y - 300.0).collect(); let mut span = String::new();
    if let (Some(a), Some(b)) = (near(lo, &gl, |i| grid[i].x), near(hi, &gl, |i| grid[i].x)) { if a != b && (grid[a].x - lo).abs() < 200.0 && (grid[b].x - hi).abs() < 200.0 {
        let val = |p: &str| f(p.trim_end_matches('\'')) - if p.ends_with('\'') { 0.5 } else { 0.0 };
        let mut q = [a, b].map(|i| grid[i].t.trim_start_matches(['X', 'Y'])); q.sort_by(|a, b| ford(val(a), val(b))); span = q.join("-")
    } }
    let id = t.n.trim_start_matches('C'); let no: String = id[1..].chars().take_while(|c| c.is_ascii_digit()).collect();
    let (px, py) = if id.starts_with(['B', 'b']) { (no, span) } else { (span, no) }; v.extend([s(&px), s(&py)]); v.extend(u); v.extend(d); v.extend(cu); v.extend(cd);
    let hoop = or(&h[1], &h[0]); let hoop = hoop.split('@').next().unwrap_or(""); v.extend([s(&hoop[hoop.find('#').unwrap_or(0)..]), Cell::N(10.0)]); v.extend(h.iter().map(|x| s(x))); v.extend([s(""), s("")]);
    let web: Vec<&Bar> = t.bars.iter().filter(|b| b.web).collect(); if web.is_empty() { v.extend([s(""), s("")]) } else { v.extend([s(&web[0].b), Cell::N(web.iter().map(|b| b.n * 2.0).sum())]) }
    v.extend([s(""), s("")]); t.warn.extend(warn); v
}
