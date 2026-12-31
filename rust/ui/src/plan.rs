//! 平面圖：圖塊的位置計算、可以縮放和點選的平面圖框。軸線和樓板範圍的資料留在頁面，這裡不放
use crate::{dom::*, host::*, o};
use std::{cell::{Cell, RefCell}, collections::{HashMap, HashSet}, rc::Rc};
use wasm_bindgen::{closure::Closure, JsCast, JsValue};
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlElement;

type Rect = [f64; 4];
fn unit() -> (f64, f64) { (global("MW").num(), global("MH").num()) }
fn at(m: &J, k: &str) -> Option<f64> { m.g(k).0.as_f64() }
fn rect(b: Rect) -> JsValue { arr(b) }
pub fn col_box(x: f64, y: f64) -> Rect { let (w, h) = unit(); [x - 0.45 * w, y - 0.45 * h, 0.9 * w, 0.9 * h] }
fn col(c: &J) -> Rect { col_box(global("GY").n(&c.s("gy")), global("GX").n(&c.s("gx"))) }
pub fn bay_box(b: &J) -> Rect { [b.n("x0") + 0.12, b.n("y0") + 0.3, b.n("x1") - b.n("x0") - 0.24, b.n("y1") - b.n("y0") - 0.6] }
pub fn block_at(x: f64) -> &'static str { if x < 52.5 { "B棟" } else { "A棟" } }

