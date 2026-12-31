//! 平面圖巡查：在圖上點位置登記問題、改善後複查、產生紀錄
use crate::{dom::*, host::*, o, part::{count, leave, make, method, once, to_det}};
use wasm_bindgen::{closure::Closure, JsCast, JsValue};
use wasm_bindgen_futures::spawn_local;

const NULL: JsValue = JsValue::NULL;
fn cur() -> J { global("TS") }
fn data() -> J { global("XD").g("pts").g(&pf()) }
fn list() -> Vec<J> { mine_of(&data()) }
fn show() -> String { gs("PTF") }
fn no(o: &J) -> String { o.s("no").split("-P").nth(1).map_or("NaN".into(), |n| J(crate::rules::num(n).into()).str()) }
fn open_(o: &J) -> bool { o.s("st") == "待改善" }
fn color(o: &J) -> &'static str { if open_(o) { "var(--bad-500)" } else { "var(--ok-700)" } }
fn key(no: &str) -> String { format!("td|{}|{}", pf(), if no.is_empty() { block() } else { no.into() }) }
fn field(k: &str) -> Option<web_sys::HtmlElement> { find(&format!("#tDet [data-t=\"{k}\"]")) }
fn typed(k: &str) -> String { field(k).map(|e| trimmed(&e)).unwrap_or_default() }
fn pins() { let b = global("PBX"); if b.yes() { run(&b.g("pins")) } }
fn is_open(o: &J) -> bool { let r = cur().g("rec"); r.yes() && r.s("no") == o.s("no") }
fn pics(o: &J) -> Vec<J> { o.g("photos").list().into_iter().filter(J::yes).collect() }
fn md(v: &str) -> String { v.replace('-', "/") }
fn badge(o: &J) -> El { txt("span", &o.s("st")).c(if open_(o) { "badge badge-x" } else { "badge badge-ok" }) }
fn draft_of(no: &str) -> J { let v = call("tdget", &[if no.is_empty() { JsValue::UNDEFINED } else { no.into() }]); if v.yes() { v } else { J(NULL) } }
/// 有名字才做，沒有就先問
pub fn named(f: impl FnOnce() + 'static) { call("named", &[go(f)]); }

fn open(o: J) { leave(move || { set("TS", o! { rec: o.0.clone() }.0); pins(); menu(); detail(); let b = global("PBX"); if b.yes() { b.m("to", &[o.g("x").0, o.g("y").0]); } to_det("#tDet") }) }
pub fn menu() {
    let Some(m) = find("#tMenu") else { return }; let (a, f) = (list(), show()); let n = |s: &str| a.iter().filter(|o| s == "全部" || o.s("st") == s).count(); if let Some(e) = find("#tCount") { e.set_text_content(Some(&format!("待改善 {} 項", n("待改善")))) }
    if let Some(e) = find("#tFil") { El(e).fill(["待改善", "已改善", "全部"].map(|s| btn("pill", move || { set("PTF", s); menu(); pins() }).a("data-s", s).a("aria-pressed", if f == s { "true" } else { "false" }).t(&format!("{s} {}", n(s)))).into_iter().collect::<Vec<_>>()) }
    let l: Vec<El> = a.iter().filter(|o| f == "全部" || o.s("st") == f).rev().map(|o| { let (me, p) = (o.clone(), pics(o).len()); btn("tli", move || open(me.clone())).a("aria-current", if is_open(o) { "true" } else { "false" }).k((txt("i", &no(o)).c("pin num").a("style", &format!("--c:{}", color(o))), el("span").css("display:grid;gap:2px").k((txt("b", &o.s("desc")).css("color:var(--ink)"), txt("span", &format!("{}　{}", o.s("cat"), o.s("loc"))).c("sub num"), txt("span", &format!("{}　{}{}", md(&o.s("date")), o.s("by"), if p > 0 { format!("　照片 {p} 張") } else { String::new() })).c("sub num"))), badge(o))) }).collect();
    if l.is_empty() { El(m).fill(sub(&if f == "待改善" { "沒有待改善的問題。看到問題時，在平面圖上點那個位置就能登記。".into() } else { format!("沒有{f}的紀錄") })) } else { El(m).fill(l) }
}
fn kind_of(tg: &str) -> &'static str { match tg.chars().next() { Some('c') => "col", Some('b') => "beam", Some('k') => "bay", _ => "" } }
fn box_of(tg: &J) -> JsValue { call("tgBox", &[tg.0.clone(), pf().into()]).0 }
fn blank(v: &J) -> bool { v.none() }

pub fn draw() {
    let f = pf(); if !data().yes() { call("xwait", &["平面圖巡查".into()]); return }
    let opt = o! { pins: func(|| {
        let (s, ptf) = (cur(), show()); let mut out: Vec<JsValue> = list().iter().filter(|o| ptf == "全部" || o.s("st") == ptf || is_open(o)).map(|o| { let me = o.clone(); let tg = o.g("tg"); o! { x: o.g("x").0, y: o.g("y").0, b: box_of(&tg), k: kind_of(&tg.str()), c: color(o), n: no(o), t: format!("{} {} {}", o.s("no"), o.s("st"), o.s("desc")), on: is_open(o), go: func(move || { open(me.clone()); JsValue::UNDEFINED }) }.0 }).collect();
        if s.yes() && !s.g("rec").yes() && !blank(&s.g("x")) { let tg = s.g("tg"); out.push(o! { x: s.g("x").0, y: s.g("y").0, b: box_of(&tg), k: kind_of(&tg.str()), c: "var(--bad-400)", n: "＋", t: "新登記的位置", on: 1 }.0) } arr(out) }),
        tap: Closure::<dyn FnMut(JsValue, JsValue, JsValue)>::new(tap).into_js_value(), at: func(|| { let s = cur(); if s.yes() && s.g("rec").yes() { s.g("rec").0 } else { s.0 } }) };
    let bx = call("planBox", &[opt.0]); set("PBX", bx.0.clone()); let doc_ = btn("btn btn-primary", || {}).a("id", "tDoc").t(&format!("產生 {f} {} 巡查紀錄", block())); let me = js(&doc_);
    El(find("main").unwrap()).fill((call("xpicks", &["平面圖巡查".into()]), el("div").c("px").k((
        el("section").c("card pad a-plan pcard").k((el("div").c("titlerow").k((el("h2").c("section-title num").a("id", "tCount"), el("div").c("row").css("gap:8px").k(bx.g("tools")))), sub("在圖上點有問題的梁、柱或 BLOCK，就能登記說明和照片。點不準沒關係，會抓最近的，登記時還可以改選。"), bx.g("box"))),
        el("section").c("card pad det a-det").a("id", "tDet").a("aria-label", "巡查內容"),
        el("section").c("card pad a-list").k((el("div").c("titlerow").k((el("div").c("row").a("id", "tFil").css("gap:8px"), btn("tool", || leave(|| { set("TS", NULL); call("xneed", &[pf().into(), true.into()]); })).t("重新整理"))), el("div").c("tlist").a("id", "tMenu"))),
        el("section").c("card pad a-doc").k((txt("h2", "產生巡查紀錄 Word").c("section-title"), sub("依上面選的狀態產生，有照片的才會列入。"), el("div").c("row").css("margin-top:12px").k(doc_.on("click", move || docx(me.clone()))), call("xout", &["pt".into()])))))));
    run(&bx.g("show")); menu(); detail()
}
fn tap(x: JsValue, y: JsValue, m: JsValue) {
    let b = call("blockAt", std::slice::from_ref(&x)).str(); let q = call("near", &[x.clone(), y.clone(), pf().into(), m]); let h = q.g(&q.s("on")); let put = move |s: &J| { s.set("x", x); s.set("y", y); s.set("nr", q.0.clone()); s.set("tg", h.g("tg").0); s.set("loc", h.g("t").0) }; let s = cur();
    if s.yes() && !s.g("rec").yes() && b == block() { put(&s); if let Some(i) = field("loc") { set_val(&i, &s.s("loc")) } target(); keep_draft(); pins(); return to_det("#tDet") }
    leave(move || { let s = o! { edit: true }; set("TS", s.0.clone()); put(&s); if b != block() { set("B", b); call("save_", &[]); call("pt", &[]); return } pins(); menu(); detail(); to_det("#tDet") })
}
/// 選是梁、柱、BLOCK 還是單純一個點
fn target() {
    let (Some(b), s) = (find("#tSel"), cur()) else { return }; if !s.yes() || !s.g("nr").yes() { return } let q = s.g("nr"); let l: Vec<(String, String)> = opts(&[("c", "柱"), ("b", "梁"), ("k", "BLOCK"), ("p", "定點")]).into_iter().filter(|k| q.g(&k.0).yes()).collect(); let now = s.s("tg").chars().next().map_or("p".into(), |c| c.to_string());
    let sg = seg(&l, &now, "檢查對象", move |k| { let s = cur(); let h = q.g(k); s.set("tg", h.g("tg").0); s.set("loc", h.g("t").0); if let Some(i) = field("loc") { set_val(&i, &s.s("loc")) } target(); pins() }); El(b).fill(sg.c("seg full"))
}
fn put(o: &J) { let l = data(); match l.list().iter().position(|x| x.g("no") == o.g("no")) { Some(i) => l.set(&i.to_string(), o.0.clone()), None => l.push(o.0.clone()) } }
fn keep_draft() { let s = cur(); let Some(d) = find("#tDet") else { return }; if !s.yes() || find("#tDet #tSave").is_none() { return } let v = o! { x: s.g("x").0, y: s.g("y").0, tg: s.s("tg") }; if let Ok(l) = d.query_selector_all("[data-t]") { for i in 0..l.length() { let e: web_sys::HtmlElement = l.item(i).unwrap().unchecked_into(); v.set(&e.get_attribute("data-t").unwrap_or_default(), val(&e)) } } store_set(&key(&s.g("rec").s("no")), &json(&v)) }
/// 上次沒存的那一筆：可以接著填
fn unsaved() -> Option<El> {
    let d = draft_of(""); if !d.yes() || !d.g("desc").yes() || blank(&d.g("x")) { return None } let text = format!("有一筆還沒儲存：{}　{}", d.s("loc"), d.s("desc"));
    let back = btn("btn btn-primary", move || { let k = |k: &str| d.g(k).0; set("TS", o! { edit: true, dr: true, x: k("x"), y: k("y"), tg: k("tg"), loc: k("loc"), cat: k("cat"), desc: k("desc"), nr: call("near", &[k("x"), k("y"), pf().into()]).0 }.0); pins(); detail(); to_det("#tDet") }).a("id", "tBack").t("繼續填");
    Some(el("div").c("notice").css("margin-top:12px").k((ic("pencil"), el("div").c("grid").css("gap:8px").k((txt("span", &text), el("div").c("row").css("gap:8px").k((back, btn("tool", || { store_del(&key("")); detail() }).t("不要了"))))))))
}
fn shots(o: &J) -> JsValue { call("shotGet", &["pt".into(), o.g("no").0]).0 }
fn big(t: &str, src: &str) { call("big", &[t.into(), src.into()]); }
fn handler(d: &web_sys::HtmlElement, on: bool) { let j = J(d.clone().into()); let f = if on { func(|| { keep_draft(); JsValue::UNDEFINED }) } else { NULL }; j.set("oninput", f.clone()); j.set("onchange", f) }
pub fn detail() {
    let Some(d) = find("#tDet") else { return }; let s = cur(); handler(&d, false); let dv = El(d.clone()); if !s.yes() { return dv.fill((txt("h2", "登記或查看問題").c("section-title"), sub("在平面圖上點位置登記，或點號碼查看").css("margin-top:4px"), unsaved())) }
    let r = s.g("rec").some(); if let Some(o) = &r { if !s.g("edit").yes() { return look(&dv, &s, o) } }
    let get = |k: &str| r.as_ref().map_or_else(|| s.s(k), |o| o.s(k)); let id = r.as_ref().map(|o| o.s("no")).unwrap_or_default(); let q = |k: &str, max: &str, v: &str| { let i = el("input").c("input").a("data-t", k); let i = if max.is_empty() { i.a("type", "date") } else { i.a("maxlength", max) }; i.a("value", v) };
    let cat = el("select").c("input").a("data-t", "cat").k(std::iter::once(String::new()).chain(global("CATS").strs()).map(|c| txt("option", if c.is_empty() { "請選擇" } else { &c }).a("value", &c)).collect::<Vec<_>>()); set_val(&cat.0, &get("cat")); let tx = el("textarea").c("input").a("data-t", "desc").a("maxlength", "300"); set_val(&tx.0, &get("desc")); let ok = btn("btn btn-primary", || {}).a("id", "tSave").t(if r.is_some() { "儲存修改" } else { "儲存" }); let me = js(&ok); let ok = ok.on("click", move || save(me.clone()));
    let sh = call("shotBox", &[arr(["照片1", "照片2", "照片3"]), r.as_ref().map_or(JsValue::UNDEFINED, |o| o.g("photos").0), r.as_ref().map_or_else(|| call("shotGet", &["pt".into(), JsValue::UNDEFINED]).0, shots)]); s.set("sh", sh.0.clone()); let (day, by) = match &r { Some(o) => (o.s("date"), o.s("by")), None => (call("today", &[]).str(), gs("who")) }; let r2 = r.clone(); let id2 = id.clone();
    let quit = btn("btn btn-soft", move || { let (r, id) = (r2.clone(), id2.clone()); leave(move || { store_del(&key(&id)); set("TS", r.map_or(NULL, |r| o! { rec: r.0 }.0)); pins(); detail() }) }).t("取消"); let by = q("by", "20", &by).a("autocomplete", "off").flag("disabled", r.is_some());
    dv.fill((el("div").c("grid").css("gap:14px").k((txt("h2", &if id.is_empty() { "登記問題".to_string() } else { format!("修改 {id}") }).c("section-title num"), el("div").a("id", "tSel"), el("label").c("fl").k(("位置", q("loc", "60", &get("loc")))), el("label").c("fl").k(("類別", cat)), el("label").c("fl").k(("問題說明", tx)), txt("h3", "照片（最多 3 張）").c("h3"), sh.g("el"), el("div").c("f2").k((el("label").c("fl").k(("登記日期", q("date", "", &day))), el("label").c("fl").k(("登記人", by))))))).k(el("div").c("savebar two").k((quit, ok))));
    if !s.g("nr").yes() { let at = r.as_ref().unwrap_or(&s); s.set("nr", if r.is_some() || !blank(&s.g("x")) { call("near", &[at.g("x").0, at.g("y").0, pf().into()]).0 } else { NULL }) } if blank(&s.g("tg")) { s.set("tg", r.as_ref().map(|o| o.s("tg")).unwrap_or_default()) } target();
    if r.is_some() { let v = draft_of(&id); if v.yes() { for k in ["cat", "desc", "date", "loc"] { if let (Some(i), true) = (field(k), v.g(k).yes()) { set_val(&i, &v.s(k)) } } toast("已帶回上次還沒儲存的內容", 0) } } handler(&d, true)
}
/// 看一筆登記過的
fn look(d: &El, s: &J, o: &J) {
    s.set("sh", NULL); let id = o.s("no"); let row = |k: &str, v: &str| (!v.is_empty()).then(|| (txt("dt", k), txt("dd", v).c("num"))); let get = shots(o); let pic = el("div").c("g3 shots").k(o.g("photos").list().into_iter().enumerate().filter(|(_, p)| p.yes()).map(|(i, p)| {
        let b = btn("shot", || {}).a("aria-label", &format!("放大照片{}", i + 1)).k(ic("image")); let (e, g, id) = (b.clone(), get.clone(), id.clone());
        spawn_local(async move { let src = match g.unchecked_ref::<js_sys::Function>().call2(&NULL, &(i as f64).into(), &p.0) { Ok(r) => J(r).wait().await, Err(e) => Err(e) }; match src { Ok(src) => { let src = src.str(); e.fill(el("img").a("src", &src).a("alt", &format!("照片{}", i + 1))); let _ = e.on("click", move || big(&id, &src)); } Err(_) => e.fill(txt("span", "讀取失敗").c("sub")) } }); b }).collect::<Vec<_>>());
    let slot = el("div"); let fixed = if o.g("fixDate").yes() { format!("{}　{}{}", md(&o.s("fixDate")), o.s("fixBy"), if o.g("fix").yes() { format!("　{}", o.s("fix")) } else { String::new() }) } else { String::new() }; let (sl, o1, o2) = (slot.clone(), o.clone(), o.clone());
    let main = if open_(o) { btn("btn btn-primary", move || fix_form(&sl, &o1)).a("id", "tDone").t("已改善") } else { let b = btn("btn btn-soft", || {}).a("id", "tOpen").t("改回待改善"); let me = js(&b); b.on("click", move || { let me = me.clone(); named(move || act(me, "open", obj())) }) };
    let s1 = s.clone(); let edit = btn("tool", move || { s1.set("edit", true); detail() }).a("id", "tEdit").k((ic("pencil"), "修改內容或照片")); let del = btn("tool", move || { let o = o2.clone(); named(move || void(&o)) }).a("id", "tVoid").k((ic("trash"), "刪除"));
    d.fill(el("div").c("grid").css("gap:14px").k((el("div").c("titlerow").k((txt("h2", &id).c("section-title num"), badge(o))), el("div").c("svr").k(el("dl").k((row("問題", &o.s("desc")), row("類別", &o.s("cat")), row("位置", &o.s("loc")), row("登記", &format!("{}　{}", md(&o.s("date")), o.s("by"))), row("改善", &fixed)))), (pic.0.child_element_count() > 0).then_some(pic), el("div").c("row").css("gap:8px").k((main, edit, del)), slot, call("xlog", &[id.as_str().into()]))))
}
fn void(o: &J) {
    let id = o.g("no").0; let f = func(move || { let id = id.clone(); later(async move { api(&["apiPt".into(), pf().into(), "void".into(), id.clone(), obj().0, global("who").0]).await?; let l = global("XD").g("pts"); l.set(&pf(), arr(data().list().into_iter().filter(|x| x.g("no").0 != id).map(|x| x.0))); set("TS", NULL); attempt("pt", &[])?; toast("已刪除", 0); Ok(JsValue::UNDEFINED) }) });
    call("askVoid", &["刪除這筆巡查？".into(), format!("{}　{}。會從網站拿掉，試算表仍留著並標成作廢。", o.s("no"), o.s("desc")).into(), f]);
}
fn act(b: JsValue, what: &'static str, x: J) {
    let s = cur(); if !s.g("rec").yes() { return } spawn_local(async move { let id = s.g("rec").g("no").0; let r = busy(&b, "儲存中…", async move { api(&["apiPt".into(), pf().into(), what.into(), id, x.0, global("who").0]).await.map(|r| r.0) }).await;
        match r { Ok(o) => { put(&o); if cur() == s { set("TS", o! { rec: o.0 }.0); detail() } menu(); pins(); toast("已儲存", 0) } Err(e) => toast(&format!("沒有存到：{}", msg(e)), 1) } })
}
fn flash(e: &El) { call("flash", &[js(e)]); }
fn fix_form(slot: &El, _: &J) {
    let d = el("input").c("input").a("type", "date").a("value", &call("today", &[]).str()); let by = el("input").c("input").a("maxlength", "20").a("autocomplete", "off").a("value", &gs("who")); let tx = el("textarea").c("input").a("maxlength", "300"); let ok = btn("btn btn-primary", || {}).a("id", "tFixOk").t("確定已改善"); let (me, d2, by2, tx2) = (js(&ok), d.clone(), by.clone(), tx.clone());
    let ok = ok.on("click", move || { let n = trimmed(&by2.0); if n.is_empty() { flash(&by2); return toast("請填確認人", 1) } if val(&d2.0).is_empty() { flash(&d2); return toast("請填改善日期", 1) } set("who", n.as_str()); store_set("who", &n); call("head", &[]); act(me.clone(), "done", o! { date: val(&d2.0), desc: val(&tx2.0) }) });
    slot.fill(el("div").c("grid").css("gap:10px;border-top:1px solid var(--grey-200);padding-top:12px").k((el("label").c("fl").k(("改善說明（有需要才填）", tx)), el("div").c("f2").k((el("label").c("fl").k(("改善日期", d)), el("label").c("fl").k(("確認人", by)))), el("div").css("display:flex;justify-content:flex-end").k(ok)))); J(js(slot)).m("scrollIntoView", &[o! { block: "nearest" }.0]);
}
fn save(b: JsValue) {
    let (s, f) = (cur(), pf()); let rec = s.g("rec").some(); if rec.is_none() && blank(&s.g("x")) { return toast("請先在平面圖上點位置", 1) } if let Some((k, t)) = [("loc", "位置"), ("cat", "類別"), ("desc", "問題說明"), ("date", "登記日期"), ("by", "登記人")].into_iter().find(|k| typed(k.0).is_empty()) { if let Some(e) = field(k) { call("flash", &[e.into()]); } return toast(&format!("請填{t}"), 1) }
    if !global("who").yes() { let n = typed("by"); set("who", n.as_str()); store_set("who", &n); call("head", &[]); } let at = |k: &str| { let v = s.g(k); if !blank(&v) { v.0 } else { rec.as_ref().map_or(JsValue::UNDEFINED, |r| r.g(k).0) } };
    let k = key(&rec.as_ref().map(|r| r.s("no")).unwrap_or_default()); let x = o! { x: at("x"), y: at("y"), tg: s.s("tg"), block: block(), loc: typed("loc"), cat: typed("cat"), desc: typed("desc"), date: typed("date") }; let by: JsValue = if rec.is_some() { global("who").0 } else { typed("by").into() };
    spawn_local(async move {
        let (s2, f2) = (s.clone(), f.clone()); let text = if count(&s) > 0.0 { "儲存並上傳照片…" } else { "儲存中…" };
        let r = busy(&b, text, async move {
            let (s, f) = (s2, f2); let q = x.copy(); q.set("by", by.clone()); let old = once(&s, global("XD").g("pts").g(&f).list(), vec!["apiPts".into(), f.as_str().into()], "", &q, &["block", "loc", "cat", "desc", "by"]).await?; let id = if s.g("rec").yes() { s.g("rec").g("no").0 } else { old.map_or("".into(), |o| o.g("no").0) };
            let o = api(&["apiPt".into(), f.as_str().into(), if id.is_truthy() { "edit" } else { "add" }.into(), id, x.0.clone(), by.clone()]).await?; store_del(&k); if pf() == f { put(&o) } s.set("rec", o.0.clone()); s.set("edit", true); let (s3, id) = (s.clone(), o.g("no").0);
            let each = Closure::<dyn FnMut(JsValue, JsValue, JsValue, JsValue) -> JsValue>::new(move |i, b, w, h| { let (id, s, f, by) = (id.clone(), s3.clone(), f.clone(), by.clone()); later(async move { let n = api(&["apiPtPhoto".into(), f.as_str().into(), id, i, b, w, h, by]).await?; if pf() == f { put(&n) } s.set("rec", n.0.clone()); Ok(n.0) }) }).into_js_value();
            method(&s.g("sh"), "send", &[x.g("date").0, each])?.wait().await?; Ok(s.g("rec").0)
        }).await;
        match r { Ok(o) => { if cur() != s || gs("V") != "pt" || pf() != f { return } set("TS", o! { rec: o.0.clone() }.0); if show() == "已改善" && open_(&o) { set("PTF", "待改善") } menu(); pins(); detail(); to_det("#tDet"); toast(&format!("已儲存 {}", o.s("no")), 0) }
            Err(e) => if cur() == s && gs("V") == "pt" { menu(); pins(); call("sfail", &[b, e, if count(&s) > 0.0 { "照片只在這一頁，先不要離開或重新整理。" } else { "" }.into()]); } else { toast(&format!("沒有存到：{}", msg(e)), 1) } }
    })
}
fn docx(b: JsValue) {
    let (f, ptf) = (pf(), show()); let l: Vec<J> = list().into_iter().filter(|o| ptf == "全部" || o.s("st") == ptf).collect(); let (w, none): (Vec<J>, Vec<J>) = l.iter().cloned().partition(|o| !pics(o).is_empty()); let out = call("xout", &["pt".into()]); if w.is_empty() { return toast(&if !l.is_empty() { "這些紀錄都沒有照片，沒有可以產生的內容".into() } else { format!("沒有{}的紀錄", if ptf == "全部" { "" } else { &ptf }) }, 1) }
    let parts = w.chunks(30).map(|c| vec!["apiPtDocx".into(), f.as_str().into(), arr(c.iter().map(|r| r.g("no").0))]).collect(); spawn_local(async move { make(b, out.clone(), parts).await; if !none.is_empty() { el("div").c("notice").k((ic("tri"), format!("{} 筆沒有照片，沒有列入 Word：{}", none.len(), none.iter().map(|r| r.s("no")).collect::<Vec<_>>().join("、")))).put(out.0.unchecked_ref()) } })
}
