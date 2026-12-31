//! 柱、版、模板的整批照片：分組、對應位置、確認、上傳
use crate::{boards, dom::*, host::*, o, part, pic, read, rules::{self, flr, Item}, vision, words};
use js_sys::Function;
use std::collections::BTreeMap;
use wasm_bindgen::{closure::Closure, JsCast, JsValue};
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlElement;

const NULL: JsValue = JsValue::NULL;
fn spec(k: &str) -> J { global("PART").g(k) }
fn data(f: &str) -> J { global("XD").g("parts").g(f) }
fn go_later(f: impl std::future::Future<Output = ()> + 'static) { spawn_local(f) }
fn none() -> JsValue { arr::<JsValue>([]) }
fn uploading() -> bool { global("BUP").yes() }
/// 上傳中就提醒，不讓人再選照片
fn hold() -> bool { if uploading() { toast("照片還在上傳，傳完再選下一批", 1); true } else { false } }
pub fn next_id(k: &str) -> f64 { let n = global(k).num() + 1.0; set(k, n); n }

/// 目前工項、樓層的這一批；鋁模柱和鋁模牆同一批
pub fn batch() -> J {
    let (kind, f, all) = (gs("KIND"), pf(), global("BU")); let al = kind.starts_with('鋁'); let k = format!("{}|{f}", if al { "鋁" } else { &kind });
    if !all.g(&k).yes() { let ks = if al { vec!["鋁柱".to_string(), "鋁牆".into()] } else { vec![kind.clone()] }; all.set(&k, o! { key: k.as_str(), f: f, ks: arr(ks), n: spec(&kind).g("ph").n("length"), ups: none(), G: none(), day: "" }.0) } all.g(&k)
}
fn is_cur(s: &J) -> bool { batch() == *s }
/// 可以對應的位置：兩棟一起，板子上寫哪個就是哪個
#[derive(Clone)] pub struct Pos { pub k: String, pub block: String, pub name: String, pub loc: String, x: J, y: J, d: J, pub rec: J }
impl Pos { pub fn id(&self) -> String { format!("{}|{}", self.k, self.name) } }
pub fn spots(s: &J) -> Vec<Pos> { s.g("ks").strs().iter().flat_map(|k| of_kind(s, k, None)).collect() }
fn of_kind(s: &J, k: &str, only: Option<&str>) -> Vec<Pos> {
    let f = s.s("f"); let x = data(&f); if !x.yes() { return vec![] } let mut out: Vec<Pos> = if spec(k).s("by") == "col" { let (gx, gy) = (global("GX"), global("GY")); x.g("cols").list().into_iter().filter(|c| only.is_none_or(|n| c.s("name") == n)).map(|c| Pos { k: k.into(), block: c.s("block"), name: c.s("name"), loc: format!("X{}/Y{}", c.s("gx"), c.s("gy")), x: gy.g(&c.s("gy")), y: gx.g(&c.s("gx")), d: c.g("d"), rec: J(NULL) }).collect() }
        else { call("bays", &[f.into()]).list().into_iter().filter(|b| only.is_none_or(|n| b.s("name") == n)).map(|b| Pos { k: k.into(), block: b.s("block"), name: b.s("name"), loc: String::new(), x: J(((b.n("x0") + b.n("x1")) / 2.0).into()), y: J(((b.n("y0") + b.n("y1")) / 2.0).into()), d: J(JsValue::UNDEFINED), rec: J(NULL) }).collect() };
    let l: Vec<(J, String, String)> = x.g("list").list().into_iter().filter(|r| r.s("kind") == k).map(|r| { let (b, n) = (r.s("block"), r.s("name")); (r, b, n) }).collect(); for p in &mut out { if let Some(r) = l.iter().find(|r| r.1 == p.block && r.2 == p.name) { p.rec = r.0.clone() } } out
}
fn at(s: &J, g: &J) -> Option<Pos> { let p = g.s("pos"); let (k, n) = p.split_once('|')?; if !s.g("ks").strs().iter().any(|x| x == k) { return None } of_kind(s, k, Some(n)).into_iter().next() }
/// 照片上要量的欄位
pub fn measured(k: &str) -> Vec<J> { spec(k).g("f").list().into_iter().filter(|f| f.at(7).yes()).collect() }
fn live(g: &J) -> Vec<J> { g.g("ups").list().into_iter().filter(|u| !u.g("off").yes()).collect() }
fn groups(s: &J) -> Vec<J> { s.g("G").list().into_iter().filter(|g| !live(g).is_empty()).collect() }
fn ready(g: &J) -> bool { g.g("ups").list().iter().all(|u| u.g("off").yes() || u.n("st") == 2.0) }
fn sort_name(u: &J) -> String { let n = u.s("sn"); if n.is_empty() { u.g("f").s("name") } else { n } }
fn order(u: &J) -> f64 { let n = u.n("so"); if n.is_nan() || n == 0.0 { u.n("id") } else { n } }
fn key_of(a: &[J]) -> String { a.iter().map(|u| u.s("id")).collect::<Vec<_>>().join(".") }
fn regroup(s: &J) {
    let nat = global("NAT"); let mut ups = s.g("ups").list(); ups.sort_by(|a, b| nat.m("compare", &[sort_name(a).into(), sort_name(b).into()]).num().total_cmp(&0.0).then(order(a).total_cmp(&order(b)))); s.set("ups", arr(ups.iter().map(|u| u.0.clone())));
    let old = s.g("G").list(); let g: Vec<JsValue> = ups.chunks(s.n("n").max(1.0) as usize).enumerate().map(|(i, a)| { let key = key_of(a); let g = old.iter().rfind(|g| g.s("key") == key).cloned().unwrap_or_else(|| o! { key: key, ups: arr(a.iter().map(|u| u.0.clone())), st: 0, k: "", pos: "", sure: false, val: obj().0, vq: obj().0, vok: obj().0, use: obj().0, day: "", err: "" }); g.set("no", i as f64 + 1.0); g.0 }).collect(); s.set("G", arr(g));
}
fn new_up(f: &JsValue) -> J { o! { id: next_id("BSEQ"), f: f.clone(), rot: 0, th: NULL, st: 0 } }
pub fn add(s: &J, files: &[JsValue], ids: Option<&[String]>) { let l = s.g("ups"); for (i, f) in files.iter().enumerate() { let u = new_up(f); if let Some(d) = ids { u.set("src", d[i].as_str()) } l.push(u.0) } regroup(s); draw(); read_all(s); }
/// 從雲端「待匯入照片」拿一張
pub async fn fetch(x: &J) -> Result<J, JsValue> { let n = (x.n("size") / 6e6).ceil().max(1.0); let mut bs: Vec<JsValue> = vec![]; let mut k = 0.0; while k < n { let s = api(&["apiInboxGet".into(), x.g("id").0, k.into()]).await?.str(); bs.push(bytes(&s)?); k += 1.0 } Ok(make("File", &[arr(bs), x.g("name").0, o! { type: x.g("type").0, lastModified: 0 }.0])) }
pub fn bytes(b64: &str) -> Result<JsValue, JsValue> { let t = web_sys::window().unwrap().atob(b64)?; Ok(js_sys::Uint8Array::from(&t.chars().map(|c| c as u8).collect::<Vec<u8>>()[..]).into()) }
pub async fn viewable(f: &J) -> bool { attempt("canShow", &[f.0.clone()]).ok().map(|p| p.wait()).map(|p| async { p.await.is_ok_and(|v| v.yes()) }).unwrap().await }
pub fn say(b: &J, t: &str) { b.g("lastChild").set("textContent", t) }
fn from_cloud(s: J, b: J) {
    go_later(async move {
        let got = std::rc::Rc::new(std::cell::RefCell::new((vec![], vec![], 0))); let (g2, s2, b2) = (got.clone(), s.clone(), b.clone());
        let r = busy(&b.0, "讀取資料夾…", async move {
            let r = api(&["apiInbox".into()]).await?; let has: Vec<String> = s2.g("ups").list().iter().map(|u| u.s("src")).collect(); let l: Vec<J> = r.g("files").list().into_iter().filter(|x| { let id = x.s("id"); !s2.g("rm").g(&id).yes() && !has.contains(&id) && !call("upName", &[x.g("name").0]).yes() }).take(300).collect();
            for (i, x) in l.iter().enumerate() { say(&b2, &format!("讀取 {} / {}", i + 1, l.len())); let f = fetch(x).await?; let ok = viewable(&f).await; let mut g = g2.borrow_mut(); if ok { g.0.push(f.0); g.1.push(x.s("id")) } else { g.2 += 1 } } Ok(NULL)
        }).await;
        match r { Ok(_) => { let (fs, ids, bad) = got.take(); if !fs.is_empty() { add(&s, &fs, Some(&ids)) } toast(&format!("{}{}", if fs.is_empty() { "「待匯入照片」裡沒有可以帶入的照片".into() } else { format!("已帶入 {} 張", fs.len()) }, if bad > 0 { format!("，{bad} 張打不開，請改存 JPG") } else { String::new() }), u8::from(fs.is_empty() || bad > 0)) } Err(e) => toast(&format!("匯入失敗：{}", msg(e)), 1) }
    })
}

/// 讀照片：每張對板子、轉正、切出手寫的格子
async fn read_one(s: &J, u: &J) {
    let run = async {
        let im = pic::load(u.g("f")).await?; u.set("day", pic::exif(&u.g("f")).await); let r = match attempt("bfind", &[im.0.clone(), s.g("ks").0]) { Ok(p) => p.wait().await.unwrap_or(J(NULL)), Err(_) => J(NULL) }; let ink = obj(); u.set("ink", ink.0.clone());
        if r.yes() && r.n("c") >= global("BOK").num() {
            let (k, q) = (r.s("k"), r.g("q")); u.set("k", k.as_str()); if !u.g("man").yes() { u.set("rot", r.g("rot").0) } let c = global("CELL").g(&k);
            for f in c.keys() { if f == "pen" || f == "line" { continue } let id = f == "id"; let x = J(vision::inkCell(im.0.clone(), q.0.clone(), c.g(&f).0, &c.s("pen"), if id { 120.0 } else { 110.0 }, !id)); let b = c.g("line").g(&f); if b.yes() { x.set("wide", read::wide(&im, &q, &b)) } ink.set(&f, x.0) }
            u.set("bd", pic::flat(&im, &q, [0.0, 0.0, 1.0, 1.0], 900.0, 0.72)); u.set("cel", read::cells(&im, &q, &k).0)
        }
        let g = s.g("G").list().into_iter().find(|g| g.g("ups").list().contains(u)); if !g.is_some_and(|g| g.g("ups").list().iter().any(|x| x.g("dyo").yes())) && attempt("oxReady", &[])?.wait().await.is_ok_and(|v| v.yes()) { if let Ok(d) = read::day(&im, pic::rot(u)).await { u.set("dyo", d) } }
        let t = pic::turn(&im, pic::rot(u)); let (w, h) = (t.n("naturalWidth"), t.n("naturalHeight")); let (c, x) = pic::canvas(640.0, pic::round(640.0 * h * 0.13 / (w * 0.5))); pic::paint(&x, &t, &[w * 0.5, h * 0.86, w * 0.5, h * 0.13, 0.0, 0.0, 640.0, c.n("height")]); u.set("strip", c.0); u.set("th", pic::thumb(&im, pic::rot(u), None)); Ok::<(), JsValue>(())
    };
    if let Err(e) = run.await { u.set("bad", msg(e)) } u.set("st", 2)
}
fn waiting(u: &J) -> bool { !(u.n("st") > 0.0) && !u.g("off").yes() }
/// 一組都好了再一起辨識
fn read_all(s: &J) {
    if s.g("run").yes() { return } let n = boards::workers().n("n").clamp(1.0, 3.0) as usize; let s2 = s.clone(); s.set("run", 1);
    go_later(async move {
        let s = s2; let q = std::rc::Rc::new(std::cell::RefCell::new(vec![]));
        let lanes = arr((0..n).map(|_| { let (s, q) = (s.clone(), q.clone()); later(async move { loop { let Some(u) = s.g("ups").list().into_iter().find(waiting) else { return Ok(NULL) }; u.set("st", 1); read_one(&s, &u).await; summary(&s); if let Some(g) = s.g("G").list().into_iter().find(|g| g.g("ups").list().contains(&u)) { if !live(&g).is_empty() && ready(&g) && g.n("st") == 0.0 { g.set("st", 1); let (s, g) = (s.clone(), g); q.borrow_mut().push(later(async move { recognise(s, g).await; Ok(NULL) })) } } } }) }));
        let _ = J(js_sys::Promise::all(&lanes).into()).wait().await; let l = arr(q.take()); let _ = J(js_sys::Promise::all(&l).into()).wait().await; s.set("run", NULL); if s.g("ups").list().iter().any(waiting) { return read_all(&s) }
        for g in groups(&s) { if g.n("st") == 0.0 && ready(&g) { g.set("st", 1); go_later(recognise(s.clone(), g)) } } if J(doc().active_element().map_or(NULL, Into::into)).m("closest", &["#bUp7".into()]).yes() { summary(&s) } else { draw() }
    })
}
/// 雲端辨識一次最多三組
struct Turn; thread_local! { static BUSY: std::cell::RefCell<(usize, std::collections::VecDeque<Function>)> = std::cell::RefCell::default(); }
impl Turn { async fn take() -> Turn { if BUSY.with(|b| b.borrow().0 >= 3) { let p = js_sys::Promise::new(&mut |ok, _| BUSY.with(|b| b.borrow_mut().1.push_back(ok))); let _ = J(p.into()).wait().await; } else { BUSY.with(|b| b.borrow_mut().0 += 1) } Turn } }
impl Drop for Turn { fn drop(&mut self) { if let Some(f) = BUSY.with(|b| { let mut b = b.borrow_mut(); let f = b.1.pop_front(); if f.is_none() { b.0 -= 1 } f }) { let _ = f.call0(&NULL); } } }
/// 一組照片排成一張圖去辨識：每張照片的編號、量測值，加上右下角印的日期
fn strip(g: &J) -> J {
    let k = g.s("k"); let a = live(g); let mut r: Vec<(String, J)> = vec![]; let fields: Vec<String> = global("CELL").g(&k).keys();
    for (i, u) in a.iter().rev().enumerate() { if !u.g("ink").yes() || u.s("k") != k { continue } for f in &fields { let q = u.g("ink").g(f); if !q.yes() || !(q.n("n") > 0.0035) { continue } r.push((format!("=== {} {} ===", if f == "id" { "NO".into() } else { f.to_uppercase() }, i + 1), q.g("c"))); if q.g("raw").yes() { r.push((format!("=== {} {} ===", f.to_uppercase(), i + 4), q.g("wide").some().unwrap_or(q.g("raw")))) } } }
    for (i, u) in a.iter().enumerate() { if u.g("strip").yes() { r.push((format!("=== DAY {} ===", i + 1), u.g("strip"))) } }
    let h = r.iter().fold(20.0, |s, x| s + x.1.n("height") + 96.0); let (c, x) = pic::canvas(1100.0, h); let n = pic::n; x.set("fillStyle", "#fff"); x.m("fillRect", &[n(0.0), n(0.0), n(1100.0), n(h)]); let mut y = 20.0; for (t, p) in r { x.set("fillStyle", "#000"); x.set("font", "bold 40px Arial"); x.m("fillText", &[t.into(), n(60.0), n(y + 44.0)]); pic::paint(&x, &p, &[90.0, y + 62.0]); y += p.n("height") + 96.0 } c
}
async fn recognise(s: J, g: J) {
    let tk = { let t = g.n("tk"); if t.is_nan() { 1.0 } else { t + 1.0 } }; g.set("tk", tk); let same = |g: &J| g.n("tk") == tk; let l = live(&g); g.set("k", l.iter().rev().find(|u| u.g("k").yes()).map_or(String::new(), |u| u.s("k")));
    for u in &l { if !g.g("day").yes() { let d = u.g("day").some().unwrap_or(u.g("dy")).str(); if !d.is_empty() { g.set("day", d.replace('/', "-")) } } } let ks = s.g("ks").strs(); if !g.g("k").yes() && ks.len() == 1 { g.set("k", ks[0].as_str()) }
    let done = global("OX").n("st") == 2.0 && !g.g("ox").yes() && read::group(&s, &g, &l).await.unwrap_or(false);
    if !done && same(&g) { let r = { let _t = Turn::take().await; match attempt("ocr", &[pic::b64(&pic::jpg(&strip(&g), 0.9)).into(), 0.into()]) { Ok(p) => p.wait().await, Err(e) => Err(e) } }; if same(&g) { match r { Ok(t) => parse(&s, &g, &t.str(), &l), Err(e) => g.set("why", format!("文字辨識沒有成功（{}），請自己選位置", msg(e))) } } }
    if !same(&g) { return } g.set("st", 2); for u in &l { u.set("strip", NULL); u.set("cel", NULL) } if part_page() && is_cur(&s) { redraw(&s, &g) }
}
fn part_page() -> bool { let v = gs("V"); v == "part" || v == "photo" && gs("PHK") != "梁" }
/// 雲端讀到的字 → 位置、量測值、日期
fn parse(s: &J, g: &J, t: &str, lv: &[J]) {
    let sec = words::sections(t); g.set("txt", t); let k = g.s("k"); let l: Vec<Pos> = spots(s).into_iter().filter(|p| p.k == k).collect(); let col = !k.is_empty() && spec(&k).s("by") == "col"; let secs: Vec<Vec<String>> = (1..4).filter_map(|i| sec.get(&format!("NO{i}"))).map(|a| words::clean(a, col)).filter(|a| !a.is_empty()).collect();
    let all = s.g("G").list(); let prev = all.iter().position(|x| x == g).and_then(|i| i.checked_sub(1)).map(|i| all[i].s("pos")).unwrap_or_default(); let want = prev.split_once('|').and_then(|p| l.iter().position(|x| x.name == p.1)).map(|i| i + 1).filter(|i| *i < l.len());
    let r = if k.is_empty() { None } else { words::pick(&l.iter().map(|p| words::code(&p.k, &p.name)).collect::<Vec<_>>(), &secs, want) };
    if let Some(m) = &r { if !m.two.is_empty() { g.set("note", read::mixed(&m.two.iter().map(|i| l[*i].name.as_str()).collect::<Vec<_>>())) } }
    match &r { Some(m) if !g.g("pick").yes() => { g.set("pos", l[m.p].id()); g.set("sure", m.sure) } _ => if !g.g("pos").yes() { g.set("why", if !k.is_empty() && !secs.is_empty() { "板子上的編號讀不出來，請選位置" } else { "照片裡沒有認出自檢板，請選位置" }) } }
    if !k.is_empty() { for f in measured(&k) { let key = f.at(0).str(); let a: Vec<u32> = (1..7).flat_map(|i| sec.get(&format!("{}{i}", key.to_uppercase())).map(|l| words::nums(l, &f)).unwrap_or_default()).collect(); if a.is_empty() || g.g("ty").g(&key).yes() { continue } let mut c: BTreeMap<u32, usize> = BTreeMap::new(); for v in &a { *c.entry(*v).or_default() += 1 } let mut o: Vec<(u32, usize)> = c.into_iter().collect(); o.sort_by_key(|x| (std::cmp::Reverse(x.1), a.iter().position(|v| *v == x.0))); read::value(g, &key, &o[0].0.to_string(), o.len() > 1 && o[0].1 < o[1].1 * 3) } }
    let ds: Vec<String> = (1..4).map(|i| words::date(sec.get(&format!("DAY{i}")).map_or(&[], |v| v))).collect(); for (u, d) in lv.iter().zip(&ds) { if !d.is_empty() { u.set("dy", d.as_str()) } } read::stamp(lv); if !g.g("day").yes() { g.set("day", ds.into_iter().find(|d| !d.is_empty()).unwrap_or_default()) }
}

/* 還沒完成的地方，順序就是跳過去的順序 */
fn has_all(s: &J, g: &J) -> bool { at(s, g).is_some_and(|p| has(&p, g)) }
fn has(p: &Pos, g: &J) -> bool { p.rec.yes() && !g.g("over").yes() && (0..spec(&p.k).g("ph").n("length") as u32).all(|i| p.rec.g("photos").at(i).yes()) }
fn value(p: Option<&Pos>, g: &J, k: &str) -> String { let h = p.map(|p| p.rec.g("a").s(k)).unwrap_or_default(); if !h.is_empty() && !g.g("use").g(k).yes() { h } else { g.g("val").s(k) } }
/// 要存的內容；上傳前也用它看有沒有不符
fn record(s: &J, g: &J, p: &Pos) -> J {
    let r = &p.rec; let or = |l: &[J]| l.iter().find(|v| v.yes()).map_or(JsValue::from(""), |v| v.0.clone()); let (d, a) = (obj(), obj()); let id = if r.none() { r.0.clone() } else { r.g("id").0 }; let x = o! { id: id, kind: p.k.as_str(), block: p.block.as_str(), name: p.name.as_str(), loc: p.loc.as_str(), x: p.x.0.clone(), y: p.y.0.clone() };
    x.set("date", if r.g("date").yes() { r.g("date").0 } else if g.g("day").yes() { g.g("day").0 } else { s.g("day").0 }); x.set("who", if r.g("who").yes() { r.g("who").0 } else { global("who").0 }); x.set("note", or(&[g.g("note"), r.g("note")])); x.set("d", d.0.clone()); x.set("a", a.0.clone());
    for q in spec(&p.k).g("f").list() { let k = q.at(0).str(); let v = or(&[r.g("d").g(&k), p.d.g(&k), q.at(4)]); d.set(&k, v.clone()); a.set(&k, if q.at(7).yes() { value(Some(p), g, &k).into() } else if r.g("a").g(&k).yes() { r.g("a").g(&k).0 } else if J(v.clone()).yes() { if q.at(3).str() == "ok" { "符合".into() } else { v } } else { "".into() }) } x
}
fn is_num(v: &str) -> bool { let n = rules::num(v); n.is_finite() && n > 0.0 }
type Todo = (String, String);
fn todo(s: &J, g: &J) -> Vec<Todo> {
    let t = |a: &str, b: &str| (a.to_string(), b.to_string()); if g.n("st") < 2.0 { return vec![t("wait", "還在讀照片")] } let Some(p) = at(s, g) else { return vec![t("pos", "選位置")] }; if has(&p, g) { return vec![] }
    let mut o = vec![]; let lv = live(g); let pos = g.s("pos"); if let Some(d) = groups(s).iter().find(|x| *x != g && x.s("pos") == pos && !has_all(s, x)) { o.push(t("pos", &format!("和第 {} 組選到同一個位置", d.s("no")))) } else if !g.g("sure").yes() { o.push(t("ok", "確認位置")) }
    let n = s.n("n") as usize; if lv.len() < n { o.push(t("few", &format!("少 {} 張照片", n - lv.len()))) } for u in &lv { if u.g("bad").yes() { o.push(t("bad", "有照片打不開")) } }
    for f in measured(&p.k) { let i = Item::of(&f); let v = value(Some(&p), g, &i.k); let k = format!("v_{}", i.k); let ok = g.g("vok").g(&i.k).yes(); if v.is_empty() { o.push((k, format!("填{}", i.name))) } else if !is_num(&v) { o.push((k, format!("{}要填數字", i.name))) } else if !ok && g.g("vq").g(&i.k).yes() && !(p.rec.yes() && p.rec.g("a").g(&i.k).yes()) { o.push((k, format!("確認{}", i.name))) } else if !ok && !i.meet(&i.std.str(), &v) { o.push((k, format!("{} {v} 不符設計，請確認", i.name))) } }
    let x = record(s, g, &p); if !rules::off(&p.k, &x).is_empty() && !x.g("note").yes() { o.push(t("note", "不符設計，請填缺失說明")) } if !(g.g("day").yes() || p.rec.g("date").yes() || s.g("day").yes()) { o.push(t("day", "填檢查日期")) } o
}
fn todos(s: &J) -> Vec<(J, Todo)> { groups(s).into_iter().flat_map(|g| todo(s, &g).into_iter().map(move |p| (g.clone(), p)).collect::<Vec<_>>()).collect() }
fn flash(e: Option<HtmlElement>) { if let Some(e) = e { call("flash", &[e.into()]); } }
fn jump(x: &(J, Todo)) { if x.1.0 == "day" { return flash(find("#bDay").and_then(|d| d.closest("label").ok().flatten()).map(|l| l.unchecked_into())) } let Some(c) = card_of(&x.0) else { return }; let n = c.query_selector(&format!("[data-b=\"{}\"]", x.1.0)).ok().flatten().map(|e| e.unchecked_into()); flash(n.or(Some(c))); toast(&format!("第 {} 組：{}", x.0.s("no"), x.1.1), 1) }
fn card_of(g: &J) -> Option<HtmlElement> { find(&format!("#bUp7 [data-g=\"{}\"]", g.s("key"))) }
fn bar(pct: f64) -> El { el("div").c("prog").k(el("i").css(&format!("width:{}%", J(pct.into()).str()))) }
fn hide(q: &str, on: bool) { if let Some(e) = find(q) { e.set_hidden(on) } }
/// 進度和最下面的大按鈕
fn summary(s: &J) {
    let Some(b) = find("#bSum") else { return }; if !is_cur(s) { return } let b = El(b); let ups = s.g("ups").list(); if ups.is_empty() { b.fill(()); return hide("#bGo", true) }
    let a: Vec<&J> = ups.iter().filter(|u| !u.g("off").yes()).collect(); let (n, d) = (a.len(), a.iter().filter(|u| u.n("st") == 2.0).count()); let g = groups(s); let off = ups.len() - n; if n == 0 { b.fill(txt("div", &format!("這批 {off} 張照片都移除了")).c("num")); return hide("#bGo", true) }
    let rd = g.iter().filter(|g| g.n("st") == 2.0).count(); let h = g.iter().filter(|g| has_all(s, g)).count(); let done = rd == g.len(); let p = if done { Some(todos(s)) } else { None }; hide("#bGo", false);
    b.fill(if done { txt("div", &format!("共 {n} 張、{} 組{}{}", g.len(), if h > 0 { format!("，其中 {h} 組已經有照片不重傳") } else { String::new() }, if off > 0 { format!("。已移除 {off} 張，不會上傳") } else { String::new() })).c("num") } else { el("div").k((txt("div", &format!("判讀中：照片 {d} / {n} 張，已對應 {rd} / {} 組", g.len())).c("num"), bar((d + rd) as f64 / (n + g.len()) as f64 * 100.0))) });
    if let Some(e) = find("#bGo") { let m = g.len() - h; J(e.clone().into()).set("disabled", !done || m == 0); let left = p.as_ref().map_or(0, Vec::len); let _ = e.set_attribute("data-left", &if done { left.to_string() } else { String::new() }); e.set_text_content(Some(&if !done { "判讀中…".into() } else if m == 0 { "這批都已經有照片了".into() } else if left > 0 { format!("還有 {left} 處沒完成，按這裡帶你去填") } else { format!("上傳 {m} 組，並產生 Word") })) }
}
fn redraw(s: &J, g: &J) { if let Some(c) = card_of(g) { let _ = c.replace_with_with_node_1(&card(s, g).0); } summary(s) }

/* 移除照片：原位留空格，組別和後面照片的編號都不動；讀過的數字用剩下的照片重算，人選過、填過的不動 */
fn reread(s: &J, g: &J) {
    let t = g.n("tk"); g.set("tk", if t.is_nan() { 1.0 } else { t + 1.0 }); for k in ["err", "note", "why", "day"] { g.set(k, "") }
    if !live(g).is_empty() { let (v, q, u, r) = (obj(), obj(), obj(), obj()); for k in g.g("ty").keys() { v.set(&k, g.g("val").g(&k).0); q.set(&k, 1); u.set(&k, g.g("use").g(&k).0); r.set(&k, g.g("read").g(&k).0) } g.set("st", 0); g.set("val", v.0); g.set("vok", q.0); g.set("use", u.0); g.set("read", r.0); g.set("vq", obj().0); if !g.g("pick").yes() { g.set("pos", ""); g.set("sure", false) } } draw(); read_all(s)
}
fn drop(s: &J, g: &J, l: &[J], how: &str) { let redo = how != "g" && l.iter().any(|u| u.s("off") != "g" && (u.g("k").yes() || u.n("st") < 2.0)); for u in l { u.set("off", how) } if redo && !live(g).is_empty() { reread(s, g) } else { draw(); if how.is_empty() { read_all(s) } } }
fn skip(s: &J, l: &[J]) { if !s.g("rm").yes() { s.set("rm", obj().0) } for u in l { if u.g("off").yes() && u.g("src").yes() { s.g("rm").set(&u.s("src"), 1) } } }
fn patch(s: &J, g: &J, i: usize, f: JsValue) {
    let l = g.g("ups"); let a = l.list(); let old = a.get(i); let Some(p) = old.or(a.last()) else { return }; let u = new_up(&f); u.set("sn", sort_name(p)); let all = s.g("ups"); let pos = all.list().iter().position(|x| x == p).unwrap_or(0) as u32;
    if let Some(o) = old { u.set("so", order(o)); skip(s, &[o.clone()]); all.set(&pos.to_string(), u.0.clone()); l.set(&i.to_string(), u.0) } else { all.m("splice", &[(pos + 1).into(), 0.into(), u.0.clone()]); l.push(u.0) } g.set("key", key_of(&l.list())); reread(s, g)
}
fn shift(s: &J, g: &J) { let mine = g.g("ups").list(); skip(s, &mine); s.set("ups", arr(s.g("ups").list().into_iter().filter(|u| !u.g("off").yes() || !mine.contains(u)).map(|u| u.0))); regroup(s); draw(); read_all(s); toast(&format!("第 {} 組起重新分組，前面的沒有動", g.s("no")), 0) }
/// 空格：可以補一張，或復原移除的那張
pub fn hole(t: &str, name: &str, add: Option<Box<dyn Fn(JsValue)>>, back: Option<Box<dyn FnMut()>>) -> El {
    let label = if t.is_empty() { name } else { t }; let f = add.map(|add| { let i = el("input").a("type", "file").a("accept", "image/*").a("aria-label", &format!("補 {label}")); let j = i.0.clone(); i.on("change", move || { let x = J(j.clone().into()).g("files").at(0); if x.yes() { add(x.0) } }) });
    el("div").c("g3i").a("data-b", if f.is_some() { "few" } else { "off" }).k(((!t.is_empty()).then(|| txt("b", t).c("sub num")), el("div").c("hole").k((txt("b", if back.is_some() { "已移除" } else { "缺照片" }), txt("span", name).c("sub"))), el("div").c("row").k((f.map(|f| el("label").c("tool file").k((txt("span", "補照片"), f))), back.map(|b| btn("tool", b).t("復原"))))))
}
/// 整組移除後留下的一列
pub fn gone(no: &str, name: &str, key: &str, back: impl FnMut() + 'static) -> El { el("section").c("gone").a("data-g", key).k((el("span").k((txt("b", &format!("第 {no} 組")), format!("{}　已移除", if name.is_empty() { String::new() } else { format!("　{name}") }))), btn("tool", back).t("復原"))) }
fn photo(s: &J, g: &J, i: usize) -> El {
    let l = g.g("ups").list(); let n = s.n("n"); let t = format!("照片 {}", (g.n("no") - 1.0) * n + i as f64 + 1.0); let u = l.get(i).cloned(); let kind = if g.g("k").yes() { g.s("k") } else { s.g("ks").at(0).str() }; let name = spec(&kind).g("ph").at(i as u32).str();
    let Some(u) = u.clone().filter(|u| !u.g("off").yes()) else { let (s1, g1) = (s.clone(), g.clone()); let add: Option<Box<dyn Fn(JsValue)>> = (i <= l.len()).then(|| Box::new(move |f| patch(&s1, &g1, i, f)) as _); let back = u.map(|u| { let (s, g) = (s.clone(), g.clone()); Box::new(move || drop(&s, &g, std::slice::from_ref(&u), "")) as Box<dyn FnMut()> }); return hole(&t, &name, add, back) };
    let (th, file, bad) = (u.s("th"), u.g("f").s("name"), u.g("bad").yes()); let (u1, u2, u3, s2, g2, s3, g3) = (u.clone(), u.clone(), u.clone(), s.clone(), g.clone(), s.clone(), g.clone());
    let view = btn("shot", move || if u1.g("th").yes() { pic::big(&u1) }).a("aria-label", &format!("放大 {file}")); let view = if th.is_empty() { view.k(ic("image")) } else { view.k(el("img").a("src", &th).a("alt", "").a("loading", "lazy")) };
    el("div").c("g3i").k((txt("b", &t).c("sub num"), view, (bad || u.n("st") < 2.0).then(|| txt("span", if bad { "打不開，請移除或補一張" } else { "讀取中…" }).c("sub").a("data-b", if bad { "bad" } else { "wait" })), el("div").c("row").k((btn("tool", move || drop(&s2, &g2, std::slice::from_ref(&u2), "p")).a("aria-label", &format!("移除 {file}")).k((ic("trash"), "移除")), (!th.is_empty()).then(|| btn("tool", move || spin(&u3, { let (s, g) = (s3.clone(), g3.clone()); move || redraw(&s, &g) })).a("aria-label", &format!("把 {file} 轉 90 度")).k("轉 90°"))))))
}
/// 人工轉 90 度
pub fn spin(u: &J, then: impl FnOnce() + 'static) { u.set("rot", (pic::rot(u) + 90.0) % 360.0); u.set("man", true); let u = u.clone(); go_later(async move { if let Ok(im) = pic::load(u.g("f")).await { u.set("th", pic::thumb(&im, pic::rot(&u), None)); then() } }) }
fn card(s: &J, g: &J) -> El {
    let (no, lv, p) = (g.s("no"), live(g), at(s, g)); let key = g.s("key"); let again = { let (s, g) = (s.clone(), g.clone()); move || redraw(&s, &g) };
    if lv.is_empty() { let (s, g) = (s.clone(), g.clone()); return gone(&no, p.as_ref().map_or("", |p| &p.name), &key, move || { let all = g.g("ups").list(); let l: Vec<J> = all.iter().filter(|u| u.s("off") == "g").cloned().collect(); drop(&s, &g, if l.is_empty() { &all } else { &l }, "") }) }
    let todo = todo(s, g); let has = p.as_ref().is_some_and(|p| has(p, g)); let st = g.n("st"); let badge = if st < 2.0 { ("判讀中", "badge-mut") } else if has { ("已經有照片", "badge-mut") } else if let Some(t) = todo.first() { (t.1.as_str(), "badge-warn") } else { ("已對應", "badge-ok") };
    let ink = |k: &str, part: &str| lv.iter().rev().map(|u| u.g("ink").g(k)).filter(|q| q.yes() && q.n("n") > 0.0035).map(|q| q.g(part)).find(J::yes); let flat: Vec<String> = lv.iter().map(|u| u.s("bd")).filter(|b| !b.is_empty()).collect();
    let see = |c: Option<J>, t: &str| c.map(|c| { let (flat, t2, no) = (flat.clone(), t.to_string(), no.clone()); btn("inkb", move || if !flat.is_empty() { modal(&t2, &format!("第 {no} 組"), js(&el("div").c("pics big").k(flat.iter().map(|b| el("img").a("src", b).a("alt", "攤平的自檢板")).collect::<Vec<_>>()))); }).a("aria-label", "放大板子").k(el("img").a("src", &c.m("toDataURL", &[]).str()).a("alt", t)) });
    let sel = el("select").c("input").a("data-b", "pos").a("aria-label", &format!("第 {no} 組的位置")).k(txt("option", "選擇位置").a("value", "")); let ks = s.g("ks").strs(); let l = spots(s); let title = |k: &str| spec(k).s("t");
    for k in &ks { for b in ["A棟", "B棟"] { let a: Vec<El> = l.iter().filter(|x| x.k == *k && x.block == b).map(|x| txt("option", &format!("{}{}{}{}", x.name, if x.loc.is_empty() { String::new() } else { format!("　{}", x.loc) }, if ks.len() > 1 { format!("　{}", title(k)) } else { String::new() }, if x.rec.yes() { "（已填過）" } else { "" })).a("value", &x.id())).collect(); if !a.is_empty() { let _ = sel.0.append_child(&el("optgroup").a("label", &format!("{}　{b}", title(k))).k(a).0); } } } set_val(&sel.0, &g.s("pos"));
    let (g1, n1) = (g.clone(), sel.0.clone()); let sel = sel.on("change", move || { let v = val(&n1); if let Some((k, _)) = v.split_once('|') { if !k.is_empty() { g1.set("k", k) } } g1.set("sure", !v.is_empty()); g1.set("pick", !v.is_empty()); g1.set("pos", v); g1.set("why", ""); g1.set("over", false); g1.set("use", obj().0); draw() });
    let head = format!("第 {no} 組{}", p.as_ref().map_or(String::new(), |p| format!("　{}　{}", p.name, title(&p.k)))); let st_ = if st < 2.0 { "wait" } else if has { "has" } else if todo.is_empty() { "ok" } else { "ask" }; let sure = g.g("sure").yes(); let (note, why, err) = (g.s("note"), g.s("why"), g.s("err")); let n_ph = spec(&if g.g("k").yes() { g.s("k") } else { ks[0].clone() }).g("ph").n("length") as usize;
    let out = el("section").c("svr up bk").a("data-g", &key).a("data-st", st_).k((el("div").c("titlerow").css("gap:8px").k((txt("b", &head).css("font-size:16px;color:var(--ink)"), txt("span", badge.0).c(&format!("badge {}", badge.1)))), (!err.is_empty()).then(|| sub(&err).css("color:var(--bad-500)")), (!note.is_empty() && !has && st == 2.0 && !sure).then(|| notice("notice bad", &note)), (p.is_none() && !why.is_empty()).then(|| sub(&why).css("color:var(--clay-700)")), el("div").c("bid").k((see(ink("id", "c"), "板子上的編號"), sel))));
    let ok = p.as_ref().filter(|_| !has && !sure && !todo.iter().any(|x| x.0 == "pos")).map(|p| { let (g, f) = (g.clone(), again.clone()); btn("btn btn-primary", move || { g.set("sure", true); g.set("pick", true); f() }).a("data-b", "ok").css("justify-self:start").k((ic("check"), format!("沒錯，就是 {}", p.name))) });
    let (s2, g2, l2) = (s.clone(), g.clone(), lv.clone()); let (s3, g3) = (s.clone(), g.clone());
    let out = out.k((ok, el("div").c("g3 shots").k((0..n_ph).map(|i| photo(s, g, i)).collect::<Vec<_>>()), el("div").c("row rmr").k((btn("tool", move || drop(&s2, &g2, &l2, "g")).a("data-a", "drop").k((ic("trash"), "整組移除")), (lv.len() < g.g("ups").list().len()).then(|| btn("tool", move || shift(&s3, &g3)).a("data-a", "shift").k("後面往前遞補")))),
        has.then(|| { let (g, f) = (g.clone(), again.clone()); el("div").c("row").css("gap:8px;flex-wrap:wrap").k((txt("span", "這個位置已經有照片，這組不會重傳。").c("sub"), btn("tool", move || { g.set("over", true); f() }).k("改用這組照片"))) })));
    let Some(p) = p.filter(|_| !has && st == 2.0) else { return out }; let rows: Vec<El> = measured(&p.k).iter().map(|f| field(g, &p, &Item::of(f), &todo, |k| see(ink(k, "raw"), &f.at(1).str()), &again)).collect(); out.k((el("div").c("grid").css("gap:8px").k(rows), fault(s, g, &p, again)))
}
/// 一個量測值：填的、板子上切下來的、和手機不同時的選擇
fn field(g: &J, p: &Pos, f: &Item, todo: &[Todo], see: impl Fn(&str) -> Option<El>, again: &(impl Fn() + Clone + 'static)) -> El {
    let k = f.k.clone(); let std = f.std.str(); let h = p.rec.g("a").s(&k); let v = value(Some(p), g, &k); let rd = g.g("read").s(&k); let bad = !v.is_empty() && !f.meet(&std, &v); let ty = { let (g, k) = (g.clone(), k.clone()); move |l: &[&str]| { if !g.g("ty").yes() { g.set("ty", obj().0) } for x in l { g.g(x).set(&k, 1) } } };
    let i = el("input").c(&format!("input num{}", if bad { " vno" } else if v.is_empty() { " need" } else { "" })).a("inputmode", "decimal").a("maxlength", "8").a("value", &v).a("placeholder", "量測").a("autocomplete", "off").a("aria-label", &format!("{} 實際", f.name));
    let (n1, f1, s1) = (i.0.clone(), f.clone(), std.clone()); let (n2, g2, k2, t2, a2) = (i.0.clone(), g.clone(), k.clone(), ty.clone(), again.clone()); let i = i.on("input", move || { let v = val(&n1); mark(&n1, "vno", !v.is_empty() && !f1.meet(&s1, &js_trim(&v))) }).on("change", move || { g2.g("val").set(&k2, trimmed(&n2)); t2(&["ty", "use", "vok"]); a2() });
    let sign = match f.kind.as_str() { "min" => "≧ ", "max" => "≦ ", _ => "" };
    let differ = (!h.is_empty() && !rd.is_empty() && rd != h && !g.g("use").g(&k).yes()).then(|| { let (g, k, a, r) = (g.clone(), k.clone(), again.clone(), rd.clone()); el("div").c("notice bad bvn").k((ic("tri"), el("div").k((txt("b", &format!("手機填 {h}，照片讀到 {rd}")), txt("div", "以手機填的為準。").c("sub"), btn("tool", move || { g.g("val").set(&k, r.as_str()); g.g("use").set(&k, 1); a() }).t(&format!("改用照片的 {rd}")))))) });
    let ask = (todo.iter().any(|x| x.0 == format!("v_{k}")) && !v.is_empty()).then(|| {
        let five = v.strip_prefix('3').map(|r| format!("5{r}")).filter(|x| bad && f.meet(&std, x)).map(|x| { let (g, k, a, t, x2) = (g.clone(), k.clone(), again.clone(), ty.clone(), x.clone()); btn("btn btn-soft", move || { g.g("val").set(&k, x2.as_str()); t(&["ty", "use", "vok"]); a() }).t(&format!("是 {x}")) });
        let (g, k, a, t, v2) = (g.clone(), k.clone(), again.clone(), ty.clone(), v.clone()); el("div").c("row bvn").css("gap:6px").k((five, btn("tool", move || { t(&["ty", "vok"]); if !g.g("val").g(&k).yes() { g.g("val").set(&k, v2.as_str()) } a() }).k((ic("check"), format!("數字沒錯，就是 {v}")))))
    });
    el("div").c("bv").a("data-b", &format!("v_{k}")).k((el("label").c("bvl").k((el("span").k((f.name.as_str(), txt("small", &format!("{sign}{std} {}", f.unit())))), i)), see(&k), differ, ask))
}
/// 不符設計時的缺失說明
fn fault(s: &J, g: &J, p: &Pos, again: impl Fn() + 'static) -> Option<El> {
    let x = record(s, g, p); let l = rules::off(&p.k, &x); if l.is_empty() { return None } let t = part::note_box("").a("data-b", "note"); let i: HtmlElement = t.0.query_selector("textarea").ok()??.unchecked_into(); let v = x.s("note"); set_val(&i, &v); mark(&i, "vno", v.is_empty()); let (i2, g, s) = (i.clone(), g.clone(), s.clone());
    let ta = El(i).on("input", move || { let v = trimmed(&i2); mark(&i2, "vno", v.is_empty()); g.set("note", v); summary(&s) }).on("change", again); let _ = ta; let line = |f: &Item| txt("div", &f.say(&x.g("d").s(&f.k), &x.g("a").s(&f.k))); Some(el("div").c("grid").css("gap:8px").k((el("div").c("notice bad").k((ic("tri"), el("div").k(l.iter().map(line).collect::<Vec<_>>()))), t)))
}
pub fn draw() {
    let Some(bx) = find("#bUp7") else { return }; if !part_page() { return } let (bx, s) = (El(bx), batch()); let up = global("BUP"); if up.yes() { bx.fill(up.g("el")); hide("#bGo", true); if let Some(b) = find("#bSum") { b.set_text_content(None) } return }
    let g = s.g("G").list(); hide("#bGo", g.is_empty()); hide("#bClr", g.is_empty()); hide("#bDayL", !groups(&s).iter().any(|g| g.n("st") == 2.0 && !g.g("day").yes() && !at(&s, g).is_some_and(|p| p.rec.yes()))); bx.fill(g.iter().map(|g| card(&s, g)).collect::<Vec<_>>()); summary(&s)
}
/// 匯入卡片：放在平面圖上方
pub fn view() -> Option<El> {
    let kind = gs("KIND"); if !global("TPL").g(&kind).yes() { return None } let (s, p) = (batch(), spec(&kind)); let f = el("input").a("type", "file").a("id", "bFile").a("accept", "image/*").flag("multiple", true); let (n, s1) = (f.0.clone(), s.clone()); let f = f.on("change", move || { let l: Vec<JsValue> = js_sys::Array::from(&J(n.clone().into()).g("files").0).to_vec(); set_val(&n, ""); if hold() { return } if !l.is_empty() { add(&s1, &l, None) } }); part::later(0, draw);
    let cloud = btn("btn btn-soft", || {}).a("id", "bCl7").k((ic("cloud"), "從雲端匯入")); let (b, s2) = (J(js(&cloud)), s.clone()); let cloud = cloud.on("click", move || if !hold() { from_cloud(s2.clone(), b.clone()) }); let m = measured(&kind).iter().map(|f| f.at(1).str()).collect::<Vec<_>>().join("、"); let ks = s.g("ks").n("length"); let day = el("input").c("input").a("type", "date").a("id", "bDay").a("value", &s.s("day")); let (dn, s3) = (day.0.clone(), s.clone()); let day = day.on("change", move || { s3.set("day", val(&dn)); draw() });
    let s4 = s.clone(); let go_ = btn("btn btn-primary", move || { let p = todos(&s4); if let Some(p) = p.first() { return jump(p) } let s = s4.clone(); call("named", &[go(move || go_later(send(s)))]); }).a("id", "bGo").flag("hidden", true).css("flex:1 1 260px;min-height:46px"); let s5 = s.clone(); let clear = btn("tool", move || wipe(s5.clone())).a("id", "bClr").flag("hidden", true).k((ic("trash"), "清掉這批"));
    Some(el("section").c("card pad").a("id", "bulk").k((el("div").c("titlerow").k((txt("h2", "整批匯入照片，自動對應").c("section-title"), el("div").c("row").css("gap:8px;flex-wrap:wrap").k((el("label").c("btn btn-soft file").k((ic("image"), txt("span", "選照片（可多選）"), f)), cloud)))), call("oxBar", &[]),
        sub(&format!("每 {} 張照片一組，依序是{}。系統讀板子上的{}{}，自動對應位置並轉正照片。{}大量照片可以先放進雲端硬碟「梁筋自檢照片／待匯入照片」，再按「從雲端匯入」。", s.s("n"), p.g("ph").strs().join("、"), if p.s("by") == "col" { "柱號" } else { "軸線" }, if m.is_empty() { m } else { format!("和{m}") }, if ks > 1.0 { "鋁模柱和鋁模牆可以混在一起選。" } else { "" })).css("margin-top:8px"),
        el("div").a("id", "bSum").a("role", "status").css("margin-top:10px"), el("label").c("fl").a("id", "bDayL").flag("hidden", true).css("margin-top:10px;max-width:260px").k(("檢查日期（有照片沒有拍攝日期）", day)), el("div").a("id", "bUp7").c("grid bks"), el("div").c("row").css("gap:8px;margin-top:12px;flex-wrap:wrap").k((go_, clear)), call("xout", &[format!("bulk{}", s.s("key")).into()]))))
}
fn wipe(s: J) { let end = std::rc::Rc::new(std::cell::RefCell::new(J(NULL))); let e2 = end.clone(); let b = btn("btn btn-primary", move || { run(&e2.borrow().clone()); s.set("ups", none()); s.set("G", none()); s.set("rm", obj().0); draw() }).t("清掉"); let m = modal("清掉這批照片？", "", js(&el("div").c("grid").k((txt("p", "只清掉畫面上還沒上傳的照片，已經上傳的不受影響。"), b)))); end.replace(m); }

/// 上傳中的進度；結束前離開網頁會先問
pub struct Sending { var: &'static str, num: El, bar: El, stay: JsValue, n: usize, k: std::cell::Cell<usize> }
impl Sending {
    pub fn start(var: &'static str, id: &str, n: usize) -> Self { let (num, bar) = (txt("div", &format!("上傳中 0 / {n} 張")).c("num"), el("i").css("width:0%")); let b = el("div").a("role", "status"); let b = if id.is_empty() { b } else { b.a("id", id) }.k((&num, el("div").c("prog").k(&bar), sub("可以切到別頁看，但不要關掉或重新整理這個網頁。").css("margin-top:8px"))); set(var, o! { el: js(&b) }.0); let stay = Closure::<dyn FnMut(web_sys::Event)>::new(|e: web_sys::Event| { e.prevent_default(); J(e.into()).set("returnValue", "") }).into_js_value(); let _ = web_sys::window().unwrap().add_event_listener_with_callback("beforeunload", stay.unchecked_ref()); Sending { var, num, bar, stay, n, k: 0.into() } }
    pub fn step(&self) { self.skip(1); let k = self.k.get(); self.num.0.set_text_content(Some(&format!("上傳中 {k} / {} 張", self.n))); let _ = self.bar.0.style().set_property("width", &format!("{}%", J((k as f64 / self.n as f64 * 100.0).into()).str())); }
    pub fn skip(&self, n: usize) { self.k.set(self.k.get() + n) }
    pub fn end(&self) { set(self.var, NULL); let _ = web_sys::window().unwrap().remove_event_listener_with_callback("beforeunload", self.stay.unchecked_ref()); }
}
fn store(x: &J, f: &str, r: J) -> J { let l = x.g("list"); let id = r.g("id"); match l.list().iter().rposition(|o| o.g("id") == id) { Some(i) => l.set(&i.to_string(), r.0.clone()), None => l.push(r.0.clone()) } let from = format!("{} {}", flr(f, &r.s("kind")), r.s("name")); x.g("mem").set(&format!("{}|{}", r.s("kind"), r.s("name")), o! { d: r.g("d").0, from: from }.0); r }
/// 一組一組存：先存數值再傳照片。失敗的留在畫面上，再按一次接著傳
async fn send(s: J) {
    if uploading() { return } let f = s.s("f"); let out: El = El(call("xout", &[format!("bulk{}", s.s("key")).into()]).0.unchecked_into()); let jobs: Vec<J> = groups(&s).into_iter().filter(|g| !has_all(&s, g)).collect(); let n = jobs.iter().map(|g| live(g).len()).sum(); let x = data(&f); let up = std::rc::Rc::new(Sending::start("BUP", "", n)); out.fill(()); draw();
    let (s2, f2, x2, u2) = (s.clone(), f.clone(), x.clone(), up.clone());
    let _ = pool(jobs.clone(), 2, move |g| { let (s, f, x, up) = (s2.clone(), f2.clone(), x2.clone(), u2.clone()); async move {
        g.set("err", ""); let at_ = std::cell::Cell::new(0); let run = async {
            let p = at(&s, &g).ok_or("沒有位置")?; let r = record(&s, &g, &p); if rules::off(&p.k, &r).is_empty() { r.set("note", "") } let who = global("who").0;
            if !g.g("rid").yes() { let r = store(&x, &f, api(&["apiPartSave".into(), f.as_str().into(), r.0.clone(), who.clone()]).await?); g.set("rid", r.g("id").0) }
            for (i, u) in g.g("ups").list().into_iter().enumerate() { if u.g("off").yes() { continue } if !u.g("done").yes() { let p = J(attempt("shrink", &[u.g("f").0, (!u.g("stamp").yes()).into(), u.g("rot").0, r.g("date").0])?.0).wait().await?; store(&x, &f, api(&["apiPartPhoto".into(), f.as_str().into(), g.g("rid").0, (i as f64).into(), pic::b64(&p.s("url")).into(), p.g("w").0, p.g("h").0, who.clone()]).await?); u.set("done", true); if u.g("src").yes() { let id = u.g("src").0; go_later(async move { let _ = api(&["apiInboxDone".into(), id]).await; }) } } up.step(); at_.set(at_.get() + 1) }
            g.set("ok", g.g("rid").0); Ok::<(), JsValue>(()) }; if let Err(e) = run.await { up.skip(live(&g).len() - at_.get()); g.set("err", format!("沒有傳完：{}", msg(e))) } Ok(()) } }).await; up.end();
    let done: Vec<J> = jobs.iter().filter(|g| g.g("ok").yes()).cloned().collect(); let er = jobs.len() - done.len(); let l: Vec<J> = done.iter().filter_map(|g| x.g("list").list().into_iter().find(|r| r.g("id") == g.g("ok"))).collect(); let ups = s.g("ups").list(); skip(&s, &ups); let sent: Vec<J> = done.iter().flat_map(|g| g.g("ups").list()).collect(); let rest: Vec<J> = if er == 0 { vec![] } else { ups.into_iter().filter(|u| !sent.contains(u)).collect() }; s.set("G", arr(s.g("G").list().into_iter().filter(|g| g.g("ups").list().iter().any(|u| rest.contains(u))).map(|g| g.0))); s.set("ups", arr(rest.into_iter().map(|u| u.0)));
    toast(&if er > 0 { format!("{} 組完成，{er} 組沒傳完，請再按一次上傳", done.len()) } else { format!("已上傳 {} 組", done.len()) }, u8::from(er > 0)); let v = gs("V"); let ps = global("PS"); if v == "part" && pf() == f && !(ps.yes() && part::dirty(&ps)) { part::refresh() } else if v == "photo" && gs("PHK") != "梁" && pf() == f && is_cur(&s) { call("photo", &[]); } draw(); if l.is_empty() { return }
    let ks = s.g("ks").strs(); let kd = if ks.len() > 1 { "鋁".to_string() } else { ks[0].clone() }; let (bad, ok): (Vec<J>, Vec<J>) = l.into_iter().partition(|r| r.g("issues").list().iter().any(|i| i.at(0).str() == "缺")); if !bad.is_empty() { let _ = out.0.append_child(&notice("notice bad", &format!("{} 還有欄位沒填，沒有放進 Word。", bad.iter().map(|r| r.s("name")).collect::<Vec<_>>().join("、"))).0); }
    let st = sub("Word 產生中…"); let _ = out.0.append_child(&st.0); let word = async { for c in ok.chunks(30) { let r = api(&["apiPartDocx".into(), f.as_str().into(), kd.as_str().into(), arr(c.iter().map(|r| r.g("id").0))]).await?; call("fileRow", &[r.0]).put(&out.0) } Ok::<(), JsValue>(()) }; match word.await { Ok(()) => st.0.remove(), Err(e) => st.0.set_text_content(Some(&format!("照片都存好了，但 Word 沒有產生：{}。可以到「自主檢查照片表」再按一次產生 Word。", msg(e)))) }
}