/// 梁的編號：去掉懸臂的 C 之後的第一個字和下一個字
fn head(n: &str) -> (bool, char, char) { let c = n.strip_prefix('C'); let mut i = c.unwrap_or(n).chars(); (c.is_some(), i.next().unwrap_or(' '), i.next().unwrap_or(' ')) }
fn main_beam(n: &str) -> bool { let (_, a, b) = head(n); matches!(a, 'B' | 'G') && b.is_ascii_digit() }
fn upright(n: &str) -> bool { let n = n.to_ascii_lowercase(); n.strip_prefix('c').unwrap_or(&n).starts_with('g') }
struct Beam { id: String, name: String, block: String, ver: bool, x: f64, y: f64, big: bool, r: u8, lo: Option<f64>, hi: Option<f64>, soft: bool }
/// 每支梁的方向和兩端
fn lines(l: &[J]) -> Vec<Beam> {
    let (gx, gy) = (global("GX"), global("GY")); let mut out: Vec<Beam> = vec![];
    for b in l {
        let d = b.g("d"); let dot = d.g("dot"); if !dot.yes() { continue } let n = d.s("beam"); let ver = upright(&n); let (x, y) = (dot.at(0).num(), dot.at(1).num());
        let s = d.s(if ver { "x" } else { "y" }); let mut r = s.split('-'); let m = if ver { &gx } else { &gy }; let mut end = || r.next().and_then(|k| at(m, k)); let (e0, e1) = (end(), end());
        let c = if ver { y } else { x }; let big = main_beam(&n) || n.starts_with("b3-") || n.starts_with("b4-");
        let mut o = Beam { id: d.s("id"), block: d.s("block"), ver, x, y, big, r: if main_beam(&n) { 3 } else if ["b0", "b5", "g0", "g0a", "g1", "g5"].contains(&n.as_str()) { 1 } else { 2 }, lo: None, hi: None, soft: false, name: n };
        if o.name.starts_with("CB") || o.name.starts_with("CG") {
            let mut root: Option<f64> = None; for q in [e0, e1].into_iter().flatten() { if root.is_none_or(|r| (q - c).abs() < (r - c).abs()) { root = Some(q) } }
            if let Some(r) = root { o.lo = Some(r.min(2.0 * c - r)); o.hi = Some(r.max(2.0 * c - r)) }
        } else if let (true, Some(a), Some(b)) = (big, e0, e1) { if ((a + b) / 2.0 - c).abs() < if ver { 0.9 } else { 0.25 } { o.lo = Some(a); o.hi = Some(b) } }
        out.push(o)
    }
    // 小梁：找兩側的支承，讓中點最接近圖上的中心點
    let (mw, mh) = unit(); let mut last: HashMap<String, usize> = HashMap::new(); let mut order: Vec<String> = vec![];
    for (i, o) in out.iter().enumerate() { if last.insert(o.id.clone(), i).is_none() { order.push(o.id.clone()) } }
    for _ in 0..4 { for id in &order {
        let i = last[id]; let o = &out[i]; if o.lo.is_some() && !o.soft { continue } let (c, u) = if o.ver { (o.y, mh) } else { (o.x, mw) };
        let sup: Vec<f64> = out.iter().enumerate().filter(|(j, s)| *j != i && s.ver != o.ver && s.r >= o.r && s.block == o.block && match (s.lo, s.hi) { (Some(lo), Some(hi)) => if o.ver { o.x >= lo - 0.2 && o.x <= hi + 0.2 } else { o.y >= lo - 0.5 && o.y <= hi + 0.5 }, _ => false }).map(|(_, s)| if o.ver { s.y } else { s.x }).collect();
        let mut best: Option<(f64, f64, f64)> = None;
        for &a in &sup { if a >= c - 0.4 * u { continue } for &b in &sup { if b <= c + 0.4 * u { continue } let g = ((a + b) / 2.0 - c).abs() / u; let e = g + (b - a) / u * 0.1; if g < 0.8 && best.is_none_or(|t| e < t.0) { best = Some((e, a, b)) } } }
        if let Some((_, a, b)) = best { let o = &mut out[i]; o.lo = Some(a); o.hi = Some(b); o.soft = true }
    } }
    let mut keep: Vec<Option<Beam>> = out.into_iter().map(Some).collect(); order.iter().filter_map(|k| keep[last[k]].take()).collect()
}
fn beam_box(o: &Beam) -> Rect {
    let (mw, mh) = unit(); let (u, c) = if o.ver { (mh, o.y) } else { (mw, o.x) }; let e = if o.big { 0.45 } else { 0.2 }; let t = if o.big && !o.name.starts_with('b') { 0.55 } else { 0.4 };
    let (mut lo, mut hi) = match (o.lo, o.hi) { (Some(a), Some(b)) => (a, b), _ => (c - 1.2 * u, c + 1.2 * u) }; lo += e * u; hi -= e * u;
    if o.ver { [o.x - t * mw / 2.0, lo, t * mw, hi - lo] } else { [lo, o.y - t * mh / 2.0, hi - lo, t * mh] }
}
thread_local! { static BOXES: RefCell<Option<(J, String, usize, J)>> = const { RefCell::new(None) }; static BAYS: RefCell<Option<(J, Vec<J>)>> = const { RefCell::new(None) }; }
/// 這一層每支梁的長條
pub fn boxes() -> J {
    let (b, f) = (global("beams"), gs("F")); let l = b.list();
    if let Some(v) = BOXES.with(|c| c.borrow().as_ref().filter(|c| c.0 == b && c.1 == f && c.2 == l.len()).map(|c| c.3.clone())) { return v }
    let v = obj(); for o in lines(&l) { v.set(&o.id, rect(beam_box(&o))) } BOXES.with(|c| *c.borrow_mut() = Some((b, f, l.len(), v.clone()))); v
}
fn names(m: &J) -> Vec<(String, f64)> { let mut l: Vec<(String, f64)> = m.keys().into_iter().map(|k| { let v = m.n(&k); (k, v) }).collect(); l.sort_by(|a, b| a.1.total_cmp(&b.1)); l }
/// 哪些格子有樓板：四邊至少三邊有梁
pub fn bay_list(l: &[J]) -> Vec<J> {
    let (xs, ys) = (names(&global("GX")), names(&global("GY")));
    struct B { n: String, block: String, x: String, y: String, dot: Option<(f64, f64)> }
    let l: Vec<B> = l.iter().map(|b| { let d = b.g("d"); let p = d.g("dot"); B { n: d.s("beam"), block: d.s("block"), x: d.s("x"), y: d.s("y"), dot: p.yes().then(|| (p.at(0).num(), p.at(1).num())) } }).collect();
    let has: HashSet<(&str, &str, &str)> = l.iter().filter(|b| matches!(head(&b.n).1, 'B' | 'G')).map(|b| (b.block.as_str(), b.x.as_str(), b.y.as_str())).collect();
    let mut bl: Vec<&str> = vec![]; for b in &l { if !bl.contains(&b.block.as_str()) { bl.push(&b.block) } } let mut out = vec![];
    for b in bl { for i in xs.windows(2) { for j in ys.windows(2) {
        let (xx, yy) = (format!("{}-{}", i[0].0, i[1].0), format!("{}-{}", j[0].0, j[1].0)); let on = |x: &str, y: &str| has.contains(&(b, x, y));
        let (left, right, low, high) = (on(&i[0].0, &yy), on(&i[1].0, &yy), on(&xx, &j[0].0), on(&xx, &j[1].0)); if [left, right, low, high].iter().filter(|v| **v).count() < 3 { continue }
        let (mut x0, mut x1, mut y0, mut y1) = (j[0].1, j[1].1, i[0].1, i[1].1);
        // 缺梁的那一邊：樓板只到格子裡最外側的那支梁
        let inn = |ver: bool, x0: f64, x1: f64| -> Vec<f64> { l.iter().filter(|q| q.block == b && upright(&q.n) == ver).filter_map(|q| q.dot).filter(|d| d.0 > x0 + 0.3 && d.0 < x1 - 0.3 && d.1 > y0 + 0.6 && d.1 < y1 - 0.6).map(|d| if ver { d.0 } else { d.1 }).collect() };
        let (max, min) = (|v: Vec<f64>| v.into_iter().reduce(f64::max), |v: Vec<f64>| v.into_iter().reduce(f64::min));
        if let Some(v) = (!high).then(|| max(inn(true, x0, x1))).flatten() { x1 = v } else if let Some(v) = (!low).then(|| min(inn(true, x0, x1))).flatten() { x0 = v }
        let (hi, lo) = ((!right).then(|| max(inn(false, x0, x1))).flatten(), (!left).then(|| min(inn(false, x0, x1))).flatten());
        if let Some(v) = hi { y1 = v } else if let Some(v) = lo { y0 = v }
        out.push(o! { block: b, name: format!("X{xx}/Y{yy}"), x0: x0, x1: x1, y0: y0, y1: y1 })
    } } }
    out
}
/// 這一層的樓板格子；沒有梁資料的樓層用平面圖上的範圍
pub fn bays(f: &str) -> Vec<J> {
    let t = global("BAYS").g(f);
    if t.yes() {
        let (gx, gy, yn) = (global("GX"), global("GY"), global("YN").strs()); let pos = |k: &str| yn.iter().position(|y| y == k).unwrap_or(0); let mut out = vec![];
        for l in t.str().split(';') { let c: Vec<&str> = l.split(',').collect(); let Some((a, b)) = c[1].split_once('-') else { continue }; for i in pos(c[2])..pos(c[3]) { out.push(o! { block: c[0], name: format!("X{}/Y{}-{}", c[1], yn[i], yn[i + 1]), x0: gy.n(&yn[i]), x1: gy.n(&yn[i + 1]), y0: gx.n(a), y1: gx.n(b) }) } }
        return out;
    }
    if gs("F") != f { return vec![] } let b = global("beams");
    if let Some(v) = BAYS.with(|c| c.borrow().as_ref().filter(|c| c.0 == b).map(|c| c.1.clone())) { return v }
    let v = bay_list(&b.list()); BAYS.with(|c| *c.borrow_mut() = Some((b, v.clone()))); v
}
fn axis(m: &J, v: f64, p: &str) -> String {
    let l = names(m); if l.is_empty() { return String::new() } let lead = |s: &str| s.trim_end_matches('\'').parse::<f64>().unwrap_or(0.0);
    for i in 0..l.len() {
        let gap = if i + 1 < l.len() { l[i + 1].1 - l[i].1 } else if i > 0 { l[i].1 - l[i - 1].1 } else { 0.0 }; let tol = gap * 0.16;
        if (v - l[i].1).abs() <= tol { return format!("{p}{}", l[i].0) }
        if v < l[i].1 - tol { if i == 0 { return format!("{p}{} 外側", l[0].0) } let mut q = [&l[i - 1].0, &l[i].0]; q.sort_by(|a, b| lead(a).total_cmp(&lead(b)).then(b.len().cmp(&a.len()))); return format!("{p}{}~{p}{}", q[0], q[1]) }
    }
    format!("{p}{} 外側", l[l.len() - 1].0)
}
pub fn place(x: f64, y: f64) -> String { let (a, b) = (axis(&global("GX"), y, "X"), axis(&global("GY"), x, "Y")); if a.is_empty() || b.is_empty() { String::new() } else { format!("Line {a}/Line {b}") } }
/// 標的（柱、梁、BLOCK）在圖上的範圍
pub fn target(tg: &str, f: &str) -> Option<JsValue> {
    let mut k = tg.split('|'); let (t, n) = (k.next()?, k.next()?);
    match t { "c" => global("XD").g("parts").g(f).g("cols").list().iter().find(|c| c.s("name") == n).map(|c| rect(col(c))), "b" => if gs("F") == f { boxes().g(n).some().map(|b| b.0) } else { None }, "k" => bays(f).iter().find(|b| b.s("name") == n).map(|b| rect(bay_box(b))), _ => None }
}
/// 點的位置附近有什麼：c 柱、b 梁、k BLOCK、p 只有位置；on 是最可能的那一個
pub fn near(x: f64, y: f64, f: &str, m: Option<f64>) -> J {
    let m = m.filter(|m| *m > 0.0).unwrap_or(0.35); let (mw, mh) = unit(); let bk = block_at(x); let out = obj();
    let gap = |b: &Rect| js_sys::Math::hypot((b[0] - x).max(0.0).max(x - b[0] - b[2]) / mw, (b[1] - y).max(0.0).max(y - b[1] - b[3]) / mh);
    let hit = |d: f64, b: JsValue, tg: String, t: String| o! { d: d, b: b, tg: tg, t: t }; let (mut c, mut bm): (Option<f64>, Option<f64>) = (None, None);
    for q in global("XD").g("parts").g(f).g("cols").list() { if q.s("block") != bk { continue } let b = col(&q); let d = gap(&b); if d < 4.0 && c.is_none_or(|c| d < c) { c = Some(d); let n = q.s("name"); out.set("c", hit(d, rect(b), format!("c|{n}"), format!("柱 {n}（X{}/Y{}）", q.s("gx"), q.s("gy"))).0) } }
    if gs("F") == f { let bb = boxes(); for q in global("beams").list() { let q = q.g("d"); let id = q.s("id"); let b = bb.g(&id); if !b.yes() || q.s("block") != bk { continue } let d = gap(&[0, 1, 2, 3].map(|i| b.at(i).num())); if d < 2.5 && bm.is_none_or(|c| d < c) { bm = Some(d); let (gx, gy) = (q.s("x"), q.s("y")); out.set("b", hit(d, b.0, format!("b|{id}"), format!("梁 {}{}", q.s("beam"), if gx.is_empty() || gy.is_empty() { String::new() } else { format!("（X{gx}/Y{gy}）") })).0) } } }
    for q in bays(f) { if q.s("block") == bk && x >= q.n("x0") && x <= q.n("x1") && y >= q.n("y0") && y <= q.n("y1") { let n = q.s("name"); out.set("k", hit(0.0, rect(bay_box(&q)), format!("k|{n}"), format!("BLOCK {n}")).0) } }
    out.set("p", o! { tg: "", t: place(x, y) }.0);
    out.set("on", match (c, bm) { (Some(c), b) if c < m && b.is_none_or(|b| c <= b.max(0.35)) => "c", (_, Some(b)) if b < m => "b", _ if out.has("k") => "k", _ => "p" }); out
}

