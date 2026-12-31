//! 梁的填表。畫面元件放在頁面共用的 R，白板讀字和照片整理才找得到
use crate::{beamrule::{self, Off}, dom::*, host::*, part::{legend, lim_bar, note_box, st}};
use js_sys::Function;
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlElement;

const NULL: JsValue = JsValue::NULL;
const MAIN: [&str; 10] = ["topBar", "tL", "tM", "tR", "botBar", "bL", "bM", "bR", "webBar", "webN"];
const HOOP: [&str; 3] = ["sL", "sM", "sR"];
const GROUPS: [(&str, &[&str], &str, &str); 2] = [("m", &MAIN, "#dM", "主筋"), ("s", &HOOP, "#dS", "箍筋")];

fn r() -> J { global("R") }
fn part(k: &str) -> Option<HtmlElement> { r().g(k).0.dyn_into().ok() }
fn keep(k: &str, e: &El) -> El { r().set(k, js(e)); e.clone() }
fn prop(e: &HtmlElement, k: &str, v: impl Into<JsValue>) { J(e.clone().into()).set(k, v) }
fn width() -> f64 { global("innerWidth").num() }
fn cur() -> String { gs("C") }
pub fn by_id(id: &str) -> J {
    // 每換一份梁資料才重建一次對照表
    type Map = (JsValue, std::collections::HashMap<String, J>); thread_local! { static LAST: RefCell<Option<Map>> = const { RefCell::new(None) }; }
    if id.is_empty() { return J(JsValue::UNDEFINED) } let l = global("beams"); LAST.with(|m| { let mut m = m.borrow_mut(); if !m.as_ref().is_some_and(|m| m.0 == l.0) { let mut h = std::collections::HashMap::new(); for b in l.list() { h.entry(b.g("d").s("id")).or_insert(b); } *m = Some((l.0, h)) } m.as_ref().unwrap().1.get(id).cloned().unwrap_or(J(JsValue::UNDEFINED)) })
}
fn mine() -> Vec<J> { let b = block(); global("beams").list().into_iter().filter(|x| x.g("d").s("block") == b).collect() }
fn inp(k: &str) -> Option<HtmlElement> { find(&format!("[data-k=\"{k}\"]")) }
fn typed(k: &str) -> String { inp(k).map(|e| trimmed(&e)).unwrap_or_default() }
fn key(b: &J) -> String { format!("d|{}|{}", b.g("d").s("floor"), b.g("d").s("id")) }
fn count(b: &J, t: &str) -> usize { b.g("issues").list().iter().filter(|i| i.at(0).str() == t).count() }
fn badge(b: &J) -> String { match stat(b) { 'x' => format!("{} 項不符", count(b, "不符")), 'i' => format!("缺 {} 項", count(b, "缺")), s => st(s).1.into() } }
fn to_field(k: &str) { call("toField", &[k.into()]); }

/// 有梁資料的樓層才有平面圖和梁選單
pub fn draw() {
    if !has_beams(&pf()) { return nob("填表") }
    let wide = width() >= 1024.0; let o = obj(); o.set("hs", obj().0); o.set("mi", obj().0); set("R", o.0);
    let title = keep("count", &el("h2").c("section-title num")); let bar = keep("bar", &el("i"));
    let nx = keep("next", &btn("btn btn-primary", next).k(("下一支未檢查", ic("arrow")))); let out = keep("out", &btn("tool zm", || zoom(-1.0)).t("縮小")); let inn = keep("in", &btn("tool zm", || zoom(1.0)).t("放大"));
    let sh = keep("sheet", &el("div").c("sheet")); let plan = keep("plan", &el("div").c("plan").a("tabindex", "0").a("aria-label", "平面圖").k(sh)); let det = keep("det", &el("section").c("card pad det").a("aria-label", "梁配筋")); let mn = keep("menu", &el("div").c("menu"));
    let q = el("input").c("input").a("id", "q").a("aria-label", "搜尋梁").a("placeholder", "搜尋梁編號、流水號、軸線").a("autocapitalize", "off").css("margin-top:12px"); set_val(&q.0, &gs("Q")); let me = q.clone(); let q = q.on("input", move || { set("Q", value(&me)); menu() });
    let fs = call("fsBtns", &[func(|| r().g("plan").0), func(|| { if global("Z").num() < 2.0 { zoom(1.0) } JsValue::UNDEFINED }), func(|| { set("Z", 1); paint(); home(); JsValue::UNDEFINED })]);
    let cko = keep("cko", &el("p").c("sub").a("role", "status")); let flt = keep("flt", &el("div").c("row flt").a("role", "group").a("aria-label", "狀態"));
    let lst = keep("lst", &el("section").c("card pad lst").k((el("div").c("titlerow").k((txt("h2", "梁選單").c("section-title"), el("div").c("row").css("gap:8px;flex-wrap:wrap").k((btn("btn btn-soft", std).a("id", "bStd").k((ic("table2"), "檢查標準")), check_btn(&cko))))), &cko, q, flt, mn)));
    El(find("main").unwrap()).fill((call("xpicks", &["填表".into()]), el("div").c("grid two").k((el("div").c("grid").k((
        el("section").c("card pad pcard").k((el("div").c("titlerow").k((title, el("div").c("row").css("gap:8px").k((out, inn, fs, nx)))), el("div").c("prog").a("aria-hidden", "true").k(bar), plan, el("div").c("key sub").k((legend(), el("span").k((el("i").css("--c:var(--brand-500)"), "選取中")))))),
        (!wide).then(|| det.clone()), lst)), wide.then_some(&det)))));
    sheet(); menu(); detail()
}
/// 目前選的樓層沒有梁資料
pub fn nob(title: &str) {
    set("R", obj().0); let f = pf(); let l = global("floors").strs();
    El(find("main").unwrap()).fill((call("xpicks", &[title.into()]), el("section").c("card pad").k((txt("h2", &format!("{f}L 還沒有梁資料")).c("section-title"), sub(&format!("梁的設計值只匯入了 {}。這一層可以先做柱、版、模板。", l.iter().map(|x| format!("{x}L")).collect::<Vec<_>>().join("、"))).css("margin:6px 0 14px"),
        el("div").c("row").css("gap:8px;flex-wrap:wrap").k((l.into_iter().map(|f| { let t = format!("看 {f}L 的梁"); btn("btn btn-primary", move || { set("PF", f.as_str()); if f == gs("F") { call("draw", &[]); } else { call("load", &[f.as_str().into()]); } }).t(&t) }).collect::<Vec<_>>(),
            btn("btn btn-soft", || { set("KIND", "柱"); call("view", &["part".into()]); }).t(&format!("改做 {} 柱箍筋", call("toF", &[f.as_str().into(), (-1).into()]).str()))))))))
}
fn check_btn(out: &El) -> El {
    let b = btn("btn btn-soft", || {}).a("id", "bChk").k((ic("download"), "存成檢查清單")); let (me, out) = (js(&b), out.clone());
    b.on("click", move || { let (me, out) = (me.clone(), out.clone()); spawn_local(async move { let r = busy(&me, "整理中…", async { api(&["apiCheck".into(), gs("F").into()]).await.map(|v| v.0) }).await; match r { Ok(_) => out.0.set_text_content(Some(&format!("已寫入試算表「梁筋自檢_資料」的「檢查清單」分頁（{}L 整層）", gs("F")))), Err(e) => toast(&msg(e), 1) } }) })
}
/// 檢查標準表是工程資料，留在後台的頁面，不放進公開的原始碼
fn std() { call("std", &[]); }

