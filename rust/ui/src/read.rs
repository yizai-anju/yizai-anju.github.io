//! 讀白板：手機自己讀，沒把握的才問雲端
use crate::{bulk, host::*, o, pic::*, vision::*, words};
use std::collections::{BTreeMap, BTreeSet};
use wasm_bindgen::JsValue;

fn ox() -> J { global("OX") }
async fn text_of(c: JsValue) -> Result<J, JsValue> { J(oxText(c)).wait().await }
fn desc(l: &mut [f64]) { l.sort_by(|a, b| b.total_cmp(a)) }
fn good(v: &J) -> bool { v.yes() && v.n("p") >= 0.85 && v.n("g") > -3.5 }
fn number(r: &J, lap: bool) -> J { J(oxNum(r.0.clone(), global(if lap { "oxLapNx" } else { "oxNumNx" }).0, JsValue::NULL)) }

/// 右下角印的日期：最近一年多的每一天都比對，最像的才算
pub async fn day(im: &J, deg: f64) -> Result<String, JsValue> {
    let t = turn(im, deg); let (w, h) = (t.n("naturalWidth"), t.n("naturalHeight")); let now = js_sys::Date::new_0(); let mut d: Vec<(String, Vec<f64>, f64)> = (-1..400).map(|i| { let x = js_sys::Date::new_with_year_month_day(now.get_full_year(), now.get_month() as i32, now.get_date() as i32 - i); (format!("{}/{:02}/{:02}", x.get_full_year(), x.get_month() + 1, x.get_date()), vec![], 0.0) }).collect(); let mut top = (String::new(), 0.0, 0.0);
    for (k, at) in [0.92, 0.9, 0.94].into_iter().enumerate() {
        let (c, g) = canvas(round(48.0 * w * 0.5 / (h * 0.06)).min(900.0), 48.0); smooth(&g); paint(&g, &t, &[w * 0.5, h * at, w * 0.5, h * 0.06, 0.0, 0.0, c.n("width"), 48.0]); let r = text_of(c.0).await?; let n = r.n("t") as usize;
        for x in &mut d { x.1.push(same(&r, |r| board::ctc::spot(r, std::slice::from_ref(&x.0), 0, n))); let mut v = x.1.clone(); desc(&mut v); x.2 = v[0] + v.get(1).map_or(0.0, |b| b.max(-12.0) * 0.2) }
        let mut s: Vec<&(String, Vec<f64>, f64)> = d.iter().collect(); s.sort_by(|a, b| b.2.total_cmp(&a.2)); top = (s[0].0.clone(), s[0].2, s[1].2); if top.1 > -1.5 && top.1 - top.2 > 2.0 { return Ok(top.0) } if k == 0 && top.1 < -25.0 { break }
    }
    Ok(if top.1 > -6.0 && top.1 - top.2 > 1.0 { top.0 } else { String::new() })
}
struct Who { k: [String; 3], b: Vec<J>, v: Vec<f64>, s: f64 }
struct Name { b: Vec<J>, s: f64, m: f64, fl: Option<String> }
/// 哪支梁：樓層、梁編號、X、Y 印在同一列，拿這層每一支去比對
async fn name(im: &J, q: &J, bs: &[J], f: &str) -> Result<Name, JsValue> {
    let z = |s: String| s.replace(char::is_whitespace, "").replace(['~', '～'], "-"); let mut ks: Vec<Who> = vec![]; for b in bs { let d = b.g("d"); let k = [d.s("beam"), z(d.s("x")), z(d.s("y"))]; match ks.iter_mut().find(|g| g.k == k) { Some(g) => g.b.push(b.clone()), None => ks.push(Who { k, b: vec![b.clone()], v: vec![], s: -99.0 }) } } if ks.is_empty() { return Ok(Name { b: vec![], s: -99.0, m: 0.0, fl: None }) }
    let mut ys = vec![0.28, 0.31, 0.295, 0.265, 0.325, 0.34]; let y0 = ox().n("y"); if y0 != 0.0 && !y0.is_nan() { ys.retain(|y| *y != y0); ys.insert(0, y0) } let mut rs: Vec<(J, f64)> = vec![]; let mut top: Vec<usize> = vec![];
    // 上下錯開幾條各讀一次：最像的一條，加上第二像的一半，兩條都說是它才算穩
    let rank = |ks: &mut Vec<Who>| { for g in ks.iter_mut() { let mut v = g.v.clone(); desc(&mut v); g.s = v[0] + v.get(1).copied().unwrap_or(v[0]).max(-12.0) * 0.5 } let mut t: Vec<usize> = (0..ks.len()).collect(); t.sort_by(|a, b| ks[*b].s.total_cmp(&ks[*a].s)); t }; let gap = |ks: &[Who], t: &[usize]| t.get(1).map_or(9.0, |b| ks[t[0]].s - ks[*b].s);
    for p in ys.chunks(2) {
        let run: Vec<J> = p.iter().map(|y| J(oxText(warp(im.0.clone(), q.0.clone(), 0.05, *y, 0.75, y + 0.05, 912.0, Some(48.0))))).collect();
        for (r, y) in run.into_iter().zip(p) { let r = r.wait().await?; let n = r.n("t") as usize; same(&r, |x| for g in &mut ks { let mut v = board::ctc::spot(x, &g.k, 0, n); let q = g.k[2].replace('\'', ""); if q != g.k[2] { v = v.max(board::ctc::spot(x, &[g.k[0].clone(), g.k[1].clone(), q], 0, n) - 0.5) } g.v.push(v) }); rs.push((r, *y)) }
        top = rank(&mut ks); let (s, m) = (ks[top[0]].s, gap(&ks, &top)); if s > -1.5 && m > 4.0 || s > -8.0 && m > 7.0 { break }
    }
    // 白板的位置和設計寫法不同時，用編號＋X 或只用編號
    if ks[top[0]].s < -3.0 { for (i, (r, _)) in rs.iter().enumerate() { let n = r.n("t") as usize; same(r, |x| for g in &mut ks { g.v[i] = g.v[i].max(board::ctc::spot(x, &g.k[..2], 0, n) - 5.0).max(board::ctc::spot(x, &g.k[..1], 0, n) - 8.0) }) } top = rank(&mut ks) }
    let a = &ks[top[0]]; let mx = a.v.iter().copied().fold(f64::NEG_INFINITY, f64::max); let (r, y) = &rs[a.v.iter().position(|v| *v == mx).unwrap_or(0)]; let mut out = Name { b: a.b.clone(), s: a.s, m: gap(&ks, &top), fl: None }; if a.s > -5.0 { ox().set("y", *y) }
    // 樓層：只有很確定是別的樓層才擋
    let fl: Vec<String> = floors().into_iter().filter(|x| !f.ends_with(x.as_str())).collect(); let e = round(r.n("t") * 0.42) as usize; let is = |x: &str| same(r, |r| board::ctc::spot(r, &[format!("{x}L")], 0, e)); let me = is(f);
    if me < -1.5 { let mut h: Vec<(String, f64)> = fl.into_iter().map(|x| { let s = is(&x); (x, s) }).collect(); h.sort_by(|x, y| y.1.total_cmp(&x.1).then(y.0.len().cmp(&x.0.len()))); if let Some(h) = h.into_iter().next() { if h.1 - me > if h.1 > -1.0 { 2.5 } else { 4.5 } && h.1 > -3.0 { out.fl = Some(h.0) } } }
    Ok(out)
}
fn flip(q: &J) -> JsValue { arr([2, 3, 0, 1].map(|i| q.at(i).0)) }
fn upside(u: &J, im: &J, q: &JsValue) { let p = u.g("q"); p.set("q", q.clone()); p.set("sure", 1); u.set("auto", true); if !u.g("man").yes() { let r = (p.n("rot") + 180.0) % 360.0; p.set("rot", r); u.set("rot", r); u.set("th", thumb(im, r, None)) } }
fn paper(u: &J) -> Option<J> { u.g("q").some().filter(|q| q.n("fit") > 0.6).map(|q| q.g("q")).filter(J::yes) }
fn clear(u: &J) -> bool { u.g("auto").yes() && u.g("q").n("sure") > 0.55 }