fn go(f: &J, a: &JsValue) { if let Some(f) = f.0.dyn_ref::<js_sys::Function>() { if let Err(e) = f.call1(&JsValue::NULL, a) { wasm_bindgen::throw_val(e) } } }
fn opt(e: El, k: &str, v: &J) -> El { if v.none() || v.0 == JsValue::FALSE { e } else { e.a(k, &v.str()) } }
fn pressed(e: El, p: &J) -> El { e.a("aria-pressed", if p.g("on").yes() { "true" } else { "false" }) }
/// 圖塊
pub fn block_el(p: &J) -> El { block_go(p, p.g("go")) }
fn block_go(p: &J, f: J) -> El {
    let b = p.g("b"); let [x, y, w, h] = [0, 1, 2, 3].map(|i| b.at(i).num()); let e = el("button").c(&format!("hs blk {}", p.s("k"))).a("type", "button").css(&format!("left:{}%;top:{}%;width:{w}%;height:{h}%;--c:{}", x + w / 2.0, y + h / 2.0, p.s("c")));
    pressed(opt(opt(opt(e, "aria-label", &p.g("t")), "title", &p.g("t")), "data-n", &p.g("nm")), p).on_ev("click", move |e| { e.stop_propagation(); go(&f, &e) })
}
fn pin(p: &J, f: J) -> El { let e = el("button").c("pin num").a("type", "button").css(&format!("left:{}%;top:{}%;--c:{}", p.s("x"), p.s("y"), p.s("c"))); pressed(opt(opt(e, "aria-label", &p.g("t")), "title", &p.g("t")), p).t(&p.s("n")).on_ev("click", move |e| { e.stop_propagation(); go(&f, &JsValue::UNDEFINED) }) }

