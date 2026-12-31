//! 軀體圖：梁、柱、版、門、窗、增築
use crate::draw::*;

/// r 的順序：梁、柱、版、門、窗、梁增築
pub struct Form { pub r: [Vec<Vec<Cell>>; 6], pub bad: Vec<String>, pub no: String, pub date: String, pub zone: String }
pub fn read(db: &Db) -> Form {
    let (mut r, mut bad): ([Vec<Vec<Cell>>; 6], Vec<String>) = Default::default();
    let (bre, up, wh) = (re(r"^([A-Za-z]+\d[\w'-]*)_? ?(\d+)x(\d+)(?: ([+-]\d+(?:\.\d+)?))?$"), re(r"^樑[側上]增築$"), re(r"^W=(\d+)[,.]H=(\d+)$"));
    let n = |t: &str| Cell::N(f(t));
    let b = db.on("S-BEAM-IDEN"); let mut i = 0;
    while i < b.len() {
        let t = &b[i].t;
        if let Some(m) = bre.captures(t) { let k = g(&m, 1); r[0].push(vec![s(k.strip_suffix('_').unwrap_or(k)), n(g(&m, 2)), n(g(&m, 3)), if g(&m, 4).is_empty() { s("") } else { n(g(&m, 4)) }]) }
        else if up.is_match(t) {
            let (mut j, mut low) = (i + 1, String::new());
            while j < b.len() && j < i + 5 && !b[j].t.starts_with("W=") { low += &b[j].t; j += 1 }
            match b.get(j).and_then(|o| wh.captures(&o.t)) { Some(m) => { r[5].push(vec![s(&(t.clone() + &low)), n(g(&m, 1)), n(g(&m, 2))]); i = j } None => bad.push(t.clone()) }
        } else { bad.push(t.clone()) }
        i += 1;
    }
    let gr = db.on("S-GRID-IDEN");
    // k＝軸線固定的方向：X 軸線是水平線，看 y
    let ax = |p: &str, k: usize| -> Vec<(&str, f64)> {
        let q = re(p); let l: Vec<f64> = db.lines.iter().filter(|l| l.layer == "S-GRID" && (l.a[k] - l.b[k]).abs() < 1.0).map(|l| l.a[k]).collect();
        gr.iter().filter(|o| q.is_match(&o.t)).map(|o| { let v = if k == 1 { o.y } else { o.x }; (o.t.as_str(), near(v, &l, |x| x).unwrap_or(v)) }).collect()
    };
    let (xs, ys, c) = (ax(r"^X\d+$", 1), ax(r"^Y\d+'?$", 0), db.on("S-COLS-IDEN"));
    let (sz, dg) = (re(r"^(\d+)x(\d+)$"), re(r"^\d+x")); i = 0;
    while i < c.len() {
        match c.get(i + 1).and_then(|o| sz.captures(&o.t)).filter(|_| !dg.is_match(&c[i].t)) {
            None => bad.push(c[i].t.clone()),
            Some(m) => { let a = |v: f64, l: &[(&str, f64)]| s(near(v, l, |o| o.1).filter(|o| (o.1 - v).abs() < 100.0).map_or("", |o| o.0)); r[1].push(vec![s(&c[i].t), n(g(&m, 1)), n(g(&m, 2)), a(c[i].y, &xs), a(c[i].x, &ys)]); i += 1 }
        }
        i += 1;
    }
    let (wd, fl) = (re(r"^([\d.]+)x ?([\d.]+)$"), re(r"^FL([+-][\d.]+)$"));
    for (k, l) in [(3, "A-DOOR-IDEN"), (4, "A-GLAZ-IDEN")] {
        let t = db.on(l); let mut i = 0;
        while i < t.len() {
            match wd.captures(&t[i].t).zip(t.get(i + 2).and_then(|o| fl.captures(&o.t))) { Some((m, e)) => { r[k].push(vec![s(&t[i + 1].t), n(g(&m, 1)), n(g(&m, 2)), n(g(&e, 1))]); i += 3 } None => { bad.push(t[i].t.clone()); i += 1 } }
        }
    }
    let (hr, sr, t) = (re(r"^\+?(-?[\d.]+)$"), re(r"^(\w+)\(([\d.]+)\)$"), db.on("A-FLOR-IDEN")); i = 0;
    while i < t.len() {
        match hr.captures(&t[i].t).zip(t.get(i + 2).and_then(|o| sr.captures(&o.t))) { Some((h, m)) => { r[2].push(vec![s(g(&m, 1)), n(g(&m, 2)), n(g(&h, 1))]); i += 3 } None => { bad.push(t[i].t.clone()); i += 1 } }
    }
    let all = db.on("G-ANNO-TTLB").iter().map(|o| o.t.as_str()).collect::<Vec<_>>().join(" ");
    let find = |p: &str| re(p).find(&all).map_or(String::new(), |m| m.as_str().to_string());
    let zone = r[1].first().map(|c| c[0].text()).filter(|c| c.starts_with("CA") || c.starts_with("CB")).map_or(String::new(), |c| format!("{}棟", &c[1..2]));
    Form { no: find(r"\bC\d+F-\d+\b"), date: find(r"\b20\d\d/\d\d/\d\d\b"), zone, r, bad }
}
