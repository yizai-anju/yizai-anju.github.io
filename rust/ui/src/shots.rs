//! 照片表的梁：三張一組對應到梁、核對數字、上傳
use crate::{beam::by_id, beamrule, bulk::{self, gone, hole, say, spin, Sending}, compare::{self as cmp, *}, dom::*, host::*, o, pic, read, word, words};
use std::rc::Rc;
use wasm_bindgen::{closure::Closure, JsCast, JsValue};
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlElement;

const NULL: JsValue = JsValue::NULL;
pub const SLOT: [&str; 3] = ["主筋", "搭接與長度", "箍筋"];
fn r() -> J { global("R") }
fn ups() -> J { global("ups") }
fn all() -> Vec<J> { ups().list() }
fn none() -> JsValue { arr::<JsValue>([]) }
fn html(k: &str) -> Option<HtmlElement> { r().g(k).0.dyn_into().ok() }
fn show(k: &str, on: bool) { if let Some(e) = html(k) { e.set_hidden(!on) } }
pub fn live_of(d: &J, a: &J) -> Vec<String> { beamrule::live(d, a).iter().map(beamrule::Off::say).collect() }
fn mine() -> Vec<J> { let b = block(); global("beams").list().into_iter().filter(|x| x.g("d").s("block") == b).collect() }
/// 目前畫面上的組別（移除的不算）
pub fn groups() -> Vec<J> { let mut l: Vec<J> = vec![]; for u in all() { if u.g("off").yes() { continue } let g = u.g("g"); if g.yes() && !l.contains(&g) { l.push(g) } } l }
fn every(g: &J) -> Vec<J> { all().into_iter().filter(|u| u.g("g") == *g).collect() }
fn inside(g: &J) -> Vec<J> { every(g).into_iter().filter(|u| !u.g("off").yes()).collect() }
fn emptied() -> Vec<J> { let live = groups(); let mut l: Vec<J> = vec![]; for u in all() { let g = u.g("g"); if g.yes() && !l.contains(&g) && !live.contains(&g) { l.push(g) } } l }
fn forget(u: &J) { let l = ups(); if let Some(i) = l.list().iter().position(|x| x == u) { l.m("splice", &[(i as u32).into(), 1.into()]); } }
fn scrap(l: &[J]) { for u in l { if u.g("off").yes() && u.g("src").yes() { global("RMV").set(&u.s("src"), 1) } let _ = web_sys::Url::revoke_object_url(&u.s("url")); forget(u) } }
fn no(g: &J) -> f64 { g.n("no") }
fn url_of(f: &JsValue) -> String { web_sys::Url::create_object_url_with_blob(f.unchecked_ref()).unwrap_or_default() }

/// 檔名裡的梁編號和第幾張
fn file_id(n: &str) -> Option<(String, String)> { words::group(&n.to_uppercase(), r"([A-Z]?\d{0,2}F-[A-Z]-\d{3})(?:[_\- ]?([123])(?!\d))?").map(|m| (m[1].clone(), m[2].clone())) }
fn add(f: JsValue, src: JsValue) { let m = file_id(&J(f.clone()).s("name")).filter(|m| by_id(&m.0).yes()); let slot = m.as_ref().and_then(|m| m.1.parse::<u32>().ok()).map_or(String::new(), |n| (n - 1).to_string()); ups().push(o! { url: url_of(&f), f: f, src: src, id: m.map_or(String::new(), |m| m.0), slot: slot }.0) }
fn from_cloud() {
    let (f, note, bt) = (gs("F"), r().g("note"), r().g("cl")); let got = Rc::new(std::cell::Cell::new((0u32, 0u32)));
    spawn_local(async move {
        let (f1, g1, b1) = (f.clone(), got.clone(), bt.clone()); let res = busy(&bt.0, "讀取資料夾…", async move {
            let r = api(&["apiInbox".into()]).await?; let mut other = 0; let l: Vec<J> = r.g("files").list().into_iter().filter(|x| { let id = x.s("id"); if global("RMV").g(&id).yes() || all().iter().any(|u| u.s("src") == id) { return false } if file_id(&x.s("name")).is_some_and(|m| m.0.split('-').next() != Some(&f1)) { other += 1; return false } true }).collect(); let n = l.len().min(300);
            for (i, x) in l.iter().take(300).enumerate() { if gs("F") != f1 { continue } say(&b1, &format!("讀取 {} / {n}", i + 1)); let file = bulk::fetch(x).await?; let ok = bulk::viewable(&file).await; let (a, b) = g1.get(); if !ok { g1.set((a, b + 1)) } else if gs("F") == f1 { add(file.0, x.g("id").0); g1.set((a + 1, b)) } }
            if gs("F") != f1 { return Ok(NULL) } let (a, bad) = g1.get(); let mut t = vec![if a > 0 { format!("已帶入 {a} 張。") } else { format!("「待匯入照片」裡沒有可以帶入的 {f1}L 照片。") }]; if l.len() > 300 { t.push(format!("還有 {} 張，這批上傳後再按一次。", l.len() - 300)) } if other > 0 { t.push(format!("{other} 張檔名是其他樓層，請切換樓層再匯入。")) } if bad > 0 { t.push(format!("{bad} 張這台裝置打不開（可能是 iPhone 的 HEIC），請改存 JPG。")) } if let Ok(e) = note.0.dyn_into::<HtmlElement>() { El(e).fill(t) } Ok(NULL)
        }).await;
        if let Err(e) = res { toast(&format!("匯入失敗：{}", msg(e)), 1) } if gs("V") == "photo" && gs("F") == f && r().g("up").yes() { if got.get().0 > 0 { judge("") } else { draw() } }
    })
}

/* 判讀：檔名順序每三張一組，第 3 張決定是哪支梁，1、2 張跟著它。
   例外：張數不是 3 的倍數，或使用者按「逐張重讀」，才每張都讀 */