/// 一張梁的照片：傳回和雲端判讀一樣的格式；sure＝編號和手寫都有把握
async fn on_device(u: &J, bs: &[J], f: &str) -> Result<Option<J>, JsValue> {
    let im = look(u).await?; let Some(mut q) = paper(u) else { return Ok(None) }; let mut nm = name(&im, &q, bs, f).await?;
    if nm.s < -16.0 && nm.fl.is_none() && !clear(u) { let q2 = J(flip(&q)); let n2 = name(&im, &q2, bs, f).await?; if n2.s > nm.s + 4.0 && n2.s > -14.0 { nm = n2; upside(u, &im, &q2.0); q = q2 } }
    let act = obj(); let r = o! { ids: arr::<JsValue>([]), name: "", floor: nm.fl.clone().unwrap_or(f.into()), why: "", act: act.0.clone(), ox: 1 }; let k = J(handRow(im.0.clone(), q.0.clone())); let (kl, kd) = (k.g("lap"), k.g("ldh"));
    let read = |h: &J| h.yes().then(|| J(oxHand(h.g("rgb").0))); let (rl, rd) = (read(&kl), read(&kd)); let dy = day(&im, rot(u)).await?; if !dy.is_empty() { r.set("day", dy) }
    let get = |r: Option<J>, lap: bool| async move { Ok::<J, JsValue>(match r { Some(p) => number(&p.wait().await?, lap), None => J(JsValue::NULL) }) }; let (a, l) = (get(rl, true).await?, get(rd, false).await?);
    let mut idok = nm.s > -14.0 && nm.m > 2.5;
    if let Some(fl) = &nm.fl { r.set("other", true); r.set("why", format!("白板是 {fl}L，請切換樓層再匯入")); idok = true } else if idok { let n = nm.b.len(); let nm = nm.b[0].g("d").s("beam"); r.set("name", nm.as_str()); r.set("ok", n == 1); if n != 1 { r.set("why", format!("{f}L 有 {n} 支 {nm}，白板沒寫是哪一支")) } } if idok && nm.fl.is_none() { r.set("ids", arr(nm.b.iter().map(|b| b.g("d").g("id").0))) }
    let la = if kl.yes() { good(&a) } else { k.g("lap0").yes() }; let lb = if kd.yes() { good(&l) } else { k.g("ldh0").yes() }; let two = |s: String| { let p: Vec<String> = s.split('/').map(String::from).collect(); arr(p) };
    if a.yes() { let mut v = vec![two(a.s("v"))]; if !la && a.g("alt").yes() { v.push(two(a.s("alt"))) } let v = J(arr(v)); act.set("lapT", v.at(0).at(0).0); act.set("lapB", v.at(0).at(1).0); act.set("_lap", v.0) } else if k.g("lap0").yes() { act.set("_lap0", true) }
    if l.yes() { let mut v = vec![l.s("v")]; if !lb && l.g("alt").yes() { v.push(l.s("alt")) } act.set("_ldh", arr(v)); act.set("ldh", l.g("v").0) } else if k.g("ldh0").yes() { act.set("_ldh0", true) }
    r.set("idok", idok); r.set("lapok", la); r.set("ldhok", lb); r.set("sure", idok && (nm.fl.is_some() || la && lb)); r.set("crop", crops(&im, &q)); r.set("dbg", arr([nm.s.into(), nm.m.into(), a.0, l.0])); Ok(Some(r))
}
/// 編號、手寫哪一個沒把握就用雲端補，兩邊一起投票
pub fn mix(a: Option<J>, c: J) -> J {
    let Some(a) = a else { return c }; if c.g("fail").yes() { if !a.g("idok").yes() && a.g("ids").n("length") == 0.0 { a.set("why", "白板上的梁編號讀不出來") } return a } let r = c.copy(); let (x, y) = (a.g("act"), c.g("act")); let z = y.copy();
    if a.g("idok").yes() { for k in ["ids", "name", "floor", "ok", "why", "other"] { r.set(k, a.g(k).0) } r.set("slab", false) }
    let join = |k: &str| { let more = if y.g(k).n("length") > 0.0 { y.g(k).list() } else { x.g(k).list().split_off(1) }; arr(std::iter::once(x.g(k).at(0)).chain(more).map(|v| v.0)) };
    if a.g("lapok").yes() { for k in ["_lap", "lapT", "lapB", "_lap0"] { z.set(k, x.g(k).0) } } else if x.g("_lap").yes() { z.set("_lap", join("_lap")) } if !z.g("lapT").yes() && z.g("_lap").yes() { let f = z.g("_lap").at(0); z.set("lapT", f.at(0).0); z.set("lapB", f.at(1).0) }
    if a.g("ldhok").yes() { for k in ["_ldh", "ldh", "_ldh0"] { z.set(k, x.g(k).0) } if !x.g("_ldh").yes() { z.del("ldh"); z.del("_ldh") } } else if x.g("_ldh").yes() { z.set("_ldh", join("_ldh")) } if !z.g("ldh").yes() && z.g("_ldh").yes() { z.set("ldh", z.g("_ldh").at(0).0) }
    r.set("act", z.0); for k in ["day", "crop"] { r.set(k, if a.g(k).yes() { a.g(k).0 } else { c.g(k).0 }) } r
}
pub async fn one(u: J, bs: J, f: String) -> Result<J, JsValue> { let l = bs.list(); let a = match attempt("oxReady", &[])?.wait().await { Ok(y) if y.yes() => on_device(&u, &l, &f).await.unwrap_or(None), _ => None }; if let Some(a) = &a { if a.g("sure").yes() { return Ok(a.clone()) } } Ok(mix(a, cloud(&u, &l, &f).await)) }

