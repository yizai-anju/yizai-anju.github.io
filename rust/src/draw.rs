//! 圖面資料、共用工具
use regex_lite::{Captures, Regex};
use serde_json::Value;
use std::cmp::Ordering;

#[derive(Clone, Debug, PartialEq)]
pub enum Cell { S(String), N(f64) }
impl Cell {
    pub fn text(&self) -> String { match self { Cell::S(s) => s.clone(), Cell::N(n) => num(*n) } }
    /// 寫進表格的字
    pub fn show(&self) -> String { match self { Cell::N(n) if n.is_nan() => String::new(), _ => self.text() } }
    pub fn json(&self) -> String { match self { Cell::S(s) => Value::from(s.as_str()).to_string(), Cell::N(n) => num(*n) } }
    pub fn value(&self) -> Value { match self { Cell::S(s) => s.as_str().into(), Cell::N(n) if n.fract() == 0.0 => (*n as i64).into(), Cell::N(n) => (*n).into() } }
}
pub fn s(t: &str) -> Cell { Cell::S(t.to_string()) }
/// 讀不成數字的（例如 1.2.3）留空
pub fn num(n: f64) -> String { if n.is_nan() { "null".into() } else if n == 0.0 { "0".into() } else { format!("{n}") } }
pub fn round(v: f64) -> f64 { (v + 0.5).floor() }
pub fn re(p: &str) -> Regex { Regex::new(p).unwrap() }
pub fn g<'a>(m: &Captures<'a>, i: usize) -> &'a str { m.get(i).map_or("", |x| x.as_str()) }
pub fn f(t: &str) -> f64 { t.parse().unwrap_or(f64::NAN) }
pub fn ford(a: f64, b: f64) -> Ordering { a.partial_cmp(&b).unwrap_or(Ordering::Equal) }

/// 編號的自然排序（B7-2 在 B7-10 前面），用瀏覽器內建的排序規則
#[cfg(target_arch = "wasm32")]
pub fn nat(a: &str, b: &str) -> Ordering {
    #[link(wasm_import_module = "env")]
    extern "C" { fn nat(a: *const u8, an: usize, b: *const u8, bn: usize) -> i32; }
    unsafe { nat(a.as_ptr(), a.len(), b.as_ptr(), b.len()) }.cmp(&0)
}
#[cfg(not(target_arch = "wasm32"))]
pub fn nat(a: &str, b: &str) -> Ordering { a.cmp(b) }
pub fn cmp(a: &[Cell], b: &[Cell]) -> Ordering { a.iter().zip(b).map(|(x, y)| nat(&x.text(), &y.text())).find(|o| o.is_ne()).unwrap_or(Ordering::Equal) }
/// 離 v 最近的一個；一樣近取前面的
pub fn near<T: Copy>(v: f64, list: &[T], at: impl Fn(T) -> f64) -> Option<T> {
    let mut m: Option<T> = None;
    for &o in list { if !m.is_some_and(|m| (at(m) - v).abs() <= (at(o) - v).abs()) { m = Some(o) } }
    m
}

#[derive(Clone)] pub struct Text { pub layer: String, pub t: String, pub x: f64, pub y: f64 }
pub struct Line { pub layer: String, pub a: [f64; 2], pub b: [f64; 2] }
pub struct Dim { pub layer: String, pub t: String, pub lo: f64, pub hi: f64, pub x: f64, pub y: f64, pub v: f64 }
pub struct Db { pub name: String, pub layers: Vec<String>, pub texts: Vec<Text>, pub lines: Vec<Line>, pub dims: Vec<Dim>, pub polys: Vec<Vec<[f64; 2]>> }

struct Clean([(Regex, &'static str); 5]);
impl Clean {
    fn new() -> Self { Clean([(re(r"\\[fHWACQTp][^;\\]*;"), ""), (re(r"\\P"), " "), (re(r"[{}]"), ""), (re(r"%%[uUoO]"), ""), (re(r"\\[LlOoKk]"), "")]) }
    fn run(&self, t: &str) -> String {
        let mut o = t.to_string();
        for (r, b) in &self.0 { if r.is_match(&o) { o = r.replace_all(&o, *b).into_owned() } }
        o.split(|c: char| (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}').filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" ")
    }
}
impl Db {
    pub fn new(v: &Value) -> Db {
        let c = Clean::new();
        let n = |v: &Value| v.as_f64().unwrap_or(f64::NAN);
        let st = |v: &Value| v.as_str().unwrap_or("").to_string();
        let arr = |k: &str| v[k].as_array().map(|a| a.as_slice()).unwrap_or(&[]);
        Db {
            name: st(&v["name"]), layers: arr("layers").iter().map(st).collect(),
            texts: arr("texts").iter().map(|e| Text { layer: st(&e[0]), t: c.run(e[1].as_str().unwrap_or("")), x: n(&e[2]), y: n(&e[3]) }).filter(|t| !t.t.is_empty()).collect(),
            lines: arr("lines").iter().map(|e| Line { layer: st(&e[0]), a: [n(&e[1]), n(&e[2])], b: [n(&e[3]), n(&e[4])] }).collect(),
            dims: arr("dims").iter().map(|e| { let (a, b, m) = (n(&e[2]), n(&e[3]), e[5].as_f64().unwrap_or(0.0)); Dim { layer: st(&e[0]), t: c.run(e[1].as_str().unwrap_or("")), lo: a.min(b), hi: a.max(b), x: (a + b) / 2.0, y: n(&e[4]), v: if m != 0.0 { m } else { (a - b).abs() } } }).collect(),
            polys: arr("polys").iter().map(|p| p.as_array().map(|p| p.iter().map(|q| [n(&q[0]), n(&q[1])]).collect()).unwrap_or_default()).collect(),
        }
    }
    pub fn on(&self, layer: &str) -> Vec<&Text> { self.texts.iter().filter(|t| t.layer == layer).collect() }
    fn has(&self, l: &str) -> bool { self.layers.iter().any(|x| x == l) }
}

pub enum Kind { Form(crate::form::Form), Rebar(crate::rebar::Rebar), Text(Vec<Vec<Cell>>) }
pub struct File { pub name: String, pub kind: Kind }
pub fn read(db: &Db) -> File {
    let name = db.name.clone();
    if db.has("NBAR") && db.has("TITLE") { return File { name, kind: Kind::Rebar(crate::rebar::read(db)) } }
    if db.has("S-BEAM-IDEN") || db.has("S-COLS-IDEN") { let f = crate::form::read(db); if f.r.iter().any(|a| !a.is_empty()) { return File { name, kind: Kind::Form(f) } } }
    let mut t: Vec<&Text> = db.texts.iter().collect();
    t.sort_by(|a, b| nat(&a.layer, &b.layer).then(ford(b.y, a.y)).then(ford(a.x, b.x)));
    let r1 = |v: f64| Cell::N(round(v * 10.0) / 10.0);
    File { name, kind: Kind::Text(t.into_iter().take(60000).map(|o| vec![s(&o.layer), s(&o.t), r1(o.x), r1(o.y)]).collect()) }
}