/// 平面圖全螢幕：平常在頁面裡只能左右滑，上下滑一律是捲頁面
pub fn full(plan: impl Fn() -> Option<web_sys::Element> + 'static, up: impl Fn() + 'static, down: impl Fn() + 'static) -> JsValue {
    let c = Rc::new(move || plan().and_then(|p| p.closest(".card").ok().flatten())); let c2 = c.clone();
    let x = btn("tool fsx", move || { down(); if let Some(c) = c() { let _ = c.class_list().remove_1("fs"); } }).k((ic("x"), "關閉")); let x2 = x.clone();
    let o = btn("tool fso", move || { if let Some(c) = c2() { let _ = c.class_list().add_1("fs"); } up(); let _ = x2.0.focus(); }).k((ic("eye"), "放大看圖")); arr([js(&o), js(&x)])
}
/// 選到之後先收起全螢幕，再帶到下面的表格
pub fn full_end() { if let Some(x) = find(".pcard.fs .fsx") { x.click() } }
/// 沒點準：抓最近的圖塊
pub fn near_hit(sh: &HtmlElement, e: &J) {
    let (cx, cy) = (e.n("clientX"), e.n("clientY")); let l = sh.query_selector_all(".hs").unwrap(); let (mut best, mut d) = (None, 30.0);
    for i in 0..l.length() { let h: HtmlElement = l.get(i).unwrap().unchecked_into(); let r = J(h.clone().into()).m("getBoundingClientRect", &[]); let q = (r.n("left") - cx).max(0.0).max(cx - r.n("right")).hypot((r.n("top") - cy).max(0.0).max(cy - r.n("bottom"))); if q < d { d = q; best = Some(h) } }
    match best { Some(b) => b.click(), None => toast("這裡沒有可以選的位置，請點有顏色的圖塊", 0) }
}