/// 看一張照片：找白板的四個角，算出要轉幾度才是正的（只做一次；人工轉過就照人工的）
pub async fn look(u: &J) -> Result<J, JsValue> {
    let im = load(u.g("f")).await?; let man = u.g("man").yes();
    if u.g("q").0.is_undefined() { let q = J(paperQuad(im.0.clone())); u.set("q", q.0.clone()); u.set("tall", im.n("naturalHeight") > im.n("naturalWidth")); let auto = q.yes() && q.n("fit") > 0.7 && q.n("sure") > 0.3; u.set("auto", auto); if !man { u.set("rot", if auto { q.n("rot") } else { 0.0 }) } }
    if !u.g("th").yes() { u.set("th", thumb(&im, rot(u), None)) } Ok(im)
}
/// 白板拍得太小、看不出方向的直式照片，跟著同組已判斷出來的方向轉
pub fn align(a: &[J]) { let yes = |u: &J, k: &str| u.g(k).yes(); if let Some(s) = a.iter().find(|u| yes(u, "auto") && yes(u, "tall") && rot(u) % 180.0 != 0.0) { for u in a { if !yes(u, "auto") && !yes(u, "man") && yes(u, "tall") && u.n("rot") != s.n("rot") { u.set("rot", s.g("rot").0); u.set("th", JsValue::NULL) } } } }
fn seen(r: &J) -> bool { r.g("ids").n("length") > 0.0 || r.g("other").yes() || r.g("slab").yes() }
pub fn crops(im: &J, q: &J) -> JsValue { (o! { h: flat(im, q, [0.0, 0.24, 0.75, 0.4], 1100.0, 0.78), s: flat(im, q, [0.47, 0.45, 0.98, 0.71], 1100.0, 0.78), f: flat(im, q, [0.48, 0.24, 1.0, 0.97], 1200.0, 0.78) }).0 }
/// 送去辨識的圖：左上（樓層、梁編號）＋右半邊（實際）＋照片底部一條（日期）＋單獨放大的手寫搭接、Ldh
pub fn sheet(im: &J, q: Option<&J>, deg: f64) -> J {
    let (w, h) = (im.n("naturalWidth"), im.n("naturalHeight")); let Some(q) = q else { let t = turn(im, deg); let s = (2200.0 / w.max(h)).min(3.0); let (c, g) = canvas(round(t.n("naturalWidth") * s), round(t.n("naturalHeight") * s)); smooth(&g); paint(&g, &t, &[0.0, 0.0, c.n("width"), c.n("height")]); return o! { b64: b64(&jpg(&c, 0.88)) } };
    let cut = |b: [f64; 4], w: f64| J(warp(im.0.clone(), q.0.clone(), b[0], b[1], b[2], b[3], w, None)); let (l, t) = (cut([0.0, 0.06, 0.56, 0.46], 1700.0), cut([0.48, 0.24, 1.0, 0.97], 1900.0)); let k = J(handRow(im.0.clone(), q.0.clone())); let (lap, ldh) = (k.g("lap"), k.g("ldh")); let sh = round(h * 0.14 * 1900.0 / w); let (lh, th) = (l.n("height"), t.n("height")); let mut y = lh + 150.0 + th + sh;
    let mut rows: Vec<(&str, Vec<J>)> = vec![]; if lap.yes() { rows.push(("=== INK ===", vec![lap.g("bin")])); rows.push(("=== PEN ===", vec![lap.g("gray")])) } if ldh.yes() { rows.push(("=== LDH ===", vec![ldh.g("bin"), ldh.g("gray")])) }
    let (c, g) = canvas(1900.0, y + rows.iter().fold(40.0, |s, r| s + 130.0 + r.1.len() as f64 * 210.0)); g.set("fillStyle", "#fff"); g.m("fillRect", &[n(0.0), n(0.0), n(c.n("width")), n(c.n("height"))]); smooth(&g); paint(&g, &l, &[0.0, 0.0]); g.set("fillStyle", "#000"); g.set("font", "bold 80px Arial"); let say = |t: &str, y: f64| { g.m("fillText", &[t.into(), n(100.0), n(y)]); }; say("=== RIGHT ===", lh + 105.0); paint(&g, &t, &[0.0, lh + 150.0]); paint(&g, im, &[0.0, h * 0.86, w, h * 0.14, 0.0, lh + 150.0 + th, 1900.0, sh]);
    for (t, l) in rows { say(t, y + 90.0); y += 130.0; for p in l { let (pw, ph) = (p.n("width"), p.n("height")); let s = (170.0 / ph).min(1500.0 / pw); paint(&g, &p, &[140.0, y + 10.0, pw * s, ph * s]); y += 210.0 } }
    o! { b64: b64(&jpg(&c, 0.88)), lap: lap.yes(), ldh: ldh.yes(), lap0: k.g("lap0").0, ldh0: k.g("ldh0").0, crop: crops(im, q) }
}
pub async fn ocr(b: String) -> Result<J, JsValue> { let mut n = 0.0; loop { match api(&["apiOcr".into(), b.as_str().into()]).await { Ok(t) => return Ok(t), Err(e) => { if n >= 3.0 || msg(e.clone()).contains("還沒更新") { return Err(e) } } } sleep(2500.0 * (n + 1.0) + js_sys::Math::random() * 1500.0).await; n += 1.0 } }
async fn ask(p: &J, bs: &[J], f: &str) -> Result<J, JsValue> { let t = attempt("ocr", &[p.g("b64").0, 0.into()])?.wait().await?.str(); let r = words::board(&t, bs, f); r.set("act", words::actual(&t).0); Ok(r) }
async fn cloud(u: &J, bs: &[J], f: &str) -> J {
    let run = async { let im = look(u).await?; let q = paper(u); let mut p = sheet(&im, q.as_ref(), rot(u)); let mut r = ask(&p, bs, f).await?; let keep = |z: &J, r: &J| if !z.g("day").yes() { z.set("day", r.g("day").0) };
        if let Some(q) = &q {
            if !seen(&r) && !clear(u) { let q2 = J(flip(q)); let p2 = sheet(&im, Some(&q2), rot(u)); let z = ask(&p2, bs, f).await?; if seen(&z) { keep(&z, &r); r = z; p = p2; upside(u, &im, &q2.0) } }
            if !seen(&r) { let z = ask(&sheet(&im, None, rot(u)), bs, f).await?; keep(&z, &r); if seen(&z) { z.set("act", r.g("act").0); r = z } }
        }
        r.set("crop", p.g("crop").0); let a = r.g("act"); if q.is_some() { if p.g("ldh0").yes() { a.del("ldh"); a.del("_ldh"); a.set("_ldh0", true) } if p.g("lap0").yes() && !a.g("_lap").yes() { a.set("_lap0", true) } } Ok::<J, JsValue>(r) };
    run.await.unwrap_or_else(|e| o! { ids: arr::<JsValue>([]), why: format!("判讀失敗：{}", msg(e)), fail: true, act: obj().0 })
}

