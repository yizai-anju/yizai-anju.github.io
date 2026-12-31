//! 柱、版、模板的填表。狀態放在頁面共用的 PS，還沒改寫的頁面才讀得到
use crate::{dom::*, host::*, rules::{self, fix_bar, flr, items, tight, Item}};
use js_sys::{Array, Function};
use std::{cell::RefCell, collections::HashMap, rc::Rc};
use wasm_bindgen::{closure::Closure, JsCast, JsValue};
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlElement;

const NULL: JsValue = JsValue::NULL;
/// 四種狀態：代號、名稱、顏色、標籤樣式
pub const ST: [(char, &str, &str, &str); 4] = [('n', "未檢查", "var(--grey-800)", "badge-mut"), ('i', "有缺漏", "var(--chart-orange)", "badge-warn"), ('x', "不符設計", "var(--bad-400)", "badge-x"), ('k', "已完成", "var(--ok-500)", "badge-ok")];
pub fn st(c: char) -> (char, &'static str, &'static str, &'static str) { ST.into_iter().find(|s| s.0 == c).unwrap_or(ST[0]) }
/// 平面圖下面的顏色說明
pub fn legend() -> Vec<El> { ST.iter().map(|s| el("span").k((el("i").a("style", &format!("--c:{}", s.2)), s.1))).collect() }

fn kind() -> String { gs("KIND") }
fn spec(k: &str) -> J { global("PART").g(k) }
fn cur() -> J { global("PS") }
fn data(f: &str) -> J { global("XD").g("parts").g(f) }
fn issues(r: &J, t: &str) -> Vec<J> { r.g("issues").list().into_iter().filter(|i| i.at(0).str() == t).collect() }
fn join(l: &[J]) -> String { l.iter().map(|i| i.at(1).str()).collect::<Vec<_>>().join("、") }
fn field(k: &str) -> Option<HtmlElement> { find(&format!("#pDet [data-p=\"{k}\"]")) }
fn typed(k: &str) -> Option<String> { field(k).map(|e| trimmed(&e)) }
fn wide(e: &J, k: &str) -> f64 { e.n(k) }

/// 該檢查的一個位置，連同已有的紀錄
#[derive(Clone)] pub struct Spot { pub rec: J, pub name: String, pub loc: String, pub x: J, pub y: J, pub b: J, pub d: J, pub fix: bool }
pub fn all(k: &str, f: &str) -> Vec<Spot> {
    let (x, by) = (data(f), spec(k).s("by")); let rec: Vec<J> = mine_of(&x.g("list")).into_iter().filter(|r| r.s("kind") == k).collect();
    let mut out: Vec<Spot> = match by.as_str() {
        "col" => { let (gx, gy) = (global("GX"), global("GY")); mine_of(&x.g("cols")).into_iter().map(|c| { let (a, b) = (gy.g(&c.s("gy")), gx.g(&c.s("gx"))); Spot { rec: J(NULL), name: c.s("name"), loc: format!("X{}/Y{}", c.s("gx"), c.s("gy")), b: call("colBox", &[a.0.clone(), b.0.clone()]), x: a, y: b, d: c.g("d"), fix: true } }).collect() }
        "bay" => mine_of(&call("bays", &[f.into()])).into_iter().map(|b| Spot { rec: J(NULL), name: b.s("name"), loc: String::new(), x: J(((wide(&b, "x0") + wide(&b, "x1")) / 2.0).into()), y: J(((wide(&b, "y0") + wide(&b, "y1")) / 2.0).into()), b: call("bayBox", &[b.0.clone()]), d: J(NULL), fix: true }).collect(),
        _ => vec![]
    };
    for i in &mut out { if let Some(r) = rec.iter().find(|r| r.s("name") == i.name) { i.rec = r.clone() } }
    let used: Vec<JsValue> = out.iter().map(|i| i.rec.0.clone()).collect();
    out.extend(rec.into_iter().filter(|r| !used.contains(&r.0)).map(|r| Spot { name: r.s("name"), loc: r.s("loc"), x: r.g("x"), y: r.g("y"), b: J(JsValue::UNDEFINED), d: J(NULL), fix: false, rec: r }));
    out
}
fn spots() -> Vec<Spot> { all(&kind(), &pf()) }
fn same(i: &Spot) -> bool { let p = cur(); if !p.yes() { return false } if p.g("fix").yes() || i.fix { p.s("name") == i.name } else { i.rec.yes() && p.g("rec").yes() && p.g("rec").s("id") == i.rec.s("id") } }
fn label(r: &J) -> String { match pst(r) { 'x' => format!("{} 項不符", issues(r, "不符").len()), 'i' => format!("缺 {} 項", r.g("issues").n("length")), s => st(s).1.into() } }
fn key(s: &J) -> String { format!("pe|{}|{}|{}|{}", pf(), block(), s.s("kind"), if s.g("fix").yes() { s.s("name") } else if s.g("rec").yes() { s.g("rec").s("id") } else { "new".into() }) }

pub fn to_det(id: &str) { if let Some(d) = find(id) { call("toDet", &[d.into()]); } }
fn pins() { let b = global("PBX"); if b.yes() { run(&b.g("pins")) } }
/// 有照片還沒上傳就先問，沒有才往下做
pub fn leave(f: impl FnOnce() + 'static) { call("leave", &[go(f)]); }
fn open(i: Spot) {
    leave(move || {
        let s = obj(); let or = |v: &J| if v.0.is_undefined() { NULL } else { v.0.clone() };
        s.set("kind", kind()); s.set("rec", if i.rec.yes() { i.rec.0.clone() } else { NULL }); s.set("fix", i.fix); s.set("dd", if i.d.yes() { i.d.0.clone() } else { NULL }); s.set("name", i.name.as_str()); s.set("loc", i.loc.as_str()); s.set("x", or(&i.x)); s.set("y", or(&i.y));
        set("PS", s.0); pins(); menu(); detail(); to_det("#pDet")
    })
}
/// 給還沒改寫的頁面呼叫
pub fn open_js(i: &J) { open(Spot { rec: i.g("rec"), name: i.s("name"), loc: i.s("loc"), x: i.g("x"), y: i.g("y"), b: i.g("b"), d: i.g("d"), fix: i.g("fix").yes() }) }
fn fresh(x: J, y: J, loc: String) -> Spot { Spot { rec: J(NULL), name: String::new(), loc, x, y, b: J(NULL), d: J(NULL), fix: false } }

pub fn menu() {
    let Some(m) = find("#pMenu") else { return }; let (l, k) = (spots(), kind()); let p = spec(&k); let (t, u) = (p.s("t"), p.s("u"));
    let bx = El(m); let n = l.iter().filter(|i| pst(&i.rec) == 'k').count();
    if l.is_empty() { bx.fill(sub(&if p.s("by") == "free" { format!("還沒有{t}的紀錄。在平面圖上點位置就能新增。") } else { format!("{} {} 沒有這一項", flr(&pf(), &k), block()) })) }
    else { bx.fill(l.iter().map(|i| { let s = pst(&i.rec); let to = i.clone(); btn(&format!("mi {s}"), move || open(to.clone())).a("aria-current", if same(i) { "true" } else { "false" }).k((txt("b", &i.name), (!i.loc.is_empty()).then(|| txt("span", &i.loc).c("sub")), txt("span", &label(&i.rec)).c(&format!("badge {}", st(s).3)))) }).collect::<Vec<_>>()) }
    if let Some(c) = find("#pCount") { c.set_text_content(Some(&format!("已完成 {n}／{} {u}", l.len()))) }
    if let Some(b) = find("#pBar") { let _ = b.style().set_property("width", &format!("{}%", if l.is_empty() { 0.0 } else { n as f64 / l.len() as f64 * 100.0 })); }
    if let Some(nx) = find("#pNext") { let m = l.into_iter().find(|i| !i.rec.yes()); J(nx.clone().into()).set("disabled", m.is_none()); El(nx).on("click", move || if let Some(m) = &m { open(m.clone()) }); }
}

pub fn draw() {
    let f = pf(); if !data(&f).yes() { call("xwait", &["填表".into()]); return }
    let k = kind(); let p = spec(&k); let (t, u, by) = (p.s("t"), p.s("u"), p.s("by")); let free = by == "free";
    let o = obj(); let by2 = by.clone();
    o.set("pins", func(move || {
        let out = Array::new();
        for i in spots() { if i.x.0.is_null() || i.x.0.is_undefined() { continue } let s = st(pst(&i.rec)); let q = obj(); q.set("x", i.x.0.clone()); q.set("y", i.y.0.clone()); q.set("b", i.b.0.clone()); q.set("k", by2.as_str()); q.set("n", if i.b.yes() { NULL } else { "●".into() }); q.set("c", s.2); q.set("t", format!("{} {}", i.name, s.1)); q.set("nm", i.name.as_str()); q.set("on", same(&i)); let to = i.clone(); q.set("go", func(move || { open(to.clone()); JsValue::UNDEFINED })); out.push(&q.0); }
        let s = cur(); if s.yes() && !s.g("rec").yes() && !s.g("fix").yes() && s.g("x").0.as_f64().is_some() { let q = obj(); q.set("x", s.g("x").0); q.set("y", s.g("y").0); q.set("c", "var(--brand-500)"); q.set("t", "新增的位置"); q.set("n", "＋"); q.set("on", 1); out.push(&q.0); }
        out.into()
    }));
    if free { o.set("tap", Closure::<dyn FnMut(JsValue, JsValue)>::new(tap).into_js_value()) }
    o.set("at", func(|| cur().0));
    let bx = call("planBox", &[o.0]); set("PBX", bx.0.clone());
    let doc_out = call("xout", &[format!("part{k}").into()]);
    let word = |two: bool, class: &str, id: &str, t: &str| { let b = btn(class, || {}).a("id", id).t(t); let me = b.clone(); b.on("click", move || docx(&js(&me), two)) };
    El(find("main").unwrap()).fill((call("xpicks", &["填表".into()]), p.g("draft").yes().then(|| el("div").c("notice").k((ic("tri"), format!("{t}試用中：檢查項目是先擬的，還沒有公司表格可以對照，正式紀錄請先確認。")))),
        el("div").c("px").k((
            el("section").c("card pad a-plan pcard").k((el("div").c("titlerow").k((el("h2").c("section-title num").a("id", "pCount"), el("div").c("row").css("gap:8px").k((bx.g("tools"), (!free).then(|| btn("btn btn-primary", || {}).a("id", "pNext").t(&format!("下一{u}未檢查"))))))),
                el("div").c("prog").a("aria-hidden", "true").k(el("i").a("id", "pBar")), bx.g("box"), el("div").c("key sub").k(legend()),
                sub(&match by.as_str() { "col" => "點柱子開始檢查。主筋、箍筋的設計值取自下冊結構圖說。".into(), "bay" => "點格子（BLOCK）開始檢查。".into(), _ => format!("在圖上點{t}的位置就能新增。設計值照圖說填一次，同編號下次自動帶入。") }).css("margin-top:8px"))),
            el("section").c("card pad det a-det").a("id", "pDet").a("aria-label", &format!("{t}檢查")),
            el("section").c("card pad a-list").k((el("div").c("titlerow").k((txt("h2", &t).c("section-title"), el("div").c("row").css("gap:8px").k((free.then(|| btn("btn btn-soft", || open(fresh(J(NULL), J(NULL), String::new()))).a("id", "pNew").t(&format!("新增{t}"))), btn("tool", || leave(|| { set("PS", NULL); call("xneed", &[pf().into(), true.into()]); })).t("重新整理"))))), el("div").c("menu").a("id", "pMenu"))),
            el("section").c("card pad a-doc").k((txt("h2", "產生 Word 自檢表").c("section-title"), sub(&format!("格式和公司的自主檢查照片一樣，一{u}一頁。")),
                el("div").c("row").css("margin-top:12px").k((word(false, "btn btn-primary", "pDoc", &format!("產生 {} {} {t}的 Word", flr(&f, &k), block())), k.starts_with('鋁').then(|| word(true, "btn btn-soft", "pDoc2", "鋁模柱、牆合成一份")), global("TPL").g(&k).yes().then(|| btn("tool", || { call("toBulk", &[]); }).a("id", "pBulk").k((ic("image"), "整批匯入照片"))))),
                doc_out, board()))))));
    run(&bx.g("show")); menu(); detail()
}
/// 在平面圖空白處點一下：新增一筆，或移動還沒存的那一筆
fn tap(x: JsValue, y: JsValue) {
    let s = cur(); let b = call("blockAt", &[x.clone(), y.clone()]).str(); let loc = call("placeAt", &[x.clone(), y.clone()]).str();
    if s.yes() && !s.g("rec").yes() && !dirty(&s) && b == block() { s.set("x", x); s.set("y", y); if let Some(i) = find("#pLoc") { set_val(&i, &loc) } draft(); pins(); to_det("#pDet"); return }
    leave(move || { set("PS", NULL); if b != block() { set("B", b.as_str()); call("save_", &[]); call("part", &[]); } open(fresh(J(x), J(y), loc)) })
}
pub fn method(o: &J, f: &str, a: &[JsValue]) -> Result<J, JsValue> { o.g(f).0.dyn_into::<Function>()?.apply(&o.0, &a.iter().collect::<Array>()).map(J) }
pub fn dirty(s: &J) -> bool { method(&s.g("sh"), "dirty", &[]).map(|v| v.yes()).unwrap_or(false) }
pub fn count(s: &J) -> f64 { method(&s.g("sh"), "count", &[]).map(|v| v.num()).unwrap_or(0.0) }

/// 自檢白板：只有空白版
pub fn board() -> Option<El> {
    let k = kind(); if !["柱", "續接", "板", "鋁柱", "鋁牆", "支撐"].contains(&k.as_str()) { return None }
    let (p, b, s) = (spec(&k), block(), cur()); let (t, u) = (p.s("t"), p.s("u")); let o = call("xout", &[format!("board{k}").into()]);
    let op = |v: &str, t: String| txt("option", &t).a("value", v);
    let sc = el("select").c("input").a("id", "bdS").a("aria-label", "範圍").k((op("a", format!("{b} 全部")), op("n", format!("{b} 還沒檢查的")), op("r", format!("{b} 填過的")), (s.yes() && s.g("fix").yes()).then(|| op("1", format!("只有 {}", s.s("name"))))));
    let b1 = btn("btn btn-primary", || {}).a("id", "bd0").k((ic("download"), "空白版")); let (me, sel, out, f, t2) = (js(&b1), sc.clone(), o.clone(), pf(), t.clone());
    let b1 = b1.on("click", move || {
        let (v, s, b) = (value(&sel), cur(), block());
        let l: Vec<String> = spots().into_iter().filter(|i| i.fix && match v.as_str() { "a" => true, "n" => !i.rec.yes(), "r" => i.rec.yes(), _ => s.yes() && i.name == s.s("name") }).map(|i| format!("{b}|{}", i.name)).collect();
        if l.is_empty() { return toast(&format!("這個範圍沒有{t2}"), 1) }
        let parts = l.chunks(40).map(|c| vec!["apiPartBoards".into(), f.as_str().into(), k.as_str().into(), arr(c.iter().map(|s| JsValue::from_str(s))), false.into()]).collect();
        let (me, out) = (me.clone(), out.clone()); spawn_local(async move { make(me, out, parts).await })
    });
    Some(el("div").k((txt("h2", "產生自檢白板").c("section-title").css("margin-top:24px"), el("label").c("fl").css("margin:10px 0 12px").k(("範圍", sc)), el("div").c("row").css("gap:8px;flex-wrap:wrap").k(b1), sub(&format!("A4 橫式，一{u}一張，樓層、位置和設計值都先印好，只留日期、實際值和人員現場手寫。")).css("margin-top:8px"), o)))
}
/// 一份一份產生，做好一份就列一份
pub async fn make(btn: JsValue, out: J, parts: Vec<Vec<JsValue>>) {
    if let Some(e) = out.0.dyn_ref::<HtmlElement>() { e.set_text_content(None) }
    let n = parts.len(); let o = out.clone();
    let r = busy(&btn, &format!("產生中，共 {n} 份…"), async move { for p in parts { let r = api(&p).await?; attempt("fileRow", &[r.0])?.put(o.0.unchecked_ref()); } Ok(JsValue::UNDEFINED) }).await;
    if let Err(e) = r { toast(&format!("產生失敗：{}", msg(e)), 1) }
}

/// 設計值：紀錄 → 這個位置的設計 → 標準
fn design(s: &J, f: &Item) -> J { let r = s.g("rec").g("d").g(&f.k); if r.yes() { return r } let d = s.g("dd").g(&f.k); if d.yes() { d } else if f.std.yes() { f.std.clone() } else { J("".into()) } }
/// 表單上填的全部內容
fn read() -> J {
    let s = cur(); let (o, d, a, r, fix) = (obj(), obj(), obj(), s.g("rec"), s.g("fix").yes()); let q = |k: &str| typed(k).unwrap_or_default();
    o.set("id", if r.yes() { r.g("id").0 } else { r.0.clone() }); o.set("kind", s.g("kind").0); o.set("block", if r.yes() { r.g("block").0 } else { block().into() }); o.set("x", s.g("x").0); o.set("y", s.g("y").0); o.set("d", d.0.clone()); o.set("a", a.0.clone());
    o.set("name", if fix { s.s("name") } else { q("name") }); o.set("loc", if fix { s.s("loc") } else { q("loc") }); for k in ["date", "who", "note"] { o.set(k, q(k)) }
    for f in items(&s.s("kind")) { d.set(&f.k, match typed(&format!("d_{}", f.k)) { Some(v) => v.into(), None => design(&s, &f).0 }); a.set(&f.k, q(&format!("a_{}", f.k))) }
    o
}
fn draft() { let s = cur(); if s.yes() { store_set(&key(&s), &json(&read())) } }

/// 不符時才出現的說明欄
pub fn note_box(attr: &str) -> El { el("label").c("fl nbox").k((txt("b", "缺失說明（必填）"), el("textarea").c("input").a("rows", "2").a("maxlength", "200").a("placeholder", "哪裡不符、怎麼處理").a(attr, "note"))) }
/// 儲存按鈕上面固定顯示的不符提示
pub fn lim_bar(b: &El, n: usize, note: bool, to: impl FnMut() + 'static) {
    J(js(b)).set("hidden", n == 0); if n == 0 { if let Some(o) = find(".toast.bad") { o.remove() } return }
    b.0.set_class_name("notice bad lim-bar"); let s = el("span").k(txt("b", &format!("{n} 項不符"))); b.fill((ic("tri"), if note { s.k("，已填缺失說明") } else { s.k(("，要填缺失說明才能儲存　", lnk("去填", to))) }))
}

/// 開著的這張表單
struct Form { s: J, items: Vec<Item>, d: HashMap<String, String>, note: El, bar: El, from: El, told: RefCell<HashMap<String, String>> }
impl Form {
    fn pair(&self, f: &Item) -> Option<(HtmlElement, String, String)> { let a = field(&format!("a_{}", f.k))?; let x = trimmed(&a); Some((a, typed(&format!("d_{}", f.k)).unwrap_or_else(|| self.d.get(&f.k).cloned().unwrap_or_default()), x)) }
    fn check(&self) {
        let t = typed("note").unwrap_or_default(); let mut n = 0;
        for f in &self.items { let Some((a, d, x)) = self.pair(f) else { continue }; let no = !d.is_empty() && !x.is_empty() && !f.meet(&d, &x); mark(&a, "vno", no); if let Some(m) = find(&format!("#pDet [data-m=\"{}\"]", f.k)) { J(m.clone().into()).set("hidden", !no); m.set_text_content(Some(&if no { format!("不符，{}", f.gap(&d, &x)) } else { String::new() })) } if no { n += 1 } }
        J(js(&self.note)).set("hidden", n == 0); if let Some(e) = field("note") { mark(&e, "vno", n > 0 && t.is_empty()) } lim_bar(&self.bar, n, !t.is_empty(), || jump("note"))
    }
    /// 改完一格跳出警告；同一組數字只跳一次
    fn warn(&self, f: &Item) {
        let Some((_, d, x)) = self.pair(f) else { return }; let k = format!("{d}|{x}");
        if d.is_empty() || x.is_empty() || f.meet(&d, &x) { self.told.borrow_mut().remove(&f.k); return }
        if self.told.borrow_mut().insert(f.k.clone(), k.clone()).as_ref() == Some(&k) { return } toast(&f.say(&d, &x), 2)
    }
    /// 同一個編號填過設計值就沿用
    fn recall(&self) {
        if self.s.g("rec").yes() || self.s.g("fix").yes() { return } let n = typed("name").unwrap_or_default(); self.from.0.set_text_content(Some("")); if n.is_empty() { return }
        let q = data(&pf()).g("mem").g(&format!("{}|{n}", self.s.s("kind"))); if !q.yes() { return }
        let mut hit = false; for f in &self.items { if let Some(i) = field(&format!("d_{}", f.k)) { let v = q.g("d").s(&f.k); if val(&i).is_empty() && !v.is_empty() { set_val(&i, &v); hit = true } } }
        if hit { self.from.0.set_text_content(Some(&format!("設計值沿用 {}，請對圖說確認。", q.s("from")))) } self.check()
    }
}
fn plain() -> El { el("input").c("input") }
pub fn detail() {
    let Some(dv) = find("#pDet") else { return }; let dv = El(dv); let (s, k) = (cur(), kind()); let p = spec(&k); let (t, by) = (p.s("t"), p.s("by")); let free = by == "free";
    if !s.yes() { dv.fill((txt("h2", "尚未選取").c("section-title"), sub(&if free { "在平面圖上點位置新增，或從紀錄選一筆".into() } else { format!("點平面圖上的{}，或從下面的選單選", if by == "col" { "柱子" } else { "格子" }) }).css("margin-top:4px"))); return }
    let r = s.g("rec"); let has = r.yes(); let fix = s.g("fix").yes(); let sk = s.s("kind"); let list = items(&k); let who = gs("who");
    let mut v: HashMap<String, String> = [("name", if has { r.s("name") } else { s.s("name") }), ("loc", if has { r.s("loc") } else { s.s("loc") }), ("date", if has { r.s("date") } else { call("today", &[]).str() }), ("who", if has { r.s("who") } else { who.clone() }), ("note", if has { r.s("note") } else { String::new() })].into_iter().map(|(k, v)| (k.to_string(), v)).collect();
    let mut lock = HashMap::new();
    // 第一次開：量測以外的實際值先照設計帶入
    for f in &list { let d = design(&s, f).str(); lock.insert(f.k.clone(), s.g("dd").g(&f.k).yes() || f.kind == "ok" || !free && f.std.yes()); v.insert(format!("a_{}", f.k), if has { r.g("a").s(&f.k) } else if free || f.need || d.is_empty() { String::new() } else if f.kind == "ok" { "符合".into() } else { d.clone() }); v.insert(format!("d_{}", f.k), d); }
    let dr = store_get(&key(&s)).and_then(|t| js_sys::JSON::parse(&t).ok()).map(J).filter(J::yes);
    if let Some(dr) = &dr {
        for k in ["name", "date", "who", "note"] { if dr.g(k).yes() { v.insert(k.into(), dr.s(k)); } }
        let none = |j: J| j.0.is_null() || j.0.is_undefined();
        if (has || none(s.g("x"))) && dr.g("loc").yes() { v.insert("loc".into(), dr.s("loc")); }
        if !has && none(s.g("x")) { for k in ["x", "y"] { let g = dr.g(k); s.set(k, if none(g.clone()) { NULL } else { g.0 }) } }
        for (o, m) in [("d", dr.g("d")), ("a", dr.g("a"))] { for k in m.keys() { v.insert(format!("{o}_{k}"), m.s(&k)); } }
    }
    let inp = |k: &str| plain().a("data-p", k).a("value", v.get(k).map_or("", |s| s));
    let rows: Vec<_> = list.iter().map(|f| {
        let (ak, dk) = (format!("a_{}", f.k), format!("d_{}", f.k)); let base = |e: El| { let e = e.a("maxlength", "40").a("autocapitalize", "off").a("autocomplete", "off"); if f.number() { e.a("inputmode", "decimal") } else { e } }; let al = format!("{} 實際", f.name);
        let ac = if f.kind == "ok" { let e = el("select").c("input").a("data-p", &ak).a("aria-label", &al).k(["", "符合", "不符"].iter().map(|t| txt("option", if t.is_empty() { "請選擇" } else { t }).a("value", t)).collect::<Vec<_>>()); set_val(&e.0, &v[&ak]); e } else { let e = base(inp(&ak)).a("aria-label", &al); if f.need { e.c("input need").a("placeholder", "量測") } else { e } };
        let dc = if lock[&f.k] { txt("span", &format!("{}{}", match f.kind.as_str() { "min" => "≧ ", "max" => "≦ ", _ => "" }, v[&dk])).c(if f.kind == "ok" { "fx num tx" } else { "fx num" }) } else { let e = base(inp(&dk)).a("aria-label", &format!("{} 設計", f.name)); if f.kind == "bar" { e.a("placeholder", "例 #4@15") } else { e } };
        (el("span").c("lb").k((f.name.as_str(), f.number().then(|| txt("small", f.unit())))), dc, ac, el("p").c("vnm").a("data-m", &f.k).a("hidden", ""))
    }).collect();
    let note = note_box("data-p"); if let Some(a) = J(js(&note)).g("lastChild").0.dyn_ref::<HtmlElement>() { set_val(a, &v["note"]) }
    let ph = p.g("ph"); let form = Rc::new(Form { s: s.clone(), d: list.iter().map(|f| (f.k.clone(), v[&format!("d_{}", f.k)].clone())).collect(), items: list.clone(), note: note.clone(), bar: el("div").a("hidden", ""), from: el("p").c("sub").a("id", "pFrom"), told: RefCell::default() });
    let tpl = global("TPL").g(&sk).yes();
    s.set("sh", call("shotBox", &[ph.0.clone(), if has { r.g("photos").0 } else { NULL }, call("shotGet", &["part".into(), if has { r.g("id").0 } else { NULL }]).0, if tpl { arr([sk.as_str()]) } else { NULL }]).0);
    let must: Vec<_> = list.iter().filter(|f| f.need).map(|f| f.name.clone()).collect(); let save_b = btn("btn btn-primary", || {}).a("id", "pSave").t("儲存"); let me = js(&save_b); let save_b = save_b.on("click", move || save(me.clone()));
    let hint = if free { let f = form.clone(); Some(btn("btn btn-soft", move || {
        let mut n = 0; for i in &f.items { if i.need { continue } if let (Some(a), Some(d)) = (field(&format!("a_{}", i.k)), typed(&format!("d_{}", i.k))) { if !d.is_empty() && val(&a).is_empty() { set_val(&a, &d); n += 1 } } }
        f.check(); draft(); if n > 0 { toast(&format!("已帶入 {n} 項"), 0) } else { toast("沒有可以帶入的項目，請先填設計值", 1) }
    }).a("id", "pSame").css("justify-self:start;white-space:normal").k((ic("check"), "現場和設計相同，帶入實際"))) }
        else if !has { Some(el("div").c("notice").a("id", "pPre").k((ic("pencil"), format!("已先帶入設計值，不是量測結果。請現場核對，不同就改{}", if must.is_empty() { "。".into() } else { format!("；{}要填量到的數字。", must.join("、")) })))) } else { None };
    let title = if has || fix { format!("{} {}{}", flr(&pf(), &sk), if has { r.s("name") } else { s.s("name") }, if fix && !s.s("loc").is_empty() { format!("（{}）", s.s("loc")) } else { String::new() }) } else { format!("新增{t}") };
    let void = has.then(|| { let (r, s, t) = (r.clone(), s.clone(), t.clone()); btn("tool", move || ask_void(&r, &s, &t)).a("id", "pVoid").css("justify-self:start").k((ic("trash"), "刪除這筆")) });
    dv.fill(el("div").c("grid").css("gap:14px").k((
        (el("div").k((txt("h2", &title).c("section-title"), sub(&format!("{t}{}", if has { format!("　{}", r.s("id")) } else { String::new() })).c("sub num"))), el("div").c("grid").a("id", "pIss").css("gap:8px"),
            (!fix).then(|| el("div").c("grid").css("gap:10px").k((el("label").c("fl").k((format!("{t}編號"), inp("name").a("maxlength", "30").a("placeholder", match sk.as_str() { "牆" => "例 W15", "樓梯" => "例 ST1", _ => "" }).a("autocapitalize", "characters").a("autocomplete", "off"))), el("label").c("fl").k(("位置", inp("loc").a("id", "pLoc").a("maxlength", "60")))))), &form.from),
        (hint, el("div").c("cmpg").k((el("span"), txt("b", "設計").c("sub"), txt("b", "實際").c("sub"), rows)), &note, sub("沒有的項目兩格都空著，Word 不會列。")),
        (txt("h3", &format!("照片（{} 張）", ph.n("length"))).c("h3"), s.g("sh").g("el"), sub(&format!("{}照片右下角會印上日期。按儲存才上傳。", if tpl { "板子拍歪或拍倒會自動轉正，" } else { "" }))),
        el("div").c("f2").k((el("label").c("fl").k(("檢查日期", inp("date").a("type", "date"))), el("label").c("fl").k(("檢查人", inp("who").a("maxlength", "20").a("autocomplete", "off"))))),
        has.then(|| call("xlog", &[r.g("id").0])), void, el("div").c("savebar").k((&form.bar, save_b)))));
    let f = form.clone(); let dv = dv.on("input", move || { f.check(); draft() }); let f = form.clone();
    dv.on_ev("change", move |e| {
        let Some(i) = e.target().and_then(|t| t.dyn_into::<HtmlElement>().ok()) else { return }; let Some(k) = i.get_attribute("data-p") else { return };
        let it = f.items.iter().find(|f| k.strip_prefix("a_").or(k.strip_prefix("d_")) == Some(&f.k)); if let Some(it) = it { if it.kind == "bar" { set_val(&i, &fix_bar(&val(&i))) } }
        if k == "name" { f.recall() } f.check(); draft(); if let Some(it) = it { f.warn(it) }
    });
    form.check(); status(); if dr.is_some() { toast("已帶回上次還沒儲存的內容", 0) }
}
fn ask_void(r: &J, s: &J, t: &str) {
    let (r2, s2) = (r.clone(), s.clone());
    let f = func(move || { let (r, s) = (r2.clone(), s2.clone()); wasm_bindgen_futures::future_to_promise(async move {
        let who = gs("who"); let f = pf(); api(&["apiPartVoid".into(), f.into(), r.g("id").0, if who.is_empty() { r.g("who").0 } else { who.into() }]).await?;
        let x = data(&pf()); let id = r.s("id"); x.set("list", arr(x.g("list").list().into_iter().filter(|o| o.s("id") != id).map(|o| o.0))); store_del(&key(&s)); set("PS", NULL); attempt("part", &[])?; toast("已刪除", 0); Ok(JsValue::UNDEFINED)
    }).into() });
    call("askVoid", &["刪除這筆檢查？".into(), format!("{} 的{t}紀錄會從網站拿掉，試算表仍留著並標成作廢。", r.s("name")).into(), f]);
}
/// 這筆的狀態：不符、還缺什麼，點了跳過去
pub fn status() {
    let Some(b) = find("#pIss") else { return }; let s = cur(); let r = s.g("rec"); let bx = El(b); bx.fill(()); J(js(&bx)).set("hidden", !r.yes()); if !r.yes() { return }
    let (bad, mis) = (issues(&r, "不符"), issues(&r, "缺")); let li = |l: &[J]| el("ul").k(l.iter().map(|i| { let k = i.at(2).str(); el("li").k(lnk(&i.at(1).str(), move || jump(&k))) }).collect::<Vec<_>>());
    let ok = r.g("issues").list().is_empty().then(|| el("div").c("notice ok").k((ic("check"), txt("b", "已完成，全部符合設計"))));
    let bad = (!bad.is_empty()).then(|| { let l = bad.clone(); el("div").c("notice bad").k((ic("tri"), el("div").k((txt("b", &format!("{} 項和設計不符", bad.len())), li(&bad), btn("tool", move || patrol(&l)).a("id", "pToPt").css("margin-top:8px").t("登記到平面圖巡查"))))) });
    let mis = (!mis.is_empty()).then(|| el("div").c("notice").k((ic("pencil"), el("div").k((txt("b", &format!("還缺 {} 項", mis.len())), li(&mis))))));
    bx.fill((ok, bad, mis))
}
/// 把不符的內容帶去平面圖巡查登記
fn patrol(bad: &[J]) {
    let s = cur(); let (k, r) = (s.s("kind"), s.g("rec")); let p = spec(&k); let col = p.s("by") == "col"; let fix = s.g("fix").yes(); let desc: String = format!("{} {} {}", p.s("t"), r.s("name"), bad.iter().map(|i| i.at(1).str()).collect::<Vec<_>>().join("；")).chars().take(300).collect();
    leave(move || {
        set("PS", NULL); let t = obj(); let n = s.s("name"); t.set("x", s.g("x").0); t.set("y", s.g("y").0); t.set("tg", if fix { format!("{}{n}", if col { "c|" } else { "k|" }) } else { String::new() });
        t.set("loc", if fix { if col { format!("柱 {n}（{}）", s.s("loc")) } else { format!("BLOCK {n}") } } else if s.g("loc").yes() { s.s("loc") } else { r.s("loc") }); t.set("cat", if k.starts_with('鋁') || k.contains("支撐") { "模板" } else { "鋼筋" }); t.set("desc", desc); t.set("edit", true);
        set("TS", t.0); set("V", "pt"); call("head", &[]); call("draw", &[]); to_det("#tDet")
    })
}
/// 跳到某一欄並閃一下
pub fn jump(k: &str) {
    let n = if let Some(i) = k.strip_prefix("photo") { let i = rules::num(i); find("#pDet .shots").and_then(|b| b.children().item(if i.is_finite() { i as u32 } else { 0 })).and_then(|c| c.query_selector(".file").ok().flatten()).map(JsValue::from) } else { field(k).map(JsValue::from) };
    if let Some(n) = n { call("flash", &[n]); }
}
pub fn later(ms: i32, f: impl FnOnce() + 'static) { let _ = web_sys::window().unwrap().set_timeout_with_callback_and_timeout_and_arguments_0(go(f).unchecked_ref(), ms); }

/// 上次送出後斷線，可能其實有存到：先找一樣的接著用，不會重複登記
pub async fn once(s: &J, have: Vec<J>, fetch: Vec<JsValue>, pick: &str, x: &J, ks: &[&str]) -> Result<Option<J>, JsValue> {
    let id = |o: &J| if o.g("id").yes() { o.g("id") } else { o.g("no") };
    if s.g("rec").yes() || !s.g("sent").yes() { if !s.g("sent").yes() { s.set("sent", arr(have.iter().map(|o| id(o).0))) } return Ok(None) }
    let r = api(&fetch).await?; let l = if pick.is_empty() { r } else { r.g(pick) }; let sent = s.g("sent").strs();
    Ok(l.list().into_iter().find(|o| !sent.contains(&id(o).str()) && ks.iter().all(|k| tight(&o.s(k)) == tight(&x.s(k)))))
}
/// 存回畫面用的資料
fn keep(f: &str, s: &J, r: &J) { let x = data(f); let id = r.s("id"); let l = x.g("list"); match l.list().iter().position(|o| o.s("id") == id) { Some(i) => { let _ = js_sys::Reflect::set_u32(&l.0, i as u32, &r.0); } None => { l.0.unchecked_ref::<Array>().push(&r.0); } } let m = obj(); m.set("d", r.g("d").0); m.set("from", format!("{} {}", flr(f, &r.s("kind")), r.s("name"))); x.g("mem").set(&format!("{}|{}", r.s("kind"), r.s("name")), m.0); s.set("rec", r.0.clone()) }
pub fn save(btn: JsValue) {
    let (s, x, f) = (cur(), read(), pf()); let k = key(&s); let kd = s.s("kind"); let stop = |k: &str, t: &str, bad: u8| { jump(k); toast(t, bad) };
    if x.s("name").is_empty() { return stop("name", &format!("請填{}編號", spec(&kd).s("t")), 1) } if !s.g("fix").yes() && x.s("loc").is_empty() { return stop("loc", "請填位置，或在平面圖上點一下", 1) } if x.s("who").is_empty() { return stop("who", "請填檢查人", 1) }
    let off = rules::off(&kd, &x); if off.is_empty() { x.set("note", "") } else if x.s("note").is_empty() { return stop("note", &format!("有 {} 項不符（{}{}），請先填缺失說明再儲存", off.len(), off[0].name, if off.len() > 1 { "等" } else { "" }), 2) }
    if gs("who").is_empty() { set("who", x.s("who")); store_set("who", &x.s("who")); call("head", &[]); }
    draft(); let text = if count(&s) > 0.0 { "儲存並上傳照片…" } else { "儲存中…" };
    spawn_local(async move {
        let (s2, f2) = (s.clone(), f.clone());
        let r = busy(&btn, text, async move {
            let (s, f) = (s2, f2); if let Some(o) = once(&s, data(&f).g("list").list(), vec!["apiParts".into(), f.as_str().into()], "list", &x, &["kind", "name", "loc", "block"]).await? { x.set("id", o.g("id").0) }
            let who: JsValue = gs("who").into(); let r = api(&["apiPartSave".into(), f.as_str().into(), x.0.clone(), who]).await?; keep(&f, &s, &r); store_del(&k);
            let (id, s3, f3) = (r.g("id").0, s.clone(), f.clone());
            let each = Closure::<dyn FnMut(JsValue, JsValue, JsValue, JsValue) -> JsValue>::new(move |i, b, w, h| { let (id, s, f) = (id.clone(), s3.clone(), f3.clone()); wasm_bindgen_futures::future_to_promise(async move { let r = api(&["apiPartPhoto".into(), f.as_str().into(), id, i, b, w, h, gs("who").into()]).await?; keep(&f, &s, &r); Ok(r.0) }).into() }).into_js_value();
            method(&s.g("sh"), "send", &[x.g("date").0, each])?.wait().await?; Ok(s.g("rec").0)
        }).await;
        let mine = cur().0 == s.0 && gs("V") == "part";
        match r {
            Ok(r) => { if !mine || pf() != f { return } call("pdet", &[]); call("pmenu", &[]); pins(); to_det("#pDet"); let mis = issues(&r, "缺"); let bad = r.g("issues").list().len() - mis.len();
                if let Some(m) = mis.first() { toast(&format!("已儲存。還缺 {} 項，先填「{}」", mis.len(), m.at(1).str()), 1); let k = m.at(2).str(); later(420, move || jump(&k)) } else if bad > 0 { toast(&format!("已儲存，有 {bad} 項和設計不符"), 0) } else { toast("已儲存，這筆完成", 0) } }
            Err(e) => if mine { if s.g("rec").yes() { menu(); status() } call("sfail", &[btn, e, if count(&s) > 0.0 { "照片只在這一頁，先不要離開或重新整理。" } else { "" }.into()]); } else { toast(&format!("沒有存到：{}", msg(e)), 1) }
        }
    })
}

/// 產生前的防呆：沒填完的列出來，點了直接跳過去
fn gate(bad: Vec<J>, good: Vec<J>, unit: &str, open: impl Fn(J) + Clone + 'static, ok: impl Fn(Vec<J>) + 'static) {
    let end: Rc<RefCell<Option<J>>> = Rc::default(); let close = { let e = end.clone(); move || { let f = e.borrow().clone(); if let Some(f) = f { run(&f) } } };
    let l: Vec<_> = bad.iter().map(|r| { let (c, o, r2) = (close.clone(), open.clone(), r.clone()); el("li").k(lnk(&format!("{}{}：缺 {}", r.s("name"), if r.s("loc").is_empty() { String::new() } else { format!("　{}", r.s("loc")) }, join(&issues(r, "缺"))), move || { c(); o(r2.clone()) })) }).collect();
    let n = good.len(); let body = el("div").c("grid").k((el("div").c("notice").k((ic("pencil"), el("div").k((txt("b", &format!("{} {unit}還沒填完，點一下就會跳過去", bad.len())), el("ul").c("go").k(l))))),
        (n > 0).then(|| el("div").css("display:flex;justify-content:flex-end").k(btn("btn btn-primary", move || { close(); ok(good.clone()) }).a("id", "xGo").t(&format!("先產生填好的 {n} {unit}"))))));
    *end.borrow_mut() = Some(modal("還不能產生全部", &format!("{} {}", flr(&pf(), &kind()), block()), js(&body)));
}
pub fn docx(btn: &JsValue, two: bool) {
    let (k, f) = (kind(), pf()); let p = spec(&k); let (t, u) = (p.s("t"), p.s("u"));
    let a = if two { let w = all("鋁牆", &f); all("鋁柱", &f).into_iter().flat_map(|c| { let mut o = vec![c.clone()]; o.extend(w.iter().filter(|w| w.name == c.name).cloned()); o }).collect() } else { spots() };
    let i: Vec<Spot> = a.iter().filter(|i| i.rec.yes()).cloned().collect(); let (bad, good): (Vec<J>, Vec<J>) = i.iter().map(|i| i.rec.clone()).partition(|r| !issues(r, "缺").is_empty()); let left = if p.s("by") == "free" { 0 } else { a.len() - i.len() };
    let s = cur(); if s.yes() && dirty(&s) { return toast("照片還沒上傳，請先按儲存", 1) } if i.is_empty() { return toast(&format!("還沒有{t}的檢查紀錄"), 1) }
    let (b, u2) = (btn.clone(), u.clone()); let go = move |g: Vec<J>| {
        let parts = g.chunks(30).map(|c| vec!["apiPartDocx".into(), f.as_str().into(), if two { "鋁" } else { &k }.into(), arr(c.iter().map(|r| r.g("id").0))]).collect(); let (b, u, name) = (b.clone(), u2.clone(), JsValue::from(format!("part{k}")));
        let out = call("xout", &[name.clone()]); spawn_local(async move { make(b, out, parts).await; if left > 0 { if let Ok(o) = attempt("xout", &[name]) { sub(&format!("另外還有 {left} {u}未檢查，沒有列入。")).put(o.0.unchecked_ref()) } } })
    };
    if bad.is_empty() { return go(good) }
    gate(bad, good, &u, move |r| {
        if gs("V") != "part" || r.s("kind") != kind() { set("KIND", r.s("kind")); set("PS", NULL); set("V", "part"); call("head", &[]); call("part", &[]); }
        let id = r.s("id"); if let Some(s) = i.iter().find(|s| s.rec.s("id") == id) { open(s.clone()) } if let Some(m) = issues(&r, "缺").first() { let k = m.at(2).str(); later(420, move || jump(&k)) }
    }, go)
}
/// 照片傳完：換上新的紀錄，重畫這一頁
pub fn refresh() { let p = cur(); if p.yes() { if let Some(i) = spots().iter().find(|i| same(i)) { p.set("rec", if i.rec.yes() { i.rec.0.clone() } else { NULL }) } } pins(); menu(); detail() }
