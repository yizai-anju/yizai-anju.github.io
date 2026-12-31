//! 模型輸出的機率怎麼變成字
use js_sys::Math;

pub const TEXT: &str = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz!\"#$%&'()*+,-./:;<=>?@[\\]_`{|}";
pub const HAND: &str = "0123456789/CAB";
/// p 每一格每個字的機率、l 取對數、mx 每一格最大的；t 格、c 種字
pub struct Read { pub p: Vec<f32>, pub l: Vec<f32>, pub mx: Vec<f32>, pub t: usize, pub c: usize }
fn at(set: &str, c: char) -> Option<usize> { set.chars().position(|x| x == c).map(|i| i + 1) }
pub fn log(p: &[f32], t: usize, c: usize) -> (Vec<f32>, Vec<f32>) { let (mut l, mut mx) = (vec![0f32; p.len()], vec![0f32; t]); for i in 0..t { let mut m = -99f64; for j in 0..c { let v = Math::log(f64::from(p[i * c + j]) + 1e-4); l[i * c + j] = v as f32; if v > m { m = v } } mx[i] = m as f32 } (l, mx) }
/// 在一整列裡依序找幾個字串，中間可以夾別的字；0 就是完全一樣，越負越不像
pub fn spot(r: &Read, ws: &[String], t0: usize, t1: usize) -> f64 {
    const NO: f64 = -1e9; let (mut st, mut eq) = (vec![-1i32], vec![false]); for w in ws { let mut last = None; for ch in w.chars() { if let Some(l) = last { st.push(0); eq.push(l == ch) } let Some(c) = at(TEXT, ch) else { return NO }; st.push(c as i32); eq.push(false); last = Some(ch) } st.push(-1); eq.push(false) }
    let n = st.len(); let (mut d, mut e) = (vec![NO; n], vec![0f64; n]); let get = |i: i64| usize::try_from(i).ok().and_then(|i| r.l.get(i)).map_or(f64::NAN, |v| f64::from(*v)); d[0] = 0.0; if n > 1 { d[1] = get((t0 * r.c) as i64 + i64::from(st[1])) - f64::from(r.mx[t0]) }
    for t in t0 + 1..t1 { let (o, m) = (t * r.c, f64::from(r.mx[t])); for j in 0..n { let mut v = d[j]; if j > 0 && d[j - 1] > v { v = d[j - 1] } if st[j] > 0 && j > 1 && (st[j - 1] == 0 && !eq[j - 1] || st[j - 1] == -1) && d[j - 2] > v { v = d[j - 2] } e[j] = if st[j] < 0 { v } else { v + f64::from(r.l[o + st[j] as usize]) - m } } std::mem::swap(&mut d, &mut e) }
    if n < 2 { return f64::NAN } d[n - 1].max(d[n - 2])
}
/// 整串字的可能性，和最像的任意字比
pub fn like(r: &Read, s: &str) -> f64 {
    let ix: Vec<Option<usize>> = s.chars().map(|c| at(HAND, c)).collect(); let s: Vec<char> = s.chars().collect(); if s.is_empty() { return f64::NAN } let n = s.len() * 2 + 1; let p = |o: usize, i: Option<usize>| i.map_or(f64::NAN, |i| f64::from(r.p[o + i])) + 1e-5;
    let mut d = vec![0f64; n]; let mut g = 0f64; d[0] = p(0, Some(0)); d[1] = p(0, ix[0]);
    for t in 0..r.t { let o = t * r.c; let mut m = 0f64; if t > 0 { let mut e = vec![0f64; n]; for j in 0..n { let mut a = d[j] + if j > 0 { d[j - 1] } else { 0.0 }; if j % 2 == 1 && j > 1 && s[(j - 1) / 2] != s[(j - 3) / 2] { a += d[j - 2] } e[j] = a * p(o, if j % 2 == 1 { ix[(j - 1) / 2] } else { Some(0) }) } d = e } for v in &d { m += v } if m == 0.0 || m.is_nan() { return -99.0 } for v in &mut d { *v /= m } g += Math::log(m) - f64::from(r.mx[t]) }
    g + Math::log(d[n - 1] + d[n - 2] + 1e-30)
}
type Beam = Vec<(String, [f64; 2])>;
fn slot<'a>(n: &'a mut Beam, k: &str) -> &'a mut [f64; 2] { let i = n.iter().position(|x| x.0 == k).unwrap_or_else(|| { n.push((k.into(), [0.0; 2])); n.len() - 1 }); &mut n[i].1 }
/// 數字當鍵的排前面、由小到大，其他照放進去的順序（和 JavaScript 物件一樣，同分時結果才會相同）
fn order(n: Beam) -> Beam { let int = |k: &str| (k == "0" || !k.is_empty() && !k.starts_with('0') && k.bytes().all(|c| c.is_ascii_digit())).then(|| k.parse::<u64>().unwrap_or(0)); let (mut a, b): (Beam, Beam) = n.into_iter().partition(|x| int(&x.0).is_some()); a.sort_by_key(|x| int(&x.0)); a.extend(b); a }
/// 照格式解碼手寫數字：搭接 260/205，或一般的兩三位數
pub fn beam(r: &Read, lap: bool) -> Vec<(String, f64)> {
    let nx = |s: &str| -> &'static str { let n = s.len(); if lap { match n { 0 | 4 => "1234", 3 => "/", 7.. => "", _ => "0123456789" } } else if n == 0 { "123456789" } else if n < 3 { "0123456789" } else { "" } }; let ok = |s: &str| if lap { s.len() == 7 } else { s.len() > 1 };
    let mut b: Beam = vec![(String::new(), [1.0, 0.0])];
    for t in 0..r.t {
        let o = t * r.c; let p = |c: Option<char>| f64::from(r.p[o + c.and_then(|c| at(HAND, c)).unwrap_or(0)]) + 1e-5; let mut n: Beam = vec![];
        for (s, [x, y]) in &b { let l = s.chars().last(); let a = slot(&mut n, s); a[0] += (x + y) * p(None); if l.is_some() { a[1] += y * p(l) } for c in nx(s).chars() { let z = slot(&mut n, &format!("{s}{c}")); z[1] += if l == Some(c) { *x } else { x + y } * p(Some(c)) } }
        let mut k = order(n); k.sort_by(|x, y| (y.1[0] + y.1[1] - x.1[0] - x.1[1]).partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal)); k.truncate(24); let mut m = 0f64; for x in &k { m += x.1[0] + x.1[1] } b = k.into_iter().map(|(s, x)| (s, [x[0] / m, x[1] / m])).collect(); last(&mut b)
    }
    // 最後一輪的名次
    let k = RANK.with(|r| r.borrow().clone()); let v = |s: &str| b.iter().find(|x| x.0 == s).map_or(0.0, |x| x.1[0] + x.1[1]); let a: Vec<(String, f64)> = k.into_iter().filter(|s| ok(s)).map(|s| { let p = v(&s); (s, p) }).collect(); let mut s = 0f64; for x in &a { s += x.1 } if s == 0.0 { s = 1.0 } a.into_iter().map(|(k, p)| (k, p / s)).collect()
}
thread_local! { static RANK: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(vec![]) }; }
fn last(b: &mut Beam) { RANK.with(|r| *r.borrow_mut() = b.iter().map(|x| x.0.clone()).collect()); *b = order(std::mem::take(b)) }
pub fn text(r: &Read) -> String { let set: Vec<char> = TEXT.chars().collect(); let (mut o, mut l) = (String::new(), 0usize); for t in 0..r.t { let (mut b, mut m) = (0usize, -1f64); for c in 0..r.c { let v = f64::from(r.p[t * r.c + c]); if v > m { m = v; b = c } } if b > 0 && b != l { if let Some(c) = set.get(b - 1) { o.push(*c) } } l = b } o }