/// 柱、版、模板、支撐：從自檢板切出編號和量測值
pub fn cells(im: &J, q: &J, k: &str) -> J { let c = global("CELL").g(k); let o = obj(); for f in c.keys() { if f == "pen" || f == "line" { continue } let b = c.g(&f); o.set(&f, wide(im, q, &b)) } o }
pub fn wide(im: &J, q: &J, b: &J) -> JsValue { let b = [0, 1, 2, 3].map(|i| b.at(i).num()); warp(im.0.clone(), q.0.clone(), b[0], b[1], b[2], b[3], round(130.0 * (b[2] - b[0]) / (b[3] - b[1]) * 1.41), Some(130.0)) }
fn fit(c: &J) -> JsValue { let (w, h) = (c.n("width"), c.n("height")); let (o, g) = canvas(round(w * 48.0 / h), 48.0); smooth(&g); paint(&g, c, &[0.0, 0.0, o.n("width"), 48.0]); o.0 }
/// 一組幾張照片一起比對位置，量測值取大家都同意的。讀得出來才傳回 true
pub async fn group(s: &J, g: &J, l: &[J]) -> Result<bool, JsValue> {
    let k = g.s("k"); let us: Vec<J> = l.iter().filter(|u| u.g("cel").yes() && u.s("k") == k).cloned().collect(); if us.is_empty() { if k.is_empty() || !l.iter().any(|u| u.n("st") == 2.0) { return Ok(false) } if !g.g("pos").yes() { g.set("why", "照片裡沒有認出自檢板，請選位置") } days(g, l); g.set("ox", 1); return Ok(true) }
    let pos: Vec<bulk::Pos> = bulk::spots(s).into_iter().filter(|p| p.k == k).collect(); if pos.is_empty() { return Ok(false) } let run: Vec<J> = us.iter().map(|u| J(oxHand(u.g("cel").g("id").0))).collect(); let mut r = vec![]; for p in run { r.push(p.wait().await?) }
    struct T { p: usize, c: String, s: Vec<f64>, sum: f64 } let mut t: Vec<T> = pos.iter().enumerate().map(|(p, x)| T { p, c: words::code(&x.k, &x.name), s: vec![], sum: 0.0 }).collect(); for r in &r { same(r, |r| for t in &mut t { let v = board::ctc::like(r, &t.c).max(-14.0); t.s.push(v); t.sum += v }) } t.sort_by(|a, b| b.sum.total_cmp(&a.sum)); let a = &t[0]; let b = t.iter().find(|x| x.c != a.c);
    // 有兩張各自很確定、卻是不同位置：混到別組的照片
    let top: Vec<&T> = (0..r.len()).filter_map(|i| { let mut x: Vec<&T> = t.iter().collect(); x.sort_by(|x, y| y.s[i].total_cmp(&x.s[i])); let y = x.iter().find(|t| t.c != x[0].c); (x[0].s[i] > -2.0 && y.is_none_or(|y| x[0].s[i] - y.s[i] > 4.0)).then_some(x[0]) }).collect(); let two = top.iter().find(|t| t.c != top[0].c);
    let mx = a.s.iter().copied().fold(f64::NEG_INFINITY, f64::max); let ok = two.is_none() && t.iter().filter(|t| t.c == a.c).count() == 1 && mx > -3.5 && b.is_none_or(|b| a.sum - b.sum > 3.0); if !ok && two.is_none() { return Ok(false) }
    let mut out: Vec<(String, String, bool)> = vec![];
    for f in bulk::measured(&k) {
        let key = f.at(0).str(); let std = f.at(4).num(); let (mut c, mut w): (BTreeMap<u32, f64>, BTreeSet<u32>) = Default::default();
        for u in &us { let cel = u.g("cel").g(&key); let q = u.g("ink").g(&key); if !cel.yes() || !q.yes() || !(q.n("n") > 0.0035) { continue } if key == "tq" { let r = text_of(fit(&cel)).await?; for v in words::nums(&[oxRead(r.0)], &f) { *c.entry(v).or_default() += 1.0 } continue }
            let z = number(&J(oxHand(cel.0)).wait().await?, false); if !z.yes() || z.n("g") < -6.0 { continue } let v = z.n("v"); if std != 0.0 && (v < std * 0.35 || v > std * 5.0) { continue } *c.entry(v as u32).or_default() += if good(&z) { 2.0 } else { 1.0 } * z.n("p"); if good(&z) { w.insert(v as u32); } }
        let mut l: Vec<(u32, f64)> = c.into_iter().collect(); l.sort_by(|x, y| y.1.total_cmp(&x.1)); if let Some(x) = l.first() { out.push((key.clone(), x.0.to_string(), key != "tq" && !w.contains(&x.0) || l.len() > 1 && x.1 < l[1].1 * 3.0)) }
    }
    g.set("ox", 1); if let Some(t2) = two { g.set("note", mixed(&[&pos[top[0].p].name, &pos[t2.p].name])) } if !g.g("pick").yes() { g.set("pos", pos[a.p].id()); g.set("sure", two.is_none()) }
    for (k, v, q) in out { if g.g("ty").g(&k).yes() { continue } value(g, &k, &v, q) } days(g, l); Ok(true)
}
pub fn mixed(l: &[&str]) -> String { format!("這幾張照片讀到不同位置：{}。請看照片確認，也檢查有沒有混到別組的照片", l.join("、")) }
pub fn value(g: &J, k: &str, v: &str, ask: bool) { g.g("val").set(k, v); if !g.g("read").yes() { g.set("read", obj().0) } g.g("read").set(k, v); g.g("vq").set(k, ask) }
fn days(g: &J, l: &[J]) { for u in l { let d = u.s("dyo"); if !d.is_empty() { u.set("dy", d.replace('/', "-")) } } stamp(l); if !g.g("day").yes() { g.set("day", l.iter().map(|u| u.s("dy")).find(|d| !d.is_empty()).unwrap_or_default()) } }
pub fn stamp(l: &[J]) { let y = l.iter().any(|x| x.g("dy").yes()); for u in l { u.set("stamp", y) } }
