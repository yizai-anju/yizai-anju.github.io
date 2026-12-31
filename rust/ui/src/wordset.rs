//! 調整 Word 設計內容：照 Word 右側的樣子排，點設計的任一行就能改
use crate::{beamrule, compare::has_record, dom::*, host::*, o, patrol::named, rules};
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{closure::Closure, JsCast, JsValue};
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlElement;

const NULL: JsValue = JsValue::NULL;
const BEAM: &str = "梁";
fn spec(k: &str) -> J { global("PART").g(k) }
fn flash(e: &HtmlElement) { call("flash", &[e.clone().into()]); }
fn rows() -> J { global("XD").g("word") }
/// 印 Word 時後端也用這幾個函式，所以直接呼叫同一份，看到的才會和印出來的一樣
fn standard(rows: &JsValue, kind: &str, k: &str, floor: &str, tg: JsValue) -> String { call("wordStd", &[rows.clone(), kind.into(), k.into(), floor.into(), tg]).str() }
fn filled(t: &str, m: &J) -> String { call("wordFill", &[t.into(), m.0.clone()]).str() }

pub fn button(kind: String) -> El { el("div").k((txt("h2", "Word 右側的設計內容").c("section-title").css("margin-top:24px"), sub("設計的數字、寫法都能改，也能加一行。實際值照舊，由填表和白板照片自動帶入。").css("margin:6px 0 12px"), btn("btn btn-soft", move || open(&kind)).a("id", "bWord").k((ic("pencil"), "調整設計內容")))) }
/// 開著的這個視窗：S 是頁面上的 WD
#[derive(Clone)] struct Win { s: J, kind: String, f: String, bx: El }
impl Win {
    fn beam(&self) -> bool { self.kind == BEAM }
    fn who(&self) -> String { if self.beam() { "全部的梁".into() } else { format!("全部{}", spec(&self.kind).s("t")) } }
    fn live(&self) -> bool { global("WD") == self.s }
    fn edit(&self, k: &str) { self.s.set("ed", k); draw(self) }
}
pub fn open(kind: &str) {
    if global("UP").yes() || global("TD").yes() { return toast("照片還在上傳，傳完再調整", 1) } let f = pf(); let bx = el("div").c("grid wset").css("gap:14px").k(sub("讀取中").a("role", "status")); let s = o! { kind: kind, f: f.as_str(), box: js(&bx), ed: "", ch: false }; set("WD", s.0.clone()); let w = Win { s: s.clone(), kind: kind.into(), f: f.clone(), bx: bx.clone() };
    s.set("end", call("modal", &["調整 Word 設計內容".into(), format!("{}　{}　{}", if w.beam() { "梁鋼筋".into() } else { spec(kind).s("t") }, rules::flr(&f, kind), block()).into(), js(&bx), true.into()]).0);
    if let Ok(Some(ov)) = bx.0.closest(".overlay") { let w = w.clone(); let look = Closure::<dyn FnMut(JsValue, web_sys::MutationObserver)>::new(move |_, m: web_sys::MutationObserver| { if ov.is_connected() { return } m.disconnect(); if w.live() { set("WD", NULL) } if w.s.g("ch").yes() { call("draw", &[]); } }).into_js_value(); if let Ok(m) = web_sys::MutationObserver::new(look.unchecked_ref()) { let i = web_sys::MutationObserverInit::new(); i.set_child_list(true); let _ = m.observe_with_options(&doc().body().unwrap(), &i); } }
    spawn_local(async move { match api(&["apiWord".into()]).await { Ok(r) => { global("XD").set("word", r.0.clone()); call("usePartStd", &[r.0, f.into()]); let l = list(&w); w.s.set("id", l.iter().find(|i| i.done).or(l.first()).map_or(JsValue::UNDEFINED, |i| i.id.as_str().into())); draw(&w) } Err(e) => w.bx.fill(notice("notice bad", &format!("讀取失敗：{}", msg(e)))) } })
}
/// 可以拿來看的梁或位置
#[derive(Clone)] struct Pick { id: String, done: bool, t: String, beam: J, rec: J, name: String, d: J }
fn list(w: &Win) -> Vec<Pick> {
    if w.beam() { let me = block(); return global("beams").list().into_iter().filter(|b| b.g("d").s("block") == me).map(|b| { let d = b.g("d"); let side = d.s("side"); Pick { id: d.s("id"), done: has_record(&b), t: format!("{}　{}{}", d.s("beam"), d.s("id"), if side.is_empty() { side } else { format!("　{side}") }), name: d.s("beam"), rec: J(NULL), d: J(NULL), beam: b } }).collect() }
    let free = spec(&w.kind).s("by") == "free"; crate::part::all(&w.kind, &pf()).into_iter().filter(|i| !free || i.rec.yes()).map(|i| Pick { id: if free { format!("{}|{}", i.name, i.rec.s("id")) } else { i.name.clone() }, done: i.rec.yes(), t: i.name.clone(), beam: J(NULL), name: i.name, rec: i.rec, d: i.d }).collect()
}
fn cur(w: &Win) -> Option<Pick> { let id = w.s.g("id"); if id.none() { return None } let id = id.str(); list(w).into_iter().find(|i| i.id == id) }
/// Word 上的一行
#[derive(Clone)] struct Line { k: String, n: String, t: String, t0: String, d: String, a: String, m: J, off: bool, std: String, f: J, v: String, x: J }
impl Line { fn of(j: &J) -> Line { Line { k: j.s("k"), n: j.s("n"), t: j.s("t"), t0: j.s("t0"), d: j.s("d"), a: j.s("a"), m: j.g("m"), off: j.g("off").yes(), std: j.s("std"), f: J(NULL), v: String::new(), x: j.g("x") } } }
fn setting(w: &Win) -> J { call("wordOf", &[rows().0, w.kind.as_str().into()]) }
/// 三格的內容，和印 Word 用同一份程式
fn lines(w: &Win, with: Option<&J>) -> Vec<Vec<Line>> {
    let (cfg, c) = (setting(w), cur(w)); if w.beam() { let d = with.cloned().or_else(|| c.as_ref().map(|c| c.beam.g("d"))); let Some(d) = d else { return vec![vec![]; 3] }; let c = c.unwrap(); let a = if has_record(&c.beam) { c.beam.g("a").0 } else { call("preset", &[o! { d: d.0.clone() }.0]).0 }; return call("wordBeam", &[d.0, a, cfg.0]).list().iter().map(|p| p.list().iter().map(Line::of).collect()).collect() }
    let p = spec(&w.kind); let (r, dd) = (c.as_ref().map_or(J(NULL), |c| c.rec.clone()), c.as_ref().map_or(J(NULL), |c| c.d.clone())); let first = |l: &[J]| l.iter().find(|x| x.yes()).cloned().unwrap_or(J("".into())); let n = p.g("ph").list().len(); let head = first(&[cfg.g("t").g("h"), p.g("head")]).str(); let blank = Line { k: String::new(), n: String::new(), t: String::new(), t0: String::new(), d: String::new(), a: String::new(), m: obj(), off: false, std: String::new(), f: J(NULL), v: String::new(), x: J(NULL) };
    let mut out: Vec<Vec<Line>> = (0..n).map(|_| vec![Line { k: "h".into(), n: "標題".into(), t: head.clone(), t0: p.s("head"), d: head.clone(), a: "實際：".into(), ..blank.clone() }]).collect();
    for f in p.g("f").list() {
        let (k, name, ok, need) = (f.at(0).str(), f.at(1).str(), f.at(3).str() == "ok", f.at(7).yes()); let main = if k == "main" { first(&[J(standard(&rows().0, &w.kind, "main", &w.f, c.as_ref().map_or(JsValue::UNDEFINED, |c| c.name.as_str().into())).into()), dd.g("main")]) } else { J(NULL) }; let v = first(&[with.map_or(J(NULL), |d| d.g(&k)), r.g("d").g(&k), main, f.at(4)]).str(); let a = if r.yes() { r.g("a").s(&k) } else if need { String::new() } else if ok { "符合".into() } else { v.clone() }; if r.yes() && !r.g("d").g(&k).yes() && a.is_empty() { continue }
        let t0 = call("partTpl", &[f.0.clone()]).str(); let ct = cfg.g("t").s(&k); let at = if p.g("both").yes() { 0 } else { (f.at(2).num() as usize).min(n - 1) }; let real = if !a.is_empty() { call("partLine", &[f.0.clone(), a.into(), "a".into()]).str() } else if need { format!("{name}　＿＿") } else { String::new() };
        out[at].push(Line { t: if ct.is_empty() { t0.clone() } else { ct }, t0, d: if !v.is_empty() || ok { call("partD", &[f.0.clone(), v.as_str().into(), cfg.0.clone()]).str() } else { format!("{name}：（填表時填）") }, a: real, m: if ok { obj() } else { let m = obj(); m.set("數值", call("partVal", &[f.0.clone(), if v.is_empty() { "＿＿".into() } else { v.as_str().into() }]).0); m }, off: cfg.g("off").g(&k).yes(), n: name, k, f, v, ..blank.clone() })
    }
    for x in cfg.g("x").list() { out[(x.n("p") as usize).min(n - 1)].push(Line { k: x.s("k"), n: "另外加的".into(), d: x.s("d"), a: x.s("a"), x, ..blank.clone() }) } out
}
#[derive(Clone, Copy, PartialEq)] enum Scope { Beam, Std, Col }
/// 這一行有哪些數字可以改：Beam＝這支梁、Std＝全部、Col＝這根柱
#[derive(Clone)] struct Num { n: &'static str, k: String, v: String, s: Scope, u: &'static str }
fn numbers(w: &Win, l: &Line, c: Option<&Pick>) -> Vec<Num> {
    if w.beam() { let Some(c) = c else { return vec![] }; let d = c.beam.g("d"); if !l.std.is_empty() { return vec![Num { n: "標準", k: l.k.clone(), v: l.m.s("標準"), s: Scope::Std, u: "公分" }] } let l: &[(&str, &str)] = match l.k.as_str() { "top" => &[("號數", "topBar"), ("左", "tL"), ("中", "tM"), ("右", "tR")], "bot" => &[("號數", "botBar"), ("左", "bL"), ("中", "bM"), ("右", "bR")], "web" => &[("號數", "webBar"), ("支數", "webN")], "lap" => &[("頂層", "lapT"), ("下層", "lapB")], "ldh" => &[("長度", "ldh")], "big" => &[("間距", "lapHoop")], "hp" => &[("左", "sL"), ("中", "sM"), ("右", "sR")], "cap" => &[("帽蓋", "cap")], _ => &[] }; return l.iter().map(|&(n, k)| Num { n, k: k.into(), v: d.s(k), s: Scope::Beam, u: "" }).collect() }
    if !l.f.yes() { return vec![] } if l.f.at(0).str() == "main" { return if c.is_some() { vec![Num { n: "主筋", k: "main".into(), v: l.v.clone(), s: Scope::Col, u: "" }] } else { vec![] } } if !call("partFix", &[w.kind.as_str().into(), l.f.0.clone()]).yes() { return vec![] } vec![Num { n: "標準", k: l.k.clone(), v: l.v.clone(), s: Scope::Std, u: if l.f.at(3).str() == "bar" { "" } else if l.f.at(5).str().contains("N-m") { "N-m" } else { "公分" } }]
}
fn data(e: &web_sys::Element, k: &str) -> String { e.get_attribute(k).unwrap_or_default() }
fn draw(w: &Win) {
    let hot = doc().active_element(); let was = hot.as_ref().is_some_and(|h| w.bx.0.contains(Some(h)) || doc().body().is_some_and(|b| *h == *b)); let hk = hot.as_ref().and_then(|h| h.closest("[data-l],[data-ed],[data-add],#wPick").ok().flatten()); let (l, c, ls, cfg) = (list(w), cur(w), lines(w, None), setting(w)); let p = spec(&w.kind);
    let names = if w.beam() { vec!["主筋".to_string(), "搭接與長度".into(), "箍筋".into()] } else { p.g("ph").strs() }; let un = if w.beam() { "支梁" } else if p.s("by") == "col" { "根柱" } else { "個位置" }; let id = w.s.s("id");
    let pick = el("select").c("input").a("id", "wPick").k([(true, "已檢查"), (false, "還沒檢查")].into_iter().filter_map(|(y, t)| { let l: Vec<El> = l.iter().filter(|i| i.done == y).map(|i| txt("option", &i.t).a("value", &i.id).flag("selected", i.id == id)).collect(); (!l.is_empty()).then(|| el("optgroup").a("label", t).k(l)) }).collect::<Vec<_>>()); if !w.s.g("id").none() { set_val(&pick.0, &id) } let (w2, e) = (w.clone(), pick.0.clone()); let pick = pick.on("change", move || { w2.s.set("id", val(&e)); w2.edit("") });
    let ed = w.s.s("ed"); let panes: Vec<El> = ls.iter().enumerate().map(|(i, a)| { let w3 = w.clone(); let add = if ed == format!("+{i}") { extra(w, i, None) } else { btn("tool wadd", move || { w3.edit(&format!("+{i}")); focus(&w3) }).a("data-add", &i.to_string()).k((ic("plus"), "加一行")) };
        el("section").c("wp").a("data-p", &i.to_string()).k((txt("h3", &format!("第 {} 張　{}", i + 1, names[i])).c("wph"), el("div").c("wpc").k((a.iter().flat_map(|l| line(w, l, i, &cfg)).collect::<Vec<_>>(), full(a, i, false), add)), el("div").c("wpc wpa").k((txt("small", "自動帶入，不用改"), a.iter().filter(|l| !l.off && !l.a.is_empty()).map(|l| txt("div", &l.a)).collect::<Vec<_>>(), full(a, i, true))))) }).collect();
    w.bx.fill((sub("下面就是 Word 右側會印的字。點「設計」的任一行來改；實際值會自動帶入，不用在這裡改。"), if !l.is_empty() { el("label").c("fl").k((format!("看哪一{un}"), &pick)) } else { notice("notice warn", &format!("這一層還沒有{un}可以看，先照原本的標準顯示。")) }, c.as_ref().is_some_and(|c| !c.done).then(|| sub(&format!("這{un}還沒檢查，實際值先用設計值示意。"))), el("div").c("grid wps").css("gap:14px").k(panes)));
    // 重畫後把焦點放回剛才那一行，鍵盤和 Esc 才能用
    if was { let ln = hk.as_ref().map(|h| { let l = data(h, "data-l"); if l.is_empty() { data(h, "data-ed") } else { l } }).unwrap_or_default(); let to: Option<HtmlElement> = if hk.as_ref().is_some_and(|h| h.id() == "wPick") { Some(pick.0.clone()) } else { let all = w.bx.0.query_selector_all(".wl").ok(); let hit = all.filter(|_| !ln.is_empty()).and_then(|l| (0..l.length()).filter_map(|i| l.item(i)).map(|n| n.unchecked_into::<HtmlElement>()).find(|b| data(b, "data-l") == ln)); hit.or_else(|| w.bx.0.closest(".dialog").ok().flatten().and_then(|d| d.query_selector(".dlg-head button").ok().flatten()).map(|e| e.unchecked_into())) }; if let Some(n) = to { quiet(&n) } }
}
fn quiet(n: &HtmlElement) { J(n.clone().into()).m("focus", &[o! { preventScroll: true }.0]); }
/// 字太多放不下：Word 會自動縮小，先講清楚
fn full(a: &[Line], p: usize, real: bool) -> Option<El> { let l: Vec<&str> = a.iter().filter(|l| !l.off).map(|l| if real { l.a.as_str() } else { l.d.as_str() }).filter(|t| !t.is_empty()).collect(); let z = call("wordFit", &[arr(l), global("WCAP").at(p as u32).at(real.into()).0]).num(); let z2 = J((z / 2.0).into()).str(); (z < 20.0).then(|| sub(&if z < 16.0 { format!("這一格字太多，Word 會縮到 {z2} 級字，不好讀，建議刪短。") } else { format!("這一格字比較多，Word 會自動把字縮小一點（{z2} 級）。") }).c("sub wfull")) }
fn line(w: &Win, l: &Line, p: usize, cfg: &J) -> Vec<El> {
    let me = format!("{}/{p}", l.k); let on = w.s.s("ed") == me; let tag = if l.off { "不印" } else if l.x.yes() { "另外加的" } else if cfg.g("t").g(&l.k).yes() { "寫法改過" } else { "" }; let w2 = w.clone(); let b = btn(if l.off { "wl off" } else { "wl" }, move || { w2.edit(if on { "" } else { &me }); if !on { focus(&w2) } }).a("data-l", &l.k).a("aria-expanded", if on { "true" } else { "false" }).k((txt("span", &l.d), (!tag.is_empty()).then(|| txt("small", tag)), ic("pencil"))); let mut o = vec![b]; if on { o.push(if l.x.yes() { extra(w, p, Some(l)) } else { edit(w, l) }) } o
}
fn focus(w: &Win) { let Some(e) = w.bx.0.query_selector(".wed").ok().flatten() else { return }; let hover = web_sys::window().unwrap(); let hover = J(hover.into()).m("matchMedia", &["(hover:hover)".into()]).g("matches").yes(); if hover { if let Some(i) = e.query_selector("input,select,textarea").ok().flatten() { quiet(i.unchecked_ref()) } } J(e.into()).m("scrollIntoView", &[o! { block: "nearest", behavior: "smooth" }.0]); }
/// 照原本數字的寫法：只打數字也可以
fn tidy(k: &str, v: &str, v0: &str) -> String {
    let v: String = v.chars().map(|c| match c { '＃' => '#', '＠' => '@', '０'..='９' => char::from_u32(c as u32 - 65248).unwrap(), c => c }).collect(); let mut v = js_trim(&v); if k != "cap" { v = v.chars().filter(|c| js_trim(&c.to_string()) != "").collect() } let digits = !v.is_empty() && v.chars().all(|c| c.is_ascii_digit()); let num = !v.is_empty() && v.chars().all(|c| c.is_ascii_digit() || c == '.'); let head = v0.split('@').next().unwrap_or("");
    if k.ends_with("Bar") && digits { format!("#{v}") } else if matches!(k, "sL" | "sM" | "sR") && num { format!("{}@{v}", if head.is_empty() { "#4" } else { head }) } else if matches!(k, "co" | "ti" | "tp" | "bt") && num { format!("{head}@{v}") } else { v }
}
fn js_num(v: &str) -> f64 { rules::num(v) }
/// {號數} 這種會自動換成數字的字
fn tokens(t: &str) -> Vec<String> { let mut o = vec![]; let mut at = None; for (i, c) in t.char_indices() { match c { '{' => at = Some(i), '}' => if let Some(a) = at.take() { o.push(t[a..=i].to_string()) }, _ => {} } } o }
struct Form { w: Win, l: Line, c: Option<Pick>, n: Vec<Num>, vals: Vec<HtmlElement>, sib: Vec<J>, scope: Option<HtmlElement>, same: Option<HtmlElement>, tx: HtmlElement, off: Option<HtmlElement>, pv: El, wn: El, sv: HtmlElement, sure: RefCell<Option<String>>, one: String, std: bool }
fn on(e: &Option<HtmlElement>) -> bool { e.as_ref().is_some_and(|e| J(e.clone().into()).g("checked").yes()) }
impl Form {
    fn now(&self, i: usize) -> String { tidy(&self.n[i].k, &val(&self.vals[i]), &self.n[i].v) }
    fn changed(&self) -> Vec<usize> { (0..self.n.len()).filter(|&i| self.now(i) != self.n[i].v).collect() }
    fn design(&self) -> J { let d = if self.w.beam() { self.c.as_ref().unwrap().beam.g("d").copy() } else { obj() }; for (i, n) in self.n.iter().enumerate() { let v = self.now(i); if self.w.beam() && n.s == Scope::Std { let x = js_num(&v); if x.is_nan() || x == 0.0 { d.set(&self.l.std, v) } else { d.set(&self.l.std, x) } } else { d.set(&n.k, v) } } d }
    fn words(&self) -> J { if self.n.is_empty() { return self.l.m.clone() } lines(&self.w, Some(&self.design())).into_iter().flatten().find(|x| x.k == self.l.k).map_or(self.l.m.clone(), |x| x.m) }
    fn label(&self, t: &str) { J(self.sv.clone().into()).g("lastChild").set("textContent", t) }
    fn paint(&self) {
        let t = trimmed(&self.tx); let t = if t.is_empty() { self.l.t0.clone() } else { t }; let off = on(&self.off); self.pv.fill((txt("small", if off { "這一行不會印" } else { "會印成" }), if off { String::new() } else { filled(&t, &self.words()) })); mark(&self.pv.0, "off", off); *self.sure.borrow_mut() = None; self.wn.fill(()); self.label("儲存");
        let keys = self.l.m.keys(); let lost: Vec<String> = tokens(&self.l.t0).into_iter().filter(|m| !t.contains(m)).collect(); let odd: Vec<String> = tokens(&t).into_iter().filter(|m| !keys.contains(&m[1..m.len() - 1].to_string())).collect(); J(self.sv.clone().into()).set("disabled", !odd.is_empty()); if !odd.is_empty() { self.wn.fill(notice("notice bad", &format!("{} 不能用在這一行，請刪掉。", odd[0]))) } else if !lost.is_empty() && !off { self.wn.fill(notice("notice warn", &format!("少了 {}，Word 就不會印出這個數字。", lost.join("、")))) }
    }
    /// 改標準或設計後，已檢查的會不會變成不符：先講清楚再存
    fn hurt(&self) -> Vec<String> {
        if self.changed().is_empty() { return vec![] } let std = self.n[0].s == Scope::Std; if self.w.beam() {
            let me = self.c.as_ref().unwrap(); let l: Vec<J> = if std { global("beams").list() } else { std::iter::once(me.beam.clone()).chain(if on(&self.same) { self.sib.clone() } else { vec![] }).collect() }; let v = obj(); for (i, n) in self.n.iter().enumerate() { if n.s == Scope::Std { v.set(&self.l.std, js_num(&self.now(i))) } else { v.set(&n.k, self.now(i)) } }
            return l.into_iter().filter(has_record).filter(|b| { let (d, a) = (b.g("d"), b.g("a")); let d2 = d.copy(); js_sys::Object::assign(d2.0.unchecked_ref(), v.0.unchecked_ref()); beamrule::live(&d2, &a).len() > beamrule::live(&d, &a).len() }).map(|b| format!("{}（{}）", b.g("d").s("beam"), b.g("d").s("id"))).collect() }
        let (k, m) = (&self.l.k, self.l.f.at(3).str()); let now = self.now(0); let col = self.n[0].s == Scope::Col; let mine = self.c.as_ref().map(|c| c.name.clone()).unwrap_or_default(); global("XD").g("parts").g(&self.w.f).g("list").list().into_iter().filter(|r| r.s("kind") == self.w.kind && (!col || r.s("name") == mine) && r.g("a").g(k).yes() && r.g("d").g(k).yes()).filter(|r| rules::meet(&m, &r.g("d").s(k), &r.g("a").s(k)) && !rules::meet(&m, &now, &r.g("a").s(k))).map(|r| r.s("name")).collect()
    }
    fn save(self: &Rc<Self>) {
        let c = self.changed(); if let Some(&i) = c.iter().find(|&&i| self.now(i).is_empty() && !self.n[i].k.starts_with("web")) { flash(&self.vals[i]); return toast(&format!("請填{}", self.n[i].n), 1) } let h = self.hurt(); let key = format!("{h:?}{:?}", c.iter().map(|&i| self.now(i)).collect::<Vec<_>>());
        if !h.is_empty() && self.sure.borrow().as_ref() != Some(&key) { *self.sure.borrow_mut() = Some(key); let un = if self.w.beam() { "支梁".into() } else { spec(&self.w.kind).s("u") }; self.wn.fill(el("div").c("notice warn").k((ic("tri"), el("div").k((txt("b", &format!("改了以後，已檢查的 {} {un}會變成不符", h.len())), txt("div", &format!("{}{}。實際值不會自動改，要到「填表」核對現場後再改。", h[..h.len().min(6)].join("、"), if h.len() > 6 { "…等" } else { "" })).c("sub")))))); return self.label("知道了，還是要改") }
        let me = self.clone(); named(move || spawn_local(async move { let (m, w) = (me.clone(), me.w.clone()); let r = busy(&me.sv.clone().into(), "儲存中…", async move { m.send().await }).await; match r { Ok(n) => { w.s.set("ed", ""); if n.yes() { w.s.set("ch", true) } if w.live() { draw(&w) } toast(if n.yes() { "已儲存，之後產生的 Word 都會用新的內容" } else { "沒有改到東西" }, 0) } Err(e) => toast(&format!("沒有存到：{}", msg(e)), 1) } }))
    }
    async fn send(&self) -> Result<JsValue, JsValue> {
        let (w, l, c) = (&self.w, &self.l, self.changed()); let mut out: Vec<J> = vec![]; let t = trimmed(&self.tx); let t1 = if t == l.t0 { String::new() } else { t }; if (if l.t == l.t0 { "" } else { &l.t }) != t1 { out.push(o! { k: l.k.as_str(), t: "寫法", v: t1 }) } if self.off.is_some() && on(&self.off) != l.off { out.push(o! { k: l.k.as_str(), t: "不印", v: if on(&self.off) { "1" } else { "" } }) }
        let sc = self.scope.as_ref().map(val).unwrap_or_default(); let first = c.first().map(|&i| self.n[i].s); let num = |v: String, f: &str| o! { k: l.k.as_str(), t: "數字", v: v, floor: f }; if let Some(s) = first { if s != Scope::Beam { let n = num(self.now(0), if s == Scope::Col || !sc.is_empty() { &w.f } else { "" }); n.set("tg", if s == Scope::Col { self.c.as_ref().unwrap().name.as_str() } else { "" }); out.push(n) } }
        let one = !self.one.is_empty(); if self.std { if sc.is_empty() && one { out.push(num(String::new(), &w.f)) } if c.is_empty() && !sc.is_empty() && !one { out.push(num(self.now(0), &w.f)) } if sc.is_empty() && one && c.is_empty() { out.push(num(self.now(0), "")) } }
        if first == Some(Scope::Beam) { let id = |b: &J| b.g("d").g("id").0; let mut ids = vec![id(&self.c.as_ref().unwrap().beam)]; if on(&self.same) { ids.extend(self.sib.iter().map(id)) } let v = obj(); for &i in &c { v.set(&self.n[i].k, self.now(i)) } for b in api(&["apiBeamSet".into(), w.f.as_str().into(), arr(ids), v.0, global("who").0]).await?.list() { attempt("put", &[b.0])?; } }
        if !out.is_empty() { let num = out.iter().any(|x| x.s("t") == "數字"); send(w, out.iter().map(|x| x.0.clone()).collect(), num).await? } Ok((!c.is_empty() || !out.is_empty()).into())
    }
}
/// 存設定，並更新畫面用的資料；標準數字會影響每一筆，要重新讀
async fn send(w: &Win, l: Vec<JsValue>, num: bool) -> Result<(), JsValue> {
    let r = api(&["apiWordSave".into(), w.kind.as_str().into(), arr(l), global("who").0]).await?; global("XD").set("word", r.0.clone()); attempt("usePartStd", &[r.0, pf().into()])?; if !num { return Ok(()) } if w.beam() { let b = api(&["apiLoad".into(), w.f.as_str().into()]).await?; if gs("F") == w.f { let l = b.list().into_iter().map(|b| attempt("norm", &[b.0]).map(|b| b.0)).collect::<Result<Vec<_>, _>>()?; set("beams", arr(l)) } return Ok(()) }
    attempt("xneed", &[w.f.as_str().into(), true.into()])?.wait().await?; if global("XE").g(&w.f).yes() { return Err(js_sys::Error::new("已儲存，但重新讀取失敗，請重新整理").into()) } Ok(())
}
fn edit(w: &Win, l: &Line) -> El {
    let c = cur(w); let n = numbers(w, l, c.as_ref()); let head = matches!(l.k.as_str(), "h" | "h1" | "h2" | "h3"); let first = n.first().map(|n| n.s); let std = first == Some(Scope::Std); let bar = l.f.at(3).str() == "bar"; let sib: Vec<J> = match (&c, first) { (Some(c), Some(Scope::Beam)) => { let me = block(); global("beams").list().into_iter().filter(|b| { let d = b.g("d"); d.s("block") == me && d.s("beam") == c.name && d.s("id") != c.id }).collect() } _ => vec![] };
    let key = |b: &J| n.iter().map(|n| b.g("d").s(&n.k)).collect::<Vec<_>>(); let same = !sib.is_empty() && sib.iter().all(|b| key(b) == key(&c.as_ref().unwrap().beam)); let one = if std { standard(&arr(rows().list().into_iter().filter(|r| r.g("floor").yes()).map(|r| r.0)), &w.kind, &l.k, &w.f, JsValue::UNDEFINED) } else { String::new() };
    let vals: Vec<El> = n.iter().map(|n| if n.k == "cap" { let s = el("select").c("input").a("data-n", "cap").k(["帽蓋90°置樓板側", "帽蓋交錯配置"].map(|t| txt("option", t).a("value", t)).into_iter().collect::<Vec<_>>()); set_val(&s.0, &n.v); s } else { el("input").c("input num").a("data-n", &n.k).a("value", &n.v).a("autocomplete", "off").a("maxlength", "20").a("inputmode", if n.s == Scope::Std && !bar || matches!(n.k.as_str(), "lapT" | "lapB" | "ldh" | "lapHoop") { "decimal" } else { "text" }) }).collect();
    let scope = std.then(|| { let s = el("select").c("input").a("id", "wScope").k((txt("option", "全部樓層").a("value", ""), txt("option", &format!("只有 {}", rules::flr(&w.f, &w.kind))).a("value", &w.f))); if !one.is_empty() { set_val(&s.0, &w.f) } s }); let check = |id: &str, v: bool| { let i = el("input").a("type", "checkbox").a("id", id).flag("checked", v); i }; let sb = (!sib.is_empty()).then(|| check("wSame", same)); let off = (!head).then(|| check("wOff", l.off));
    let tx = el("input").c("input").a("id", "wText").a("value", &l.t).a("maxlength", "80").a("autocomplete", "off"); let (pv, wn, sv) = (el("p").c("wpv").a("id", "wPv"), el("div").c("grid").css("gap:8px"), btn("btn btn-primary", || {}).a("id", "wSave").t("儲存")); let node = |e: &Option<El>| e.as_ref().map(|e| e.0.clone());
    let me = Rc::new(Form { w: w.clone(), l: l.clone(), c: c.clone(), vals: vals.iter().map(|e| e.0.clone()).collect(), sib: sib.clone(), scope: node(&scope), same: node(&sb), tx: tx.0.clone(), off: node(&off), pv: pv.clone(), wn: wn.clone(), sv: sv.0.clone(), sure: RefCell::new(None), one, std, n: n.clone() }); let paint = || { let m = me.clone(); move || m.paint() };
    let nums: Vec<El> = n.iter().zip(vals).map(|(n, i)| el("label").c("fl").k((format!("{}{}", n.n, if n.u.is_empty() { String::new() } else { format!("（{}）", n.u) }), i.on("input", paint()).on("change", paint())))).collect(); let tx = tx.on("input", paint()); let off = off.map(|o| o.on("change", paint())); let m = me.clone(); let sv = sv.on("click", move || m.save());
    let back = (l.t != l.t0 || l.off || std && !standard(&rows().0, &w.kind, &l.k, &w.f, JsValue::UNDEFINED).is_empty()).then(|| { let b = btn("tool", || {}).a("id", "wBack").t("恢復原本"); let (e, w, k) = (js(&b), w.clone(), l.k.clone()); b.on("click", move || { let (e, w, k) = (e.clone(), w.clone(), k.clone()); named(move || spawn_local(async move {
        let mut out = vec![o! { k: k.as_str(), t: "寫法", v: "" }.0]; if !head { out.push(o! { k: k.as_str(), t: "不印", v: "" }.0) } if std { out.push(o! { k: k.as_str(), t: "數字", v: "", floor: "" }.0); out.push(o! { k: k.as_str(), t: "數字", v: "", floor: w.f.as_str() }.0) } let w2 = w.clone(); let r = busy(&e, "恢復中…", async move { send(&w2, out, std).await.map(|_| JsValue::UNDEFINED) }).await; done(&w, r, "已恢復原本的內容", "沒有成功")
    })) }) });
    let ks = l.m.keys(); let chips: Vec<El> = ks.iter().map(|k| { let (m, k) = (me.clone(), format!("{{{k}}}")); let t = k.clone(); btn("wtk", move || { let e = J(m.tx.clone().into()); let v: Vec<u16> = val(&m.tx).encode_utf16().collect(); let a = e.g("selectionStart"); let a = if a.none() { v.len() } else { a.num() as usize }; let b = e.g("selectionEnd"); let b = if b.none() { a } else { b.num() as usize }; let mut o = v[..a].to_vec(); o.extend(k.encode_utf16()); o.extend(&v[b..]); set_val(&m.tx, &String::from_utf16_lossy(&o)); m.paint(); let _ = m.tx.focus(); }).a("title", "插入").k(t) }).collect();
    let all = w.who(); let note = match first { Some(Scope::Std) => format!("這是{all}共用的標準，填表的合格判斷和自檢白板會一起換。"), Some(Scope::Col) => format!("只改 {}，填表和自檢白板會一起換。", c.as_ref().unwrap().name), Some(Scope::Beam) => { let c = c.as_ref().unwrap(); format!("只改 {}（{}），填表的設計值和自檢白板會一起換。", c.name, c.id) } None => String::new() };
    let field = if !n.is_empty() { Some(el("fieldset").c("wfs").k((txt("legend", "數字"), el("div").c(&if n.len() > 1 { format!("wn{}", n.len()) } else { String::new() }).k(nums), scope.map(|s| el("label").c("fl").css("margin-top:8px").k(("套用到", s))), sub(&note).css("margin-top:6px"), sb.map(|s| el("label").c("cbx").k((s, format!("同編號的另外 {} 支也一起改（{}）", sib.len(), sib.iter().map(|b| b.g("d").s("id").split('-').next_back().unwrap_or("").to_string()).collect::<Vec<_>>().join("、")))))))) } else { (!w.beam() && l.f.yes() && l.f.at(3).str() != "ok").then(|| sub("這一項的數字每一筆不同，請在「填表」改。")) };
    let more = el("details").c("wmore").flag("open", n.is_empty() || l.t != l.t0 || l.off).k((txt("summary", if head { "文字" } else if off.is_some() { "改寫法，或這一行不要印" } else { "改寫法" }), tx, (!chips.is_empty()).then(|| el("p").c("sub").css("margin-top:6px").k(("大括號會自動換成數字，請留著：", chips))), sub(&format!("寫法是{all}共用，只影響 Word。")).css("margin-top:4px"), off.map(|o| el("label").c("cbx").k((o, "Word 不印這一行（設計和實際都不印）")))));
    let w2 = w.clone(); let bx = el("div").c("wed grid").css("gap:12px").a("data-ed", &l.k).k((txt("b", &l.n), pv, field, more, wn, el("div").c("row").css("gap:8px;flex-wrap:wrap").k((sv, btn("btn btn-soft", move || w2.edit("")).t("取消"), back)))); me.paint(); bx
}
fn done(w: &Win, r: Result<J, JsValue>, ok: &str, bad: &str) { match r { Ok(_) => { w.s.set("ed", ""); w.s.set("ch", true); if w.live() { draw(w) } toast(ok, 0) } Err(e) => toast(&format!("{bad}：{}", msg(e)), 1) } }
/// 另外加的行
fn extra(w: &Win, p: usize, l: Option<&Line>) -> El {
    let x = l.map(|l| l.x.clone()); let i = |id: &str, v: String, h: &str| el("input").c("input").a("id", id).a("maxlength", "80").a("value", &v).a("placeholder", h).a("autocomplete", "off"); let get = |k: &str| x.as_ref().map(|x| x.s(k)).unwrap_or_default(); let (d, a) = (i("wXd", get("d"), "例：墊塊間距≦90公分"), i("wXa", get("a"), "例：墊塊間距90公分")); let id = x.as_ref().map(|x| x.s("k"));
    let push = { let w = w.clone(); move |b: JsValue, v: String, r: String, t: &'static str| { let (w, id) = (w.clone(), id.clone()); named(move || spawn_local(async move { let k = id.unwrap_or_else(|| format!("x{}", J(js_sys::Date::now().into()).str())); let row = o! { k: k, t: "加行", v: v, a: r, tg: p.to_string() }.0; let w2 = w.clone(); let r = busy(&b, "儲存中…", async move { send(&w2, vec![row], false).await.map(|_| JsValue::UNDEFINED) }).await; done(&w, r, t, "沒有存到") })) } };
    let (sv, had) = (btn("btn btn-primary", || {}).a("id", "wXs").t("儲存"), x.is_some()); let (me, d2, a2, p2) = (js(&sv), d.0.clone(), a.0.clone(), push.clone()); let sv = sv.on("click", move || { let v = trimmed(&d2); if v.is_empty() { flash(&d2); return toast("請填設計要印的字", 1) } p2(me.clone(), v, trimmed(&a2), if had { "已儲存" } else { "已加一行" }) });
    let del = had.then(|| { let b = btn("tool", || {}).a("id", "wXx").k((ic("trash"), "刪掉這一行")); let me = js(&b); b.on("click", move || push(me.clone(), String::new(), String::new(), "已刪掉這一行")) }); let w2 = w.clone();
    el("div").c("wed grid").css("gap:12px").a("data-ed", "+").k((txt("b", if had { "另外加的" } else { "加一行" }), el("label").c("fl").k(("設計要印的字", d)), el("label").c("fl").k(("實際要印的字（可以空白）", a)), sub(&format!("{}的第 {} 張照片旁邊都會印。這一行沒有量測值可以自動帶入，實際要印什麼請自己寫。", w.who(), p + 1)), el("div").c("row").css("gap:8px;flex-wrap:wrap").k((sv, btn("btn btn-soft", move || w2.edit("")).t("取消"), del))))
}