/* 梁選單 */
fn filters(l: &[J]) {
    let Some(f) = part("flt") else { return }; let (only, q) = (gs("only"), js_trim(&gs("Q")));
    let mut o = vec![("".to_string(), "全部", l.len())]; o.extend(['x', 'i', 'n', 'k'].iter().map(|&s| (s.to_string(), st(s).1, l.iter().filter(|b| stat(b) == s).count())));
    El(f).fill(o.into_iter().map(|(k, t, n)| { let on = q.is_empty() && only == k; let d = if k.is_empty() { "a".into() } else { k.clone() }; btn("pill", move || { set("only", k.as_str()); set("Q", ""); if let Some(i) = find("#q") { set_val(&i, "") } menu() }).a("data-s", &d).a("aria-pressed", if on { "true" } else { "false" }).t(&format!("{t} {n}")) }).collect::<Vec<_>>())
}
pub fn menu() {
    let Some(m) = part("menu") else { return }; let mi = obj(); r().set("mi", mi.0.clone()); let q = js_trim(&gs("Q")).to_lowercase(); let only = gs("only");
    let l: Vec<J> = mine().into_iter().filter(|b| if q.is_empty() { only.is_empty() || stat(b).to_string() == only } else { let d = b.g("d"); format!("{} {} x{}/y{}", d.s("beam"), d.s("id"), d.s("x"), d.s("y")).to_lowercase().contains(&q) }).collect();
    let one = q.is_empty() && (only == "x" || only == "i"); r().set("one", one); mark(&m, "one", one);
    if l.is_empty() { El(m).fill(sub(&if !q.is_empty() { "找不到符合的梁".into() } else if !only.is_empty() { format!("沒有「{}」的梁", st(only.chars().next().unwrap()).1) } else { "這一棟沒有梁".to_string() })) }
    else { El(m).fill(l.iter().map(|b| { let id = b.g("d").s("id"); let i = id.clone(); let e = btn("mi", move || pick(&i, true)); mi.set(&id, js(&e)); e }).collect::<Vec<_>>()) }
    paint()
}
/// 存檔後狀態變了，篩選中的清單要跟著更新
fn stale(l: &[J]) -> bool { let only = gs("only"); if only.is_empty() || !js_trim(&gs("Q")).is_empty() { return false } let ids = r().g("mi").keys(); l.iter().filter(|b| stat(b).to_string() == only).count() != ids.len() || ids.iter().any(|i| stat(&by_id(i)).to_string() != only) }
fn issue_text(b: &J) -> String {
    let l = b.g("issues").list(); if !b.g("a").yes() || l.is_empty() { return String::new() } let n = b.g("a").s("note");
    format!("{}{}", l.iter().map(|i| if i.at(0).str() == "缺" { format!("缺 {}", i.at(1).str()) } else { i.at(1).str() }).collect::<Vec<_>>().join("；"), if n.is_empty() { n } else { format!("；說明：{n}") })
}

