//! 監造查驗：清單、填一份查驗表、拍照、缺失複查
use crate::{dom::*, host::*, o, part::{leave, make, once, st, later as wait_ms}, patrol::named, pic, rules::{self, Item}};
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{closure::Closure, JsCast, JsValue};
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlElement;

const NULL: JsValue = JsValue::NULL;
const OWN: &str = "自訂";
const MARKS: [(&str, &str, &str); 3] = [("o", "○", "合格"), ("x", "✕", "有缺失"), ("n", "／", "沒有這一項")];
fn cur() -> J { global("IS") }
fn spec(k: &str) -> J { global("INSP").g(k) }
fn unused(k: &str) -> bool { global("IOFF").g(k).yes() }
fn name(r: &J) -> String { let (k, t) = (r.s("kind"), r.s("title")); if k == OWN && !t.is_empty() { t } else { spec(&k).s("t") } }
fn md(v: &str) -> String { v.replace('-', "/") }
fn lack(r: &J) -> usize { r.g("chk").g("lack").list().len() }
fn flash(e: &HtmlElement) { call("flash", &[e.clone().into()]); }
fn field(k: &str) -> Option<HtmlElement> { find(&format!("#iDet [data-p=\"{k}\"]")) }
fn pins() { let b = global("PBX"); if b.yes() { run(&b.g("pins")) } }
fn status(r: &J) -> String { let c = r.g("chk"); match c.s("st").as_str() { "有缺失" => format!("缺失 {} 項", c.g("bad").list().len()), "未完成" => format!("還缺 {} 項", lack(r)), s => s.into() } }
fn state(r: &J) -> char { if !r.yes() { return 'n' } match r.g("chk").s("st").as_str() { "合格" | "已改善" => 'k', "有缺失" => 'x', _ => 'i' } }
/// 這一層這一棟的查驗表，新的在前
fn list(k: &str) -> Vec<J> { let mut l: Vec<J> = mine_of(&global("XD").g("insp").g(&pf())).into_iter().filter(|r| k.is_empty() || r.s("kind") == k).collect(); let c = |a: &J, b: &J, k: &str| b.s(k).cmp(&a.s(k)); l.sort_by(|a, b| c(a, b, "date").then(c(a, b, "id"))); l }
fn put(r: J) -> J {
    let l = global("XD").g("insp").g(&r.s("floor")); if !l.yes() { return r } match l.list().iter().rposition(|x| x.g("id") == r.g("id")) { Some(i) => l.set(&i.to_string(), r.0.clone()), None => l.push(r.0.clone()) }
    let (m, it, k) = (global("XD").g("imem"), r.g("items"), r.s("kind")); for i in it.keys() { let s = it.g(&i).g("s"); if s.yes() { if !m.g(&k).yes() { m.set(&k, obj().0) } m.g(&k).set(&i, s.0) } } r
}
pub fn need(f: &str, force: bool) -> JsValue {
    if global("XD").g("insp").g(f).yes() && !force { return js_sys::Promise::resolve(&JsValue::UNDEFINED).into() } let q = global("IQ"); if q.g(f).yes() { return q.g(f).0 } let fl = f.to_string();
    let p = later(async move { let r = api(&["apiInsp".into(), fl.as_str().into()]).await; let (x, e) = (global("XD"), global("IE")); match r { Ok(r) => { x.g("insp").set(&fl, r.g("list").0); x.set("imem", r.g("mem").0); x.set("itpl", if r.g("tpl").yes() { r.g("tpl").0 } else { obj().0 }); e.set(&fl, "") } Err(er) => e.set(&fl, msg(er)) }
        global("IQ").del(&fl); let v = gs("V"); let here = pf(); if (here == fl || v == "home" && call("upF", &[here.into()]).str() == fl) && !cur().yes() && (v == "insp" || v == "home") { attempt("draw", &[])?; } Ok(JsValue::UNDEFINED) }); q.set(f, p.clone()); p
}
pub fn draw() {
    if cur().yes() { return form() } let f = pf(); let Some(main) = find("main").map(El) else { return }; let picks = || call("xpicks", &["監造查驗".into()]);
    if !global("XD").g("insp").g(&f).yes() {
        let e = global("IE").s(&f); let bad = !e.is_empty() && !global("IQ").g(&f).yes(); let f2 = f.clone(); main.fill((picks(), el("section").c("card pad").k(if bad { el("div").c("grid").k((notice("notice bad", &format!("讀取失敗：{e}")), btn("btn btn-primary", move || { global("IE").set(&f2, ""); need(&f2, false); draw() }).css("justify-self:start").t("再試一次"))) } else { sub("讀取中").a("role", "status") }))); if !bad { need(&f, false); } return
    }
    let good: Vec<J> = list("").into_iter().filter(|r| lack(r) == 0).collect(); let mut rows: Vec<(String, J)> = vec![]; for k in global("INSP").keys() { let l = list(&k); if !l.is_empty() { rows.extend(l.into_iter().map(|r| (k.clone(), r))) } else if k != OWN && !unused(&k) { rows.push((k, J(NULL))) } }
    let cat = |k: &str| if k == OWN { OWN } else { "監造查驗" }; let cnt = |c: &str| rows.iter().filter(|r| cat(&r.0) == c).count(); if !gs("ICAT").is_empty() && cnt(&gs("ICAT")) == 0 { set("ICAT", "") } let now = gs("ICAT"); let out = call("xout", &["insp".into()]);
    let cats: Vec<El> = [("", "全部", rows.len()), ("監造查驗", "監造查驗", cnt("監造查驗")), (OWN, OWN, cnt(OWN))].into_iter().filter(|c| c.2 > 0).map(|(k, t, n)| btn("pill num", move || { set("ICAT", k); draw() }).a("aria-pressed", if now == k { "true" } else { "false" }).k((t, format!("（{n}）")))).collect();
    let body: Vec<El> = rows.iter().filter(|x| now.is_empty() || cat(&x.0) == now).map(|(k, r)| {
        let nm = if r.yes() { name(r) } else { spec(k).s("t") }; let (k2, r2) = (k.clone(), r.clone()); let go = move || open(&k2, r2.clone(), J(NULL)); let or = |v: String| if v.is_empty() { "—".into() } else { v }; let s = st(state(r)); let wd = (r.yes() && lack(r) == 0).then(|| { let b = btn("tool", || {}).a("aria-label", &format!("產生 Word：{nm} {}", r.s("loc"))).k((ic("download"), "Word")); let (me, r) = (js(&b), r.clone()); b.on("click", move || word(me.clone(), vec![r.clone()])) });
        let op = if r.yes() { btn("btn btn-soft", go).a("data-id", &r.s("id")).a("aria-label", &format!("打開 {nm} {}", r.s("loc"))).t("打開") } else { btn("btn btn-primary", go).a("data-new", k).a("aria-label", &format!("填表 {nm}")).k((ic("pen"), "填表")) };
        el("tr").c(if r.yes() { "" } else { "no" }).k((el("td").c("c1").k(txt("span", cat(k)).c("itag")), txt("td", &nm).c("c2"), txt("td", &if r.yes() { or(r.s("loc")) } else { "—".into() }).c("c3"), txt("td", &or(md(&r.s("date")))).c("c4 num"), el("td").c("c5").k(txt("span", &if r.yes() { status(r) } else { "未填".into() }).c("ist").a("style", &format!("--c:{}", s.2))), el("td").c("c6").k(el("div").k((wd, op)))))
    }).collect();
    let all = (good.len() > 1).then(|| { let b = btn("btn btn-soft", || {}).a("id", "iAll").t(&format!("填好的 {} 份合成一份 Word", good.len())); let me = js(&b); b.on("click", move || word(me.clone(), good.clone())) });
    main.fill((picks(), el("section").c("card pad").k((el("div").c("ihead").k((el("h2").c("section-title num").k((ic("stamp"), format!("查驗紀錄表（{}）", rows.len()))), txt("span", &format!("{f} {}", block())).c("badge badge-mut num"), el("div").c("ibtns").k((btn("btn btn-primary", add_new).a("id", "iNew").k((ic("plus"), "增加查驗表")), btn("btn btn-neutral", add_own).a("id", "iOwn").k((ic("clip"), "自訂空白檢查表")))))), el("div").c("icats").a("role", "group").a("aria-label", "類別").k(cats),
        el("table").c("itb").a("id", "iList").k((el("thead").k(el("tr").k(["類別", "查驗表", "位置", "日期", "狀態", ""].map(|t| txt("th", t).a("scope", "col")).into_iter().collect::<Vec<_>>())), el("tbody").k(body))), el("div").c("row").css("gap:8px;margin-top:14px").k((all, btn("tool", || { need(&pf(), true); }).t("重新整理"))), out))))
}
type End = Rc<RefCell<J>>;
fn close(e: &End) { let f = e.borrow().clone(); run(&f) }
fn end() -> End { Rc::new(RefCell::new(J(NULL))) }
fn right() -> El { el("div").css("display:flex;justify-content:flex-end") }
fn place() -> String { format!("{} {}", pf(), block()) }
/// 增加查驗表：選種類就開一份新的
fn add_new() {
    let k = el("select").c("input").a("id", "nKind").k(global("INSP").keys().into_iter().filter(|k| k != OWN && !unused(k)).map(|k| txt("option", &spec(&k).s("t")).a("value", &k)).collect::<Vec<_>>()); let l = el("input").c("input").a("id", "nLoc").a("maxlength", "300").a("placeholder", "可以空白，下一頁在平面圖上點"); let (e, k2, l2) = (end(), k.clone(), l.clone()); let e2 = e.clone();
    let go = btn("btn btn-primary", move || { close(&e2); open(&value(&k2), J(NULL), o! { loc: trimmed(&l2.0) }) }).a("id", "nGo").t("開始填寫"); let m = modal("增加查驗表", &place(), js(&el("div").c("grid").css("gap:14px").k((el("label").c("fl").k(("查驗表種類", k)), el("label").c("fl").k(("查驗位置", l)), right().k(go))))); e.replace(m);
}
fn cut(s: &str, n: usize) -> String { let v: Vec<u16> = s.encode_utf16().take(n).collect(); String::from_utf16_lossy(&v) }
/// 自訂空白檢查表：自己取名、一行一項；以前做過的可以直接帶出來用
fn add_own() {
    let t = el("input").c("input").a("id", "oName").a("maxlength", "40").a("placeholder", "例如：防水施工"); let x = el("textarea").c("input").a("id", "oItems").a("rows", "7").a("placeholder", "一行一項，標準寫在｜後面\n素地清潔｜乾燥、沒有灰塵\n塗布厚度｜2 mm 以上"); let tpl = global("XD").g("itpl"); let n = tpl.keys(); let e = end(); let d = parse(&format!("ie|{}|{}|{OWN}|new", pf(), block())); let e2 = e.clone();
    let back = (d.yes() && d.g("title").yes()).then(|| btn("btn btn-soft", move || { close(&e2); open(OWN, J(NULL), J(NULL)) }).a("id", "oBack").css("justify-self:start").t(&format!("接著填還沒儲存的「{}」", d.s("title"))));
    let old = (!n.is_empty()).then(|| el("div").c("fl").k(("用以前做過的", el("div").c("row").css("gap:8px").k(n[n.len().saturating_sub(8)..].iter().map(|n| { let (t, x, n2) = (t.clone(), x.clone(), n.clone()); let l = tpl.g(n); btn("pill", move || { set_val(&t.0, &n2); set_val(&x.0, &l.list().iter().map(|i| { let s = i.s("s"); format!("{}{}", i.s("t"), if s.is_empty() { s } else { format!("｜{s}") }) }).collect::<Vec<_>>().join("\n")) }).k(n.as_str()) }).collect::<Vec<_>>()))));
    let (e3, t2, x2) = (e.clone(), t.clone(), x.clone()); let go = btn("btn btn-primary", move || {
        let n = trimmed(&t2.0); let l: Vec<(String, String)> = value(&x2).split('\n').map(|i| { let p: Vec<&str> = i.split(['｜', '|', '\t']).collect(); (cut(&js_trim(p[0]), 60), cut(&js_trim(&p[1..].join(" ")), 200)) }).filter(|i| !i.0.is_empty()).take(60).collect(); if n.is_empty() { flash(&t2.0); return toast("請填檢查表名稱", 1) } if l.is_empty() { flash(&x2.0); return toast("請至少寫一個檢查項目", 1) }
        close(&e3); open(OWN, J(NULL), o! { title: n, extra: arr(l.into_iter().enumerate().map(|(j, (t, s))| o! { k: format!("x{j}"), t: t, s: s }.0)) })
    }).a("id", "oGo").t("開始填寫");
    let m = modal("自訂空白檢查表", &place(), js(&el("div").c("grid").css("gap:14px").k((back, old, el("label").c("fl").k(("檢查表名稱", t)), el("label").c("fl").k(("檢查項目", x)), right().k(go))))); e.replace(m);
}
fn word(b: JsValue, l: Vec<J>) { let (out, f) = (call("xout", &["insp".into()]), pf()); let parts = l.chunks(20).map(|c| vec!["apiInspDocx".into(), f.as_str().into(), arr(c.iter().map(|r| r.g("id").0))]).collect(); spawn_local(async move { make(b, out.clone(), parts).await; if out.g("isConnected").yes() && out.g("children").n("length") > 0.0 { out.m("scrollIntoView", &[o! { block: "nearest", behavior: "smooth" }.0]); } }) }

