//! 梁：照片讀到的數字和設計、手機填的比對
use crate::{beam::by_id, host::*, o, rules::{num, r1, show}, shots::live_of};
use wasm_bindgen::JsValue;

/// 一個欄位：代號、名稱、設計值、怎麼比（1 至少、-1 至多、2 支數、0 相同）
#[derive(Clone)] pub struct Field { pub k: &'static str, pub label: &'static str, pub std: String, mode: i8 }
impl Field { pub fn name(&self) -> String { self.label.replacen(" ≧", "", 1).replacen(" ≦", "", 1) } pub fn hand(&self) -> bool { hand(self.k) } }
pub fn hand(k: &str) -> bool { matches!(k, "lapT" | "lapB" | "ldh") }
pub const HAND: [(&str, &str); 3] = [("lapT", "搭接頂層"), ("lapB", "搭接下層"), ("ldh", "Ldh")];
pub fn fields(d: &J) -> Vec<Field> {
    let cut = |k: &str, i: usize| d.s(k).split('@').nth(i).unwrap_or("").to_string(); let when = |on: &str, k: &str| if d.g(on).yes() { d.s(k) } else { String::new() }; let s = |k: &str| d.s(k);
    let l: [(&str, &str, String, i8); 26] = [("lapT", "搭接 頂層 ≧", s("lapT"), 1), ("lapB", "搭接 下層 ≧", s("lapB"), 1), ("ldh", "主筋入柱 Ldh ≧", s("ldh"), 1), ("topBar", "上層 號數", s("topBar"), 0), ("tL", "上層支數 左", s("tL"), 2), ("tM", "上層支數 中", s("tM"), 2), ("tR", "上層支數 右", s("tR"), 2), ("botBar", "下層 號數", s("botBar"), 0), ("bL", "下層支數 左", s("bL"), 2), ("bM", "下層支數 中", s("bM"), 2), ("bR", "下層支數 右", s("bR"), 2), ("tcL", "上層斷筋 左 ≧", s("tcL"), 1), ("tcR", "上層斷筋 右 ≧", s("tcR"), 1), ("bcL", "下層斷筋 左 ≧", s("bcL"), 1), ("bcR", "下層斷筋 右 ≧", s("bcR"), 1), ("hb", "箍筋 號數", cut("sL", 0), 0), ("gL", "箍筋間距 左 ≦", cut("sL", 1), -1), ("gM", "箍筋間距 中 ≦", cut("sM", 1), -1), ("gR", "箍筋間距 右 ≦", cut("sR", 1), -1), ("first", "第一箍距柱 ≦", s("first"), -1), ("lapHoop", "搭接處箍筋間距 ≦", when("askLapHoop", "lapHoop"), -1), ("hook90", "90° 彎鉤 ≧", s("hook"), 1), ("hook135", "135° 彎鉤 ≧", s("hook"), 1), ("cover", "保護層 ≧", s("cover"), 1), ("cap", "帽蓋", s("cap"), 0), ("webBar", "腹筋 號數", s("webBar"), 0)];
    let mut out: Vec<Field> = l.into_iter().map(|(k, label, std, mode)| Field { k, label, std, mode }).collect(); out.push(Field { k: "webN", label: "腹筋 支數", std: when("webBar", "webN"), mode: 2 }); out.retain(|f| !f.std.is_empty()); out
}
pub fn hands(d: &J) -> Vec<Field> { fields(d).into_iter().filter(Field::hand).collect() }
/// 紀錄轉成一欄一個數字
pub fn values(a: &J) -> J { let o = obj(); for k in a.keys() { let v = a.g(&k); o.set(&k, if v.0.as_string().as_deref() == Some("？") { "".into() } else { v.0 }) } let cut = |k: &str, i: usize| a.s(k).split('@').nth(i).unwrap_or("").to_string(); o.set("hb", cut("sL", 0)); o.set("gL", cut("sL", 1)); o.set("gM", cut("sM", 1)); o.set("gR", cut("sR", 1)); o }
fn sum(v: &str) -> f64 { v.split('+').fold(0.0, |a, b| a + num(b)) }
pub fn same(x: &str, y: &str) -> bool { let n = |v: &str| v.replace(|c: char| c == '#' || c.is_whitespace(), ""); let (x, y) = (n(x), n(y)); x == y || !x.is_empty() && !y.is_empty() && sum(&x) == sum(&y) }
pub fn nil(v: &str) -> bool { let v = v.trim(); v.is_empty() || v == "無" || num(v) == 0.0 }
fn meets(f: &Field, v: &str) -> bool { let v = v.trim(); if v.is_empty() { return false } if f.mode == 0 { return same(v, &f.std) } let (n, d) = if f.mode == 2 { (sum(v), sum(&f.std)) } else { (num(v), num(&f.std)) }; !n.is_nan() && match f.mode { -1 => n <= d, 2 => n == d, _ => n >= d && n <= d * 3.0 } }
/// 手寫的常讀錯首字（250→750），超過設計 1.5 倍就不直接用
pub fn sane(f: &Field, v: &str) -> bool { meets(f, v) && (!f.hand() || num(v) <= num(&f.std) * 1.5) }
pub fn std_of(d: &J, k: &'static str) -> Field { Field { k, label: "", std: d.s(k), mode: 1 } }

/// 手寫的搭接、Ldh 讀三次，合理的裡面取最多次的；開頭 2 常被看成 7 或 3，超過設計太多時改判為 2
pub fn vote(d: &J, act: &J, rec: Option<&J>) -> J {
    let (o, guess, alt, weak) = (act.copy(), obj(), obj(), obj());
    for (j, (k, _)) in HAND.into_iter().enumerate() {
        let l: Vec<String> = if j < 2 { act.g("_lap").list().iter().map(|p| p.at(j as u32).str()).collect() } else { act.g("_ldh").strs() }.into_iter().filter(|v| !v.is_empty()).collect(); if l.is_empty() || !d.g(k).yes() { continue } let f = std_of(d, k);
        let fix = |v: &str| { let b = v.as_bytes(); if j < 2 && b.len() == 3 && matches!(b[0], b'3' | b'7') && v.bytes().all(|c| c.is_ascii_digit()) && !sane(&f, v) { let w = format!("2{}", &v[1..]); if sane(&f, &w) { return w } } v.to_string() };
        let mut ord: Vec<(String, usize, Option<String>)> = vec![]; for v in &l { let w = fix(v); if !sane(&f, &w) { continue } let i = ord.iter().position(|x| x.0 == w).unwrap_or_else(|| { ord.push((w.clone(), 0, None)); ord.len() - 1 }); ord[i].1 += 1; if w != *v { ord[i].2 = Some(v.clone()) } }
        if ord.is_empty() { o.set(k, l[0].as_str()); continue } let r = rec.map(|r| r.s(k)); let hit = r.as_ref().and_then(|r| ord.iter().find(|x| same(&x.0, r))).unwrap_or_else(|| ord.iter().rev().max_by_key(|x| x.1).unwrap()); let other = ord.iter().find(|x| x.0 != hit.0); o.set(k, hit.0.as_str());
        if let Some(raw) = &hit.2 { if !l.contains(&hit.0) { guess.set(k, raw.as_str()) } } if let Some(y) = other { if !r.is_some_and(|r| same(&hit.0, &r)) { alt.set(k, y.0.as_str()); if hit.1 < 2 || y.1 >= hit.1 { weak.set(k, 1) } } }
    }
    o.set("_guess", guess.0); o.set("_alt", alt.0); o.set("_weak", weak.0); o
}
/// 和手機填的比對：相同幾項、不同哪幾項、沒讀到哪幾項
pub fn compare(d: &J, a: &J, act: &J, has: impl Fn(&str) -> bool) -> J {
    let v = values(a); let act = vote(d, act, Some(&v)); let (mut same_, mut diff, mut skip): (u32, Vec<JsValue>, Vec<String>) = (0, vec![], vec![]);
    for f in hands(d).into_iter().filter(|f| has(f.k)) { let p = act.s(f.k); let na = f.k == "ldh" && v.g("ldhNA").yes(); if p.is_empty() { if !(na || nil(&v.s(f.k))) { skip.push(f.name()) } continue } let m = if f.k == "ldh" && (na || nil(&v.s("ldh"))) { "無入柱".into() } else { v.s(f.k) }; if same(&m, &p) { same_ += 1 } else { diff.push((o! { k: f.k, n: f.name(), rec: if m.is_empty() { "沒填" } else { &m }, pic: p, hand: true }).0) } }
    o! { same: same_, diff: arr(diff), skip: arr(skip) }
}
pub fn done_photo(p: &str) -> bool { p.ends_with("|v2") }
fn group_beam(g: &J) -> J { by_id(&g.s("id")) }
/// 這一欄手機填過了嗎？舊版判讀漏掉搭接時會寫成「無」，那種不算填過，照片重讀後補上
pub fn filled(b: &J, k: &str, g: &J) -> bool { let a = b.g("a"); if !a.yes() || g.g("use").g(k).yes() { return false } let p = a.g("photos").at(2).str(); let old = !p.is_empty() && !done_photo(&p); let v = if a.has(k) { a.s(k) } else { values(&a).s(k) }; let v = v.trim(); if k == "ldh" && a.g("ldhNA").yes() { return !old } if v.is_empty() || v == "？" { return false } if hand(k) && nil(v) { !old } else { true } }
const KEYS: [&str; 16] = ["topBar", "tL", "tM", "tR", "botBar", "bL", "bM", "bR", "webBar", "webN", "sL", "sM", "sR", "lapT", "lapB", "ldh"];
pub fn has_record(b: &J) -> bool { let a = b.g("a"); a.yes() && KEYS.iter().any(|k| a.g(k).yes()) }
pub fn hand_had(g: &J) -> bool { let b = group_beam(g); b.yes() && has_record(&b) && hands(&b.g("d")).iter().any(|f| filled(&b, f.k, g)) }
pub fn result(g: &J) -> J { if g.g("r").yes() { return g.g("r") } let b = group_beam(g); if hand_had(g) && g.g("val").yes() { compare(&b.g("d"), &b.g("a"), &g.g("read").some().unwrap_or(g.g("val")), |k| filled(&b, k, g)) } else { o! { same: 0, diff: arr::<JsValue>([]), skip: arr::<JsValue>([]), none: "rec" } } }
/// 還有欄位要用照片或設計值補
pub fn use_act(g: &J) -> bool { let b = group_beam(g); b.yes() && g.g("val").yes() && fields(&b.g("d")).iter().any(|f| !filled(&b, f.k, g)) }
pub fn need(g: &J, k: &str) -> bool { !filled(&group_beam(g), k, g) }
fn held(g: &J) -> Vec<String> { if !g.g("held").yes() { let v = g.g("val"); let l: Vec<&str> = hands(&group_beam(g).g("d")).iter().filter(|f| { let x = v.s(f.k); !nil(&x) && (!sane(f, &x) || v.g("_weak").g(f.k).yes() || v.g("_guess").g(f.k).yes()) }).map(|f| f.k).collect(); g.set("held", arr(l)) } g.g("held").strs() }
/// 讀到但沒把握，要人看過的
pub fn pending(g: &J) -> Vec<String> { if g.g("fok").yes() { held(g); return vec![] } held(g).into_iter().filter(|k| g.g("val").g(k).yes() && need(g, k) && !g.g("typed").g(k).yes()).collect() }
/// 沒讀到數字：確定那一格沒有筆跡（或人填 0）才算沒有；否則是「有寫但讀不到」，記成 ？
pub fn missed(g: &J, k: &str) -> bool { let v = g.g("val"); need(g, k) && nil(&v.s(k)) && !v.g(if k == "ldh" { "_ldh0" } else { "_lap0" }).yes() && !g.g("typed").g(k).yes() && group_beam(g).g("d").g(k).yes() }
pub fn no_lap(g: &J) -> bool { HAND.iter().any(|(k, _)| missed(g, k)) || !pending(g).is_empty() }
/// 搭接、Ldh 看照片，其他照設計帶入
fn fill(g: &J) -> J { let o = obj(); let h = pending(g); let d = group_beam(g).g("d"); for f in fields(&d) { if !need(g, f.k) { continue } let v: J = if f.hand() { g.g("val").g(f.k) } else { let raw = d.g(if f.k.starts_with("hook") { "hook" } else { f.k }); if raw.yes() && raw.str() == f.std { raw } else { J(f.std.into()) } }; if v.yes() && !h.iter().any(|x| x == f.k) { o.set(f.k, v.0) } } o }
pub fn rec_day(g: &J) -> String { group_beam(g).g("a").s("date") }
pub fn day_of(g: &J) -> String { let r = rec_day(g); if !r.is_empty() { return r } let d = g.s("day"); if !d.is_empty() { return d } let d = global("day7"); if d.0.is_null() { g.s("alb") } else { d.str() } }
/// 不要照片欄的紀錄
pub fn plain(a: &J) -> J { let o = a.copy(); o.del("photos"); o }
/// 要存的紀錄：手機填過的照舊，沒填的補上（照片讀的、下面手填的、設計值）
pub fn record(g: &J) -> J {
    let b = group_beam(g); let (d, a, w, p) = (b.g("d"), b.g("a"), fill(g), pending(g)); let o = plain(&a); let or = |a: String, b: String| if a.is_empty() { b } else { a }; o.set("place", or(g.s("place"), a.s("place"))); o.set("date", or(a.s("date"), day_of(g))); o.set("inspector", or(a.s("inspector"), gs("who")));
    for k in w.keys() { if !matches!(k.as_str(), "hb" | "gL" | "gM" | "gR") { o.set(&k, w.g(&k).0) } } let held = |k: &str| missed(g, k) || p.iter().any(|x| x == k); for k in ["lapT", "lapB"] { if d.g(k).yes() && need(g, k) && nil(&w.s(k)) { o.set(k, if held(k) { "？" } else { "無" }) } }
    if need(g, "ldh") { o.set("ldhNA", ""); if nil(&w.s("ldh")) { o.set("ldh", ""); if held("ldh") { o.set("ldh", "？") } else { o.set("ldhNA", "是") } } } for k in ["sL", "sM", "sR"] { if !a.g(k).yes() && d.g(k).yes() { o.set(k, d.g(k).0) } } o
}
pub fn changed(g: &J, o: &J) -> bool { let a = group_beam(g).g("a"); o.keys().iter().any(|k| o.s(k) != a.s(k)) }
/// 舊版把左邊的號數（2#4）套到中間：認得出是那樣抄錯的才改回設計值，自己填的不動
pub fn hoops(d: &J, a: &J) -> Vec<&'static str> { if !a.yes() { return vec![] } let left = d.s("sL"); let left = left.split('@').next().unwrap_or("").to_string(); ["sL", "sM", "sR"].into_iter().filter(|k| { let (x, y) = (a.s(k), d.s(k)); !x.is_empty() && !y.is_empty() && x != y && x == format!("{left}@{}", y.split('@').nth(1).unwrap_or("undefined")) }).collect() }
/// 欄位下面的說明
pub fn hint(g: &J, f: &Field) -> String {
    let k = f.k; let v = g.g("val").s(k); let (t, r) = (g.g("typed").g(k).yes(), g.g("read").s(k)); let n = num(&v); if t && !v.is_empty() && !nil(&v) && n.is_nan() { return "請填數字".into() } if nil(&v) { return if missed(g, k) { "白板有寫但讀不到，請填；沒有就填 0" } else { "沒寫就是沒有，Word 不列" }.into() }
    if pending(g).iter().any(|x| x == k) { let (a, b) = (g.g("val").g("_guess").s(k), g.g("val").g("_alt").s(k)); return if !a.is_empty() { format!("看起來像 {a}，猜是 {v}，請確認") } else if !b.is_empty() { format!("也可能是 {b}，請對照片") } else { "可能讀錯，請確認".into() } }
    let d = num(&f.std); if n < d { return format!("不符，差 {} 公分，請再對一次", show(r1(d - n))) } if t && !r.is_empty() && !same(&v, &r) && sane(f, &r) { return format!("系統讀到 {r}，請對照片") } if t { "會寫入" } else { "照片讀到的，會寫入" }.into()
}
pub fn bad(g: &J, k: &str) -> bool { let v = g.g("val").s(k); pending(g).iter().any(|x| x == k) || missed(g, k) || !nil(&v) && num(&v).is_nan() }
/// 和設計不符的項目
pub fn off(g: &J) -> Vec<String> { let b = group_beam(g); if !b.yes() || g.g("wait").yes() { return vec![] } let a = if use_act(g) && !g.g("saved").yes() { record(g) } else { b.g("a") }; if !a.yes() { return vec![] } let (o, d) = (a.copy(), b.g("d")); for k in hoops(&d, &a) { o.set(k, d.g(k).0) } live_of(&d, &o) }