fn shot_no(u: &J) -> f64 { let n = u.s("sn"); let n = if n.is_empty() { u.g("f").s("name") } else { n }; words::group(&n, r"^(.*?)(\.[^.]*)?$").and_then(|m| words::group(&m[1], r"(\d+)\D*$")).map_or(f64::NAN, |m| { let d = &m[1]; d[d.len().saturating_sub(9)..].parse().unwrap_or(f64::NAN) }) }
fn most(l: &[Vec<J>], f: impl Fn(&[J]) -> bool) -> bool { l.iter().filter(|t| f(t)).count() * 2 > l.len() }
fn rd(ids: JsValue, ok: bool, name: JsValue) -> J { o! { ids: ids, ok: ok, name: name, act: obj().0 } }
struct Run { f: String, bs: J, k: std::cell::Cell<usize>, n: std::cell::Cell<usize>, note: std::cell::RefCell<String> }
impl Run {
    fn here(&self) -> bool { gs("F") == self.f }
    fn tick(&self) { let Some(p) = html("prog") else { return }; if !self.here() { return } p.set_hidden(false); let (k, n, note) = (self.k.get(), self.n.get(), self.note.borrow().clone()); let pct = if n > 0 { k as f64 / n as f64 * 100.0 } else { 0.0 }; El(p).fill((txt("div", &format!("{}{k} / {n} 張{}", if note == "轉正照片" { "處理中 " } else { "判讀中 " }, if note.is_empty() { String::new() } else { format!("　{note}") })).c("num"), el("div").c("prog").k(el("i").css(&format!("width:{}%", J(pct.into()).str()))))) }
    async fn read(self: &Rc<Self>, a: Vec<J>) -> Result<(), JsValue> {
        let a: Vec<J> = a.into_iter().filter(|u| !u.g("rd").yes()).collect(); self.n.set(self.n.get() + a.len()); self.tick(); let me = self.clone();
        pool(a, 3, move |u| { let me = me.clone(); async move { if !me.here() { return Ok(()) } let id = u.s("id"); let r = attempt("readOne", &[u.0.clone(), me.bs.0.clone(), me.f.as_str().into()])?.wait().await?; if !id.is_empty() { r.set("ids", arr([id.as_str()])); r.set("ok", true); r.set("why", ""); r.set("name", by_id(&id).g("d").s("beam")) } u.set("rd", r.0); u.set("full", true); me.k.set(me.k.get() + 1); me.tick(); Ok(()) } }).await
    }
}
/// all：空的照平常分組、3 重新三張一組、all 每張都讀
pub fn judge(mode: &'static str) { spawn_local(async move { if let Err(e) = judge_run(mode).await { wasm_bindgen::throw_val(e) } }) }
async fn judge_run(mode: &'static str) -> Result<(), JsValue> {
    if global("JB").yes() { return Ok(()) } let run = Rc::new(Run { f: gs("F"), bs: global("beams"), k: 0.into(), n: 0.into(), note: Default::default() }); if all().iter().all(|u| u.g("g").yes()) { draw(); return Ok(()) } set("JB", true); if !all().iter().any(|u| u.g("g").yes()) { set("gno", 0) }
    let nat = global("NAT"); let nm = |u: &J| { let n = u.s("sn"); if n.is_empty() { u.g("f").s("name") } else { n } }; let cmp_ = move |a: &J, b: &J| nat.m("compare", &[nm(a).into(), nm(b).into()]).num(); let mut l = all(); l.sort_by(|a, b| cmp_(a, b).total_cmp(&0.0)); for (i, u) in l.iter().enumerate() { ups().set(&i.to_string(), u.0.clone()) }
    let res = sort_out(&run, mode, l).await; set("JB", false); if !res? || !run.here() { return Ok(()) } show("prog", false); if gs("V") != "photo" { return Ok(()) } draw(); if all().iter().any(|u| !u.g("g").yes()) { judge(""); return Ok(()) }
    let p = problems(true).len(); toast(&format!("讀完 {} 組{}", groups().len(), if p > 0 { format!("，還有 {p} 處要處理，按最下面的按鈕會帶你過去") } else { "，都完成了，可以產生".into() }), u8::from(p > 0)); Ok(())
}
async fn sort_out(run: &Rc<Run>, mode: &str, l: Vec<J>) -> Result<bool, JsValue> {
    let (named, plain): (Vec<J>, Vec<J>) = l.into_iter().filter(|u| !u.g("g").yes()).partition(|u| u.g("id").yes()); draw();
    for u in &named { let s = u.s("slot"); if s == "0" || s == "1" { let id = u.s("id"); u.set("rd", rd(arr([id.as_str()]), true, by_id(&id).g("d").g("beam").0).0) } }
    let full = mode == "all" || mode != "3" && plain.len() % 3 != 0; let mut t: Vec<Vec<J>> = vec![]; let mut rest = vec![]; if full { *run.note.borrow_mut() = if mode.is_empty() { "張數不是 3 的倍數，每張都讀，找出缺哪一張" } else { "逐張重讀，重新分組" }.into() } else { t = plain.chunks(3).map(<[J]>::to_vec).collect(); if t.last().is_some_and(|t| t.len() < 3) { rest = t.pop().unwrap() } }
    run.read(named.into_iter().chain(rest.clone()).chain(if full { plain.clone() } else { t.iter().map(|t| t[2].clone()).collect() }).collect()).await?; let bk = if run.here() { main_block() } else { String::new() }; if run.here() { for u in &plain { narrow(&u.g("rd"), &bk) } }
    if !t.is_empty() && run.here() {
        let taken: Vec<String> = groups().iter().map(|g| g.s("id")).filter(|i| !i.is_empty()).collect();
        // 第 3 張讀不到梁編號，才看同組的第 2 張；只拿編號，搭接、Ldh 仍以第 3 張為準
        let ids = |r: &J| r.g("ids").n("length") > 0.0; let known = |r: &J| ids(r) || r.g("other").yes() || r.g("slab").yes(); let bl: Vec<Vec<J>> = t.iter().filter(|t| !known(&t[2].g("rd"))).cloned().collect(); if !bl.is_empty() { *run.note.borrow_mut() = format!("有 {} 組第 3 張讀不到編號", bl.len()); run.read(bl.iter().map(|t| t[1].clone()).collect()).await?; for t in &bl { narrow(&t[1].g("rd"), &bk) } }
        let step = |t: &[J]| shot_no(&t[2]) - shot_no(&t[0]) == 2.0; let (st, lp) = (most(&t, step), most(&t, |t| t[2].g("rd").g("act").g("lapT").yes())); let mut cnt: std::collections::HashMap<String, usize> = Default::default(); for t in &t { let r = t[2].g("rd"); if r.g("ok").yes() { *cnt.entry(r.g("ids").at(0).str()).or_default() += 1 } }
        for t in &t {
            if !run.here() { return Ok(false) } let r = t[2].g("rd"); let second = t[1].g("rd"); let borrow = !known(&r) && second.yes() && ids(&second); let q = if borrow { second } else { r.clone() }; let mut odd = "";
            // 只提醒，不重分：第 3 張沒寫搭接、前面卻有寫，或檔名編號中間跳號
            if lp && r.g("act").g("_lap0").yes() { for u in &t[..2] { if odd.is_empty() { if let Ok(im) = read::look(u).await { let q = u.g("q"); if q.yes() && q.n("fit") > 0.6 && attempt("handRow", &[im.0, q.g("q").0]).is_ok_and(|h| h.g("lap").yes()) { odd = "第 3 張沒寫搭接，前面的卻有寫，順序可能不對" } } } } } if odd.is_empty() && st && !step(t) { odd = "檔名編號中間跳號，可能漏了照片" }
            let ok = q.g("ok").yes(); let ids = q.g("ids").0; let id = if ok { q.g("ids").at(0).str() } else { String::new() }; let why = q.s("why"); let grd = o! { ids: ids.clone(), why: if why.is_empty() { odd } else { &why }, only: if borrow && ok { "第 3 張讀不到梁編號，用同組第 2 張的".into() } else { q.g("only").0 }, other: q.g("other").0, slab: q.g("slab").0 };
            let clash = !id.is_empty() && (taken.contains(&id) || cnt.get(&id).is_some_and(|n| *n > 1) && groups().iter().any(|x| x.s("id") == id)); let g = o! { no: bulk::next_id("gno"), sig: "", id: if clash { "" } else { &id }, n: 3, ids: ids.clone(), rd: grd.0.clone(), odd: odd, sure: false }; if clash { grd.set("why", format!("和另一組讀到同一支梁（{}），請選正確的", q.s("name"))) }
            for (j, u) in t.iter().enumerate() { u.set("g", g.0.clone()); u.set("slot", j.to_string()); if !u.g("rd").yes() { u.set("rd", o! { ids: ids.clone(), act: obj().0 }.0) } }
        }
    }
    if !rest.is_empty() && run.here() { leftover(&rest) } if !run.here() { return Ok(false) }
    by_content(); *run.note.borrow_mut() = "轉正照片".into(); let turn = |tick: bool| { let run = run.clone(); async move { let mut i = 0; while let Some(u) = all().get(i).cloned() { if !u.g("th").yes() && run.here() { if tick { run.k.set(i); run.n.set(all().len()); run.tick() } let _ = read::look(&u).await; } i += 1 } } }; turn(true).await; for g in groups() { read::align(&inside(&g)) } turn(false).await;
    for g in groups() { if g.g("val").yes() { continue } let a = inside(&g); let src = a.iter().find(|u| u.s("slot") == "2" && u.g("rd").g("act").yes()); g.set("src", src.map_or(JsValue::UNDEFINED, |u| u.0.clone())); let act = src.map(|u| u.g("rd").g("act")).unwrap_or_else(obj); g.set("crop", src.map_or(JsValue::UNDEFINED, |u| u.g("rd").g("crop").0)); take(&g, act); let day = a.iter().map(|u| u.g("rd").s("day")).find(|d| !d.is_empty()).unwrap_or_default(); g.set("stamped", !day.is_empty()); let day = if day.is_empty() { exif(&a[a.len() - 1].g("f")).await } else { day }; g.set("day", day.replace('/', "-")); g.set("alb", album(&a[0].g("f").s("name"))) }
    Ok(true)
}
async fn exif(f: &J) -> String { pic::exif(f).await }
/// LINE 相簿名稱裡的日期
fn album(n: &str) -> String { words::group(n, r"LINE_ALBUM_(20\d\d)(\d\d)(\d\d)(?!\d)").filter(|m| { let n = |i: usize| m[i].parse::<u32>().unwrap_or(0); (1..13).contains(&n(2)) && (1..32).contains(&n(3)) }).map_or(String::new(), |m| format!("{}-{}-{}", m[1], m[2], m[3])) }
/// 收下照片讀到的數字
fn take(g: &J, act: J) { g.set("raw", act.0.clone()); let b = by_id(&g.s("id")); let v = if b.yes() { vote(&b.g("d"), &act, None) } else { act.copy() }; g.set("read", v.copy().0); g.set("val", v.0) }
// 同名的梁（A、B 棟都有 g2、b2…）：先看這批照片都是哪一棟，再看是不是只有一支手機填過
fn main_block() -> String { let mut c: Vec<(String, usize)> = vec![]; for u in all() { let r = u.g("rd"); if u.g("off").yes() || !r.g("ok").yes() || r.g("ids").n("length") != 1.0 || u.s("slot") != "2" && u.g("g").yes() { continue } let b = by_id(&r.g("ids").at(0).str()); if b.yes() { let k = b.g("d").s("block"); match c.iter_mut().find(|x| x.0 == k) { Some(x) => x.1 += 1, None => c.push((k, 1)) } } } let n: usize = c.iter().map(|x| x.1).sum(); c.sort_by_key(|x| std::cmp::Reverse(x.1)); c.into_iter().next().filter(|x| n >= 3 && x.1 as f64 >= n as f64 * 0.8).map_or(String::new(), |x| x.0) }
fn narrow(r: &J, blk: &str) {
    if !r.yes() || r.g("ok").yes() || r.g("ids").n("length") < 2.0 { return } let mut a: Vec<J> = r.g("ids").strs().iter().map(|i| by_id(i)).filter(J::yes).collect(); let n = a.len(); let nm = a.first().map(|b| b.g("d").s("beam")).unwrap_or_default(); let mut say = String::new();
    let cut = |a: &mut Vec<J>, f: &dyn Fn(&J) -> bool| { let h: Vec<J> = a.iter().filter(|b| f(b)).cloned().collect(); let y = !h.is_empty() && h.len() < a.len(); if y { *a = h } y }; if !blk.is_empty() && cut(&mut a, &|b| b.g("d").s("block") == blk) { say = format!("這批照片都是 {blk}") } if a.len() > 1 && cut(&mut a, &has_record) { say = format!("{}只有這支手機填過", if say.is_empty() { say } else { say + "、" }) }
    r.set("ids", arr(a.iter().map(|b| b.g("d").g("id").0))); let f = gs("F"); if a.len() == 1 { r.set("ok", true); r.set("why", ""); r.set("only", format!("{f}L 有 {n} 支 {nm}，{say}，所以選這支")) } else if !say.is_empty() { r.set("why", format!("{f}L 有 {n} 支 {nm}，請看白板上的位置選")) }
}
fn leftover(l: &[J]) { let live = groups(); let r = l.iter().map(|u| u.g("rd")).find(|r| r.g("ok").yes() && !live.iter().any(|x| x.g("id") == r.g("ids").at(0))); let ids = r.map_or_else(none, |r| r.g("ids").0); let g = o! { no: bulk::next_id("gno"), sig: "", id: J(ids.clone()).at(0).str(), n: l.len() as f64, ids: ids.clone(), rd: o! { ids: ids.clone(), why: format!("最後只剩 {} 張，請確認是哪支梁，缺的補上照片", l.len()) }.0, sure: false }; for (j, u) in l.iter().enumerate() { u.set("g", g.0.clone()); u.set("slot", j.to_string()); if !u.g("rd").yes() { u.set("rd", o! { ids: ids.clone(), act: obj().0 }.0) } } }
/// 逐張讀的時候，依白板內容分組
fn by_content() {
    let l: Vec<J> = all().into_iter().filter(|u| !u.g("g").yes()).collect(); let sig = |u: &J| u.g("rd").g("ids").strs().join(","); let at = |i: Option<usize>| i.and_then(|i| l.get(i)).map(sig).filter(|s| !s.is_empty());
    for (i, u) in l.iter().enumerate() { let r = u.g("rd"); if !sig(u).is_empty() || r.g("other").yes() || r.g("slab").yes() || r.g("fail").yes() { continue } let Some(p) = at(i.checked_sub(1)) else { continue }; let back = |n| at(i.checked_sub(n)).as_ref() == Some(&p); if l.get(i + 1).is_some_and(|q| sig(q) == p && !q.g("guess").yes()) || back(2) && !back(3) { let c = r.copy(); let q = l[i - 1].g("rd"); for k in ["ids", "ok", "name", "why"] { c.set(k, q.g(k).0) } u.set("rd", c.0); u.set("guess", true) } }
    let mut cur: Option<J> = None; let mut known: std::collections::HashMap<String, J> = Default::default(); for u in all() { let g = u.g("g"); if g.yes() && g.g("id").yes() { known.insert(g.s("id"), g); } }
    for u in &l {
        let s = sig(u); let r = u.g("rd"); let one = if r.g("ok").yes() { r.g("ids").at(0).str() } else { String::new() }; let g = if !one.is_empty() { known.get(&one).cloned() } else { cur.clone().filter(|c| !s.is_empty() && c.s("sig") == s && c.n("n") < 3.0 && !c.g("id").yes()) };
        let g = g.unwrap_or_else(|| { let g = o! { no: bulk::next_id("gno"), sig: s, id: one.as_str(), n: 0, ids: r.g("ids").0, rd: r.0.clone(), sure: false }; if !one.is_empty() { known.insert(one.clone(), g.clone()); } g }); g.set("n", g.n("n") + 1.0); g.set("sure", false); if u.g("guess").yes() { g.set("guess", true) } if !g.g("rd").g("why").yes() && r.g("why").yes() { g.set("rd", r.0.clone()) } u.set("g", g.0.clone()); cur = one.is_empty().then_some(g)
    }
    for g in groups() { let a = inside(&g); let mut used: Vec<String> = a.iter().map(|u| u.s("slot")).filter(|s| !s.is_empty()).collect(); for u in &a { if u.s("slot").is_empty() { if let Some(j) = (0..3).map(|j: i32| j.to_string()).find(|j| !used.contains(j)) { u.set("slot", j.as_str()); used.push(j) } } } }
}

/* 移除、復原、補照片：原位留空格，組別編號和後面的分組都不動 */
const KEEP: [&str; 12] = ["raw", "val", "read", "crop", "src", "held", "typed", "use", "r", "fok", "vok", "saved"];
fn remove(g: &J, u: &J) {
    if g.g("sure").yes() { g.set("pick", true); g.set("guess", false); g.set("sure", false) } u.set("off", "p");
    // 移除的剛好是讀數字的第 3 張：照片讀到的數字一起拿掉，人填的留著；復原時整份放回來
    if g.g("src") == *u { let (k, v) = (obj(), obj()); for x in KEEP { k.set(x, g.g(x).0) } for x in g.g("typed").keys() { v.set(&x, g.g("val").g(&x).0) } g.set("keep", o! { u: u.0.clone(), id: g.g("id").0, s: k.0 }.0); for x in ["src", "crop", "held", "r", "use"] { g.set(x, NULL) } g.set("raw", obj().0); g.set("read", obj().0); g.set("fok", false); g.set("vok", false); let b = by_id(&g.s("id")); let n = if b.yes() { vote(&b.g("d"), &obj(), None) } else { obj() }; for x in v.keys() { n.set(&x, v.g(&x).0) } g.set("val", n.0) } draw()
}
fn assign(to: &J, from: &J) { js_sys::Object::assign(to.0.unchecked_ref(), from.0.unchecked_ref()); }
fn undo(g: &J, l: &[J]) { for u in l { u.set("off", "") } let k = g.g("keep"); if k.yes() && !k.g("u").g("off").yes() { if g.g("id") == k.g("id") { assign(g, &k.g("s")) } g.set("keep", NULL) } if g.g("id").yes() && groups().iter().any(|x| x != g && x.g("id") == g.g("id")) { g.set("id", ""); g.set("pick", false); g.set("sure", false); let c = g.g("rd").copy(); c.set("why", "這支梁已經有另一組照片，請選正確的"); g.set("rd", c.0) } draw(); third(g) }
/// 補一張到指定的格子
async fn patch(g: J, j: u32, old: Option<J>, file: J) {
    if !bulk::viewable(&file).await { return toast("這張照片打不開，請改存 JPG", 1) } if every(&g).is_empty() { return } let f = gs("F"); let a: Vec<J> = every(&g).into_iter().filter(|u| Some(u) != old.as_ref() && !u.s("slot").is_empty()).collect(); let lo = a.iter().rfind(|u| u.n("slot") < f64::from(j)).cloned(); let before = old.is_none() && lo.is_none(); let near = old.clone().or(lo).or(a.first().cloned()).unwrap_or_else(|| every(&g)[0].clone()); let nm = near.s("sn");
    let u = o! { url: url_of(&file.0), f: file.0.clone(), id: "", slot: j.to_string(), g: g.0.clone(), rd: o! { ids: g.g("ids").0, act: obj().0 }.0, sn: if nm.is_empty() { near.g("f").s("name") } else { nm } }; let i = all().iter().position(|x| *x == near).unwrap_or(0) as u32; ups().m("splice", &[(i + u32::from(!before)).into(), 0.into(), u.0.clone()]); if let Some(old) = old { if g.g("keep").yes() && g.g("keep").g("u") == old { g.set("keep", NULL) } scrap(&[old]) } g.set("wait", true); draw();
    let run = async { read::look(&u).await?; read::align(&inside(&g)); for x in inside(&g) { if !x.g("th").yes() { read::look(&x).await?; } } if !g.g("day").yes() { g.set("day", exif(&file).await.replace('/', "-")) } if gs("F") == f && j == 2 { third_run(g.clone()).await? } Ok::<(), JsValue>(()) }; let _ = run.await; g.set("wait", false); if gs("F") == f && gs("V") == "photo" { draw() }
}
/// 多拍一張：拿掉空格，這一組起重新三張一組；前面的和已經上傳的不動
fn shift(g: &J) { let k = no(g); let off: Vec<J> = every(g).into_iter().filter(|u| u.g("off").yes()).collect(); scrap(&off); let mut a: Vec<J> = all().into_iter().filter(|u| u.g("g").yes() && no(&u.g("g")) >= k).collect(); if a.iter().any(|u| u.g("done").yes()) { a.retain(|u| !every(&u.g("g")).iter().any(|x| x.g("done").yes())) } else { set("gno", k - 1.0) } for u in &a { u.set("g", NULL); if !u.g("id").yes() { u.set("slot", "") } u.set("guess", false); if !u.g("full").yes() && !u.g("id").yes() { u.set("rd", NULL) } } judge("3") }
fn regroup() { let off: Vec<J> = all().into_iter().filter(|u| u.g("off").yes()).collect(); scrap(&off); for u in all() { if !u.g("done").yes() { u.set("g", NULL); u.set("slot", ""); if !u.g("id").yes() { u.set("rd", NULL) } } } judge("all") }
fn drop_all(l: &[J]) { for g in l { for u in inside(g) { u.set("off", "g") } } draw() }
/// 換了第 3 張：搭接、Ldh 改讀那一張；梁編號還沒定的也用它
fn third(g: &J) { let g = g.clone(); spawn_local(async move { if let Err(e) = third_run(g).await { wasm_bindgen::throw_val(e) } }) }
async fn third_run(g: J) -> Result<(), JsValue> {
    let a: Vec<J> = inside(&g).into_iter().filter(|x| x.s("slot") == "2").collect(); let f = gs("F"); if a.len() != 1 || g.g("src") == a[0] { return Ok(()) } let u = &a[0]; g.set("src", u.0.clone()); if !u.g("full").yes() { toast("改讀新的第 3 張…", 0); let r = attempt("readOne", &[u.0.clone(), global("beams").0, f.as_str().into()])?.wait().await?; u.set("rd", r.0); u.set("full", true); if gs("F") != f || gs("V") != "photo" || !all().contains(u) { return Ok(()) } }
    let r = u.g("rd"); if !g.g("id").yes() && r.g("ok").yes() && !groups().iter().any(|x| x.g("id") == r.g("ids").at(0)) { g.set("id", r.g("ids").at(0).0); g.set("ids", r.g("ids").0); g.set("rd", r.0.clone()) } take(&g, r.g("act").some().unwrap_or_else(obj)); g.set("crop", r.g("crop").0); for k in ["held", "typed", "r", "use"] { g.set(k, NULL) } for k in ["fok", "vok", "saved"] { g.set(k, false) } draw(); Ok(())
}

/* 還沒完成的地方，依畫面順序；全部清掉才能產生 */
#[derive(Clone)] pub struct Todo { g: Option<J>, k: String, t: String }
fn state(g: &J) -> &'static str { let a = inside(g); let mut s: Vec<String> = vec![]; let dup = a.iter().any(|u| { let k = u.s("slot"); let d = k.is_empty() || s.contains(&k); s.push(k); d }); let sure = g.g("sure").yes(); if !g.g("id").yes() { "no" } else if dup { "slot" } else if !sure && (g.g("rd").g("why").yes() && !g.g("pick").yes() || g.g("guess").yes()) { "ask" } else if !sure && a.len() != 3 { "few" } else if !g.g("vok").yes() && !g.g("saved").yes() && differ(g) > 0 { "val" } else { "ok" } }
fn differ(g: &J) -> usize { cmp::result(g).g("diff").n("length") as usize }
fn note(g: &J) -> String { let n = g.s("note"); if n.is_empty() { by_id(&g.s("id")).g("a").s("note") } else { n } }
fn todo_of(g: &J) -> Vec<Todo> {
    let (s, b) = (state(g), by_id(&g.s("id"))); let nm = format!("第 {} 組{}", g.s("no"), if b.yes() { format!(" {}", b.g("d").s("beam")) } else { String::new() }); let mut p = vec![]; let mut add = |k: &str, t: &str| p.push(Todo { g: Some(g.clone()), k: k.into(), t: format!("{nm}：{t}") }); if g.g("wait").yes() { add("sure", "照片還在讀，請等一下"); return p }
    match s { "no" => { let r = g.g("rd"); let why = r.s("why"); add("sel", if r.g("slab").yes() { "這是樓板的白板，不是梁，請按「整組移除」" } else if r.g("other").yes() { &why } else { "請選是哪支梁，不要的按「整組移除」" }); return p } "slot" => add("slot", "兩張選了同一個類別，請改"), "ask" => add("sure", "請確認是不是這支梁"), "few" => add("sure", &format!("只有 {} 張照片，請確認有沒有漏", inside(g).len())), "val" => add("val", &format!("有 {} 項和手機填的不同，請選用哪一個", differ(g))), _ => {} }
    if use_act(g) && !g.g("saved").yes() { for f in hands(&b.g("d")) { if need(g, f.k) && cmp::bad(g, f.k) { add(f.k, &format!("{} {}", f.name(), hint(g, &f))) } } } if note(g).is_empty() && !cmp::off(g).is_empty() { add("note", "有不符的項目，請填缺失說明") } p
}
fn sent_before(g: &J) -> bool { let b = by_id(&g.s("id")); b.yes() && has_record(&b) && b.g("a").g("photos").strs().iter().filter(|p| done_photo(p)).count() == 3 && !inside(g).iter().any(|u| u.g("done").yes()) }
fn skipped() -> Vec<J> { let g = groups(); let h: Vec<J> = g.iter().filter(|g| sent_before(g)).cloned().collect(); let s = global("SKIP"); if !h.is_empty() && if s.0.is_null() { h.len() < g.len() } else { s.yes() } { h } else { vec![] } }
fn todo() -> Vec<J> { let h = skipped(); groups().into_iter().filter(|g| !h.contains(g)).collect() }
fn no_day() -> Vec<J> { todo().into_iter().filter(|g| by_id(&g.s("id")).yes() && !g.g("day").yes() && rec_day(g).is_empty()).collect() }
/// full：連數字一起檢查；只上傳照片時不看數字
fn problems(full: bool) -> Vec<Todo> { let mut p = vec![]; if no_day().iter().any(|g| day_of(g).is_empty()) { p.push(Todo { g: None, k: "day7".into(), t: "照片上沒有日期，請先選檢查日期".into() }) } let mut l = todo(); let ord = |g: &J| { let n = g.n("ord"); if n.is_nan() { 0.0 } else { n } }; l.sort_by(|a, b| ord(a).total_cmp(&ord(b)).then(no(a).total_cmp(&no(b)))); p.extend(l.iter().flat_map(todo_of)); if !full { p.retain(|p| matches!(p.k.as_str(), "sel" | "slot" | "sure" | "val")) } p }
fn jump(p: &[Todo], quiet: bool) {
    let (Some(x), Some(up)) = (p.first(), html("up")) else { return }; let c: Option<web_sys::Element> = match &x.g { Some(g) => up.query_selector(&format!("[data-g=\"{}\"]", g.s("no"))).ok().flatten(), None => Some(up.into()) }; if let Some(c) = c { let q = match x.k.as_str() { "sel" => "select".into(), "slot" => ".g3i select".into(), "sure" | "val" => "[data-a=\"sure\"],[data-a=\"pic\"]".into(), k => format!("[data-v=\"{k}\"]") }; let n = c.query_selector(&q).ok().flatten().unwrap_or(c); let n = if n.has_attribute("data-v") { n.closest("label").ok().flatten().unwrap_or(n) } else { n }; call("flash", &[n.into()]); }
    if !quiet { toast(&format!("{}{}", x.t, if p.len() > 1 { format!("（還有 {} 處）", p.len() - 1) } else { String::new() }), 1) }
}
fn next() { let p = problems(true); if !p.is_empty() { jump(&p, true) } }

/* 畫面 */
fn big(title: &str, l: &[(String, &str)]) { modal(title, "", js(&el("div").c("pics big").k(l.iter().map(|(s, a)| el("img").a("src", s).a("alt", a)).collect::<Vec<_>>()))); }
fn head_pic(c: &J) -> El { let (h, f) = (c.s("h"), c.s("f")); let i = el("img").a("src", &h).a("alt", "白板的梁編號和位置"); btn("vcrop", move || big("白板", &[(h.clone(), "白板的梁編號和位置"), (f.clone(), "白板實際欄")])).a("aria-label", "放大白板").k(i) }
pub fn row_pic(c: &J) -> Option<El> { if !c.yes() { return None } let f = c.s("f"); Some(btn("vcrop", move || big("白板「實際」欄", &[(f.clone(), "白板實際欄")])).a("aria-label", "放大白板實際欄").k(el("img").a("src", &c.s("s")).a("alt", "白板的搭接、Ldh 那一列"))) }
pub fn cmp_box(r: &J, crop: &J, fresh: &[String]) -> El {
    let bx = el("div").c("grid cmp").css("gap:10px"); let none = r.s("none"); if !none.is_empty() { return bx.k(notice("notice", if none == "fill" { "照片的數字已寫入，剩下的照片請再按一次上傳。" } else { "白板的搭接、Ldh 讀不到，沒有比對，請自己看照片。" })) }
    let (diff, same, skip) = (r.g("diff").list(), r.n("same") as usize, r.g("skip").strs()); let bx = bx.k((!fresh.is_empty()).then(|| el("div").c("notice").k((ic("pencil"), format!("已帶入照片讀到的 {}，請對一下，再按儲存。", fresh.join("、")))))).k(if !diff.is_empty() { el("div").c("notice").k((ic("tri"), txt("b", &format!("有 {} 項和手機填的不同", diff.len())))) } else if same > 0 { el("div").c("notice ok").k((ic("check"), txt("b", "搭接、Ldh 和手機填的相符"))) } else { notice("notice", "白板的搭接、Ldh 讀不到，沒有比對，請自己看照片。") });
    let bx = if !diff.is_empty() { bx.k((el("div").c("table-wrap").k(el("table").c("table").k((el("thead").k(el("tr").k((txt("th", "項目"), txt("th", "手機填寫"), txt("th", "照片白板")))), el("tbody").k(diff.iter().map(|x| el("tr").k((txt("td", &x.s("n")), txt("td", &x.s("rec")).c("num"), txt("td", &x.s("pic")).c("num").css("font-weight:700;color:var(--bad-500)")))).collect::<Vec<_>>())))), diff.iter().any(|x| x.g("hand").yes()).then(|| sub("搭接、Ldh 是手寫的，系統可能讀錯，請看下圖。")), row_pic(crop))) } else if same == 0 { bx.k(row_pic(crop)) } else { bx }; bx.k((!skip.is_empty() && same + diff.len() > 0).then(|| sub(&format!("照片沒讀到、沒有比對：{}", skip.join("、")))))
}
fn log_box() -> Option<El> {
    let (f, log) = (gs("F"), global("cmpLog")); let l: Vec<J> = log.keys().iter().map(|k| log.g(k)).filter(|x| x.s("f") == f).collect(); if l.is_empty() || !all().is_empty() { return None } let is = |f: &dyn Fn(&J) -> bool| l.iter().filter(|x| f(&x.g("r"))).cloned().collect::<Vec<J>>(); let n = |r: &J| r.g("diff").n("length"); let bad = is(&|r| n(r) > 0.0); let fl = is(&|r| r.s("none") == "fill"); let hd = is(&|r| r.g("held").yes()); let no = is(&|r| r.s("none") != "fill" && (r.g("none").yes() || r.n("same") == 0.0 && n(r) == 0.0));
    Some(el("div").c("grid").a("id", "cmpRes").css("gap:8px").k((txt("b", &format!("這次核對結果：相符 {} 支、不同 {} 支、用照片數字 {} 支、沒比對 {} 支", l.len() as i64 - (bad.len() + no.len() + fl.len()) as i64, bad.len(), fl.len(), no.len())).css("color:var(--ink)"), (!hd.is_empty()).then(|| notice("notice", &format!("搭接等數字沒讀到或可能讀錯，已留空，請到填表補：{}", hd.iter().map(|x| x.s("n")).collect::<Vec<_>>().join("、")))), bad.iter().map(|x| el("div").c("notice").k((ic("tri"), el("span").k((txt("b", &format!("{}　", x.s("n"))), x.g("r").g("diff").list().iter().map(|y| format!("{}：手機 {}、照片 {}", y.s("n"), y.s("rec"), y.s("pic"))).collect::<Vec<_>>().join("；")))))).collect::<Vec<_>>(), (!no.is_empty()).then(|| sub(&format!("沒比對：{}", no.iter().map(|x| format!("{}{}", x.s("n"), if x.g("r").s("none") == "rec" { "（只有照片）" } else { "（白板讀不到）" })).collect::<Vec<_>>().join("、")))))))
}
fn skip_box() -> Option<El> { let n = groups().iter().filter(|g| sent_before(g)).count(); if n == 0 || global("JB").yes() { return None } let i = el("input").a("type", "checkbox").a("id", "skip7"); J(js(&i)).set("checked", !skipped().is_empty()); let e = J(js(&i)); Some(el("label").c("cbx").k((i.on("change", move || { set("SKIP", e.g("checked").yes()); draw() }), format!("網站上已經有照片的 {n} 支不重傳（要換成新照片就取消勾選）")))) }
fn day_box() -> Option<El> { let l = no_day(); if l.is_empty() || global("JB").yes() { return None } let mut a: Vec<String> = vec![]; for g in &l { let x = g.s("alb"); if !a.contains(&x) { a.push(x) } } let d = global("day7"); let i = el("input").c("input").a("type", "date").a("id", "day7").a("data-v", "day7"); set_val(&i.0, &if !d.0.is_null() { d.str() } else if a.len() == 1 { a[0].clone() } else { String::new() }); let e = i.0.clone(); Some(el("label").c("fl").k((format!("檢查日期（{} 支的照片上沒有日期{}，請確認）", l.len(), if d.0.is_null() && !a[0].is_empty() { "，先用 LINE 相簿名稱帶入" } else { "" }), i.on("change", move || { set("day7", val(&e)); draw() })))) }
fn note_box(g: &J) -> El {
    let ta = el("textarea").c("input").a("rows", "2").a("maxlength", "200").a("placeholder", "哪裡不符、怎麼處理").a("data-v", "note"); set_val(&ta.0, &note(g)); let (e, g1) = (ta.0.clone(), g.clone()); let ta = ta.on("input", move || { g1.set("note", trimmed(&e)); go_button(); }); let ul = el("ul"); let n = el("div").c("grid lim7").a("data-n", &g.s("no")).css("gap:8px").k((el("div").c("notice bad").k((ic("tri"), el("div").k((txt("b", "和設計不符"), &ul)))), el("label").c("fl nbox").k((txt("b", "缺失說明（必填）"), &ta))));
    let (bx, g) = (n.0.clone(), g.clone()); let paint = move || { let l = cmp::off(&g); bx.set_hidden(l.is_empty()); ul.fill(l.iter().map(|t| txt("li", t)).collect::<Vec<_>>()); mark(&ta.0, "vno", trimmed(&ta.0).is_empty()) }; paint(); J(js(&n)).set("paint", Closure::<dyn FnMut()>::new(paint).into_js_value()); n
}
/// 最下面的大按鈕和每組的標籤
fn go_button() -> Vec<Todo> {
    let Some(up) = html("up") else { return vec![] }; if let Ok(l) = up.query_selector_all(".lim7") { for i in 0..l.length() { if let Some(n) = l.item(i) { run(&J(n.into()).g("paint")) } } } let p = problems(true); let n = todo().iter().filter(|g| state(g) != "no").count();
    if let Some(b) = html("go") { say(&J(b.clone().into()), &if p.is_empty() { format!("上傳，並產生 Word 和描寫版白板（{n} 支）") } else { format!("還有 {} 處沒完成，按這裡帶你去填", p.len()) }); mark(&b, "btn-primary", p.is_empty()); mark(&b, "btn-soft", !p.is_empty()); let _ = b.set_attribute("data-left", &p.len().to_string()); } for g in groups() { if let Some(b) = up.query_selector(&format!("[data-g=\"{}\"] .st7", g.s("no"))).ok().flatten() { badge(&g, b.unchecked_into()) } } p
}
fn badge(g: &J, b: HtmlElement) { let (p, s, d) = (todo_of(g).len(), state(g), differ(g)); let r = g.g("rd"); let (t, c) = if g.g("saved").yes() { ("數字已寫入".into(), "badge-ok") } else if s == "no" { (if r.g("slab").yes() { "不是梁" } else if r.g("other").yes() { "其他樓層" } else if g.g("ids").n("length") > 0.0 { "請選哪一支" } else { "讀不到" }.to_string(), "badge-x") } else if p > 0 { if s == "val" { (format!("{d} 項不同"), "badge-x") } else { (format!("還有 {p} 處要填"), "badge-warn") } } else if d > 0 { ("不同，已看過".into(), "badge-ok") } else if use_act(g) && !hand_had(g) { ("完成".into(), "badge-ok") } else { ("和手機相符".into(), "badge-ok") }; b.set_text_content(Some(&t)); b.set_class_name(&format!("badge st7 {c}")) }
/// 手機沒填的欄位：搭接、Ldh 用照片白板的數字（或人在這裡填的），其他照設計帶入
fn fill_box(g: &J) -> Option<El> {
    let b = by_id(&g.s("id")); let l: Vec<Field> = fields(&b.g("d")).into_iter().filter(|f| need(g, f.k)).collect(); let shown: Vec<Field> = l.iter().filter(|f| f.hand()).cloned().collect(); let n = l.len() - shown.len(); let had = hand_had(g) || has_record(&b); let day = day_of(g); let bx = el("div").c("grid cmp").css("gap:10px").k(sub(&format!("{}{}。檢查日期：{}", if shown.is_empty() { "" } else { "搭接和 Ldh 讀照片，也可以直接在下面改" }, if n > 0 { format!("{}{}{n} 項照設計帶入", if shown.is_empty() { "" } else { "；" }, if had { "手機沒填的 " } else { "其他 " }) } else { String::new() }, if day.is_empty() { "還沒填" } else { &day })));
    if shown.is_empty() { return (n > 0).then_some(bx) } let bx = if differ(g) == 0 { bx.k(row_pic(&g.g("crop"))) } else { bx };
    let rows = shown.into_iter().map(|f| {
        let i = el("input").c("input").a("autocomplete", "off").a("inputmode", "decimal").a("enterkeyhint", "next").a("data-v", f.k); let m = el("span").c("vmsg"); let v = g.g("val").s(f.k); if v != "？" { set_val(&i.0, &v) } let (g1, f1, i1, m1) = (g.clone(), f.clone(), i.0.clone(), m.0.clone()); let paint = move || { let v = g1.g("val").s(f1.k); m1.set_text_content(Some(&hint(&g1, &f1))); mark(&i1, "vbad", cmp::bad(&g1, f1.k)); mark(&i1, "vno", !nil(&v) && crate::rules::num(&v) < crate::rules::num(&f1.std)) }; paint();
        let (g, i2, k) = (g.clone(), i.0.clone(), f.k); let typed = Rc::new(move || { g.g("val").set(k, trimmed(&i2)); if !g.g("typed").yes() { g.set("typed", obj().0) } g.g("typed").set(k, 1); paint(); go_button(); }); let t2 = typed.clone(); let i = i.on("input", move || typed()).on("change", move || t2()).on_ev("keydown", |e| { if J(e.clone().into()).s("key") == "Enter" { e.prevent_default(); let p = problems(true); if !p.is_empty() { jump(&p, false) } else if let Some(b) = html("go") { let _ = b.focus(); } } }); el("label").c("fl").k((format!("{} ", f.label), txt("i", &f.std), i, m))
    }).collect::<Vec<_>>(); let g1 = g.clone(); Some(bx.k((el("div").c("vg").k(rows), (!pending(g).is_empty()).then(|| btn("btn btn-primary", move || { g1.set("fok", true); draw(); next() }).css("justify-self:start").a("data-a", "fok").k((ic("check"), "對過照片，數字正確"))))))
}
fn cells(g: &J, a: &[J], one: impl Fn(&J) -> El) -> Vec<El> {
    let off: Vec<J> = every(g).into_iter().filter(|u| u.g("off").yes()).collect(); let (mut out, mut used) = (vec![], vec![]); let back = |u: &J| { let (g, u) = (g.clone(), u.clone()); Box::new(move || undo(&g, std::slice::from_ref(&u))) as Box<dyn FnMut()> };
    for j in 0..3u32 { let k = j.to_string(); let l: Vec<&J> = a.iter().filter(|u| u.s("slot") == k).collect(); let o = off.iter().find(|u| u.s("slot") == k).cloned(); if !l.is_empty() { out.extend(l.into_iter().map(&one)); continue } if let Some(o) = &o { used.push(o.clone()) } if o.is_some() || g.g("id").yes() { let (g1, o1) = (g.clone(), o.clone()); out.push(hole("", &format!("{}. {}", j + 1, SLOT[j as usize]), Some(Box::new(move |f| spawn_local(patch(g1.clone(), j, o1.clone(), J(f))))), o.as_ref().map(back))) } }
    out.extend(a.iter().filter(|u| u.s("slot").is_empty()).map(&one)); out.extend(off.iter().filter(|u| !used.contains(u)).map(|u| hole("", &u.g("f").s("name"), None, Some(back(u))))); out
}
fn choose(g: &J, a: &[J]) -> El {
    let (ids, my) = (g.g("ids").strs(), block()); let many = ids.len() > 1; let opt = |x: &J| { let d = x.g("d"); txt("option", &format!("{}　{}　{}", d.s("beam"), d.s("id"), loc(x))).a("value", &d.s("id")) }; let sel = el("select").c("input").a("aria-label", "這組照片是哪支梁").k(txt("option", "選擇梁").a("value", "")); let sel = sel.k(many.then(|| { let mut l: Vec<J> = ids.iter().map(|i| by_id(i)).filter(J::yes).collect(); l.sort_by_key(|x| x.g("d").s("block") != my); el("optgroup").a("label", "白板讀到的").k(l.iter().map(opt).collect::<Vec<_>>()) }));
    let l = global("beams").list(); let f = gs("F"); let sel = sel.k([true, false].into_iter().filter_map(|y| { let a: Vec<El> = l.iter().filter(|x| has_record(x) == y && !(many && ids.contains(&x.g("d").s("id")))).map(opt).collect(); (!a.is_empty()).then(|| el("optgroup").a("label", &format!("{f}{}", if y { " 手機填過的" } else { " 手機還沒填的" })).k(a)) }).collect::<Vec<_>>()); set_val(&sel.0, &g.s("id"));
    let (g, e, a) = (g.clone(), sel.0.clone(), a.to_vec()); sel.on("change", move || { let v = val(&e); if !v.is_empty() && groups().iter().any(|x| *x != g && x.s("id") == v) { toast("這支梁已經有另一組照片，請先確認是不是選錯", 1); return set_val(&e, &g.s("id")) } g.set("id", v.as_str()); take(&g, g.g("raw").some().unwrap_or_else(obj)); for k in ["use", "held", "typed", "r"] { g.set(k, NULL) } g.set("pick", !v.is_empty()); for k in ["guess", "vok", "fok", "saved"] { g.set(k, false) } for u in &a { u.set("done", false) } draw() })
}
fn shot(g: &J, u: &J, b: &J, split: bool) -> El {
    let f = u.g("f").s("name"); let slot = u.s("slot"); let k = el("select").c("input").a("aria-label", &format!("{f} 的類別")).k((txt("option", "選類別").a("value", ""), SLOT.iter().enumerate().map(|(j, n)| txt("option", &format!("{}. {n}", j + 1)).a("value", &j.to_string())).collect::<Vec<_>>())); set_val(&k.0, &slot); let (u1, g1, e) = (u.clone(), g.clone(), k.0.clone()); let k = k.on("change", move || { u1.set("slot", val(&e)); u1.set("done", false); draw(); third(&g1) }); let (u2, u3, u4, u5, g3, g5) = (u.clone(), u.clone(), u.clone(), u.clone(), g.clone(), g.clone()); let th = u.s("th"); let over = b.yes() && b.g("a").yes() && !u.g("done").yes() && !slot.is_empty() && b.g("a").g("photos").g(&slot).yes();
    el("div").c("g3i").k((btn("", move || pic::big(&u2)).a("aria-label", &format!("放大 {f}")).k(el("img").a("src", &if th.is_empty() { u.s("url") } else { th }).a("alt", "").a("loading", "lazy")), k, over.then(|| txt("span", "會換掉原本的照片").c("sub").css("color:var(--clay-700)")), el("div").c("row").k((btn("tool", move || remove(&g3, &u3)).a("aria-label", &format!("移除 {f}")).k((ic("trash"), "移除")), btn("tool", move || { u4.set("done", false); spin(&u4, || { draw(); }) }).a("data-a", "rot").a("aria-label", &format!("把 {f} 轉 90 度")).k("轉 90°"),
        split.then(|| btn("tool", move || { let r = u5.g("rd"); let act = r.g("act"); u5.set("g", o! { no: bulk::next_id("gno"), sig: "", id: "", n: 1, ids: r.g("ids").0, rd: o! { ids: r.g("ids").0, why: "從另一組拆出來的" }.0, sure: false, raw: act.clone().some().unwrap_or_else(obj).0, val: act.copy().0, read: act.copy().0, crop: r.g("crop").0, day: g5.g("day").0, stamped: g5.g("stamped").0 }.0); u5.set("slot", ""); draw() }).k("拆開"))))))
}
fn card(g: &J) -> El {
    let mut a = inside(g); let key = |u: &J| { let s = u.s("slot"); if s.is_empty() { 9.0 } else { crate::rules::num(&s) } }; a.sort_by(|x, y| key(x).total_cmp(&key(y))); let (s, b, c, crop) = (state(g), by_id(&g.s("id")), cmp::result(g), g.g("crop")); let diff = c.g("diff").n("length") > 0.0; let (rd, gone_) = (g.g("rd"), every(g).len() - a.len()); let sure = g.g("sure").yes(); let bd = el("span"); badge(g, bd.0.clone());
    let why = if g.g("guess").yes() && !sure { "有照片讀不到白板，依拍照順序推測是同一支".to_string() } else if s == "few" { if gone_ > 0 { format!("已移除 {gone_} 張，請補照片。不補的話，按下面的「沒錯，就是這支」") } else { "一支梁要 3 張，請確認有沒有漏拍".into() } } else if g.g("pick").yes() { String::new() } else { rd.s("why") }; let first = by_id(&g.g("ids").at(0).str()); let title = if b.yes() { format!("{}　{}", b.g("d").s("beam"), b.g("d").s("id")) } else if first.yes() { format!("白板寫「{}」", first.g("d").s("beam")) } else { "沒有對應到梁".into() }; let (err, only) = (g.s("err"), rd.s("only"));
    let out = el("section").c("svr up").a("data-st", s).a("data-g", &g.s("no")).k((el("div").c("titlerow").css("gap:8px").k((txt("b", &format!("第 {} 組　{title}", g.s("no"))).css("font-size:16px;color:var(--ink)"), bd)), if !why.is_empty() { Some(sub(&why).css("color:var(--clay-700)")) } else { (!only.is_empty() && !g.g("pick").yes()).then(|| sub(&only)) }, (!err.is_empty()).then(|| sub(&err).css("color:var(--bad-500)")), choose(g, &a), el("div").c("g3").k(cells(g, &a, |u| shot(g, u, &b, s != "ok" && a.len() > 1)))));
    let last = !groups().iter().chain(&emptied()).any(|x| no(x) > no(g)); let (g1, g2, g3, g4, g5) = (g.clone(), g.clone(), g.clone(), g.clone(), g.clone()); let tools = el("div").c("row rmr").k((btn("tool", move || drop_all(std::slice::from_ref(&g1))).a("data-a", if s == "no" { "drop" } else { "rmall" }).k((ic("trash"), "整組移除")), (a.len() < 3 && gone_ > 0 && !last).then(|| btn("tool", move || shift(&g2)).a("data-a", "shift").k("後面往前遞補")))); let v = s == "val";
    let ask = matches!(s, "ask" | "few" | "val").then(|| el("div").c("row").css("gap:8px;flex-wrap:wrap").k((v.then(|| { let c = c.clone(); btn("btn btn-primary", move || { if !g3.g("use").yes() { g3.set("use", obj().0) } for x in c.g("diff").list() { g3.g("use").set(&x.s("k"), 1) } g3.set("r", NULL); g3.set("held", NULL); draw(); next() }).a("data-a", "pic").k((ic("image"), "用照片的數字")) }), btn(if v { "btn btn-soft" } else { "btn btn-primary" }, move || { g4.set("sure", true); g4.set("vok", true); draw(); next() }).a("data-a", "sure").k((ic("check"), if v { "手機填的才對" } else { "沒錯，就是這支" })), diff.then(|| { let k = c.g("diff").at(0).s("k"); btn("tool", move || { let b = by_id(&g5.s("id")); let id = b.g("d").g("id").0; global("chk").set(&call("dkey", &[b.0]).str(), o! { rd: o! { ids: arr([id.clone()]), act: g5.g("read").0, crop: g5.g("crop").0 }.0 }.0); call("fixAt", &[id, k.as_str().into()]); }).a("data-a", "edit").k((ic("pencil"), "去填表改")) }))));
    out.k((tools, (!b.yes() && crop.g("h").yes()).then(|| head_pic(&crop)), (b.yes() && hand_had(g)).then(|| cmp_box(&c, &crop, &[])), if b.yes() && use_act(g) { fill_box(g) } else { None }, b.yes().then(|| note_box(g)), ask))
}
pub fn draw() {
    let Some(up) = html("up") else { return }; let up = El(up); if global("UP").yes() { return sending() } let jb = global("JB").yes(); let mut g = todo(); let wait = all().iter().any(|u| !u.g("g").yes()); let non: Vec<J> = g.iter().filter(|g| state(g) == "no").cloned().collect(); let on = !g.is_empty() && !jb && !wait; show("go", on); show("go2", on); if groups().is_empty() { set("SKIP", NULL) } if let Some(b) = html("go2") { b.set_text_content(Some("先只上傳照片和數字，不產生")) }
    g.sort_by(|a, b| no(a).total_cmp(&no(b))); for (i, g) in g.iter().enumerate() { g.set("ord", i as f64 + 1.0) } up.fill((log_box(), skip_box(), day_box())); if jb { sub(&format!("共 {} 張。處理時請不要關掉這一頁。", all().len())).put(&up.0) } else {
        g.iter().any(|g| g.g("odd").yes() && state(g) == "ask").then(|| el("div").c("notice").a("id", "oddBox").k((ic("tri"), el("div").c("grid").css("gap:8px").k((txt("b", "有照片的順序怪怪的，可能中間漏了或多了一張"), txt("span", "每三張一組，一張沒對上，後面就會全部錯開。請對一下下面標「請確認」的幾組；真的錯開了，再按下面重新分組。"), btn("btn btn-soft", regroup).a("id", "bAll").css("justify-self:start").k("每張都讀，重新分組")))))).put(&up.0);
        (non.len() > 1).then(|| { let t = format!("沒對應到梁的 {} 組都移除", non.len()); btn("tool", move || drop_all(&non)).a("id", "bDrop").css("justify-self:start").k((ic("trash"), t)) }).put(&up.0);
        let mut l: Vec<J> = g.iter().cloned().chain(emptied()).collect(); l.sort_by(|a, b| no(a).total_cmp(&no(b))); l.iter().map(|g| if inside(g).is_empty() { let g1 = g.clone(); gone(&g.s("no"), &by_id(&g.s("id")).g("d").s("beam"), &g.s("no"), move || { let l = every(&g1); let w: Vec<J> = l.iter().filter(|u| u.s("off") == "g").cloned().collect(); undo(&g1, if w.is_empty() { &l } else { &w }) }) } else { card(g) }).collect::<Vec<_>>().put(&up.0)
    } if !g.is_empty() { go_button(); }
}
fn sending() { show("go", false); show("go2", false); if let Some(e) = html("up") { El(e).fill(global("UP").g("el")) } }

pub fn put(b: J) { call("put", &[b.0]); }
/// 一支梁為單位：先存數值再傳照片；失敗的整組留在畫面上，再按一次會接著傳
async fn upload(word: bool) {
    if global("UP").yes() { return draw() } let f = gs("F"); let p = problems(word); let gl: Vec<J> = todo().into_iter().filter(|g| state(g) != "no").collect(); let jobs: Vec<J> = gl.iter().filter(|g| !inside(g).is_empty()).cloned().collect(); let n = jobs.iter().map(|g| inside(g).len()).sum(); let mark_ = find("#stamp7").is_some_and(|e| J(e.into()).g("checked").yes()); let skip = skipped(); if !p.is_empty() { return jump(&p, false) } if jobs.is_empty() { return }
    let up = Rc::new(Sending::start("UP", "upBox", n)); sending(); let tally = Rc::new(std::cell::Cell::new((0u32, 0u32))); let (f2, u2, t2) = (f.clone(), up.clone(), tally.clone());
    let _ = pool(jobs, 2, move |g| { let (f, up, tally) = (f2.clone(), u2.clone(), t2.clone()); async move {
        let a = inside(&g); g.set("err", ""); let id = g.g("id").0; let fj: JsValue = f.as_str().into(); let run = async {
            let who = global("who").0; let save = |o: J| api_put(vec!["apiSave".into(), fj.clone(), id.clone(), o.0, who.clone()]);
            if !g.g("saved").yes() && use_act(&g) { let w = record(&g); if g.g("note").yes() { w.set("note", g.g("note").0) } let h = u32::from(!pending(&g).is_empty() || no_lap(&g)); let (hd, rr) = (hand_had(&g), cmp::result(&g)); if changed(&g, &w) { save(w).await? } let r = if hd { rr.copy() } else { o! { same: 0, diff: none(), skip: none(), none: "fill" } }; r.set("held", h); g.set("r", r.0); g.set("saved", true) }
            let nb = by_id(&g.s("id")); if g.g("note").yes() && nb.g("a").yes() && nb.g("a").g("note") != g.g("note") { let c = nb.g("a").copy(); c.set("note", g.g("note").0); save(c).await? }
            for u in &a { if !u.g("done").yes() { let r = attempt("shrink", &[u.g("f").0, (mark_ && (!g.g("stamped").yes() || pic::rot(u) != 0.0)).into(), u.g("rot").0, day_of(&g).into()])?.wait().await?; api_put(vec!["apiPhoto".into(), fj.clone(), id.clone(), u.n("slot").into(), pic::b64(&r.s("url")).into(), r.g("w").0, r.g("h").0, who.clone(), "v2".into()]).await?; u.set("done", true) } up.step() }
            for u in &a { if u.g("src").yes() && api(&["apiInboxDone".into(), u.g("src").0]).await.is_err() { let (x, y) = tally.get(); tally.set((x, y + 1)) } }
            let key = g.s("id"); global("cmpLog").set(&format!("{f}{key}"), o! { f: f.as_str(), n: format!("{}　{key}", by_id(&key).g("d").s("beam")), r: cmp::result(&g).0 }.0); let (x, y) = tally.get(); tally.set((x + 1, y)); if !global("upIds").strs().contains(&key) { global("upIds").push(key) } scrap(&every(&g)); Ok::<(), JsValue>(()) };
        if let Err(e) = run.await { g.set("err", format!("上傳失敗：{}", msg(e))) } Ok(()) } }).await; up.end();
    let er = gl.iter().filter(|g| g.g("err").yes()).count(); if er == 0 { for g in skip.iter().chain(&emptied()) { scrap(&every(g)) } } let (ok, stuck) = tally.get(); toast(&if er > 0 { format!("{ok} 支完成，{er} 支失敗，請再按一次上傳") } else { format!("已上傳 {ok} 支梁{}", if skip.is_empty() { String::new() } else { format!("，略過已經有照片的 {} 支", skip.len()) }) }, u8::from(er > 0)); if stuck > 0 { toast(&format!("{stuck} 張已上傳，但原檔還留在「待匯入照片」，請手動移走，避免重複匯入"), 1) }
    if gs("F") != f { return } if gs("V") != "photo" { if word && er == 0 { toast("照片都傳好了，請到「照片表」產生 Word", 0) } return } call("photo", &[]); if word && er == 0 { run(&r().g("make")) }
}
pub async fn api_put(a: Vec<JsValue>) -> Result<(), JsValue> { put(api(&a).await?); Ok(()) }

/// 這一頁：左邊匯入照片，右邊產生 Word 和白板
fn view() {
    if !has_beams(&pf()) { return crate::beam::nob("照片表") } let (f, b, beams) = (gs("F"), block(), global("beams").list()); let own = mine(); let sent = global("upIds").strs(); let checked = |l: &[J]| l.iter().filter(|b| b.g("a").yes()).count(); let up: Vec<J> = beams.iter().filter(|b| b.g("a").yes() && sent.contains(&b.g("d").s("id"))).cloned().collect(); let un = own.iter().filter(|b| !has_record(b)).count(); let op = |v: &str, t: String| txt("option", &t).a("value", v); let just = || (!up.is_empty()).then(|| op("up", format!("這次上傳的 {} 支", up.len())));
    let sc = el("select").c("input").a("id", "pS").k((just(), op("b", format!("{b} 已檢查的 {} 支", checked(&own))), op("", format!("{f}L 整層已檢查的 {} 支", checked(&beams))))); let wsc = el("select").c("input").a("id", "pW").k((just(), op("b", format!("{b} 全部 {} 支", own.len())), op("n", format!("{b} 手機還沒填的 {un} 支")), op("", format!("{f}L 整層 {} 支", beams.len()))));
    let key = format!("{f}{b}"); let mut out = global("OUTW"); if !out.yes() || !global("TD").yes() && out.s("k") != key { out = J(js(&el("div").c("grid out").css("gap:8px;margin-top:12px"))); out.set("k", key); set("OUTW", out.0.clone()) } let out2 = J(js(&el("div").c("grid out").css("gap:8px;margin-top:12px")));
    let done_of = |e: &El, up: Vec<J>| { let e = e.0.clone(); move || match val(&e).as_str() { "up" => up.clone(), v => { let l = if v == "b" { mine() } else { global("beams").list() }; l.into_iter().filter(|b| b.g("a").yes()).collect() } } }; let (rng, up1) = (Rc::new(done_of(&sc, up.clone())), up.clone()); let e = wsc.0.clone(); let wall = Rc::new(move || match val(&e).as_str() { "up" => up1.clone(), "n" => mine().into_iter().filter(|b| !has_record(b)).collect(), "b" => mine(), _ => global("beams").list() });
    fn press(b: El, o: J, l: Rc<dyn Fn() -> Vec<J>>, wb: &'static str) -> El { let e = J(js(&b)); b.on("click", move || { let (e, o, l) = (e.clone(), o.clone(), l()); spawn_local(async move { word::docx(e, o, l, wb).await }) }) } let main = btn("btn btn-primary", || {}).a("id", "bPh").k((ic("download"), "產生照片表 Word")); let light = btn("btn btn-primary", || {}).a("id", "bWb").k((ic("download"), "描寫版（淺灰實際值）")); let (m, w) = (J(js(&main)), J(js(&light)));
    let main = press(main, out.clone(), rng.clone(), ""); let light = press(light, out2.clone(), wall.clone(), "light"); let empty = press(btn("btn btn-soft", || {}).a("id", "bWb0").k((ic("download"), "空白版")), out2.clone(), wall, "blank");
    let send = |word: bool| move || { call("named", &[go(move || spawn_local(upload(word)))]); }; let (bx, prog, note) = (el("div").c("grid").css("gap:10px;margin-top:12px"), el("div").a("role", "status").css("margin-top:12px").flag("hidden", true), el("p").c("sub").a("role", "status").css("margin-top:8px")); let go_ = btn("btn btn-primary", send(true)).a("id", "bUp").css("margin-top:12px;width:100%;min-height:46px").k("上傳"); let go2 = btn("tool", send(false)).a("id", "bUp2").css("margin-top:8px").k("只上傳照片"); let cl = btn("btn btn-soft", from_cloud).a("id", "bCloud").k((ic("cloud"), "從雲端匯入"));
    let (o1, o2, rn, up2) = (out.clone(), out2.clone(), rng, up); let make = Closure::<dyn FnMut()>::new(move || { let (m, w, o1, o2, l, up) = (m.clone(), w.clone(), o1.clone(), o2.clone(), rn(), up2.clone()); spawn_local(async move { word::docx(m, o1, l, "").await; word::docx(w, o2, up, "light").await }) }).into_js_value(); set("R", o! { up: js(&bx), make: make, prog: js(&prog), go: js(&go_), go2: js(&go2), note: js(&note), cl: js(&cl) }.0);
    let file = el("input").a("type", "file").a("id", "fPh").a("accept", "image/*").flag("multiple", true); let e = file.0.clone(); let file = file.on("change", move || { if global("UP").yes() { set_val(&e, ""); return toast("照片還在上傳，傳完再選下一批", 1) } let l = js_sys::Array::from(&J(e.clone().into()).g("files").0); for f in l.iter() { add(f, JsValue::UNDEFINED) } set_val(&e, ""); judge("") });
    let head = el("div").c("titlerow").k((txt("h2", "匯入照片，自動對應梁").c("section-title"), el("div").c("row").css("gap:8px").k((el("label").c("btn btn-soft file").k((ic("image"), txt("span", "選照片（可多選）"), file)), cl))));
    let how = sub("把這一層的照片一次全部選進來，每支梁固定拍 3 張，依序是主筋、搭接與長度、箍筋。照片會自動轉正。系統只看第 3、6、9…張的白板決定是哪支梁，前兩張跟著它。數字有三種填法，任何一種填好都可以：填表、照片判讀、在下面的欄位直接填。沒填完的會帶你跳到那一欄，全部填好才能產生。").css("margin-top:8px"); let more = sub("大量照片：先放進雲端硬碟「梁筋自檢照片／待匯入照片」，再按「從雲端匯入」，一樣會自動判讀。上傳完成的原檔會移到「已匯入」。").css("margin-top:4px");
    let stamp = el("label").c("cbx").k((el("input").a("type", "checkbox").a("id", "stamp7").flag("checked", true), "在照片右下角加上日期（照片沒有拍攝時間就用檢查日期；已經印有日期的不會重複加）")); let left = el("section").c("card pad").k((head, call("oxBar", &[]), how, more, note)).k((stamp, prog, bx, go_, go2)); let range = |s: El| el("label").c("fl").css("margin:10px 0 12px").k(("範圍", s));
    let right = el("section").c("card pad").k((txt("h2", "自主檢查照片表").c("section-title"), range(sc), main, out, call("wordBtn", &["梁".into()]))).k((txt("h2", "產生自檢白板").c("section-title").css("margin-top:24px"), range(wsc), el("div").c("row").css("gap:8px;flex-wrap:wrap").k((empty, light)), sub("空白版：實際欄全空，現場手寫。描寫版：手機填過的實際值印成淺灰色，照著描；沒填的留空。").css("margin-top:8px"), out2));
    let Some(root) = find("main") else { return }; El(root).fill((call("picks", &["照片表".into()]), el("div").c("grid two").k((left, right)))); draw()
}
/// 柱、版、模板的照片表
fn other() {
    let k = gs("PHK"); set("KIND", k.as_str()); let f = pf(); if !global("XD").g("parts").g(&f).yes() { call("xwait", &["照片表".into()]); return } let p = global("PART").g(&k); let (t, u) = (p.s("t"), p.s("u")); let n = crate::part::all(&k, &f).iter().filter(|i| i.rec.yes()).count(); let doc_ = |c: &str, id: &str, two: bool| { let b = btn(c, || {}).a("id", id); let e = js(&b); b.on("click", move || { let mut a = vec![e.clone()]; if two { a.push(true.into()) } call("pdocx", &a); }) };
    let range = el("p").c("sub num").css("margin:10px 0 12px").t(&format!("範圍：{} {} {t}，已檢查的 {n} {u}。格式和公司的自主檢查照片一樣，一{u}一頁。", crate::rules::flr(&f, &k), block())); let row = el("div").c("row").css("gap:8px;flex-wrap:wrap").k((doc_("btn btn-primary", "pDoc", false).k((ic("download"), "產生照片表 Word")), k.starts_with('鋁').then(|| doc_("btn btn-soft", "pDoc2", true).k("鋁模柱、牆合成一份"))));
    let right = el("section").c("card pad").k((txt("h2", "自主檢查照片表").c("section-title"), range, row, call("xout", &[format!("part{k}").into()]), call("wordBtn", &[k.as_str().into()]), call("pboard", &[]))); let Some(root) = find("main") else { return }; El(root).fill((call("xpicks", &["照片表".into()]), el("div").c("grid two").k((bulk::view(), right))))
}
pub fn page() {
    let k = gs("PHK"); let f = pf(); if k != "梁" && !global("XD").g("parts").g(&f).yes() && !global("XE").g(&f).yes() && call("b3busy", &[]).yes() { set("KIND", k); call("xneed", &[f.into()]); return } if k == "梁" { view() } else { other() }
    if let Some(h) = find("main").and_then(|m| m.first_element_child()) { if let Ok(p) = call("phPills", &[]).0.dyn_into::<web_sys::Node>() { let _ = h.after_with_node_1(&p); } } call("b3photo", &[]);
}