/* 一份查驗表 */
fn key(s: &J) -> String { format!("ie|{}|{}|{}|{}", s.s("floor"), s.s("block"), s.s("kind"), if s.g("rec").yes() { s.g("rec").s("id") } else { "new".into() }) }
fn parse(k: &str) -> J { J(store_get(k).and_then(|v| js_sys::JSON::parse(&v).ok()).unwrap_or(NULL)) }
fn clone(x: &J) -> JsValue { js_sys::JSON::parse(&json(x)).unwrap_or(NULL) }
/// 這種表在平面圖上點什麼；還沒有梁資料的樓層改點格子
fn by(k: &str) -> String { let b = spec(k).s("by"); if b == "beam" && !(gs("F") == pf() && !global("beams").list().is_empty()) { "bay".into() } else { b } }
pub fn open(k: &str, r: J, init: J) {
    let s = o! { kind: k, rec: r.0.clone(), floor: pf(), block: block(), up: arr::<JsValue>([]), auto: obj().0, open: obj().0 }; let g = |k: &str| r.g(k).0;
    let v = if r.yes() { o! { loc: g("loc"), tg: clone(&r.g("tg")), date: g("date"), when: g("when"), sub: g("sub"), by: g("by"), items: clone(&r.g("items")), extra: clone(&r.g("extra")), title: g("title") } } else { let it = obj(); let m = global("XD").g("imem").g(k); for i in m.keys() { it.set(&i, o! { s: m.g(&i).0 }.0) } o! { loc: "", tg: arr::<JsValue>([]), date: call("today", &[]).0, when: global("IWHEN").at(0).0, sub: "", by: global("who").0, items: it.0, extra: arr::<JsValue>([]), title: "" } }; s.set("v", v.0.clone());
    if init.yes() && k == OWN { js_sys::Object::assign(v.0.unchecked_ref(), init.0.unchecked_ref()); } else { let d = parse(&key(&s)); if d.yes() && d.g("items").yes() && (!r.yes() || d.g("upd") == r.g("upd")) { let v = d.g("v").some().unwrap_or(d); v.del("upd"); s.set("v", v.0); s.set("back", true) } }
    if init.g("loc").yes() && !s.g("v").g("loc").yes() { s.g("v").set("loc", init.g("loc").0) } let (a, b) = (s.clone(), s.clone()); s.set("sh", o! { dirty: func(move || (!a.g("up").list().is_empty()).into()), count: func(move || (a_len(&b) as f64).into()) }.0); set("IS", s.0.clone()); form(); call("scrollTo", &[0.into(), 0.into()]); if s.g("back").yes() { toast("接著上次還沒儲存的內容", 0) }
}
fn a_len(s: &J) -> usize { s.g("up").list().len() }
fn draft() { let s = cur(); if s.yes() { let v = o! { upd: if s.g("rec").yes() { s.g("rec").g("upd").0 } else { "".into() } }; js_sys::Object::assign(v.0.unchecked_ref(), s.g("v").0.unchecked_ref()); store_set(&key(&s), &json(&v)) } }
fn shut() { leave(|| { set("IS", NULL); draw(); call("scrollTo", &[0.into(), 0.into()]); }) }
/// 圖塊：柱、梁、BLOCK 都可以選很多個；顏色是自檢的狀態
#[derive(Clone)] struct Block { g: String, n: String, b: J, k: &'static str, s: char, d: J }
fn blocks() -> Vec<Block> {
    let s = cur(); let k = s.s("kind"); let y = by(&k); let mk = |g: &str, n: String, b: J, k, s, d| Block { g: format!("{g}|{n}"), n, b, k, s, d };
    if y == "beam" { let bb = call("bboxes", &[]); let me = block(); return global("beams").list().into_iter().filter(|b| b.g("d").s("block") == me).filter_map(|b| { let id = b.g("d").s("id"); let bx = bb.g(&id).some()?; Some(Block { g: format!("b|{id}"), n: b.g("d").s("beam"), b: bx, k: "beam", s: stat(&b), d: J(JsValue::UNDEFINED) }) }).collect() }
    if !global("XD").g("parts").g(&pf()).yes() { return vec![] } if y == "col" { return crate::part::all("柱", &pf()).into_iter().filter(|i| i.fix).map(|i| mk("c", i.name, i.b, "col", pst(&i.rec), i.d)).collect() }
    let own = !spec(&k).g("self").list().is_empty(); crate::part::all("板", &pf()).into_iter().filter(|i| i.fix).map(|i| mk("k", i.name, i.b, "bay", if own { pst(&i.rec) } else { 'n' }, J(JsValue::UNDEFINED))).collect()
}
fn chosen() -> Vec<Block> { let t = cur().g("v").g("tg").strs(); blocks().into_iter().filter(|b| t.contains(&b.g)).collect() }
fn uniq(l: impl IntoIterator<Item = String>) -> String { let mut o: Vec<String> = vec![]; for x in l { if !x.is_empty() && !o.contains(&x) { o.push(x) } } o.join("、") }
fn toggle(g: &str) { let t = cur().g("v").g("tg"); match t.strs().iter().position(|x| x == g) { Some(i) => { t.m("splice", &[(i as u32).into(), 1.into()]); } None => t.push(g) } located() }
fn beam_of(g: &str) -> J { crate::beam::by_id(g.trim_start_matches("b|")) }
/// 選好位置：寫出位置文字、帶出配筋
fn located() {
    let (s, on) = (cur(), chosen()); let v = s.g("v"); v.set("tg", arr(on.iter().map(|b| b.g.as_str()))); let text = if on.is_empty() { String::new() } else if on.len() == blocks().len() { "整層".into() } else { let mut o: Vec<&str> = vec![]; for b in &on { if !o.contains(&b.n.as_str()) { o.push(&b.n) } } o.join("、") + &if by(&s.s("kind")) == "beam" && on.len() == 1 { format!("　{}", loc(&beam_of(&on[0].g))) } else { String::new() } };
    if let Some(i) = field("loc") { set_val(&i, &text) } v.set("loc", text); auto(); draft(); pins(); items(false)
}
/// 選了位置就帶出結構圖的配筋；選到不同配筋就全部列出
fn auto() {
    let (s, on) = (cur(), chosen()); let o = obj(); let y = by(&s.s("kind")); if y == "col" && !on.is_empty() { for k in ["main", "co", "ti"] { o.set(k, uniq(on.iter().map(|b| b.d.s(k)))) } }
    if y == "beam" && on.len() == 1 {
        let d = beam_of(&on[0].g).g("d"); let t = |k: &str| { let v = d.g(k); if v.0.is_undefined() { "undefined".into() } else if v.0.is_null() { "null".into() } else { v.str() } }; let or = |k: &str| if d.g(k).yes() { d.s(k) } else { "無".into() }; let lr = |t: &str, a: &str, b: &str| if d.g(a).yes() || d.g(b).yes() { format!("{t} 左 {} 右 {}", or(a), or(b)) } else { String::new() }; let join = |l: [String; 2]| l.into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join("，"); let has = |n: &str, k: &str| if d.g(k).yes() { format!("{n} {}", d.s(k)) } else { String::new() }; let bars = |b: &str, p: &str| format!("{}，左 {} 中 {} 右 {} 支", t(b), t(&format!("{p}L")), t(&format!("{p}M")), t(&format!("{p}R")));
        o.set("top", bars("topBar", "t")); o.set("bot", bars("botBar", "b")); o.set("cut", join([lr("上", "tcL", "tcR"), lr("下", "bcL", "bcR")])); let lap = join([has("上", "lapT"), has("下", "lapB")]); o.set("lap", if lap.is_empty() { "這支沒有搭接".into() } else { lap }); o.set("ldh", if d.g("ldh").yes() { d.g("ldh").0 } else { "這支沒有".into() }); o.set("st", format!("{}／{}／{}", t("sL"), t("sM"), t("sR"))); o.set("web", if d.g("webBar").yes() { format!("{} {} 支", d.s("webBar"), t("webN")) } else { "這支沒有腹筋".into() })
    }
    s.set("auto", o.0)
}
/// 選的位置自檢做完沒有
fn own_check() -> String {
    let (s, on) = (cur(), chosen()); let kinds = spec(&s.s("kind")).g("self").strs(); let y = by(&s.s("kind")); let x = global("XD").g("parts").g(&pf()); if kinds.is_empty() { return String::new() } if on.is_empty() { return "在平面圖選好位置，這裡會顯示自檢做完了沒有。".into() } if y != "beam" && !x.yes() { return String::new() } if kinds[0] == "梁" && y != "beam" { return "這一層還沒有梁的自檢資料。".into() } let me = block();
    kinds.iter().map(|k| { let n: Vec<&str> = on.iter().filter(|b| if k == "梁" { b.s != 'k' } else { x.g("list").list().iter().find(|r| r.s("kind") == *k && r.s("block") == me && r.s("name") == b.n).map_or('n', pst) != 'k' }).map(|b| b.n.as_str()).collect(); format!("{}自檢完成 {}／{}{}", if k == "梁" { "梁鋼筋".into() } else { global("PART").g(k).s("t") }, on.len() - n.len(), on.len(), if !n.is_empty() && n.len() <= 6 { format!("（還沒：{}）", n.join("、")) } else { String::new() }) }).collect::<Vec<_>>().join("　")
}
pub fn form() {
    let s = cur(); let k = s.s("kind"); let (p, r, f) = (spec(&k), s.g("rec"), pf()); let nm = match by(&k).as_str() { "col" => "柱子", "beam" => "梁", _ => "格子（BLOCK）" }; let own = !p.g("self").list().is_empty(); let s1 = s.clone();
    let bx = call("planBox", &[o! { stay: true, pins: func(move || { if cur() != s1 { return arr::<JsValue>([]) } let t = s1.g("v").g("tg").strs(); arr(blocks().into_iter().map(|b| { let on = t.contains(&b.g); let c = st(b.s); let g = b.g.clone(); o! { b: b.b.0, k: b.k, c: if on { "var(--brand-500)" } else { c.2 }, t: format!("{}{}{}", b.n, if own { format!(" 自檢{}", c.1) } else { String::new() }, if on { " 已選" } else { "" }), on: on, go: func(move || { toggle(&g); JsValue::UNDEFINED }) }.0 })) }) }.0]); set("PBX", bx.0.clone());
    let doc_ = r.yes().then(|| { let b = btn("btn btn-primary", || {}).a("id", "iDoc").t("產生 Word"); let (me, s) = (js(&b), s.clone()); let b = b.on("click", move || { if unsaved(&s) { return toast("有改過還沒儲存，請先按儲存", 1) } if lack(&s.g("rec")) > 0 { return missing(&s.g("rec").g("chk")) } word(me.clone(), vec![s.g("rec")]) }); el("section").c("card pad a-doc").k((txt("h2", "查驗紀錄 Word").c("section-title"), sub("填完並儲存後就能產生，簽名欄留白手簽。"), el("div").c("row").css("margin-top:12px").k(b), call("xout", &["insp".into()]), el("div").css("margin-top:12px").k(call("xlog", &[r.g("id").0])))) });
    let key_ = own.then(|| el("div").c("key sub").css("margin-top:8px").k((txt("span", "顏色是自檢狀態："), crate::part::legend(), el("span").k((el("i").a("style", "--c:var(--brand-500)"), "已選"))))); let t = p.s("t"); let head = el("div").c("titlerow").k((el("div").c("row").css("gap:10px").k((btn("tool", shut).a("id", "iBack").t("回清單"), txt("h1", &if k == OWN { s.g("v").s("title") } else { format!("{t}查驗") }).c("h1"))), txt("span", &format!("{} {}{}", rules::flr(&f, &k), s.s("block"), if r.yes() { format!("　{}", r.s("id")) } else { String::new() })).c("sub num").css("font-size:14px")));
    let (s2, s3) = (s.clone(), s.clone()); let sel = el("div").c("row").css("gap:8px;margin-top:10px").k((btn("tool", move || { s2.g("v").set("tg", arr(blocks().into_iter().map(|b| b.g))); located() }).a("id", "iFull").t("整層都選"), btn("tool", move || { s3.g("v").set("tg", arr::<JsValue>([])); located() }).t("全部取消")));
    El(find("main").unwrap()).fill((head, el("div").c("px").k((el("section").c("card pad a-plan pcard").k((el("div").c("titlerow").k((el("h2").c("section-title num").a("id", "iSel"), el("div").c("row").css("gap:8px").k(bx.g("tools")))), sub(&format!("點{nm}選查驗位置，可以選很多個，再點一次取消。")), bx.g("box"), sel, key_)), el("section").c("card pad det a-det").a("id", "iDet").a("aria-label", &format!("{t}查驗")), doc_))));
    auto(); run(&bx.g("show")); detail(); if !global("XD").g("parts").g(&f).yes() { let w = call("xneed", &[f.as_str().into()]); spawn_local(async move { if w.wait().await.is_ok() && cur() == s { auto(); pins(); items(false) } }) } if global("plans").g(&f).none() { call("plan1", &[f.into()]); }
}
fn unsaved(s: &J) -> bool { a_len(s) > 0 || store_get(&key(s)).is_some_and(|v| !v.is_empty()) }
fn detail() {
    let (s, Some(d)) = (cur(), find("#iDet")) else { return }; let (v, r, k) = (s.g("v"), s.g("rec"), s.s("kind")); let q = |k: &'static str, kind: &str| { let i = el("input").c("input").a("data-p", k); let i = if kind == "date" { i.a("type", "date") } else { i.a("maxlength", kind) }; let i = if v.g(k).none() { i } else { i.a("value", &v.s(k)) }; let (e, v) = (i.0.clone(), v.clone()); i.on("input", move || { v.set(k, trimmed(&e)); draft(); items(true) }) }; let fl = |t: &str, e: El| el("label").c("fl").k((t, e)); let sv = btn("btn btn-primary", || {}).a("id", "iSave").t("儲存"); let me = js(&sv); let sv = sv.on("click", move || save(me.clone()));
    let v1 = v.clone(); let when = seg(&global("IWHEN").strs().into_iter().map(|w| (w.clone(), w)).collect::<Vec<_>>(), &v.s("when"), "查驗時機", move |x| { v1.set("when", x); draft(); detail() }).c("seg full"); let s1 = s.clone(); let more = btn("tool", move || { let x = s1.g("v").g("extra"); let n = x.list().iter().fold(0.0, |m: f64, e| m.max(rules::num(&e.s("k")[1..]) + 1.0)); let k = format!("x{n}"); x.push(o! { k: k.as_str(), t: "", s: "" }.0); s1.g("open").set(&k, true); draft(); items(false) }).a("id", "iAdd").a("data-p", "add").css("justify-self:start").t("加一項");
    let (s2, r2) = (s.clone(), r.clone()); let del = r.yes().then(|| btn("btn btn-soft", move || { let (s, r) = (s2.clone(), r2.clone()); named(move || void(&s, &r)) }).a("id", "iVoid").k((ic("trash"), "刪除"))); let badge = r.yes().then(|| txt("span", &status(&r)).c(&format!("badge {}", global("ISB").s(&r.g("chk").s("st")))));
    let top = (el("div").c("titlerow").k((el("h2").c("section-title num").a("id", "iCnt"), badge)), (k == OWN).then(|| fl("檢查表名稱", q("title", "40"))), fl("查驗位置", q("loc", "300").a("placeholder", "在平面圖上點，或自己寫")), el("div").c("f2").k((fl("查驗日期", q("date", "date")), fl("查驗人員", q("by", "20").a("autocomplete", "off")))), el("div").c("fl").k(("查驗時機", when)), fl("協力廠商（沒有就空白）", q("sub", "40")));
    El(d).fill((el("div").c("grid").css("gap:14px").k(top).k((sub("○ 合格　✕ 有缺失　／ 沒有這一項　★ 檢驗停留點").css("font-size:13px"), el("div").a("id", "iItems"), more, el("div").a("id", "iFix"))), el("div").c(if r.yes() { "savebar two" } else { "savebar" }).k((del, sv)))); items(false); fix()
}
fn void(s: &J, r: &J) {
    let (s1, r1) = (s.clone(), r.clone()); let f = func(move || { let (s, r) = (s1.clone(), r1.clone()); later(async move { let f = s.s("floor"); api(&["apiInspVoid".into(), f.as_str().into(), r.g("id").0, global("who").0]).await?; store_del(&key(&s)); let l = global("XD").g("insp"); l.set(&f, arr(l.g(&f).list().into_iter().filter(|x| x.g("id") != r.g("id")).map(|x| x.0))); set("IS", NULL); draw(); toast("已刪除", 0); Ok(JsValue::UNDEFINED) }) });
    call("askVoid", &["刪除這份查驗表？".into(), format!("{}　{}。會從網站拿掉，試算表仍留著並標成作廢。", name(r), r.s("loc")).into(), f]);
}
/// 一個查驗項目：表上固定的（f）或自己加的（e）
#[derive(Clone)] struct Row { k: String, f: Option<Rc<Spec>>, e: Option<J> }
struct Spec { k: String, name: String, std: String, star: bool, kind: String, want: String, unit: String, raw: J }
impl Spec { fn of(j: &J) -> Spec { Spec { k: j.at(0).str(), name: j.at(1).str(), std: j.at(2).str(), star: j.at(3).yes(), kind: j.at(4).str(), want: j.at(5).str(), unit: j.at(6).str(), raw: j.clone() } }
    fn text(&self, v: &J) -> String { let v = if v.yes() { v.str() } else { String::new() }; if self.std.contains("{v}") { self.std.replacen("{v}", if v.is_empty() { &self.want } else { &v }, 1) } else if v.is_empty() { self.std.clone() } else { format!("{}：{v}", self.std) } }
    fn meets(&self, it: &J) -> bool { call("iMeet", &[self.raw.0.clone(), it.0.clone()]).yes() } }
