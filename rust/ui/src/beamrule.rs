//! 梁的檢查規則：和後台 check() 一致
use crate::{host::*, rules::{num, r1, show, tight}};
use wasm_bindgen::JsValue;

/// 沒通過的一項。bad 是和設計不符（dv 設計、av 實際），不然就是缺漏
pub struct Fail { pub bad: bool, pub label: String, pub dv: String, pub av: String }
impl Fail { pub fn text(&self) -> String { if self.bad && !(self.dv.is_empty() && self.av.is_empty()) { format!("{}：設計 {}、實際 {}", self.label, self.dv, self.av) } else { self.label.clone() } } }
fn n(v: &J) -> f64 { v.0.unchecked_into_f64() }
fn none(v: &str) -> bool { let v = crate::dom::js_trim(v); v.is_empty() || v == "無" || num(&v) == 0.0 }
pub fn sum(v: &str) -> f64 { v.split('+').map(num).sum() }
/// 箍筋寫法：2#4@10 是兩支 #4、間距 10
pub struct Hoop { legs: f64, bar: String, gap: f64 }
pub fn hoop(v: &str) -> Option<Hoop> {
    let v = tight(v); let (a, r) = v.split_once('#')?; let (b, g) = r.split_once('@')?; let dig = |s: &str| s.bytes().all(|c| c.is_ascii_digit());
    if !dig(a) || b.is_empty() || !dig(b) || g.is_empty() || !g.bytes().all(|c| c.is_ascii_digit() || c == b'.') { return None }
    Some(Hoop { legs: num(if a.is_empty() { "1" } else { a }), bar: b.into(), gap: num(g) })
}
pub fn check(d: &J, a: &J) -> Vec<Fail> {
    let out = std::cell::RefCell::new(vec![]);
    let miss = |t: &str| out.borrow_mut().push(Fail { bad: false, label: t.into(), dv: String::new(), av: String::new() });
    let bad = |t: &str, dv: String, av: String| out.borrow_mut().push(Fail { bad: true, label: t.into(), dv, av });
    let num_ = |k: &str, label: &str, dv: J, mode: f64| {
        if dv.0.is_null() || dv.0.is_undefined() || dv.0.as_string().is_some_and(|s| s.is_empty()) { return }
        let av = a.g(k); let s = av.str(); if matches!(k, "lapT" | "lapB") && av.yes() && none(&s) { return } if !av.yes() || s == "？" { return miss(label) }
        let v = n(&av); if v.is_nan() { bad(&format!("{label}（不是數字）"), dv.str(), s) } else if mode * (v - n(&dv)) < 0.0 { bad(label, dv.str(), s) }
    };
    let bar = |k: &str, label: &str| { if !d.g(k).yes() { return } if !a.g(k).yes() { return miss(label) } let (x, y) = (d.s(k), a.s(k)); if y.replacen('#', "", 1) != x.replacen('#', "", 1) { bad(label, x, y) } };
    let cnt = |k: &str, label: &str| { if !d.g(k).yes() { return } if !a.g(k).yes() { return miss(label) } let (x, y) = (d.s(k), a.s(k)); let s = sum(&y); if s.is_nan() || s < sum(&x) { bad(label, x, y) } };
    let gap = |k: &str, label: &str| { if !d.g(k).yes() { return } if !a.g(k).yes() { return miss(label) } let (x, y) = (d.s(k), a.s(k)); if match (hoop(&x), hoop(&y)) { (_, None) => true, (Some(x), Some(y)) => y.gap > x.gap || y.legs != x.legs || y.bar != x.bar, _ => false } { bad(label, x, y) } };
    if !a.g("date").yes() { miss("檢查日期") } if !a.g("inspector").yes() { miss("檢查人") }
    if d.g("dup").yes() && !(d.g("x").yes() && d.g("y").yes()) && !a.g("place").yes() { miss(&format!("位置說明（同樓層有多支 {}）", d.s("beam"))) }
    bar("topBar", "上層號數"); cnt("tL", "上層左支數"); cnt("tM", "上層中支數"); cnt("tR", "上層右支數");
    bar("botBar", "下層號數"); cnt("bL", "下層左支數"); cnt("bM", "下層中支數"); cnt("bR", "下層右支數");
    bar("webBar", "腹筋號數"); cnt("webN", "腹筋支數");
    for (k, t) in [("tcL", "上層斷筋左"), ("tcR", "上層斷筋右"), ("bcL", "下層斷筋左"), ("bcR", "下層斷筋右"), ("lapT", "搭接頂層"), ("lapB", "搭接下層")] { num_(k, t, d.g(k), 1.0) }
    if !a.g("ldhNA").yes() && !(a.g("ldh").yes() && none(&a.s("ldh"))) { num_("ldh", "主筋入柱Ldh", d.g("ldh"), 1.0) }
    num_("hook90", "90°彎鉤", d.g("hook"), 1.0); num_("hook135", "135°彎鉤", d.g("hook"), 1.0); num_("cover", "保護層", d.g("cover"), 1.0);
    gap("sL", "箍筋間距左"); gap("sM", "箍筋間距中"); gap("sR", "箍筋間距右"); num_("first", "第一箍距柱", d.g("first"), -1.0); if d.g("askLapHoop").yes() { num_("lapHoop", "搭接處箍筋間距", d.g("lapHoop"), -1.0) }
    if d.g("cap").yes() { if !a.g("cap").yes() { miss("帽蓋") } else if a.s("cap") != d.s("cap") { bad("帽蓋", d.s("cap"), a.s("cap")) } } else { miss("帽蓋設計值（請先補進梁資料）") }
    let hit = |f: &dyn Fn(&str) -> bool| out.borrow().iter().any(|o| o.bad && f(&o.label)); let ng = a.s("ng");
    if ng.contains("主筋") && !hit(&|t| ["上層", "下層", "腹筋"].iter().any(|p| t.strip_prefix(p).is_some_and(|r| ["號數", "支數"].iter().any(|q| r.starts_with(q) || r.chars().next().is_some_and(|c| r[c.len_utf8()..].starts_with(q)))))) { bad("主筋：現場和設計不同", String::new(), String::new()) }
    if ng.contains("箍筋") && !hit(&|t| t.starts_with("箍筋間距")) { bad("箍筋：現場和設計不同", String::new(), String::new()) }
    if hit(&|_| true) && !a.g("note").yes() { miss("缺失說明") }
    let ph = a.g("photos"); for (i, p) in ["照片1主筋", "照片2搭接", "照片3箍筋"].iter().enumerate() { if !ph.at(i as u32).yes() { miss(p) } }
    out.into_inner()
}
fn key_of(t: &str) -> String { call("keyOf", &[t.into()]).str() }
/// 一項不符差在哪裡
fn diff(k: &str, f: &Fail) -> String {
    let (dv, av) = (f.dv.as_str(), f.av.as_str()); let c: Vec<char> = k.chars().collect();
    if f.label.contains("不是數字") { return "請填數字".into() } if k.ends_with("Bar") { return "號數和設計不同".into() }
    if k == "webN" || c.len() == 2 && "tb".contains(c[0]) && "LMR".contains(c[1]) { let s = sum(av); return if s.is_nan() { format!("請填支數，例 {dv}") } else { format!("少 {} 支", show(sum(dv) - s)) } }
    if c.len() == 2 && c[0] == 's' && "LMR".contains(c[1]) { return match (hoop(dv), hoop(av)) { (Some(x), Some(y)) => if y.bar != x.bar || y.legs != x.legs { "號數或支數不同".into() } else { format!("間距多 {} 公分", show(r1(y.gap - x.gap))) }, _ => format!("寫法例 {dv}") } }
    match k { "cap" => "和設計不同".into(), "first" | "lapHoop" => format!("超過 {} 公分", show(r1(num(av) - num(dv)))), _ => format!("差 {} 公分", show(r1(num(dv) - num(av)))) }
}
/// 目前填的內容有哪些不符：k 欄位、n 名稱、s 標準、a 實際、m 差多少
#[derive(Clone)] pub struct Off { pub k: String, pub n: String, pub s: Option<String>, pub a: String, pub m: String }
impl Off {
    pub fn say(&self) -> String { match &self.s { None => format!("{}：{}", self.n, self.m), Some(s) => format!("{}不符：標準 {s}，實際 {}，{}", self.n, self.a, self.m) } }
    pub fn of(j: &J) -> Off { Off { k: j.s("k"), n: j.s("n"), s: j.g("s").0.as_string(), a: j.s("a"), m: j.s("m") } }
    pub fn js(&self) -> JsValue { let o = obj(); o.set("k", self.k.as_str()); o.set("n", self.n.as_str()); if let Some(s) = &self.s { o.set("s", s.as_str()); o.set("a", self.a.as_str()); } o.set("m", self.m.as_str()); o.0 }
}
pub fn live(d: &J, a: &J) -> Vec<Off> {
    let o = J(js_sys::Object::assign(&js_sys::Object::new(), a.0.unchecked_ref_obj()).into()); o.set("photos", arr([1, 1, 1]));
    for k in ["sL", "sM", "sR"] { let v = o.s(k); if !v.is_empty() && v.bytes().all(|c| c.is_ascii_digit() || c == b'.') && d.g(k).yes() { o.set(k, format!("{}@{v}", d.s(k).split('@').next().unwrap_or(""))) } }
    check(d, &o).into_iter().filter(|f| f.bad).map(|f| {
        if f.dv.is_empty() && f.av.is_empty() { return Off { k: key_of(&f.label), n: f.label.split('：').next().unwrap_or("").into(), s: None, a: String::new(), m: "現場和設計不同".into() } }
        let k = key_of(&f.text()); let sg = if k == "first" || k == "lapHoop" { "≦" } else if ["tc", "bc", "lap", "ldh", "hook", "cover"].iter().any(|p| k.starts_with(p)) { "≧" } else { "" };
        Off { n: f.label.replacen("（不是數字）", "", 1), s: Some(format!("{sg}{}", f.dv)), m: diff(&k, &f), a: f.av, k }
    }).collect()
}
trait AsObj { fn unchecked_ref_obj(&self) -> &js_sys::Object; }
impl AsObj for JsValue { fn unchecked_ref_obj(&self) -> &js_sys::Object { wasm_bindgen::JsCast::unchecked_ref(self) } }
