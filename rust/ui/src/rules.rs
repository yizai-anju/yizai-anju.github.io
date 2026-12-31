//! 合不合格的判斷：柱、版、模板逐項比對，和頁面、後台的規則一致
use crate::{dom::js_trim, host::*};
use wasm_bindgen::JsValue;

/// 和 JavaScript 的 Number() 一樣：空白是 0，讀不懂是 NaN
pub fn num(s: &str) -> f64 { JsValue::from_str(s).unchecked_into_f64() }
pub fn show(n: f64) -> String { J(n.into()).str() }
pub fn r1(x: f64) -> f64 { js_sys::Math::round(x * 10.0) / 10.0 }
/// 拿掉所有空白
pub fn tight(s: &str) -> String { s.chars().filter(|c| !c.is_whitespace() && *c != '\u{feff}').collect() }
fn digits(s: &str) -> bool { !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit()) }
fn decimal(s: &str) -> bool { !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit() || c == b'.') }

/// 配筋寫法：間距（#4@15）、支數（20-#8），其他當文字
#[derive(Clone, PartialEq)] pub enum Bar { Gap { n: f64, b: String, g: f64 }, Count { n: f64, b: String }, Text }
pub fn bar_of(v: &str) -> Bar {
    let v = tight(&v.replace('＃', "#").replace('＠', "@")).to_uppercase();
    if let Some((a, r)) = v.split_once('#') {
        if let Some((b, g)) = r.split_once('@') { if (a.is_empty() || digits(a)) && digits(b) && decimal(g) { return Bar::Gap { n: if a.is_empty() { 1.0 } else { num(a) }, b: b.into(), g: num(g) } } }
        let a = a.strip_suffix('-').unwrap_or(a); if digits(a) && digits(r) { return Bar::Count { n: num(a), b: r.into() } }
    }
    Bar::Text
}
/// 實際有沒有達到設計
pub fn meet(kind: &str, d: &str, a: &str) -> bool {
    if kind == "ok" { return a == "符合" }
    if matches!(kind, "min" | "thk" | "max") { let (x, y) = (num(d), num(a)); if x.is_finite() && y.is_finite() { return if kind == "max" { y <= x } else { y >= x } } }
    if kind == "bar" { match (bar_of(d), bar_of(a)) {
        (Bar::Gap { n, b, g }, Bar::Gap { n: n2, b: b2, g: g2 }) => return b == b2 && n2 >= n && g2 <= g,
        (Bar::Count { n, b }, Bar::Count { n: n2, b: b2 }) => return b == b2 && n2 >= n, _ => {}
    } }
    tight(d) == tight(a)
}
/// 手打的配筋整理成固定寫法：4@15 改成 #4@15、20#8 改成 20-#8
pub fn fix_bar(v: &str) -> String {
    let v: String = tight(&js_trim(v)).chars().map(|c| match c { '＃' => '#', '＠' => '@', '－' | '—' | '–' => '-', c => c }).collect();
    if let Some((a, b)) = v.split_once('@') { if digits(a) && decimal(b) { return format!("#{a}@{b}") } }
    let at = v.bytes().position(|c| !c.is_ascii_digit()).unwrap_or(v.len()); let (a, r) = v.split_at(at);
    if !a.is_empty() { if let Some(b) = ["-#", "-", "#"].iter().find_map(|p| r.strip_prefix(p)).filter(|b| digits(b)) { return format!("{a}-#{b}") } }
    v
}
/// 一個檢查項目
#[derive(Clone)] pub struct Item { pub k: String, pub name: String, pub kind: String, pub std: J, pub text: String, pub need: bool }
impl Item {
    pub fn of(j: &J) -> Item { Item { k: j.at(0).str(), name: j.at(1).str(), kind: j.at(3).str(), std: j.at(4), text: j.at(5).str(), need: j.at(7).yes() } }
    pub fn unit(&self) -> &'static str { if self.text.contains("N-m") { "N-m" } else { "公分" } }
    pub fn number(&self) -> bool { matches!(self.kind.as_str(), "min" | "max" | "thk") }
    pub fn meet(&self, d: &str, a: &str) -> bool { meet(&self.kind, d, a) }
    /// 差多少
    pub fn gap(&self, d: &str, a: &str) -> String {
        let un = self.unit();
        if self.kind == "ok" { return format!("不符合「{d}」") }
        if self.number() { let (x, y) = (num(d), num(a)); return if !y.is_finite() { "請填數字".into() } else if !x.is_finite() { "和設計不同".into() } else if self.kind == "max" { format!("超過 {} {un}", show(r1(y - x))) } else { format!("差 {} {un}", show(r1(x - y))) } }
        if self.kind == "bar" { return match (bar_of(d), bar_of(a)) {
            (Bar::Gap { n, b, g }, Bar::Gap { n: n2, b: b2, g: g2 }) => if b != b2 { "號數和設計不同".into() } else if n2 < n { format!("少 {} 支", show(n - n2)) } else { format!("間距多 {} {un}", show(r1(g2 - g))) },
            (Bar::Count { n, b }, Bar::Count { n: n2, b: b2 }) => if b != b2 { "號數和設計不同".into() } else if n2 < n { format!("少 {} 支", show(n - n2)) } else { format!("間距多 {} {un}", show(f64::NAN)) },
            _ => format!("寫法例 {d}")
        } }
        "和設計不同".into()
    }
    /// 跳出來的整句說明
    pub fn say(&self, d: &str, a: &str) -> String {
        if self.kind == "ok" { return format!("{}不符：標準「{d}」", self.name) }
        format!("{}不符：標準 {}{d}，實際 {a}，{}", self.name, match self.kind.as_str() { "min" | "thk" => "≧", "max" => "≦", _ => "" }, self.gap(d, a))
    }
}
pub fn items(kind: &str) -> Vec<Item> { global("PART").g(kind).g("f").list().iter().map(Item::of).collect() }
/// 這筆紀錄裡不符的項目
pub fn off(kind: &str, x: &J) -> Vec<Item> { items(kind).into_iter().filter(|f| { let (d, a) = (x.g("d").s(&f.k), x.g("a").s(&f.k)); !d.is_empty() && !a.is_empty() && !f.meet(&d, &a) }).collect() }
/// 樓層寫法：梁、版（含支撐）寫 12FL，柱、牆寫 12F
pub fn flr(f: &str, kind: &str) -> String { format!("{f}{}", if matches!(kind, "梁" | "板" | "版" | "支撐") { "L" } else { "" }) }