impl Row {
    fn item(&self) -> J { match &self.e { Some(e) => e.clone(), None => { let l = cur().g("v").g("items"); l.g(&self.k).some().unwrap_or_else(obj) } } }
    /// 要寫入時才真的放進去
    fn own(&self) -> J { match &self.e { Some(e) => e.clone(), None => { let l = cur().g("v").g("items"); if !l.g(&self.k).yes() { l.set(&self.k, obj().0) } l.g(&self.k) } } }
    fn set(&self, q: &str, x: &str) { let i = self.own(); if x.is_empty() { i.del(q) } else { i.set(q, x) } draft(); items(true) }
    /// 實測沒達到標準就自動標 ✕；改回達標時還原
    fn measured(&self, x: &str) { self.set("m", x); let it = self.own(); let f = self.f.as_ref().unwrap(); if !x.is_empty() && !f.meets(&it) { if it.s("r") != "x" { it.set("z", if it.g("r").yes() { it.g("r").0 } else { "-".into() }); it.set("r", "x") } } else if it.g("z").yes() { if it.s("z") == "-" { it.del("r") } else { it.set("r", it.g("z").0) } it.del("z") } draft(); items(true) }
    fn name(&self) -> String { self.f.as_ref().map_or_else(|| self.e.as_ref().unwrap().s("t"), |f| f.name.clone()) }
    fn title(&self) -> String { self.f.as_ref().map_or("自填項目".into(), |f| f.name.clone()) }
    fn standard(&self, it: &J) -> String { match &self.f { None => it.s("s"), Some(f) => if it.g("s").yes() { it.s("s") } else { f.text(&it.g("v")) } } }
}
fn parse_float(s: &str) -> f64 { js_sys::parse_float(s) }
/// light：只更新數字和提示，不重畫輸入框
pub fn items(light: bool) {
    let (s, Some(w)) = (cur(), find("#iItems")) else { return }; let (v, p, a) = (s.g("v"), spec(&s.s("kind")), s.g("auto")); let specs: Vec<Rc<Spec>> = p.g("f").list().iter().map(|f| Rc::new(Spec::of(f))).collect(); let it = v.g("items"); let known = !v.g("tg").list().is_empty() && !a.keys().is_empty(); for f in &specs { let x = a.g(&f.k); if x.yes() { if !it.g(&f.k).yes() { it.set(&f.k, obj().0) } it.g(&f.k).set("v", x.0) } else if it.g(&f.k).yes() && known { it.g(&f.k).del("v") } }
    let c = call("inspCheck", &[o! { kind: s.g("kind").0, title: v.g("title").0, loc: v.g("loc").0, date: v.g("date").0, by: v.g("by").0, items: it.0, extra: v.g("extra").0, fixDate: "" }.0]); let (bad, tg) = (c.g("bad").list().len(), v.g("tg").list().len()); if let Some(e) = find("#iCnt") { e.set_text_content(Some(&format!("已標記 {}／{} 項{}", c.s("done"), c.s("all"), if bad > 0 { format!("，缺失 {bad} 項") } else { String::new() }))) } if let Some(e) = find("#iSel") { e.set_text_content(Some(&if tg > 0 { format!("已選 {tg} 個位置") } else { "選查驗位置".into() })) }
    if light { return each(&w, "paint") } let n = specs.len(); let l: Vec<El> = specs.into_iter().enumerate().map(|(i, f)| item(Row { k: f.k.clone(), f: Some(f), e: None }, i + 1)).chain(v.g("extra").list().into_iter().enumerate().map(|(i, e)| item(Row { k: e.s("k"), f: None, e: Some(e) }, n + i + 1))).collect(); El(w).fill(l)
}
fn each(w: &HtmlElement, what: &str) { if let Ok(l) = w.query_selector_all(".ii") { for i in 0..l.length() { if let Some(n) = l.item(i) { run(&J(n.into()).g(what)) } } } }
pub fn pictures() { if let Some(w) = find("#iItems") { each(&w, "pics") } }
fn item(row: Row, n: usize) -> El {
    let s = cur(); let (k, it, e) = (row.k.clone(), row.item(), row.e.clone()); let own = e.is_some(); let ed = s.g("open").g(&k).yes() || own && row.name().is_empty(); let nt = el("input").c("input").a("data-q", "n").a("aria-label", &format!("{} 說明", row.name())).a("maxlength", "200").a("value", &it.s("n")); let (r1, e1) = (row.clone(), nt.0.clone()); let nt = nt.on("input", move || r1.set("n", &trimmed(&e1))); let hint = el("p").c("badc sub").css("grid-column:1/-1");
    let mk = el("div").c("omk").a("role", "group").a("aria-label", &format!("{} 結果", row.title())).k(MARKS.iter().map(|&(m, t, al)| { let (r, nt) = (row.clone(), nt.0.clone()); btn("", move || { let it = r.own(); let au = it.g("z").yes(); it.del("z"); r.set("r", if it.s("r") == m && !(au && m == "x") { "" } else { m }); let it = r.item(); if m == "x" && it.s("r") == "x" && !it.g("n").yes() { let _ = nt.focus(); } }).a("data-m", m).a("aria-label", al).t(t) }).collect::<Vec<_>>());
    let std = el("span"); let st_in = ed.then(|| { let i = el("input").c("input").a("data-q", "s").a("maxlength", "200").a("placeholder", "查驗標準").a("aria-label", "查驗標準").a("value", &row.standard(&it)); let (r, e) = (row.clone(), i.0.clone()); i.on("input", move || { let x = trimmed(&e); let x = if r.f.as_ref().is_some_and(|f| x == f.text(&r.item().g("v"))) { String::new() } else { x }; r.set("s", &x) }) });
    let ph = el("div").c("iph"); let fi = el("input").a("type", "file").a("accept", "image/*").flag("multiple", true).a("aria-label", &format!("{} 照片", row.title())); let (e1, k1) = (fi.0.clone(), k.clone()); let fi = fi.on("change", move || { let l: Vec<JsValue> = js_sys::Array::from(&J(e1.clone().into()).g("files").0).iter().collect(); set_val(&e1, ""); for f in l { add_photo(&k1, f) } });
    let title = match &e { Some(e) if ed => { let i = el("input").c("input").a("data-q", "t").a("maxlength", "60").a("placeholder", &format!("{n}. 查驗項目")).a("aria-label", "查驗項目").a("value", &e.s("t")); let (e, x) = (e.clone(), i.0.clone()); i.on("input", move || { e.set("t", trimmed(&x)); draft(); items(true) }) } _ => txt("b", &format!("{n}. {}{}", if row.f.as_ref().is_some_and(|f| f.star) { "★ " } else { "" }, row.name())) };
    let (r2, s2, k2) = (row.clone(), s.clone(), k.clone()); let change = lnk(if ed { "好了" } else if own { "改這一項" } else { "改標準" }, move || { if r2.e.is_some() && ed && r2.name().is_empty() { return toast("請寫查驗項目", 1) } s2.g("open").set(&k2, !ed); items(false) }); let istd = el("div").c("istd"); let istd = match st_in { Some(i) => istd.k(i), None => istd.k(&std) }.k(("　", change));
    let own_text = if k == "doc" { own_check() } else { String::new() }; let measure = row.f.as_ref().filter(|f| !f.kind.is_empty()).map(|f| {
        let i = el("input").c("input num").a("data-q", "m").a("maxlength", "40").a("placeholder", "實測").a("aria-label", &format!("{} 實測", f.name)).a("value", &it.s("m")); let (r, e, r3, e3, h) = (row.clone(), i.0.clone(), row.clone(), i.0.clone(), hint.0.clone());
        let i = i.on("input", move || r.measured(&trimmed(&e))).on("change", move || { let f = r3.f.as_ref().unwrap(); if f.kind == "bar" && !val(&e3).is_empty() { let v = rules::fix_bar(&val(&e3)); set_val(&e3, &v); r3.measured(&v) } let it = r3.item(); if it.g("m").yes() && !f.meets(&it) { toast(&format!("{}：{}", f.name, h.text_content().unwrap_or_default()), 2) } }); (el("label").c("imm").k((i, (!f.unit.is_empty()).then(|| txt("small", &f.unit)))), f.kind.clone()) });
    let iin = el("div").c(if measure.is_some() { "iin m" } else { "iin" }).k((measure.map(|m| m.0), &nt, el("label").c("tool file").k((ic("image"), "照片", fi)))); let drop = e.as_ref().filter(|_| ed).map(|e| { let (e, s, k) = (e.clone(), s.clone(), k.clone()); lnk("刪掉這一項", move || { let v = s.g("v"); v.set("extra", arr(v.g("extra").list().into_iter().filter(|x| *x != e).map(|x| x.0))); s.set("up", arr(s.g("up").list().into_iter().filter(|u| u.s("k") != k).map(|u| u.0))); draft(); items(false) }).css("justify-self:start") });
    let bx = el("div").c("ii").a("data-p", &format!("i_{k}")).k((el("div").c("iih").k((title, istd)), &mk, (!own_text.is_empty()).then(|| sub(&own_text).c("sub iself")), iin, &hint, &ph, drop)); let me = J(js(&bx)); let b1 = bx.0.clone();
    let paint = Closure::<dyn FnMut()>::new(move || {
        let it = row.item(); let r = it.s("r"); let kids = mk.0.children(); for (i, m) in MARKS.iter().enumerate() { if let Some(b) = kids.item(i as u32) { let _ = b.set_attribute("aria-pressed", if r == m.0 { "true" } else { "false" }); } } std.0.set_text_content(Some(&row.standard(&it))); let _ = nt.0.set_attribute("placeholder", if r == "x" { "缺失說明（必填）" } else if own { "實測或說明（有需要才寫）" } else { "說明（有需要才寫）" }); mark(&nt.0, "vno", r == "x" && !it.g("n").yes()); let no = row.f.as_ref().is_some_and(|f| !f.meets(&it)); if let Some(m) = b1.query_selector("[data-q=m]").ok().flatten() { mark(m.unchecked_ref(), "vno", no) }
        let text = if !no { String::new() } else { let f = row.f.as_ref().unwrap(); let m = it.s("m"); let gap = if f.kind == "rng" { String::new() } else { let i = Item { k: String::new(), name: String::new(), kind: f.kind.clone(), std: J(NULL), text: if f.unit == "N-m" { "N-m".into() } else { String::new() }, need: false }; let d = if it.g("v").yes() { it.s("v") } else { f.want.clone() }; format!("，{}", i.gap(&d, &if f.kind == "bar" { m.clone() } else { J(parse_float(&m).into()).str() }).replacen("公分", if f.unit.is_empty() { "公分" } else { &f.unit }, 1)) }; format!("實測 {m} 沒有達到標準{gap}{}", if r == "o" { "，卻標合格" } else if it.g("z").yes() { "，已標 ✕，請寫缺失說明" } else { "" }) }; hint.0.set_text_content(Some(&text)); hint.0.set_hidden(!no); mark(&b1, "bad", r == "x")
    }).into_js_value(); me.set("paint", paint); let ph2 = ph.clone(); let k3 = k.clone(); me.set("pics", Closure::<dyn FnMut()>::new(move || { let s = cur(); let l: Vec<El> = s.g("rec").g("ph").list().into_iter().filter(|p| p.at(0).str() == k3).map(|p| saved(&s, p.at(1).str())).chain(s.g("up").list().into_iter().filter(|u| u.s("k") == k3).map(|u| { let u2 = u.clone(); let b = btn("ith new", move || if u2.g("th").yes() { waiting(&u2) }).a("aria-label", "還沒上傳的照片，點開可以轉向"); if u.g("th").yes() { b.k(el("img").a("src", &u.s("th")).a("alt", "還沒上傳")) } else { b.k(txt("span", "處理中").c("sub")) } })).collect(); ph2.0.set_hidden(l.is_empty()); ph2.fill(l) }).into_js_value());
    run(&me.g("paint")); run(&me.g("pics")); bx
}
/* 照片 */
async fn fetch(rec: &str) -> Result<String, JsValue> { let c = global("SHOTS"); if c.g(rec).yes() { return Ok(c.s(rec)) } let s = cur(); let b = api(&["apiInspShot".into(), s.g("floor").0, s.g("rec").g("id").0, rec.into()]).await?; let u = format!("data:image/jpeg;base64,{}", b.str()); c.set(rec, u.as_str()); Ok(u) }
fn saved(s: &J, rec: String) -> El {
    let b = btn("ith", || {}).a("aria-label", "放大照片").k(ic("image")); let (e, s) = (b.clone(), s.clone());
    spawn_local(async move { match fetch(&rec).await { Ok(src) => { e.fill(el("img").a("src", &src).a("alt", "查驗照片")); let _ = e.on("click", move || { let (s, rec) = (s.clone(), rec.clone()); view(&src, "移除這張照片", move |b| { let (s, rec) = (s.clone(), rec.clone()); later(async move { let s2 = s.clone(); let r = busy(&b, "移除中…", async move { let who = global("who"); api(&["apiInspPhotoDel".into(), s2.g("floor").0, s2.g("rec").g("id").0, rec.into(), if who.yes() { who.0 } else { s2.g("v").g("by").0 }]).await.map(|r| r.0) }).await?; s.set("rec", put(r).0); if cur() == s { if store_get(&key(&s)).is_some_and(|v| !v.is_empty()) { draft() } items(false) } Ok(JsValue::UNDEFINED) }) }) }); } Err(_) => e.fill(txt("span", "讀不到").c("sub")) } }); b
}
fn view(src: &str, t: &str, f: impl Fn(JsValue) -> JsValue + 'static) {
    let e = end(); let b = btn("btn btn-soft", || {}).t(t); let (me, e2, f) = (js(&b), e.clone(), Rc::new(f)); let b = b.on("click", move || { let (me, e, f) = (me.clone(), e2.clone(), f.clone()); named(move || { let p = J(f(me)); spawn_local(async move { match p.wait().await { Ok(_) => close(&e), Err(x) => toast(&format!("沒有成功：{}", msg(x)), 1) } }) }) });
    let m = modal("查驗照片", "", js(&el("div").c("grid").k((el("div").c("pics big").k(el("img").a("src", src).a("alt", "查驗照片")), right().k(b))))); e.replace(m);
}
/// 還沒上傳的照片：點開可以轉向或不要
fn waiting(u: &J) {
    let (s, e) = (cur(), end()); let im = el("img").a("src", &u.s("th")).a("alt", "還沒上傳的照片"); let (e1, u1, u2, im2) = (e.clone(), u.clone(), u.clone(), im.0.clone()); let no = btn("btn btn-soft", move || { drop(&s, &u1); close(&e1); pictures() }).t("不要這張");
    let turn = btn("btn btn-primary", move || { u2.set("man", true); u2.set("rot", (pic::rot(&u2) + 90.0) % 360.0); let (u, im) = (u2.clone(), im2.clone()); spawn_local(async move { let m = match attempt("loadImg", &[u.g("f").0]) { Ok(m) => m.wait().await, Err(e) => Err(e) }; if let Ok(m) = m { let t = pic::thumb(&m, pic::rot(&u), Some(900.0)); let _ = im.set_attribute("src", &t); u.set("th", t); pictures() } }) }).t("轉向");
    let m = modal("還沒上傳的照片", "按儲存才會上傳", js(&el("div").c("grid").k((el("div").c("pics big").k(im), right().css("display:flex;justify-content:flex-end;gap:8px").k((no, turn)))))); e.replace(m);
}
fn drop(s: &J, u: &J) { s.set("up", arr(s.g("up").list().into_iter().filter(|x| x != u).map(|x| x.0))) }
/// 這種表會拍到哪種自檢板，用來自動轉正
fn boards(k: &str) -> JsValue { match k { "柱" => arr(["柱", "續接"]), "版" => arr(["板"]), _ => NULL } }
fn add_photo(k: &str, file: JsValue) {
    let s = cur(); if a_len(&s) + s.g("rec").g("ph").list().len() >= 40 { return toast("一份最多 40 張照片", 1) } let u = o! { k: k, f: file, rot: 0, th: NULL }; s.g("up").push(u.0.clone()); pictures();
    spawn_local(async move { let r = match attempt("lookX", &[u.0.clone(), boards(&s.s("kind"))]) { Ok(p) => p.wait().await, Err(e) => Err(e) }; match r { Ok(im) => { u.set("th", pic::thumb(&im, pic::rot(&u), Some(900.0))); if cur() == s { pictures() } } Err(_) => { drop(&s, &u); if cur() == s { pictures() } toast("有一張照片打不開，請改用 JPG", 1) } } })
}
/// 還缺什麼：說出第一項並跳過去
fn missing(c: &J) { let l = c.g("lack").list(); let k = l[0].at(1).str(); toast(&format!("還缺 {} 項：{}", l.len(), l[0].at(0).str()), 1); wait_ms(420, move || if let Some(n) = field(&k) { flash(&n) }) }
fn save(b: JsValue) {
    let s = cur(); let v = s.g("v"); let who = global("who"); let me = if who.yes() { who.0.clone() } else { v.g("by").0 }; let stop = |k: &str, t: &str| { if let Some(e) = field(k) { flash(&e) } toast(t, 1) }; if !v.g("by").yes() { return stop("by", "請填查驗人員") } if s.s("kind") == OWN && !v.g("title").yes() { return stop("title", "請填檢查表名稱") } if !v.g("loc").yes() { return stop("loc", "請在平面圖選查驗位置，或自己寫") } if !who.yes() { set("who", v.g("by").0); store_set("who", &v.s("by")); call("head", &[]); }
    let id = if s.g("rec").yes() { s.g("rec").g("id").0 } else { s.g("rec").0 }; let g = |k: &str| v.g(k).0; let x = o! { id: id, block: s.g("block").0, kind: s.g("kind").0, title: g("title"), loc: g("loc"), tg: g("tg"), date: g("date"), when: g("when"), sub: g("sub"), by: g("by"), items: g("items"), extra: arr(v.g("extra").list().into_iter().filter(|e| e.g("t").yes()).map(|e| e.0)) }; let (k, sent) = (key(&s), json(&v)); draft();
    let text = if a_len(&s) > 0 { "儲存並上傳照片…" } else { "儲存中…" }; spawn_local(async move {
        let s2 = s.clone(); let r = busy(&b, text, async move {
            let s = s2; let f = s.g("floor").0; if let Some(o) = once(&s, global("XD").g("insp").g(&s.s("floor")).list(), vec!["apiInsp".into(), f.clone()], "list", &x, &["kind", "block", "loc", "date", "by"]).await? { x.set("id", o.g("id").0) } let r = api(&["apiInspSave".into(), f.clone(), x.0.clone(), me.clone()]).await?;
            // 上次照片其實有傳到，就不再傳一次
            let n = r.g("ph").list().len(); let pn = s.g("pn"); if !pn.none() && n as f64 > pn.num() { let up = s.g("up").list(); s.set("up", arr(up.into_iter().skip(n - pn.num() as usize).map(|u| u.0))) } s.set("pn", NULL); let id = r.g("id").0; s.set("rec", put(r).0); if json(&s.g("v")) == sent { store_del(&k) }
            for u in s.g("up").list() { attempt("lookX", &[u.0.clone(), boards(&s.s("kind"))])?.wait().await?; let q = attempt("shrink", &[u.g("f").0, true.into(), u.g("rot").0, v.g("date").0])?.wait().await?; s.set("pn", s.g("rec").g("ph").list().len() as f64); let n = api(&["apiInspPhoto".into(), f.clone(), id.clone(), u.g("k").0, pic::b64(&q.s("url")).into(), q.g("w").0, q.g("h").0, me.clone()]).await?; s.set("pn", NULL); if let Some(p) = n.g("ph").list().last() { global("SHOTS").set(&p.at(1).str(), q.g("url").0) } s.set("rec", put(n).0); drop(&s, &u) } Ok(JsValue::UNDEFINED)
        }).await;
        let here = cur() == s && gs("V") == "insp"; match r { Ok(_) => { if !here { return } let c = s.g("rec").g("chk"); form(); if !c.g("lack").list().is_empty() { return missing(&c) } let bad = c.s("st") == "有缺失"; toast(&if bad { format!("已儲存，有 {} 項缺失，改善後在這裡登記複查", c.g("bad").list().len()) } else { format!("已儲存，{}", c.s("st")) }, 0); if bad { wait_ms(300, || if let Some(n) = find("#iFix") { J(n.into()).m("scrollIntoView", &[o! { block: "center", behavior: "smooth" }.0]); }) } }
            Err(e) => if here { if s.g("rec").yes() { pictures() } call("sfail", &[b, e, if a_len(&s) > 0 { "照片只在這一頁，先不要離開或重新整理。" } else { "" }.into()]); } else { toast(&format!("沒有存到：{}", msg(e)), 1) } }
    })
}
/// 缺失複查
fn fix() {
    let (s, Some(w)) = (cur(), find("#iFix").map(El)) else { return }; let r = s.g("rec"); let c = r.g("chk"); if !r.yes() || lack(&r) > 0 || c.g("bad").list().is_empty() { return w.fill(()) } let (s1, r1) = (s.clone(), r.clone());
    let go = move |b: JsValue, x: J| { if unsaved(&s1) { return toast("上面有改過還沒儲存，請先按儲存", 1) } let (s, r) = (s1.clone(), r1.clone()); named(move || spawn_local(async move { let (f, id, x2) = (s.g("floor").0, r.g("id").0, x.0.clone()); let n = busy(&b, "儲存中…", async move { api(&["apiInspFix".into(), f, id, x2, global("who").0]).await.map(|r| r.0) }).await; match n { Ok(n) => { s.set("rec", put(n).0); if cur() == s { form() } toast(if x.g("date").yes() { "已登記改善" } else { "已改回有缺失" }, 0) } Err(e) => toast(&format!("沒有存到：{}", msg(e)), 1) } })) };
    let ls = el("ul").css("margin:6px 0 0;padding-left:20px").k(c.g("bad").list().iter().map(|b| txt("li", &format!("{}：{}", b.at(0).str(), b.at(1).str()))).collect::<Vec<_>>());
    if r.g("fixDate").yes() { let b = lnk("改回還沒改善", || {}).a("id", "iOpen"); let me = js(&b); return w.fill(el("div").c("notice ok").k((ic("check"), el("div").k((txt("b", &format!("缺失已改善　{}　{}", md(&r.s("fixDate")), r.s("fixBy"))), r.g("fix").yes().then(|| txt("div", &r.s("fix"))), ls, b.on("click", move || go(me.clone(), obj()))))))) }
    let d = el("input").c("input").a("type", "date").a("value", &call("today", &[]).str()); let by = el("input").c("input").a("maxlength", "20").a("autocomplete", "off").a("value", &gs("who")); let tx = el("input").c("input").a("maxlength", "300"); let ok = btn("btn btn-primary", || {}).a("id", "iFixOk").css("justify-self:end").t("登記已改善"); let (me, d1, b1, t1) = (js(&ok), d.0.clone(), by.0.clone(), tx.0.clone());
    let ok = ok.on("click", move || { if val(&d1).is_empty() { flash(&d1); return toast("請填複查日期", 1) } if trimmed(&b1).is_empty() { flash(&b1); return toast("請填複查人員", 1) } go(me.clone(), o! { date: val(&d1), by: trimmed(&b1), note: trimmed(&t1) }) });
    w.fill(el("div").c("ifx").k((txt("h3", "缺失複查").c("h3"), ls, el("div").c("f2").k((el("label").c("fl").k(("複查日期", d)), el("label").c("fl").k(("複查人員", by)))), el("label").c("fl").k(("改善說明（有需要才寫）", tx)), ok)))
}