/* 平面圖 */
fn dots() -> Vec<(f64, f64)> { mine().iter().map(|b| b.g("d").g("dot")).filter(J::yes).map(|d| (d.at(0).num(), d.at(1).num())).collect() }
fn span() -> (f64, f64) { let d = dots(); if d.is_empty() { return (0.0, 100.0) } let a = (d.iter().map(|d| d.0).fold(f64::INFINITY, f64::min) - 3.0).max(0.0); let z = (d.iter().map(|d| d.0).fold(f64::NEG_INFINITY, f64::max) + 3.0).min(100.0); (a, z - a) }
fn plan() -> String { global("plans").s(&gs("F")) }
pub fn sheet() {
    let Some(s) = part("sheet") else { return }; let p = plan(); let hs = obj(); r().set("hs", hs.0.clone()); let s = El(s);
    if p.is_empty() || p == "none" { s.fill(sub(if p.is_empty() { "平面圖讀取中" } else { "這一層沒有平面圖，請用下方梁選單" }).c("pad sub")); return paint() }
    let im = el("img").a("src", &p).a("alt", &format!("{} 結構平面圖", gs("F"))); s.fill(&im); let me = js(&s); let s = s.on_ev("click", move |e| { call("nearHit", &[me.clone(), e.into()]); });
    let bb = call("bboxes", &[]);
    for b in mine() {
        let d = b.g("d"); let dot = d.g("dot"); if !dot.yes() { continue } let (id, nm) = (d.s("id"), d.s("beam")); let bx = bb.g(&id);
        let o = obj(); o.set("b", if bx.yes() { bx.0 } else { arr([dot.at(0).num() - 0.4, dot.at(1).num() - 1.0, 0.8, 2.0]) }); o.set("k", "beam"); o.set("c", "var(--grey-600)"); o.set("t", format!("{nm} {id}")); o.set("nm", nm); let i = id.clone(); o.set("go", func(move || { call("fsEnd", &[]); pick(&i, false); JsValue::UNDEFINED }));
        let h = call("blk", &[o.0]); hs.set(&id, h.0.clone()); h.put(&s.0)
    }
    paint(); spawn_local(async move { if let Ok(f) = J(js(&im)).g("decode").0.dyn_into::<Function>() { if let Ok(p) = f.call0(&js(&im)) { let _ = J(p).wait().await; } } home() })
}
pub fn home() {
    let (Some(s), Some(p)) = (part("sheet"), part("plan")) else { return }; if !cur().is_empty() { return center() }
    prop(&p, "scrollLeft", span().0 / 100.0 * f64::from(s.offset_width())); let d = dots(); if d.is_empty() { return }
    let (a, z) = (d.iter().map(|d| d.1).fold(f64::INFINITY, f64::min), d.iter().map(|d| d.1).fold(f64::NEG_INFINITY, f64::max)); prop(&p, "scrollTop", (a + z) / 200.0 * f64::from(s.offset_height()) - f64::from(p.client_height()) / 2.0)
}
fn center() { let (Ok(h), Some(p)) = (r().g("hs").g(&cur()).0.dyn_into::<HtmlElement>(), part("plan")) else { return }; p.scroll_to_with_x_and_y(f64::from(h.offset_left()) - f64::from(p.client_width()) / 2.0, f64::from(h.offset_top()) - f64::from(p.client_height()) / 2.0) }
fn zoom(k: f64) { set("Z", (global("Z").num() + k).clamp(1.0, 5.0)); paint(); home() }
/// 更新顏色、選單和進度
pub fn paint() {
    let Some(s) = part("sheet") else { return }; if gs("V") != "fill" { return } let l = mine(); if part("menu").is_some() && stale(&l) { return menu() } filters(&l);
    let (z, p, c, r, mut n, mut left) = (global("Z").num(), plan(), cur(), r(), 0, false); let _ = s.style().set_property("width", &format!("{}%", z * if p.is_empty() || p == "none" { 100.0 } else { 1e4 / span().1 })); let _ = s.style().set_property("--s", if width() < 640.0 && z < 2.0 { "7px" } else { "12px" });
    if let Some(o) = part("out") { prop(&o, "disabled", z <= 1.0) } if let Some(o) = part("in") { prop(&o, "disabled", z >= 5.0) }
    let (hs, mi, one) = (r.g("hs"), r.g("mi"), r.g("one").yes());
    for b in &l {
        let (k, d) = (stat(b), b.g("d")); let id = d.s("id"); let (_, name, color, class) = st(k); let on = if c == id { "true" } else { "false" }; if k == 'k' { n += 1 } if k == 'n' { left = true }
        if let Ok(h) = hs.g(&id).0.dyn_into::<HtmlElement>() { let _ = h.style().set_property("--c", color); El(h).a("aria-pressed", on).a("aria-label", &format!("{} {id} {name}", d.s("beam"))); }
        if let Ok(m) = mi.g(&id).0.dyn_into::<HtmlElement>() { El(m).c(&format!("mi {k}")).a("aria-current", on).fill((txt("b", &d.s("beam")), txt("span", &format!("({})", loc(b))).c("sub"), txt("span", &id).c("sub num"), txt("span", &badge(b)).c(&format!("badge {class}")), one.then(|| txt("span", &issue_text(b)).c("iss")))) }
    }
    if let Some(e) = part("count") { e.set_text_content(Some(&format!("已完成 {n}／{} 支", l.len()))) } if let Some(e) = part("bar") { let _ = e.style().set_property("width", &format!("{}%", if l.is_empty() { 0.0 } else { f64::from(n) / l.len() as f64 * 100.0 })); }
    if let Some(e) = part("next") { prop(&e, "disabled", !left); if let Some(t) = e.first_child() { t.set_text_content(Some(if left { "下一支未檢查" } else { "本棟都查過了" })) } }
}
/// 把表格帶到看得見的地方
fn show_form() { let Some(d) = part("det") else { return }; if width() < 1024.0 { call("toDet", &[d.into()]); } else { d.set_scroll_top(0) } }
pub fn pick(id: &str, go: bool) { set("C", id); paint(); detail(); if go { center() } show_form() }
fn next() { let (l, c) = (mine(), cur()); let s = l.iter().rposition(|b| b.g("d").s("id") == c).map_or(-1, |i| i as i64); let n = l.len() as i64; for i in 1..=n { let b = &l[((s + i + n) % n) as usize]; if stat(b) == 'n' { return pick(&b.g("d").s("id"), true) } } }

