//! 每一頁共用的外殼：標題列、選單、樓層切換、對話框、提示、存檔中的按鈕
use crate::{dom::*, host::*, o, part::later as after, pic};
use std::{cell::RefCell, collections::HashMap, rc::Rc};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlElement;
const NULL: JsValue = JsValue::NULL;

fn text_or(e: El, t: &str) -> El { if t.is_empty() { e } else { e.t(t) } }
fn node(j: &J) -> Option<HtmlElement> { j.0.dyn_ref::<HtmlElement>().cloned() }
fn focus(e: &HtmlElement) { J(e.clone().into()).m("focus", &[o! { preventScroll: true }.0]); }
/// 右上角的提示：0 一般、1 要注意、2 不符
pub fn toast_(m: &str, bad: u8) {
    let h = find(".toasts").unwrap_or_else(|| { let h = el("div").c("toasts").a("role", "status"); let _ = doc().body().unwrap().append_child(&h.0); h.0 });
    let t = el("div").c(if bad == 2 { "toast anim-pop bad" } else { "toast anim-pop" }).k((ic(if bad > 0 { "alert" } else { "check" }), txt("span", m)));
    let c = h.children(); for i in (0..c.length()).rev() { if let Some(x) = c.item(i) { if x.text_content() == t.0.text_content() { x.remove() } } }
    while c.length() > u32::from(bad == 0) { if let Some(x) = c.item(0) { x.remove() } } (&t).put(&h);
    after(match bad { 2 => 5000, 0 => 2800, _ => 7000 }, move || t.0.remove());
}
/// 按鈕在做完之前不能再按；太久就說訊號弱
pub fn busy_(b: J, text: String, f: J) -> JsValue {
    let n = b.g("lastChild"); let old = b.g("_t").some().map_or_else(|| n.s("textContent"), |t| t.str());
    if let Some(x) = node(&b.g("parentNode")).and_then(|p| p.query_selector(".sfail").ok().flatten()) { x.remove() }
    let w = web_sys::window().unwrap(); let m = n.clone(); let slow = w.set_timeout_with_callback_and_timeout_and_arguments_0(go(move || m.set("textContent", "訊號較弱，還在傳…")).unchecked_ref(), 12000).unwrap_or(0);
    b.set("_t", ""); b.set("disabled", true); b.m("setAttribute", &["aria-busy".into(), "true".into()]); n.set("textContent", text);
    let p = f.0.dyn_ref::<js_sys::Function>().map_or(Ok(NULL), |f| f.call0(&NULL));
    later(async move { let r = match p { Ok(p) => J(p).wait().await, Err(e) => Err(e) }; w.clear_timeout_with_handle(slow); b.set("disabled", false); b.m("removeAttribute", &["aria-busy".into()]); n.set("textContent", old); r.map(|v| v.0) })
}
/// 對話框；傳回關掉它的函式
pub fn dialog(title: &str, sub_: &str, body: J, keep: bool) -> JsValue {
    let back = doc().active_element().and_then(|e| e.dyn_into::<HtmlElement>().ok()); let ov = el("div").c("overlay"); let o1 = ov.clone();
    let end: Rc<dyn Fn()> = Rc::new(move || { o1.0.remove(); if let Some(b) = &back { if b.is_connected() { focus(b) } } });
    let (e1, e2, e3, o2, o3) = (end.clone(), end.clone(), end.clone(), ov.clone(), ov.clone()); let c = btn("icon-btn", move || e1()).a("aria-label", "關閉").k(ic("x"));
    let ov = ov.on_ev("click", move |e| if !keep && e.target().is_some_and(|t| JsValue::from(t) == JsValue::from(o2.0.clone())) { e2() }).on_ev("keydown", move |e| {
        let j = J(e.clone().into()); let k = j.s("key"); if k == "Escape" { e3() } if k != "Tab" { return }
        let l = o3.0.query_selector_all("button,input,a,select,textarea").unwrap(); let now = doc().active_element(); let n = l.length(); if n == 0 { return } let i = (0..n).find(|i| l.get(*i).is_some_and(|x| now.as_ref().is_some_and(|a| x == **a))); let go = |i: u32| { e.prevent_default(); if let Some(x) = l.get(i) { let _ = x.unchecked_into::<HtmlElement>().focus(); } };
        if j.g("shiftKey").yes() { if i.is_none_or(|i| i == 0) { go(n - 1) } } else if i == Some(n - 1) { go(0) }
    }).k(el("div").c("dialog anim-sheet").a("role", "dialog").a("aria-modal", "true").a("aria-label", title).k((el("div").c("dlg-head").k((el("div").k((txt("h2", title).c("dlg-title"), text_or(el("p").c("dlg-sub"), sub_))), &c)), el("div").c("dlg-body").k(body))));
    let _ = doc().body().unwrap().append_child(&ov.0); let _ = c.0.focus(); func(move || { end(); JsValue::UNDEFINED })
}
fn ends(e: &Rc<RefCell<J>>) { let f = e.borrow().clone(); run(&f) }
fn row(k: impl Kid) -> El { el("div").css("display:flex;justify-content:flex-end;gap:8px").k(k) }
/// 刪除前再問一次
pub fn ask_void(title: &str, text: &str, f: J) {
    let end = Rc::new(RefCell::new(J(NULL))); let (e1, e2) = (end.clone(), end.clone()); let ok = btn("btn btn-alert", || {}).a("id", "vOk").k("確定刪除"); let me = js(&ok);
    let ok = ok.on("click", move || { let (p, e) = (attempt("busy", &[me.clone(), "處理中…".into(), f.0.clone()]), e1.clone()); spawn_local(async move { let r = match p { Ok(p) => p.wait().await, Err(e) => Err(e) }; match r { Ok(_) => ends(&e), Err(e) => toast(&format!("沒有成功：{}", msg(e)), 1) } }) });
    let f = modal(title, &pf(), js(&el("div").c("grid").k((txt("p", text), row((btn("btn btn-soft", move || ends(&e2)).k("取消"), ok)))))); *end.borrow_mut() = f;
}
/// 離開前，還沒上傳的照片先問
pub fn leave_(f: J) {
    let s = ["PS", "TS", "IS"].into_iter().find_map(|k| global(k).g("sh").some()); let Some(s) = s.filter(|s| s.m("dirty", &[]).yes()) else { return run(&f) };
    let end = Rc::new(RefCell::new(J(NULL))); let (e1, e2) = (end.clone(), end.clone());
    let d = modal("照片還沒上傳", "", js(&el("div").c("grid").k((txt("p", &format!("剛選的 {} 張照片還沒按儲存，離開就不會保留。", s.m("count", &[]).str())), row((btn("btn btn-soft", move || { ends(&e1); run(&f) }).a("id", "lvGo").k("不要了，離開"), btn("btn btn-primary", move || ends(&e2)).k("留下來儲存"))))))); *end.borrow_mut() = d;
}
pub fn leave(f: impl FnMut() + 'static) { let mut f = f; call("leave", &[func(move || { f(); JsValue::UNDEFINED })]); }
/// 檢查人姓名
pub fn ask_name(then: J) {
    let i = el("input").c("input").a("id", "nm").a("maxlength", "20").a("autocomplete", "off").a("required", ""); let end = Rc::new(RefCell::new(J(NULL))); let (e1, i1) = (end.clone(), i.clone());
    let f = el("form").c("grid").on_ev("submit", move |e| {
        e.prevent_default(); let n = trimmed(&i1.0); if n.is_empty() { return } set("who", n.as_str()); store_set("who", &n); call("head", &[]); ends(&e1);
        if let Some(k) = find("[data-k=inspector]") { if val(&k).is_empty() { set_val(&k, &n); call("draft", &[]); } } if then.yes() { run(&then) }
    }).k((el("label").c("fl").a("for", "nm").k(("檢查人姓名", &i)), el("div").css("display:flex;justify-content:flex-end").k(txt("button", "儲存").c("btn btn-primary"))));
    set_val(&i.0, &gs("who")); *end.borrow_mut() = modal("檢查人", "會帶入檢查紀錄，並記在修改紀錄裡", js(&f)); let _ = i.0.focus();
}
fn tabs() -> Vec<(String, String, String)> { global("TABS").list().iter().map(|t| (t.at(0).str(), t.at(1).str(), t.at(2).str())).collect() }
fn page() -> String { let v = gs("V"); if v == "part" { "fill".into() } else { v } }
fn cur(e: El, on: bool) -> El { if on { e.a("aria-current", "page") } else { e } }
fn nav(v: &str) { call("nav", &[v.into()]); }
/// 標題列和手機下面的常用功能
pub fn head() {
    let on = !global("floors").list().is_empty(); let links = || tabs().into_iter().map(|(k, i, t)| { let me = k.clone(); cur(btn("tb-link", move || nav(&me)), page() == k).k((ic(&i), t)) }).collect::<Vec<_>>();
    let mn = el("nav").c("tb-mnav anim-pop").a("hidden", "").a("aria-label", "主要功能").k(links()); let bg = btn("tb-burger", || {}).a("aria-label", "選單").a("aria-expanded", "false").k(ic("menu")); let (m, b) = (mn.clone(), bg.clone());
    let bg = bg.on("click", move || { let shut = !m.0.hidden(); m.0.set_hidden(shut); let _ = b.0.set_attribute("aria-expanded", if shut { "false" } else { "true" }); b.fill(ic(if shut { "menu" } else { "x" })) });
    let who = gs("who"); let ava = who.chars().next().unwrap_or('?').to_string(); let Some(top) = find(".topbar") else { return };
    let right = el("div").c("tb-right").k(on.then(|| (btn("tb-user", || { call("askName", &[]); }).a("aria-label", &format!("檢查人 {}", if who.is_empty() { "未填" } else { &who })).k(txt("span", &ava).c("tb-ava")), bg)));
    El(top).fill((el("div").c("tb-row").k((el("span").c("tb-logo").k((el("span").c("tb-mark").k(ic("clip")), "億載安居結構")), on.then(|| el("nav").c("tb-nav").a("aria-label", "主要功能").k(links())), right)), on.then_some(mn))); bottom(on)
}
fn bottom(on: bool) {
    if let Some(o) = find(".bnav") { o.remove() } if !on { return } let l = [("home", "home", "首頁"), ("fill", "clip", "填表"), ("photo", "image", "照片表"), ("pt", "pin", "巡查")]; let now = page(); let hit = l.iter().any(|t| t.0 == now); let all = tabs();
    let name = |k: &str| all.iter().find(|t| t.0 == k).map(|t| t.2.clone()).unwrap_or_default(); let b = |i: &str, t: &str, on: bool, label: &str, f: Box<dyn Fn()>| cur(btn("", f), on).a("aria-label", label).k((ic(i), txt("span", t)));
    let mut k: Vec<El> = l.into_iter().map(|(k, i, t)| b(i, t, now == k, &name(k), Box::new(move || nav(k)))).collect(); k.push(b("menu", &if hit { "更多".to_string() } else { name(&gs("V")) }, !hit, "更多功能", Box::new(more)));
    let _ = doc().body().unwrap().append_child(&el("nav").c("bnav").a("aria-label", "常用功能").k(k).0);
}
fn more() {
    let end = Rc::new(RefCell::new(J(NULL))); let e0 = end.clone(); let now = page(); let who = gs("who");
    let l: Vec<El> = tabs().into_iter().map(|(k, i, t)| { let (e, me) = (end.clone(), k.clone()); cur(btn("kbtn", move || { ends(&e); nav(&me) }), now == k).k((ic(&i), txt("b", &t))) }).collect();
    let f = modal("更多功能", "", js(&el("div").c("grid").css("gap:12px").k((el("div").c("moreg").k(l), btn("btn btn-soft", move || { ends(&e0); call("askName", &[]); }).k(format!("檢查人：{}（按這裡更改）", if who.is_empty() { "還沒填" } else { &who })))))); *end.borrow_mut() = f;
}
thread_local! { static SIDE: RefCell<HashMap<String, f64>> = RefCell::new(HashMap::new()); }
/// 工項排成一排，可以左右滑；選到的那個會自動捲到看得見的地方
fn kinds(id: &'static str, at: &str, l: Vec<(String, String, bool)>, now: &str, f: impl Fn(&str) + Clone + 'static) -> El {
    let n = el("div").c("kx").a("id", id).a("role", "group").a("aria-label", "工項").k(l.into_iter().map(|(k, t, draft)| { let (f, me, same) = (f.clone(), k.clone(), k == now); btn("pill", move || if !same { f(&me) }).a("aria-pressed", if same { "true" } else { "false" }).a(at, &k).k((t, draft.then(|| txt("span", "試用中").c("try")))) }).collect::<Vec<_>>());
    let m = J(js(&n)); let n = n.on("scroll", move || SIDE.with(|s| { s.borrow_mut().insert(id.into(), m.n("scrollLeft")); })); let e = n.0.clone();
    let _ = web_sys::window().unwrap().request_animation_frame(go(move || {
        if !e.is_connected() { return } let j = J(e.clone().into()); j.set("scrollLeft", SIDE.with(|s| s.borrow().get(id).copied()).unwrap_or(0.0)); let Some(b) = e.query_selector("[aria-pressed=true]").ok().flatten() else { return };
        let (r, w) = (J(b.into()).m("getBoundingClientRect", &[]), j.m("getBoundingClientRect", &[])); if r.n("left") < w.n("left") + 20.0 || r.n("right") > w.n("right") - 32.0 { j.set("scrollLeft", j.n("scrollLeft") + r.n("left") - w.n("left") - (w.n("width") - r.n("width")) / 2.0) }
    }).unchecked_ref()); n
}
fn works(drafts: bool) -> Vec<(String, String, bool)> { let p = global("PART"); let mut l = vec![("梁".to_string(), "梁鋼筋".to_string(), false)]; for k in p.keys() { let d = p.g(&k).g("draft").yes(); if drafts || !d { let t = p.g(&k).s("t"); l.push((k, t, drafts && d)) } } l }
fn fill_kinds() -> El { let now = if gs("V") == "part" { gs("KIND") } else { "梁".into() }; kinds("pKinds", "data-k2", works(true), &now, |k| { let k = k.to_string(); leave(move || { set("PS", NULL); if k != "梁" { set("KIND", k.as_str()) } call("view", &[if k == "梁" { "fill" } else { "part" }.into()]); }) }) }
/// 照片表的工項
pub fn photo_kinds() -> El { kinds("phK", "data-ph", works(false), &gs("PHK"), |k| { let k = k.to_string(); leave(move || { set("PHK", k.as_str()); set("PS", NULL); if !call("ens", &[]).yes() { call("photo", &[]); } }) }) }
/// 標題、棟別和樓層
pub fn picks(title: &str) -> JsValue {
    let f = pf(); let mut fl = global("XF").strs(); for x in global("floors").strs() { if !fl.contains(&x) { fl.push(x) } } let v = gs("V"); let kind = match v.as_str() { "fill" => "梁".into(), "photo" => gs("PHK"), "part" => gs("KIND"), _ => String::new() };
    let tail = if ["梁", "板", "版", "支撐"].contains(&kind.as_str()) { "L" } else { "" }; let own = || { let b = global("B3"); if b.yes() { b.set("own", NULL) } b.yes() }; let now = f.clone();
    let side = seg(&opts(&[("A棟", "A 棟"), ("B棟", "B 棟")]), &block(), "棟別", move |x| { own(); let x = x.to_string(); leave(move || { set("B", x.as_str()); set("C", NULL); set("Z", 1.0); set("Q", ""); set("PS", NULL); set("TS", NULL); call("save_", &[]); call("draw", &[]); }) });
    let lv = seg(&fl.iter().map(|x| (x.clone(), format!("{x}{tail}"))).collect::<Vec<_>>(), &f, "樓層", move |x| { let same = x == gs("PF"); let _ = &now; if own() && same { call("b3show", &[]); } if call("busyF", &[x.into()]).yes() { return toast("照片還在處理，做完再換樓層", 1) } if !same { let x = x.to_string(); leave(move || { set("PS", NULL); set("TS", NULL); call("goF", &[x.as_str().into()]); }) } });
    let n = el("div").c("titlerow").k((txt("h1", title).c("h1"), el("div").c("pick").k((side, lv)))); if v != "fill" && v != "part" { return js(&n) }
    let g = doc().create_document_fragment(); let _ = g.append_child(&n.0); let _ = g.append_child(&fill_kinds().0); g.into()
}
/// 這一層還在讀，或讀取失敗
pub fn wait(title: &str) {
    let f = pf(); let e = global("XE").s(&f); let bad = !e.is_empty() && !global("XP").g(&f).yes(); let Some(main) = find("main") else { return }; let f2 = f.clone(); let body = el("section").c("card pad");
    let body = if bad { body.k(el("div").c("grid").k((notice("notice bad", &format!("讀取失敗：{e}")), btn("btn btn-primary", move || { global("XE").set(&f2, ""); call("xneed", &[f2.as_str().into()]); call("draw", &[]); }).css("justify-self:start").k("再試一次")))) } else { body.k(sub("讀取中").a("role", "status")) };
    El(main).fill((call("xpicks", &[title.into()]), body)); if !bad { call("xneed", &[f.into()]); }
}
/// 產生的檔案列在這裡；換頁再回來還在
pub fn out(k: &str) -> JsValue { let k = format!("{k}{}{}", pf(), block()); let x = global("XOUT"); if let Some(v) = x.g(&k).some() { return v.0 } let n = js(&el("div").c("grid out").css("gap:8px;margin-top:12px")); x.set(&k, n.clone()); n }
/// 修改紀錄
pub fn log(id: J) -> El {
    let (bd, f) = (el("div").c("sub").t("讀取中"), pf()); let b = bd.clone(); let d = el("details"); let me = d.0.clone();
    d.on("toggle", move || { if !me.has_attribute("open") { return } let (b, p) = (b.clone(), attempt("api", &["apiLog".into(), f.as_str().into(), id.0.clone()])); spawn_local(async move {
        let r = match p { Ok(p) => p.wait().await, Err(e) => Err(e) }; let t = |v: &str| if v.starts_with("https:") { "照片".to_string() } else { v.to_string() };
        match r { Err(e) => b.fill(format!("讀取失敗：{}", msg(e))), Ok(l) => { let l = l.list(); if l.is_empty() { return b.fill("還沒有修改紀錄") } b.fill(el("ul").c("log").k(l.iter().map(|x| { let (from, to) = (x.s("from"), x.s("to"));
            el("li").k((txt("div", &format!("{}　{}", x.s("t"), x.s("by"))).c("num"), txt("b", &format!("{} {}", x.s("act"), x.s("item"))).css("color:var(--ink)"), txt("div", &if !from.is_empty() && !to.is_empty() { format!("{} → {}", t(&from), t(&to)) } else if !from.is_empty() { format!("原本：{}", t(&from)) } else { t(&to) }))) }).collect::<Vec<_>>())) } }
    }) }).k((txt("summary", "修改紀錄"), bd))
}
/// 沒存到：訊息和重試按鈕留在畫面上，不會自己消失
pub fn failed(b: J, e: JsValue, t: &str) {
    let m = msg(e); let Some(n) = node(&b).filter(|n| n.is_connected()) else { return toast(&format!("沒有存到：{m}"), 1) };
    let x = el("div").c("notice bad sfail").a("role", "alert").k((ic("tri"), txt("span", &format!("沒有存到：{m}。{}", if t.is_empty() { "填的內容還在，也存在這支手機裡。" } else { t }))));
    let l = b.g("lastChild"); if !b.g("_t").yes() { b.set("_t", l.s("textContent")) } l.set("textContent", "重試儲存"); let bar = n.closest(".savebar").ok().flatten();
    if let Some(p) = bar { let _ = p.insert_before(&x.0, p.first_child().as_ref()); } else if let Some(p) = n.parent_node() { let _ = p.insert_before(&x.0, Some(&n)); }
}
/// 捲到要填的那一格，閃一下
pub fn blink(n: &HtmlElement) {
    J(n.clone().into()).m("scrollIntoView", &[o! { block: "center", behavior: "smooth" }.0]); let q = "input,select,button,textarea"; let f = if n.matches(q).unwrap_or(false) { Some(n.clone()) } else { n.query_selector(q).ok().flatten().map(|e| e.unchecked_into()) }; if let Some(f) = f { focus(&f) }
    let _ = n.class_list().remove_1("hit"); let _ = n.offset_width(); let _ = n.class_list().add_1("hit"); let n = n.clone(); after(2600, move || { let _ = n.class_list().remove_1("hit"); });
}
/// 橫幅提示：只在手機首頁出現一次
pub fn tip() -> Option<El> { if global("innerWidth").num() >= 1024.0 || global("EXT").yes() || store_get("tipG").is_some_and(|v| !v.is_empty()) { return None } let n = el("div").c("notice tipg"); let me = n.0.clone(); Some(n.k((txt("span", "畫面最上面如果有 Google 的提示，按它右邊的 × 關掉，畫面會大一點。"), btn("tool", move || { store_set("tipG", "1"); me.remove() }).k("知道了")))) }
pub fn to_detail(n: &HtmlElement) { let w = J(js_sys::global().into()); let j = J(n.clone().into()); if w.n("innerWidth") < 1024.0 { w.m("scrollTo", &[o! { top: j.m("getBoundingClientRect", &[]).n("top") + w.n("scrollY") - 12.0, behavior: "smooth" }.0]); } else { j.set("scrollTop", 0.0) } }
pub fn show_big(n: &str, src: &str) { modal(n, &pf(), js(&el("div").c("pics big").k(el("img").a("src", src).a("alt", &format!("{n}照片"))))); }

/// 對板子的印刷版面來決定方向；對不到就不轉，不亂猜
pub async fn upright(u: J, ks: J) -> Result<J, JsValue> {
    let im = pic::load(u.g("f")).await?; let plain = || if u.g("rot").none() { u.set("rot", 0.0) };
    if u.g("man").yes() || !u.g("bd").0.is_undefined() || ks.list().is_empty() { plain(); return Ok(im) }
    let b = match attempt("bfind", &[im.0.clone(), ks.0]) { Ok(p) => p.wait().await.map_or(NULL, |b| b.0), Err(_) => NULL }; u.set("bd", b.clone()); let b = J(b);
    if !u.g("man").yes() { if b.yes() && b.n("c") >= global("BOK").num() { u.set("rot", b.g("rot").0) } else { u.set("rot", 0.0) } } Ok(im)
}
/// 照片欄：選好先放著，按儲存才一起上傳；白板照片會自動轉正，也可以手動轉
struct Shots { labels: Vec<String>, new: RefCell<Vec<Option<J>>>, have: RefCell<Vec<J>>, el: El, get: J, ks: J }
impl Shots {
    fn is(&self, i: usize, u: &J) -> bool { self.new.borrow()[i].as_ref() == Some(u) }
    fn dirty(&self) -> bool { self.new.borrow().iter().any(Option::is_some) }
    fn has(&self, i: usize) -> Option<J> { self.have.borrow().get(i).cloned().and_then(J::some) }
    fn put(self: &Rc<Self>, i: usize, f: J) {
        let u = o! { f: f.0, rot: 0.0, th: NULL }; self.new.borrow_mut()[i] = Some(u.clone()); self.draw(); let me = self.clone(); let p = attempt("lookX", &[u.0.clone(), self.ks.0.clone()]);
        spawn_local(async move { let r = match p { Ok(p) => p.wait().await, Err(e) => Err(e) }; if !me.is(i, &u) { return } match r { Ok(im) => { u.set("th", pic::thumb(&im, pic::rot(&u), None)); me.draw() } Err(_) => { me.new.borrow_mut()[i] = None; me.draw(); toast("這張照片打不開，請改用 JPG", 1) } } })
    }
    fn draw(self: &Rc<Self>) { let l: Vec<El> = (0..self.labels.len()).map(|i| self.cell(i)).collect(); self.el.fill(l) }
    fn cell(self: &Rc<Self>, i: usize) -> El {
        let n = &self.labels[i]; let (u, h) = (self.new.borrow()[i].clone(), self.has(i)); let f = el("input").a("type", "file").a("accept", "image/*").a("multiple", "").a("aria-label", &format!("{n}照片")); let (me, fi) = (self.clone(), J(js(&f)));
        let f = f.on("change", move || {
            let mut l = js_sys::Array::from(&fi.g("files").0).iter().map(J).collect::<Vec<_>>().into_iter(); fi.set("value", ""); let Some(a) = l.next() else { return }; me.put(i, a);
            for k in i + 1..me.labels.len() { if me.new.borrow()[k].is_none() && me.has(k).is_none() { match l.next() { Some(x) => me.put(k, x), None => break } } } let left = l.count(); if left > 0 { toast(&format!("一筆最多 {} 張，多出的 {left} 張沒有放進來", me.labels.len()), 1) }
        });
        let ready = u.as_ref().is_some_and(|u| u.g("th").yes()); let big_ = |f: Box<dyn Fn()>| btn("shot", f).a("aria-label", &format!("放大{n}照片")); let img = |s: &str| el("img").a("src", s).a("alt", &format!("{n}照片"));
        let pic_ = match (&u, &h) {
            (Some(u), _) if ready => { let (u2, n2) = (u.clone(), n.clone()); big_(Box::new(move || { let (u, n) = (u2.clone(), n2.clone()); spawn_local(async move { if let Ok(m) = pic::load(u.g("f")).await { show_big(&n, &pic::thumb(&m, pic::rot(&u), Some(1400.0))) } }) })).k(img(&u.s("th"))) }
            (None, Some(h)) => { let b = big_(Box::new(|| {})).k(ic("image")); let p = self.get.0.dyn_ref::<js_sys::Function>().map(|g| g.call2(&NULL, &(i as f64).into(), &h.0)); let (b2, n2) = (b.clone(), n.clone());
                spawn_local(async move { let r = match p { Some(Ok(p)) => J(p).wait().await, _ => Err(NULL) }; match r { Ok(s) => { let s = s.str(); b2.fill(el("img").a("src", &s).a("alt", &format!("{n2}照片"))); let _ = b2.on("click", move || show_big(&n2, &s)); } Err(_) => b2.fill(txt("span", "讀取失敗").c("sub")) } }); b }
            _ => el("div").c("shot").k(ic("image")),
        };
        let tools = u.as_ref().map(|u| { let (me, me2, u) = (self.clone(), self.clone(), u.clone()); (el("div").c("row").css("gap:4px").k((
            btn("tool", move || { u.set("man", true); u.set("rot", (pic::rot(&u) + 90.0) % 360.0); let (me, u) = (me.clone(), u.clone()); spawn_local(async move { if let Ok(m) = pic::load(u.g("f")).await { u.set("th", pic::thumb(&m, pic::rot(&u), None)); me.draw() } }) }).t("轉向"),
            btn("tool", move || { me2.new.borrow_mut()[i] = None; me2.draw() }).t("取消"))),) .0 });
        el("div").c("g3i").k((txt("b", n).c("sub"), pic_, u.as_ref().map(|_| txt("span", if ready { "還沒上傳" } else { "處理中…" }).c("sub")), el("label").c("tool file").k((txt("span", if u.is_some() || h.is_some() { "更換" } else { "加照片" }), f)), tools))
    }
    /// 一張一張傳；每傳好一張，那一格就變成已上傳
    async fn send(self: Rc<Self>, day: JsValue, f: J) -> Result<JsValue, JsValue> {
        let mut last = NULL; let l: Vec<(usize, J)> = self.new.borrow().iter().enumerate().filter_map(|(i, u)| u.clone().map(|u| (i, u))).collect();
        for (i, u) in l {
            if let Ok(p) = attempt("lookX", &[u.0.clone(), self.ks.0.clone()]) { let _ = p.wait().await; } let r = attempt("shrink", &[u.g("f").0, true.into(), u.g("rot").0, day.clone()])?.wait().await?; let url = r.s("url");
            let a: js_sys::Array = [JsValue::from(i as f64), pic::b64(&url).into(), r.g("w").0, r.g("h").0].iter().collect(); let x = J(f.0.unchecked_ref::<js_sys::Function>().apply(&NULL, &a)?).wait().await?; let ph = x.g("photos").list();
            if let Some(k) = ph.get(i) { global("SHOTS").set(&k.str(), url) } *self.have.borrow_mut() = ph; self.new.borrow_mut()[i] = None; self.draw(); last = x.0;
        } Ok(last)
    }
}
pub fn shots(labels: J, have: J, get: J, ks: J) -> J {
    let labels = labels.strs(); let s = Rc::new(Shots { new: RefCell::new(vec![None; labels.len()]), labels, have: RefCell::new(have.list()), el: el("div").c("g3 shots"), get, ks }); s.draw();
    let (a, b, c, d) = (s.clone(), s.clone(), s.clone(), s.clone());
    o! { el: js(&s.el), count: func(move || (a.new.borrow().iter().flatten().count() as f64).into()), any: func(move || (b.dirty() || b.have.borrow().iter().any(J::yes)).into()), dirty: func(move || c.dirty().into()),
        send: wasm_bindgen::closure::Closure::<dyn Fn(JsValue, JsValue) -> JsValue>::new(move |day, f| later(d.clone().send(day, J(f)))).into_js_value() }
}
/// 已上傳的照片：讀過的留著，不重複讀
pub fn shot_get(ty: String, id: J) -> JsValue {
    wasm_bindgen::closure::Closure::<dyn Fn(JsValue, JsValue) -> JsValue>::new(move |i: JsValue, rec: JsValue| { let k = J(rec).str(); if let Some(v) = global("SHOTS").g(&k).some() { return later(async move { Ok(v.0) }) }
        let p = attempt("api", &["apiShot".into(), ty.as_str().into(), pf().into(), id.0.clone(), i]); later(async move { let u = format!("data:image/jpeg;base64,{}", p?.wait().await?.str()); global("SHOTS").set(&k, u.as_str()); Ok(u.into()) }) }).into_js_value()
}