/// 讀平面圖；讀到之後畫在目前的畫面上
pub fn fetch(f: String) {
    let plans = global("plans"); if !plans.g(&f).none() { return } plans.set(&f, "");
    spawn_local(async move {
        let r = api(&["apiPlan".into(), f.as_str().into()]).await; let Ok(b) = r else { return plans.del(&f) };
        plans.set(&f, if b.yes() { format!("data:image/png;base64,{}", b.str()) } else { "none".into() }); let (v, now, bx) = (gs("V"), pf(), global("PBX"));
        if bx.yes() && now == f && ["part", "pt", "insp"].contains(&v.as_str()) { bx.m("show", &[]); }
        else if v == "home" && !global("LDG").yes() && (now == f || call("upF", &[now.into()]).str() == f) { call("homeV", &[]); }
        else if v == "fill" && gs("F") == f { call("sheet", &[]); }
    })
}
struct Frame { z: Cell<f64>, sh: El, bx: El, minus: El, plus: El, im: Cell<bool>, o: J }
/// 這一棟在圖上的左緣和寬度（%）
fn span() -> (f64, f64) { if block() == "A棟" { (51.5, 48.5) } else { (0.0, 53.0) } }
fn round(v: f64) -> f64 { (v * 1e4 + 0.5).floor() / 100.0 }
impl Frame {
    fn dim(&self) -> (J, J) { (J(js(&self.bx)), J(js(&self.sh))) }
    fn step(&self, k: f64) {
        let (b, s) = self.dim(); let (cx, cy) = ((b.n("scrollLeft") + b.n("clientWidth") / 2.0) / s.n("offsetWidth"), (b.n("scrollTop") + b.n("clientHeight") / 2.0) / s.n("offsetHeight")); self.z.set((self.z.get() + k).clamp(1.0, 6.0)); self.size();
        b.set("scrollLeft", cx * s.n("offsetWidth") - b.n("clientWidth") / 2.0); b.set("scrollTop", cy * s.n("offsetHeight") - b.n("clientHeight") / 2.0);
    }
    fn size(&self) { let z = self.z.get(); let _ = self.sh.0.style().set_property("width", &format!("{}%", z * 1e4 / span().1)); J(js(&self.minus)).set("disabled", z <= 1.0); J(js(&self.plus)).set("disabled", z >= 6.0); }
    fn pins(&self) {
        let l = self.sh.0.query_selector_all(".hs,.pin").unwrap(); for i in 0..l.length() { l.get(i).unwrap().unchecked_into::<web_sys::Element>().remove() } if !self.im.get() { return }
        let stay = self.o.g("stay").yes();
        for p in self.o.m("pins", &[]).list() { let g = p.g("go"); let f = if g.yes() { J(Closure::<dyn Fn(JsValue)>::new(move |e: JsValue| { if !stay { full_end() } go(&g, &e) }).into_js_value()) } else { J(JsValue::UNDEFINED) }; if p.g("b").yes() { block_go(&p, f.clone()).put(&self.sh.0) } if p.g("n").yes() { pin(&p, f).put(&self.sh.0) } }
    }
    fn to(&self, x: f64, y: f64) { if self.im.get() { let (b, s) = self.dim(); b.m("scrollTo", &[o! { left: x / 100.0 * s.n("offsetWidth") - b.n("clientWidth") / 2.0, top: y / 100.0 * s.n("offsetHeight") - b.n("clientHeight") / 2.0 }.0]); } }
    fn back(&self) { let c = if self.o.g("at").yes() { self.o.m("at", &[]) } else { J(JsValue::NULL) }; if c.yes() && !c.g("x").none() { return self.to(c.n("x"), c.n("y")) } let (b, s) = self.dim(); b.set("scrollLeft", span().0 / 100.0 * s.n("offsetWidth")); b.set("scrollTop", s.n("offsetHeight")); }
    fn show(self: &Rc<Self>) {
        let f = pf(); let p = global("plans").g(&f); let u = p.str();
        if u.is_empty() || u == "none" { let _ = self.sh.0.style().set_property("width", "100%"); self.sh.fill(sub(if u.is_empty() { "平面圖讀取中" } else { "這一層沒有平面圖" }).c("pad sub")); if p.none() { fetch(f) } return }
        let im = el("img").a("src", &u).a("alt", &format!("{f} 結構平面圖")).a("draggable", "false"); self.im.set(true); self.sh.fill(&im); let me = self.clone(); let tap = self.o.g("tap");
        if tap.yes() { let _ = self.sh.0.class_list().add_1("tap"); }
        self.sh.clone().on_ev("click", move |e| {
            let e = J(e.into()); if !tap.yes() { return near_hit(&me.sh.0, &e) } let r = J(js(&me.sh)).m("getBoundingClientRect", &[]); let (w, h) = (r.n("width"), r.n("height"));
            let (x, y, m) = (round((e.n("clientX") - r.n("left")) / w), round((e.n("clientY") - r.n("top")) / h), (8.0 / (w / 100.0 * unit().0)).clamp(0.35, 1.6)); full_end(); me.o.m("tap", &[x.into(), y.into(), m.into()]);
        });
        self.size(); self.pins(); let me = self.clone(); spawn_local(async move { let _ = J(js(&im)).m("decode", &[]).wait().await; me.back() })
    }
}
/// 平面圖框：pins() 給圖塊（b＝[x,y,寬,高]）或圓點（n＝號碼），tap(x,y,m) 是點空白處
pub fn frame(o: J) -> J {
    let sh = el("div").c("sheet"); let bx = el("div").c("plan").a("tabindex", "0").a("aria-label", "平面圖").k(&sh);
    let f = Rc::new(Frame { z: Cell::new(1.0), sh, bx, minus: btn("tool zm", || {}).t("縮小"), plus: btn("tool zm", || {}).t("放大"), im: Cell::new(false), o });
    let (a, b, c, d, e) = (f.clone(), f.clone(), f.clone(), f.clone(), f.clone()); let _ = f.minus.clone().on("click", move || a.step(-1.0)); let _ = f.plus.clone().on("click", move || b.step(1.0));
    let tools = J(full(move || Some(c.bx.0.clone().into()), move || if d.z.get() < 2.0 { d.step(1.0) }, move || { e.z.set(1.0); e.size(); e.back() })); let t = J(arr([js(&f.minus), js(&f.plus)])); for x in tools.list() { t.push(x.0) }
    let (a, b, c) = (f.clone(), f.clone(), f.clone()); let call0 = |g: Box<dyn Fn()>| Closure::<dyn Fn()>::wrap(g).into_js_value();
    o! { box_: js(&f.bx), tools: t.0, show: call0(Box::new(move || a.show())), pins: call0(Box::new(move || b.pins())), to: Closure::<dyn Fn(f64, f64)>::new(move |x, y| c.to(x, y)).into_js_value() }.tap_box()
}
impl J { fn tap_box(self) -> J { self.set("box", self.g("box_").0); self.del("box_"); self } }