/* 表單 */
fn field(k: &str, label: &str, dv: J, dec: bool) -> El { let i = el("input").c("input").a("data-k", k).a("autocomplete", "off"); let s = dv.str(); el("label").c("fl").k((format!("{label} "), (!s.is_empty()).then(|| txt("i", &s)), if dec { i.a("inputmode", "decimal") } else { i })) }
fn row3(t: &str, k: impl Kid) -> El { el("div").c("f3").k((txt("b", t), k)) }
fn row2(k: impl Kid) -> El { el("div").c("f2").k(k) }
fn fields() -> Vec<HtmlElement> { let Some(d) = part("det") else { return vec![] }; let Ok(l) = d.query_selector_all("[data-k]") else { return vec![] }; (0..l.length()).filter_map(|i| l.item(i)).map(|n| n.unchecked_into()).collect() }
fn is_box(e: &HtmlElement) -> bool { e.get_attribute("type").as_deref() == Some("checkbox") }
fn checked(e: &HtmlElement) -> bool { J(e.clone().into()).g("checked").yes() }
pub fn read() -> J { let o = obj(); for i in fields() { let k = i.get_attribute("data-k").unwrap_or_default(); o.set(&k, if is_box(&i) { if checked(&i) { "是".to_string() } else { String::new() } } else { trimmed(&i) }) } o }
pub fn draft() { if r().g("cmp").yes() { call("chkDraw", &[]); } let b = by_id(&cur()); if b.yes() { store_set(&key(&b), &json(&read())) } }
fn same(ks: &[&str]) -> bool { let d = by_id(&cur()).g("d"); ks.iter().all(|k| !d.g(k).yes() || inp(k).is_none_or(|i| trimmed(&i) == d.s(k))) }
fn ng_on(name: &str) -> bool { inp("ng").is_some_and(|i| val(&i).contains(name)) }
fn ng_set(name: &str, on: bool) { if let Some(i) = inp("ng") { let v: Vec<_> = GROUPS.iter().filter(|g| if g.3 == name { on } else { ng_on(g.3) }).map(|g| g.3).collect(); set_val(&i, &v.join("、")) } }
fn box_of(it: &str) -> Option<HtmlElement> { part("det")?.query_selector(&format!("[data-it=\"{it}\"]")).ok()?.map(|e| e.unchecked_into()) }
fn inside(e: &HtmlElement, q: &str) -> Option<HtmlElement> { e.query_selector(q).ok()?.map(|e| e.unchecked_into()) }
/// 兩張「和設計相符」卡片跟著下面的數字變
pub fn sync() {
    for (it, ks, _, name) in GROUPS {
        let Some(c) = box_of(it) else { continue }; let on = same(ks) && !ng_on(name); let any = ks.iter().any(|k| !typed(k).is_empty()); let c = El(c).a("aria-checked", if on { "true" } else { "false" });
        if let Some(x) = inside(&c.0, ".box") { El(x).c(if on { "box on" } else { "box" }).fill(on.then(|| ic("check"))) } if let Some(t) = inside(&c.0, ".badge") { El(t).c(if on { "badge badge-ok" } else if any { "badge badge-warn" } else { "badge badge-mut" }).t(if on { "和設計相符" } else if any { "數字不同" } else { "未檢查" }); }
    }
    if let (Some(a), Some(b)) = (inp("ldh"), inp("ldhNA")) { let on = checked(&b); prop(&a, "disabled", on); if on { set_val(&a, "") } } live()
}
fn card_of(it: &'static str, ks: &'static [&'static str], name: &'static str, title: String, subs: Vec<String>) -> El {
    btn("chk", move || { let d = by_id(&cur()).g("d"); let off = same(ks) && !ng_on(name); ng_set(name, off); if !off { for k in ks { if let (Some(i), true) = (inp(k), d.g(k).yes()) { set_val(&i, &d.s(k)) } } } sync(); draft(); if off { toast(&format!("{name}標成不符。請在下面改成現場的數字，並填缺失說明"), 2) } })
        .a("role", "checkbox").a("data-it", it).a("aria-checked", "false").k((el("span").c("box"), el("span").c("t").k((txt("b", &title).c("num"), subs.iter().map(|s| txt("span", s).c("sub num")).collect::<Vec<_>>())), el("span").c("badge")))
}
/// 沒存過的梁先帶入設計值（搭接除外，要自己量）
fn preset(b: &J) -> J { let (d, o) = (b.g("d"), obj()); for (k, f) in [("hook90", "hook"), ("hook135", "hook"), ("cap", "cap")] { o.set(k, d.g(f).0) } for k in MAIN.iter().chain(&HOOP).chain(&["tcL", "tcR", "bcL", "bcR", "ldh", "cover", "first", "lapHoop"]) { o.set(k, d.g(k).0) } o }
pub fn detail() {
    let Some(det) = part("det") else { return }; let det = El(det); let b = by_id(&cur());
    if !b.yes() { det.fill((txt("h2", "尚未選取梁").c("section-title"), sub("點選平面圖色塊或梁選單").css("margin-top:4px"))); return }
    let (d, a) = (b.g("d"), b.g("a")); let has = a.g("inspector").yes(); let s = |k: &str| d.s(k); let y = |k: &str| d.g(k).yes();
    let f = |k: &str, t: &str| field(k, t, d.g(k), false); let fd = |k: &str, t: &str| field(k, t, d.g(k), true); let gap = |k: &str| { let v = s(k); if v.is_empty() { "－".into() } else { v.split('@').nth(1).unwrap_or("undefined").to_string() } };
    let cap = el("select").c("input").a("data-k", "cap").k(["", "帽蓋90°置樓板側", "帽蓋交錯配置"].iter().map(|x| txt("option", if x.is_empty() { "請選擇" } else { x }).a("value", x)).collect::<Vec<_>>());
    let iss = keep("iss", &el("div")); let pre = keep("pre", &el("div").c("notice").flag("hidden", has).k((ic("pencil"), "已先帶入設計值，不是量測結果。請現場核對，不同就改；搭接要自己量。"))); let sv = keep("save", &btn("btn btn-primary", save).a("id", "bSave").t("儲存"));
    let mut subs = vec![format!("上層 左{}・中{}・右{} 支", s("tL"), s("tM"), s("tR")), format!("下層 左{}・中{}・右{} 支", s("bL"), s("bM"), s("bR"))]; if y("webBar") { subs.push(format!("腹筋 {}・{} 支", s("webBar"), s("webN"))) }
    let svb = keep("svb", &el("div").c("grid").css("gap:8px")); let lap_pic = keep("lapPic", &el("div")); let nb = keep("nb", &note_box("data-k")); let ph = keep("ph", &el("div").c("grid").css("gap:8px")); let cmp = keep("cmp", &el("div").c("grid").a("id", "cmp").css("gap:8px"));
    let log = keep("log", &el("details").a("id", "dLog").on("toggle", show_log).k((txt("summary", "修改紀錄"), txt("div", "讀取中").c("sub")))); let un = keep("undo", &btn("tool", || { call("named", &[go(undo)]); }).a("id", "bUndo").css("justify-self:start").k((ic("trash"), "退回未檢查"))); let lv = keep("lv", &el("div").a("hidden", ""));
    let title = if s("topBar") == s("botBar") { s("topBar") } else { format!("上{}／下{}", s("topBar"), s("botBar")) }; let cbx = |t: &str| el("label").c("cbx").css(t);
    let head = (el("div").k((txt("h2", &format!("{}L {} ({})", gs("F"), s("beam"), loc(&b))).c("section-title"), txt("p", &format!("流水號 {}・{}{}", s("id"), s("block"), s("kind"))).c("sub num"))), iss, svb, pre);
    let cards = (card_of("m", &MAIN, "主筋", format!("主筋 {title}"), subs), el("details").a("id", "dM").k((txt("summary", "現場和設計不同，改主筋數字"), el("div").c("grid").css("gap:10px").k((row3("上層", f("topBar", "號數")), row3("支數", (f("tL", "左"), f("tM", "中"), f("tR", "右"))), row3("下層", f("botBar", "號數")), row3("支數", (f("bL", "左"), f("bM", "中"), f("bR", "右"))), y("webBar").then(|| row3("腹筋", (f("webBar", "號數"), f("webN", "支數")))))))),
        card_of("s", &HOOP, "箍筋", format!("箍筋 {}", s("sL").split('@').next().unwrap_or("")), vec![format!("間距 左{}・中{}・右{} 公分", gap("sL"), gap("sM"), gap("sR"))]), el("details").a("id", "dS").k((txt("summary", "現場和設計不同，改箍筋間距"), row3("間距", (f("sL", "左"), f("sM", "中"), f("sR", "右"))))));
    let cut = |l: &str, r: &str, t: &str| (y(l) || y(r)).then(|| row2((y(l).then(|| fd(l, &format!("{t} 左 ≧"))), y(r).then(|| fd(r, &format!("{t} 右 ≧"))))));
    let size = (txt("h3", "實際量測（公分）").c("h3"), cut("tcL", "tcR", "上層斷筋"), cut("bcL", "bcR", "下層斷筋"), row2((fd("lapT", "搭接 頂層 ≧"), fd("lapB", "搭接 下層 ≧"))), sub("沒有搭接就填 0，Word 不會列。"), lap_pic, row2((fd("ldh", "主筋入柱 Ldh ≧"), cbx("align-self:end").k((el("input").a("type", "checkbox").a("data-k", "ldhNA"), "中間跨，無入柱")))));
    let more = (row2((field("hook90", "90° 彎鉤 ≧", d.g("hook"), true), field("hook135", "135° 彎鉤 ≧", d.g("hook"), true))), row2((fd("cover", "保護層 ≧"), fd("first", "第一箍距柱 ≦"))), y("askLapHoop").then(|| row2(fd("lapHoop", "搭接處箍筋間距 ≦"))), el("label").c("fl").k(("帽蓋 ", txt("i", &if y("cap") { s("cap") } else { "設計值未提供".into() }), cap)), el("input").a("type", "hidden").a("data-k", "ng"), nb);
    let shots = (txt("h3", "照片").c("h3"), el("label").c("cbx").k((el("input").a("type", "checkbox").a("id", "stamp").a("checked", ""), "在照片右下角加上日期（照片沒有拍攝時間就用檢查日期）")), ph, sub("照片會自動轉正。貼第 3 張（箍筋）時，系統會讀白板的搭接、Ldh：還沒填的直接帶入，填過的和它核對。"), cmp);
    let place = if y("dup") && !(y("x") && y("y")) { format!("（有多支 {}，請寫清楚是哪一支）", s("beam")) } else { "（有需要才填）".into() };
    let rec = (txt("h3", "檢查紀錄").c("h3"), row2((el("label").c("fl").k(("檢查日期", el("input").c("input").a("type", "date").a("data-k", "date"))), field("inspector", "檢查人", J(NULL), false))), el("label").c("fl").k((format!("位置說明 {place}"), el("input").c("input").a("data-k", "place").a("maxlength", "13"))), log, un, el("div").c("savebar").k((lv, sv)));
    det.fill(el("div").c("grid").css("gap:14px").k((head, cards, size, more, shots, rec)));
    let dr = store_get(&key(&b)).and_then(|t| js_sys::JSON::parse(&t).ok()).map(J).filter(J::yes); let src = dr.clone().unwrap_or_else(|| if has { a.clone() } else { preset(&b) });
    for i in fields() { let v = src.g(&i.get_attribute("data-k").unwrap_or_default()); if is_box(&i) { prop(&i, "checked", v.yes() && v.str() != "？") } else { let t = if v.yes() { v.str() } else { String::new() }; set_val(&i, if t == "？" { "" } else { &t }) } }
    if let Some(i) = inp("date") { if val(&i).is_empty() && !has { set_val(&i, &call("today", &[]).str()) } } if let Some(i) = inp("inspector") { if val(&i).is_empty() { set_val(&i, &gs("who")) } }
    for (_, ks, id, _) in GROUPS { if let Some(e) = find(id) { prop(&e, "open", !same(ks) && ks.iter().any(|k| inp(k).is_some_and(|i| !val(&i).is_empty()))) } }
    sync(); issues(); photos(); if dr.is_some() { toast("已帶回上次還沒儲存的內容", 0) }
}
fn issue_box(b: &J, t: &str) -> Option<El> {
    let l: Vec<String> = b.g("issues").list().iter().filter(|i| i.at(0).str() == t).map(|i| i.at(1).str()).collect(); if l.is_empty() { return None } let bad = t == "不符";
    Some(el("div").c(if bad { "notice bad" } else { "notice" }).k((ic("tri"), el("div").k((txt("b", &if bad { format!("{} 項和設計不符", l.len()) } else { format!("還缺 {} 項", l.len()) }), el("ul").k(l.into_iter().map(|t| { let s = t.clone(); el("li").k(lnk(&t, move || { let k = call("keyOf", &[s.as_str().into()]); call("toField", &[k.0]); })) }).collect::<Vec<_>>()))))))
}
pub fn issues() {
    call("chkDraw", &[]); let b = by_id(&cur()); let a = b.g("a").yes(); if let Some(e) = part("pre") { prop(&e, "hidden", b.g("a").g("inspector").yes()) } if let Some(e) = part("undo") { prop(&e, "hidden", !a) }
    let Some(e) = part("iss") else { return }; let e = El(e).c("grid"); let _ = e.0.style().set_property("gap", "8px"); prop(&e.0, "hidden", !a);
    if !a { e.fill(()) } else if b.g("issues").list().is_empty() { e.fill(el("div").c("notice ok").k((ic("check"), txt("b", "已完成，全部符合設計")))) } else { e.fill((issue_box(&b, "不符"), issue_box(&b, "缺"))) }
}

/* 即時比對 */
fn mark_field(i: &HtmlElement, x: Option<&Off>) {
    mark(i, "vno", x.is_some()); if x.is_some() { let _ = i.set_attribute("aria-invalid", "true"); } else { let _ = i.remove_attribute("aria-invalid"); }
    let Some(lb) = i.closest("label").ok().flatten() else { return }; let m = lb.query_selector(".vnm").ok().flatten();
    match (x, m) { (Some(x), Some(m)) => m.set_text_content(Some(&format!("不符，{}", x.m))), (Some(x), None) => txt("span", &format!("不符，{}", x.m)).c("vnm").put(&lb), (None, Some(m)) => m.remove(), _ => {} }
}
pub fn live() {
    let b = by_id(&cur()); let (Some(nb), Some(note)) = (part("nb"), inp("note")) else { return }; if !b.yes() { return }
    let l = beamrule::live(&b.g("d"), &read()); r().set("bad", arr(l.iter().map(Off::js))); let at = |k: &str| l.iter().rev().find(|x| x.k == k);
    for i in fields() { let k = i.get_attribute("data-k").unwrap_or_default(); if !matches!(k.as_str(), "note" | "ng" | "date" | "inspector" | "place" | "ldhNA") { mark_field(&i, at(&k)) } }
    for (it, ks, id, name) in GROUPS { let Some(c) = box_of(it) else { continue }; let off = ng_on(name) || ks.iter().any(|k| at(k).is_some()); mark(&c, "ng", off); if off { if let Some(t) = inside(&c, ".badge") { El(t).c("badge badge-x").t("不符"); } if let Some(e) = find(id) { prop(&e, "open", true) } } }
    prop(&nb, "hidden", l.is_empty()); let t = trimmed(&note); mark(&note, "vno", !l.is_empty() && t.is_empty()); if let Some(v) = part("lv") { lim_bar(&El(v), l.len(), !t.is_empty(), || to_field("note")) }
}
/// 改完一格跳出警告；同一個數字只跳一次
pub fn warn(k: &str) {
    let o = r(); if !o.g("pop").yes() { o.set("pop", obj().0) } let pop = o.g("pop"); let Some(x) = o.g("bad").list().into_iter().find(|x| x.s("k") == k) else { let _ = js_sys::Reflect::delete_property(pop.0.unchecked_ref(), &k.into()); return };
    if pop.g(k).0 == x.g("a").0 { return } pop.set(k, x.g("a").0); toast(&Off::of(&x).say(), 2)
}
fn may_save(a: &J) -> bool {
    let l = beamrule::live(&by_id(&cur()).g("d"), a); if l.is_empty() { a.set("note", ""); if let Some(i) = inp("note") { set_val(&i, "") } return true } if a.g("note").yes() { return true }
    to_field("note"); toast(&format!("有 {} 項不符（{}{}），請先填缺失說明再儲存", l.len(), l[0].n, if l.len() > 1 { "等" } else { "" }), 2); false
}

fn put(b: &J) { call("put", &[b.0.clone()]); }
fn undo() {
    let (b, id) = (by_id(&cur()), cur()); let end: Rc<RefCell<Option<J>>> = Rc::default(); let close = { let e = end.clone(); move || { let f = e.borrow().clone(); if let Some(f) = f { run(&f) } } };
    let ok = btn("btn btn-primary", || {}).a("id", "bUndoOk").t("確定退回"); let (me, b2, c2) = (js(&ok), b.clone(), close.clone());
    let ok = ok.on("click", move || { let (me, b, id, close) = (me.clone(), b2.clone(), id.clone(), c2.clone()); spawn_local(async move {
        let d = b.g("d"); let a = obj(); a.set("place", gs("CLR")); let r = busy(&me, "處理中…", async move { api(&["apiSave".into(), d.g("floor").0, d.g("id").0, a.0, gs("who").into()]).await.map(|v| v.0) }).await;
        match r { Ok(n) => { store_del(&key(&b)); put(&n); close(); paint(); if cur() == id && gs("V") == "fill" { detail() } toast("已退回未檢查", 0) } Err(e) => toast(&format!("沒有成功：{}", msg(e)), 1) }
    }) });
    let m = modal("退回未檢查？", &format!("{}　{}", b.g("d").s("beam"), b.g("d").s("id")), js(&el("div").c("grid").k((txt("p", "這支梁填過的數字、日期和檢查人會清掉，不能復原。照片會留著。"), el("div").css("display:flex;justify-content:flex-end;gap:8px").k((btn("btn btn-soft", close).t("取消"), ok)))))); *end.borrow_mut() = Some(m);
}
fn save() {
    let (b, a, id) = (by_id(&cur()), read(), cur()); let k = key(&b); if !a.g("inspector").yes() { call("askName", &[]); return } if !may_save(&a) { return } let raw = json(&a);
    if gs("who").is_empty() { set("who", a.s("inspector")); store_set("who", &a.s("inspector")); call("head", &[]); }
    let sb = r().g("save").0; store_set(&k, &raw);
    spawn_local(async move {
        let d = b.g("d"); let d2 = d.clone(); let r = busy(&sb, "儲存中…", async move { api(&["apiSave".into(), d2.g("floor").0, d2.g("id").0, a.0, gs("who").into()]).await.map(|v| v.0) }).await; let here = || cur() == id && gs("V") == "fill";
        match r {
            Ok(n) => {
                if store_get(&k).is_none_or(|v| v.is_empty() || v == raw) { store_del(&k) } put(&n); paint(); if here() { issues(); show_log_if_open(); show_form() }
                let lk = call("lacks", &[n.0.clone()]).list(); let all = n.g("issues").n("length");
                if let (Some(m), true) = (lk.first(), here()) { let t = m.at(1).str(); toast(&format!("已儲存。還缺 {} 項，先填「{t}」", lk.len()), 1); crate::part::later(420, move || { let k = call("keyOf", &[t.into()]); call("toField", &[k.0]); }) }
                else if all > 0.0 { toast(&format!("已儲存，有 {all} 項和設計不符或資料不全"), 0) } else { toast("已儲存，這支梁完成", 0) }
            }
            Err(e) => if here() { call("sfail", &[sb, e]); } else { toast(&format!("{} 沒有存到：{}。填的內容有留在這支手機，打開那支梁再按儲存", d.s("beam"), msg(e)), 1) }
        }
    })
}

/* 照片：選好就上傳 */
struct Shot { i: u32, name: &'static str, beam: RefCell<J>, thumb: RefCell<El>, state: El, file: El, label: El, row: El, pic: RefCell<J> }
impl Shot {
    fn say(&self, t: &str, color: &str) { self.state.0.set_text_content(Some(t)); let _ = self.state.0.style().set_property("color", color); }
    fn send(self: Rc<Self>) {
        let c = by_id(&cur()); if c.yes() { *self.beam.borrow_mut() = c } prop(&self.file.0, "disabled", true); self.say("上傳中…", "");
        spawn_local(async move { if let Err(e) = self.clone().upload().await { self.say(&format!("上傳失敗：{}", msg(e)), "var(--bad-500)"); if inside(&self.row.0, ".retry").is_none() { if let Some(t) = inside(&self.row.0, ".t") { let me = self.clone(); btn("tool retry", move || { if let Some(b) = inside(&me.row.0, ".retry") { b.remove() } me.clone().send() }).t("重新上傳").put(&t) } } } prop(&self.file.0, "disabled", false) })
    }
    async fn upload(self: Rc<Self>) -> Result<(), JsValue> {
        let (d, u) = (self.beam.borrow().g("d"), self.pic.borrow().clone()); if let Ok(p) = attempt("look", &[u.0.clone()]) { let _ = p.wait().await; }
        let day = || inp("date").map(|i| val(&i)); let stamp = find("#stamp").is_none_or(|e| checked(&e)); let r = attempt("shrink", &[u.g("f").0, stamp.into(), u.g("rot").0, day().map_or(NULL, Into::into)])?.wait().await?;
        let im = el("img").c("thumb").a("src", &r.s("url")).a("alt", &format!("{}照片預覽", self.name)); let _ = self.thumb.borrow().0.replace_with_with_node_1(&im.0); *self.thumb.borrow_mut() = im;
        let x = api(&["apiPhoto".into(), d.g("floor").0, d.g("id").0, self.i.into(), r.s("url").split(',').nth(1).unwrap_or("").into(), r.g("w").0, r.g("h").0, gs("who").into(), "v2".into()]).await?;
        put(&x); if cur() == d.s("id") && gs("V") == "fill" { issues() } paint(); let day = day().unwrap_or_default().replace('-', "/"); let rd = r.s("day");
        self.state.0.set_text_content(Some(&format!("已上傳{}{}", if u.g("rot").yes() { "，已轉正" } else { "" }, if rd.is_empty() { "（沒有日期可以印，請填檢查日期後再傳一次）".into() } else if r.g("given").yes() { format!("；照片沒有拍攝時間，日期用檢查日期 {rd}") } else if !day.is_empty() && rd != day { format!("；拍攝日 {rd} 和檢查日期不同") } else { String::new() })));
        self.label.0.set_text_content(Some("更換照片")); Ok(())
    }
}
pub fn photos() {
    let Some(p) = part("ph") else { return }; let b = by_id(&cur());
    El(p).fill(["主筋", "搭接與長度", "箍筋"].into_iter().enumerate().map(|(n, name)| {
        let i = n as u32; let old = !b.g("a").yes() && b.g("kept").at(i).yes(); let has = old || b.g("a").g("photos").at(i).yes();
        let th = el("span").c("thumb").k(ic(if has { "check" } else { "image" })); let state = txt("span", if old { "沿用之前的照片，不對請更換" } else if has { "已上傳" } else { "未上傳" }).c("sub"); let file = el("input").a("type", "file").a("accept", "image/*").a("aria-label", &format!("{name}照片")); let label = txt("span", if has { "更換照片" } else { "拍照或選照片" });
        let row = el("div").c("ph").k((&th, el("div").c("t").k((txt("b", &format!("{}. {name}", n + 1)), &state, el("label").c("btn btn-soft file").k((ic("image"), &label, &file))))));
        let s = Rc::new(Shot { i, name, beam: RefCell::new(b.clone()), thumb: RefCell::new(th), state, file: file.clone(), label, row: row.clone(), pic: RefCell::new(J(NULL)) });
        file.on("change", move || {
            let f = J(js(&s.file)).g("files").at(0); if !f.yes() { return } let u = obj(); u.set("f", f.0); *s.pic.borrow_mut() = u.clone(); if i == 2 { let b = s.beam.borrow().clone(); call("chkPhoto", &[b.0, u.0]); }
            if let Some(r) = inside(&s.row.0, ".retry") { r.remove() } set_val(&s.file.0, ""); let me = s.clone(); call("named", &[go(move || me.send())]);
        }); row
    }).collect::<Vec<_>>())
}
fn show_log_if_open() { if r().g("log").g("open").yes() { show_log() } }
pub fn show_log() {
    let l = r().g("log"); if !l.g("open").yes() { return } let Ok(bx) = l.g("lastChild").0.dyn_into::<HtmlElement>() else { return }; let (bx, id) = (El(bx), cur()); let d = by_id(&id).g("d"); bx.fill("讀取中");
    spawn_local(async move {
        let r = api(&["apiLog".into(), d.g("floor").0, id.as_str().into()]).await; if cur() != id { return }
        let l = match r { Ok(l) => l.list(), Err(e) => return bx.fill(format!("讀取失敗：{}", msg(e))) }; if !bx.0.is_connected() { return } if l.is_empty() { return bx.fill("還沒有修改紀錄") }
        let t = |v: String| if v.starts_with("https:") { "照片".into() } else { v };
        bx.fill(el("ul").c("log").k(l.iter().map(|x| { let (a, z, edit) = (x.s("from"), x.s("to"), x.s("act") == "修改"); let s = match (a.is_empty(), z.is_empty()) { (false, false) => format!("{} → {}", t(a), t(z)), (false, true) => if edit { format!("{} → 空白", t(a)) } else { format!("原本：{}", t(a)) }, _ => if edit { format!("空白 → {}", t(z)) } else { t(z) } };
            el("li").k((txt("div", &format!("{}　{}", x.s("t"), x.s("by"))).c("num"), txt("b", &format!("{} {}", x.s("act"), x.s("item"))).css("color:var(--ink)"), txt("div", &s))) }).collect::<Vec<_>>()))
    })
}
