//! 白板上的字 → 哪支梁、哪個位置、量到多少。規則沿用 JavaScript 的正規表示式，結果才會一樣
use crate::{host::*, o};
use js_sys::{Array, Function, JsString, RegExp};
use std::{cell::RefCell, collections::{BTreeMap, HashMap}};
use wasm_bindgen::{closure::Closure, JsCast, JsValue};

fn rx(p: &str, f: &str) -> RegExp { thread_local! { static R: RefCell<HashMap<String, RegExp>> = RefCell::new(HashMap::new()); } R.with(|r| { let k = format!("{f}/{p}"); if let Some(x) = r.borrow().get(&k) { return x.clone() } let x = RegExp::new(p, f); r.borrow_mut().insert(k, x.clone()); x }) }
/// 文字，位置都用 JavaScript 的算法
#[derive(Clone)] pub struct Tx(JsString);
pub struct Hit { v: Vec<Option<String>>, i: u32, n: u32 }
impl Hit { fn g(&self, i: usize) -> Option<&str> { self.v.get(i).and_then(|v| v.as_deref()) } fn s(&self, i: usize) -> &str { self.g(i).unwrap_or("") } }
impl Tx {
    pub fn new(s: &str) -> Self { Tx(s.into()) }
    fn m(&self, p: &str, f: &str) -> Option<Hit> { let a: Array = rx(p, f).exec(&String::from(&self.0))?.into(); let v: Vec<Option<String>> = a.iter().map(|x| x.as_string()).collect(); let n = JsString::from(v[0].clone().unwrap_or_default()).length(); Some(Hit { v, i: J(a.into()).n("index") as u32, n }) }
    fn is(&self, p: &str, f: &str) -> bool { self.m(p, f).is_some() }
    fn at(&self, p: &str) -> i32 { self.0.search(&rx(p, "")) }
    fn rep(&self, p: &str, f: &str, w: &str) -> Tx { Tx(self.0.replace_by_pattern(&rx(p, f), w)) }
    fn rep_f(&self, p: &str, f: &str, mut w: impl FnMut([String; 3]) -> String + 'static) -> Tx { let c = Closure::<dyn FnMut(JsValue, JsValue, JsValue, JsValue) -> JsValue>::new(move |_, a: JsValue, b: JsValue, c: JsValue| w([a, b, c].map(|x| x.as_string().unwrap_or_default())).into()); Tx(self.0.replace_by_pattern_with_function(&rx(p, f), c.as_ref().unchecked_ref::<Function>())) }
    fn all(&self, p: &str) -> Vec<String> { self.0.match_(&rx(p, "g")).map(|a| Array::from(&a).iter().filter_map(|x| x.as_string()).collect()).unwrap_or_default() }
    fn from(&self, i: u32) -> Tx { Tx(self.0.slice(i, self.0.length())) }
    fn cut(&self, a: u32, b: u32) -> Tx { Tx(self.0.slice(a, b)) }
    fn str(&self) -> String { (&self.0).into() }
}
pub fn test(s: &str, p: &str) -> bool { Tx::new(s).is(p, "") }
pub fn group(s: &str, p: &str) -> Option<Vec<String>> { Tx::new(s).m(p, "").map(|m| m.v.into_iter().map(Option::unwrap_or_default).collect()) }
/// 全形改半形
fn half(t: &str) -> String { t.chars().map(|c| match c { '！'..='～' => char::from_u32(c as u32 - 65248).unwrap(), '\u{3000}' | '\u{a0}' => ' ', c => c }).collect() }
/// 長得像的字當成同一個
fn canon(s: &str) -> String { s.to_uppercase().chars().map(|c| match c { '‐'..='―' | '－' | '~' => '-', 'O' | 'Q' | 'D' => '0', 'I' | 'L' | '|' => '1', 'B' => '8', 'G' => '6', 'S' => '5', 'Z' => '2', c => c }).collect() }

/// 白板文字 → 哪支梁。bs 是這一層的梁
pub fn board(t: &str, bs: &[J], fl: &str) -> J {
    let t = Tx::new(&half(t)); let r = o! { ids: arr::<JsValue>([]), name: "", floor: "", why: "" }; let id_of = |b: &J| b.g("d").s("id"); let other = |f: &str| { r.set("why", format!("白板是 {f}L，請切換樓層再匯入")); r.set("other", true) };
    let m = t.m(r"([A-Z]?\d{1,2}|[BR])F\s*-\s*([A-Z])\s*-\s*([0-9OIl]{3})(?!\d)", "i"); if let Some(d) = t.m(r"(20\d\d)[\/.](\d\d)[\/.](\d\d)(?!\d)", "") { let n = |i| d.s(i).parse::<u32>().unwrap_or(0); if (1..13).contains(&n(2)) && (1..32).contains(&n(3)) { r.set("day", format!("{}/{}/{}", d.s(1), d.s(2), d.s(3))) } }
    let mut floor = match &m { Some(m) => format!("{}F", m.s(1)).to_uppercase(), None => t.m(r"(?:^|[^\dA-Z])([RB]?\d{1,2}F)\s*L", "im").map(|f| f.s(1).to_uppercase()).unwrap_or_default() }; if m.is_none() && !floor.is_empty() && fl.len() > floor.len() && fl.ends_with(&floor) { floor = fl.into() } r.set("floor", floor.as_str());
    // 梁編號：先看「編號」後面幾個字，再看整份
    let tok = |s: &str| -> Vec<String> { Array::from(&Tx::new(s).0.split_by_pattern(&rx(r"[\s:：,，、;|]+", ""))).iter().filter_map(|x| x.as_string()).filter(|x| { let y = Tx::new(x); y.is(r"^[A-Za-z8]{1,2}[0-9OoQDIl]{1,2}[a-z]?(-[0-9OoIl]{1,2})?$", "") && !test(&x.replace('-', ""), r"^\d+$") || y.is(r"^[A-Za-z8]{1,2}\d{1,2}-\d{1,2}$", "") }).collect() };
    let seg = t.m(r"編號[:： ]*([\s\S]{0,40})", "").map(|m| m.s(1).to_string()).unwrap_or_default(); let mut hit: Vec<J> = vec![]; let mut name = String::new();
    for x in tok(&seg).into_iter().chain(tok(&t.str()).into_iter().filter(|x| x.contains('-'))) { let k = canon(&x); let l: Vec<J> = bs.iter().filter(|b| canon(&b.g("d").s("beam")) == k).cloned().collect(); if !l.is_empty() { hit = l; name = x; break } } r.set("name", name.as_str());
    if let Some(m) = &m {
        let id = format!("{}F-{}-{}", m.s(1), m.s(2), m.s(3).replace(['O', 'o'], "0").replace(['I', 'l'], "1")).to_uppercase();
        if let Some(b) = bs.iter().find(|b| id_of(b) == id) { r.set("ids", arr([id])); r.set("name", b.g("d").g("beam").0); let bad = !hit.is_empty() && !hit.contains(b); r.set("why", if bad { "白板的流水號和梁編號對不起來" } else { "" }); r.set("ok", !bad); return r }
        if floor != fl { other(&floor); return r }
    }
    if !floor.is_empty() && floor != fl { other(&floor); return r }
    if hit.is_empty() { if t.is("厚度|標高|樓板", "") && !t.is("箍筋|搭接|斷筋", "") { r.set("slab", true); r.set("why", "這是樓板的白板，不是梁") } else { r.set("why", if t.is("編號|主筋|箍筋|搭接", "") { "有白板，但讀不到梁編號" } else { "沒有找到白板" }) } return r }
    // 同名的再用號數、位置縮小範圍；縮到沒有就不縮
    fn keep(hit: &mut Vec<J>, f: impl Fn(&J) -> bool) { let h: Vec<J> = hit.iter().filter(|b| f(&b.g("d"))).cloned().collect(); if !h.is_empty() { *hit = h } }
    let bar = if t.is("258|199", "") { "#10" } else if t.is("204|157", "") { "#8" } else { "" }; if !bar.is_empty() { keep(&mut hit, |d| d.s("topBar") == bar) }
    let low = |s: &str| s.starts_with(|c: char| c.is_ascii_lowercase()); if hit.len() > 1 && name.starts_with(|c: char| c.is_ascii_alphabetic()) { keep(&mut hit, |d| low(&d.s("beam")) == low(&name)) }
    let p = r"(\d{1,2}'?(?:\s*[-~]\s*\d{1,2})?)"; let one = |q: String, f: &str| t.m(&q, f).map(|m| m.s(1).to_string()); let x = one(format!(r"X\s*[:：]\s*{p}"), "i").or_else(|| one(format!(r"位置[^\d\n]{{0,8}}\s*{p}"), "")).unwrap_or_default(); let y = one(format!(r"Y\s*[:：]?\s*{p}"), "i").unwrap_or_default();
    let nz = |s: &str| s.replace(|c: char| c.is_whitespace() || c == '\'' || c == '\u{feff}', "").replacen('~', "-", 1); let (nx, ny) = (nz(&x), nz(&y)); let (sx, sy) = (|d: &J| nz(&d.s("x")) == nx, |d: &J| nz(&d.s("y")) == ny);
    // 位置：X、Y 都對得上最好；只讀到一個就用那一個縮小範圍
    if hit.len() > 1 && !x.is_empty() && !y.is_empty() && hit.iter().any(|b| sx(&b.g("d")) && sy(&b.g("d"))) { keep(&mut hit, |d| sx(d) && sy(d)) } else if hit.len() > 1 && y.contains('-') { keep(&mut hit, sy) } if hit.len() > 1 && x.contains('-') { keep(&mut hit, sx) }
    if let Some(sd) = one(r"靠\s*(\d{1,2})\s*軸".into(), "") { if hit.len() > 1 { keep(&mut hit, |d| Tx::new(&d.s("side")).m(r"\d+", "").is_some_and(|m| m.s(0) == sd)) } }
    r.set("ids", arr(hit.iter().map(id_of))); r.set("ok", hit.len() == 1); if hit.len() != 1 { r.set("why", format!("{fl}L 有 {} 支 {}，白板沒寫是哪一支", hit.len(), hit[0].g("d").s("beam"))) } r
}

/// 白板右半邊「實際」欄 → 檢查紀錄欄位。讀不準就留空，不用設計值補
pub fn actual(t: &str) -> J {
    let s = Tx::new(&half(t).replace('\r', " ").replace('‡', "#")); let r = obj(); let i = s.at(r"=+\s*RIGHT"); if i < 0 { return r } let s = s.from(i as u32 + 3); let one = |s: &Tx, p: &str, f: &str| s.m(p, f).map(|m| m.s(1).to_string());
    let web = s.at("帽"); let low = if web < 0 { Tx::new("") } else { s.from(web as u32) }; let (a, b, e) = (s.at(r"上層\s*#"), s.at(r"下層\s*#"), s.at(r"[上下]層\s*[斷断網数數話站]|搭接"));
    let bars = |x: Tx, k: &str, ks: [&str; 3]| {
        let Some(m) = x.m(r"^.層\s*#\s*(\d{1,2})\s*支數", "") else { return }; if test(m.s(1), "^(10|[3-9])$") { r.set(k, format!("#{}", m.s(1))) } let y = x.from(m.n); let v = r"(\d{1,2}(?:\s*\+\s*\d)?)(?![\d:])";
        let n: Vec<String> = match y.m(&format!(r"左\s*:\s*{v}\s*(?:\S\s*:)?\s*{v}\s*右\s*:\s*{v}"), "") { Some(q) => (1..4).map(|i| q.s(i).to_string()).collect(), None => y.rep(r"\d\s*:", "g", " ").rep(r"#\s*\d*", "g", " ").all(r"\d+(\s*\+\s*\d+)*") };
        if n.len() == 3 && n.iter().all(|v| test(v, r"^\d{1,2}(\s*\+\s*\d)?$")) { for (k, v) in ks.iter().zip(&n) { r.set(k, Tx::new(v).rep(r"\s", "g", "").str()) } }
    };
    if a >= 0 && b > a { bars(s.cut(a as u32, b as u32), "topBar", ["tL", "tM", "tR"]) } if b >= 0 { bars(s.cut(b as u32, if e > b { e as u32 } else { b as u32 + 60 }), "botBar", ["bL", "bM", "bR"]) }
    for (k, c) in [("上", "tc"), ("下", "bc")] { if let Some(m) = s.m(&format!(r"{k}層\s*[斷断][^:]{{0,3}}:\s*左\s*:\s*(\d{{2,3}})?[^\d:]*右\s*:\s*(\d{{2,3}})?(?!\s*\/|\d)"), "") { if let Some(v) = m.g(1) { r.set(&format!("{c}L"), v) } if let Some(v) = m.g(2) { r.set(&format!("{c}R"), v) } } }
    // 手寫的搭接：單獨放大的兩份＋整張白板各讀一次，之後再投票
    let k = s.at(r"=+\s*INK"); let (main, ink) = if k < 0 { (s.clone(), Tx::new("")) } else { (s.cut(0, k as u32), s.from(k as u32 + 3).rep(r"20\d\d[\/.]\d\d[\/.]\d\d", "g", " ")) }; let lr = main.m(r"(?:^|[^\d\/])(\d{2,3})\s*\/\s*(\d{2,3})(?![\d\/])", "");
    let c = std::rc::Rc::new(RefCell::new(Vec::<[String; 2]>::new())); let (c1, c2) = (c.clone(), c.clone());
    let ink = ink.rep_f(r"(^|[^\d\/])(\d{3})(?:[ \t]*[\/|\\lI1][ \t]*)?(\d{3})(?![\d\/])", "g", move |[a, x, y]| { c1.borrow_mut().push([x, y]); a + " " }).rep_f(r"(^|[^\d\/])(\d{3})[ \t]*\/[ \t]*\d{0,2}(?!\d)", "g", move |[a, x, _]| { c2.borrow_mut().push([x, String::new()]); a + " " });
    if let Some(m) = &lr { c.borrow_mut().push([m.s(1).into(), m.s(2).into()]) } let c = c.take(); if let Some(f) = c.first() { r.set("lapT", f[0].as_str()); r.set("lapB", f[1].as_str()); r.set("_lap", arr(c.iter().map(|p| arr(p.iter().map(String::as_str))))) }
    // Ldh：單獨放大的那一塊，再看搭接後面、標題後面
    let got = std::rc::Rc::new(RefCell::new(vec![])); let g2 = got.clone(); ink.rep_f(r"(?:^|[^\d.\/])(\d{2,3})(?![\d.\/:])", "g", move |[x, ..]| { g2.borrow_mut().push(x); String::new() }); let mut d: Vec<String> = got.take();
    if let Some(m) = &lr { let rest = main.from(m.i + m.n); let j = rest.at(r"號\s*[數款]|第[一\-]"); if let Some(q) = one(&if j < 0 { rest } else { rest.cut(0, j as u32) }, r"(?:^|[^\d.])(\d{2,3})(?![\d.])", "") { d.push(q) } }
    if let Some(v) = one(&main, r"L\s?[a-z]{1,3}h?\s*:\s*(\d{2,3}(?:\.\d)?)(?!\d)", "i") { d.push(v) } if !d.is_empty() { r.set("ldh", d[0].as_str()); r.set("_ldh", arr(d)) }
    if let Some(m) = s.m(r"[数數氣]\s*:\s*(\d?#|0|日|8)?\s*([3-6])\s*第", "") { r.set("hb", format!("#{}", m.s(2))) } if let Some(m) = s.m(r"[數氣]\s*:\s*(\d)\s*#\s*([3-6])\s*第", "") { r.set("hb", format!("{}#{}", m.s(1), m.s(2))) }
    let put = |k: &str, v: Option<String>| if let Some(v) = v { r.set(k, v) }; put("first", one(&s, r"第[一\-][^:\n]{0,5}:\s*(\d{1,2}(?:\.\d)?)\s*(?:c|公|搭)", "i")); put("lapHoop", one(&s, r"[搭寫抬招]接處\s*:?\s*(\d{1,2}(?:\.\d)?)\s*[ca]?m", "i"));
    if let Some(m) = one(&s, r#"[間問][距題隔]\s*:([\s\S]{0,60}?)(?=90\s*[°"']|135|保護)"#, "") { let n = Tx::new(&m).all(r"\d+(\.\d)?"); if n.len() == 3 && n.iter().all(|v| (5.0..=35.0).contains(&v.parse::<f64>().unwrap_or(0.0))) { for (k, v) in ["gL", "gM", "gR"].iter().zip(n) { r.set(k, v) } } }
    put("hook90", one(&s, r#"90\s*[°"'][^\d:]{0,10}:\s*(\d{1,2}(?:\.\d)?)(?!\d)"#, "")); put("hook135", one(&s, r#"1[23][58]\s*[°"']?\s*:\s*(\d{1,2}(?:\.\d)?)(?!\d)"#, "")); put("cover", one(&s, r"保[護护][層层]?\s*\d?\s*:?\s*(\d(?:\.\d)?)(?!\d)", ""));
    let (a, b) = (s.is(r"[☑✓✔]\s*帽[蓋置]\s*90", ""), s.is(r"[☑✓✔]\s*帽[蓋置置]{1,2}\s*交", "")); if a != b { r.set("cap", if a { "帽蓋90°置樓板側" } else { "帽蓋交錯配置" }) }
    let hash = |v: Option<String>| v.map(|v| format!("#{v}")); put("webBar", hash(one(&low, r"[號](?:數|款)\s*:\s*#\s*([3-9])", ""))); put("webN", one(&low, r"支數\s*:\s*(\d{1,2})\s*支?", "")); if !r.g("webBar").yes() { if let Some(m) = low.m(r"#\s*([3-9])\s*支數\s*:\s*(\d{1,2})\s*支", "") { r.set("webBar", format!("#{}", m.s(1))); r.set("webN", m.s(2)) } }
    r
}

/// 手寫常被看成別的字：讀到的、其實是、代價，代價越小越像
const LIKE: &str = "O00 I11 L12 |10 !11 /11 )73 ]73 T73 Y74 >73 J74 Z21 R23 E33 S51 $51 S35 $35 P34 G62 L64 B82 B65 S84 Q92 P94 D02 Q03 A43 H44 U44 354 385 684 605 064 084 904 494 174 145 274 235 ?73 ?24 (C2 <C2 GC3 LC4 0C3 6C4 4A3 RA4 8B3 AC5";
const ALT: &[(char, &str)] = &[('С', "C"), ('с', "C"), ('А', "A"), ('а', "A"), ('Α', "A"), ('б', "6"), ('ь', "6"), ('ч', "4"), ('з', "3"), ('З', "3"), ('о', "0"), ('О', "0"), ('л', "7"), ('т', "1"), ('г', "2"), ('Г', "1"), ('Γ', "1"), ('в', "8"), ('В', "B"), ('р', "10"), ('b', "6"), ('g', "9"), ('q', "9"), ('l', "1"), ('z', "2"), ('s', "5"), ('၁', "0"), ('･', "."), ('・', ".")];
/// 兩串字差多少
pub fn dist(a: &str, b: &str) -> f64 {
    thread_local! { static L: HashMap<(char, char), f64> = { let mut m = HashMap::new(); for t in LIKE.split(' ') { let c: Vec<char> = t.chars().collect(); let v = f64::from(c[2].to_digit(10).unwrap()) / 10.0; m.insert((c[0], c[1]), v); if c[0].is_ascii_digit() && c[1].is_ascii_digit() { m.insert((c[1], c[0]), v); } } m }; }
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect()); let (n, m) = (a.len(), b.len()); let mut d = vec![vec![0f64; m + 1]; n + 1];
    L.with(|l| for i in 0..=n { d[i][0] = i as f64 * 0.75; for j in 1..=m { d[i][j] = if i == 0 { j as f64 * 0.75 } else { let c = if a[i - 1] == b[j - 1] { 0.0 } else { l.get(&(a[i - 1], b[j - 1])).copied().unwrap_or(1.0) }; (d[i - 1][j] + 0.75).min(d[i][j - 1] + 0.75).min(d[i - 1][j - 1] + c) }; if i > 0 && j > 1 && b[j - 2] == '1' && (a[i - 1] == 'B' && b[j - 1] == '3' || a[i - 1] == 'M' && b[j - 1] == '7') { d[i][j] = d[i][j].min(d[i - 1][j - 2] + 0.3) } } }); d[n][m]
}
pub fn code(k: &str, name: &str) -> String { if global("PART").g(k).s("by") == "col" { name.into() } else { name.chars().filter(char::is_ascii_digit).collect() } }
/// 讀到的編號先整理：每一行一份，全部接起來再一份
pub fn clean(a: &[String], col: bool) -> Vec<String> {
    let cl = |s: &str| { let mut x = String::new(); for c in s.chars() { match ALT.iter().find(|p| p.0 == c) { Some(p) => x.push_str(p.1), None => x.push(c) } } let x: String = x.to_uppercase().replace("LINE", "").chars().filter(|c| c.is_ascii_digit() || c.is_ascii_uppercase() || r"|/!()?<>$]".contains(*c)).collect(); if !col { return x.replace('X', "") } match x.find(['C', '(', '<', 'G', '0']) { Some(i) if x.as_bytes()[i] != b'0' => x[i..].into(), _ => x } };
    a.iter().map(|s| cl(s)).chain([cl(&a.concat())]).filter(|s| s.len() > 1).collect()
}
pub struct Match { pub p: usize, pub sure: bool, pub two: Vec<usize> }
/// 幾張照片各自比，最像的又明顯贏過第二名才算數。l 是每個位置的編號，want 是照順序該輪到的
pub fn pick(l: &[String], secs: &[Vec<String>], want: Option<usize>) -> Option<Match> {
    struct T { p: usize, ds: Vec<f64>, min: f64, n: f64, all: f64 } if secs.is_empty() { return None }
    let mut t: Vec<T> = l.iter().enumerate().map(|(p, c)| { let ds: Vec<f64> = secs.iter().map(|s| s.iter().map(|t| dist(t, c)).fold(f64::INFINITY, f64::min)).collect(); let mut d = ds.clone(); d.sort_by(f64::total_cmp); let k = d.len().div_ceil(2); T { p, min: d[0], n: d[..k].iter().fold(0.0, |a, b| a + b) / k as f64, all: d.iter().fold(0.0, |a, b| a + b.min(1.5)) / d.len() as f64, ds } }).collect();
    t.sort_by(|a, b| (a.n + a.all * 0.5 - b.n - b.all * 0.5).partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal)); let a = t.first()?; let sc = |x: &T| x.n + x.all * 0.5;
    let mut hit: Vec<&T> = t.iter().filter(|t| t.min < 0.02).collect(); if hit.len() > 1 { hit.sort_by(|x, y| x.ds[0].total_cmp(&y.ds[0])); return Some(Match { p: hit[0].p, sure: false, two: hit.iter().map(|t| t.p).collect() }) }
    let gap = t.get(1).map_or(9.0, |b| sc(b) - sc(a)); if gap < 0.12 { if let Some(w) = want.and_then(|w| t.iter().find(|t| t.p == w)) { if sc(w) - sc(a) < 0.12 { return Some(Match { p: w.p, sure: false, two: vec![] }) } } }
    if a.min > 0.8 { return None } Some(Match { p: a.p, sure: a.n <= 0.45 && gap >= 0.3 || a.min < 0.02 && gap >= 0.15, two: vec![] })
}
/// 量測值：只留合理範圍的數字。f 是欄位定義
pub fn nums(lines: &[String], f: &J) -> Vec<u32> {
    let (k, d) = (f.at(0).str(), f.at(4).num()); let mut out = vec![];
    for l in lines {
        let l: String = l.chars().map(|c| match c { 'g' | 'q' => '9', 'b' => '6', 'o' | 'о' | 'О' | 'р' | 'ρ' => '0', c => c }).collect::<String>().to_uppercase().chars().map(|c| match c { 'O' | 'Q' => '0', 'I' | 'L' | '|' => '1', 'S' => '5', 'Z' => '2', 'B' => '8', c => c }).collect();
        let mut l = Tx::new(&l).rep(r"\s+", "g", "").rep(r"\/(?=\d)", "g", "1").rep(r"^.*(?:長度|長庋|間距|度)[^\d#]*(?=[\d#$])", "", "").rep(r"(\d)\s*C[MN8].*$", "", "$1");
        if k == "an" { if let Some(w) = l.m(r"(?:^|[^\d])[49]\D*(\d\d)", "").or_else(|| l.m(r"[49](\d\d)\d?$", "")) { l = Tx::new(w.s(1)) } } if k == "tq" { l = l.rep(r"^.*?8(?=[^\d])", "", "").rep(r"^\D+", "", ""); if l.is(r"^8\d{3}", "") { l = l.from(1) } }
        let (lo, hi) = if k == "tq" { (0.8, 2.0) } else { (0.35, 5.0) }; out.extend(l.all(r"\d{2,3}").iter().filter_map(|v| v.parse::<u32>().ok()).filter(|v| { let v = f64::from(*v); v >= d * lo && v <= d * hi }))
    }
    out
}
/// 辨識結果依標題分段
pub fn sections(t: &str) -> BTreeMap<String, Vec<String>> {
    let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new(); let mut cur: Option<String> = None;
    for l in t.split('\n') { let l = Tx(Tx::new(l).0.trim()); if let Some(m) = l.rep(r"\s", "g", "").m(r"^[^A-Z0-9]*(NO|N0|DAY|LT|LB|AN|BM|SL|TQ)([1-6IL])(?![0-9])[=\-—–_:.]*(.*)$", "i") { let k = format!("{}{}", m.s(1).to_uppercase().replacen("N0", "NO", 1), if test(m.s(2), "[ILil]") { "1" } else { m.s(2) }); let e = out.entry(k.clone()).or_default(); if test(m.s(3), "[0-9A-Za-z]") { e.push(m.s(3).into()) } cur = Some(k); continue } if let Some(c) = &cur { if l.is(r"[^=\-—–_\s.:]", "") { out.get_mut(c).unwrap().push(l.str()) } } }
    out
}
/// 一段文字裡的日期 → 2026-01-02
pub fn date(l: &[String]) -> String { Tx::new(&l.join(" ")).rep(r"\s", "g", "").m(r"(20\d\d)[\/.\-年](\d{1,2})[\/.\-月](\d{1,2})", "").and_then(|m| { let n = |i| m.s(i).parse::<u32>().unwrap_or(0); ((1..13).contains(&n(2)) && (1..32).contains(&n(3))).then(|| format!("{}-{:02}-{:02}", m.s(1), n(2), n(3))) }).unwrap_or_default() }
