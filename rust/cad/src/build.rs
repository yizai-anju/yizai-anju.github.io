//! 組成 Excel 分頁
use crate::{draw::*, form::Form, rebar::{Rebar, Row}};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap, HashSet};

const HEAD: [&str; 26] = ["梁編號", "位置X", "Y", "主筋上層號數", "支數左", "中", "右", "主筋下層號數", "支數左", "中", "右", "上層斷筋左", "右", "下層斷筋左", "右", "箍筋號數", "搭接處", "箍筋間距左", "中", "右", "帽蓋交錯配置", "帽蓋90°置樓板側", "腹筋號數", "支數", "搭接：", "主筋入柱(梁)Ldh："];
const FORM: [(&str, &[&str]); 6] = [("梁", &["梁編號", "寬(cm)", "高(cm)", "標示高程(cm)"]), ("柱", &["柱編號", "寬(cm)", "深(cm)", "X軸", "Y軸"]), ("版", &["版編號", "厚度(cm)", "標示高程(cm)"]), ("門", &["門編號", "寬(cm)", "高(cm)", "離FL(cm)"]), ("窗", &["窗編號", "寬(cm)", "高(cm)", "離FL(cm)"]), ("梁增築", &["種類", "W(cm)", "H(cm)"])];
pub struct Sheet { pub name: String, pub head: Vec<String>, pub rows: Vec<Vec<Cell>> }
pub struct Built { pub sheets: Vec<Sheet>, pub sum: Vec<(String, usize)>, pub notes: Vec<String> }
fn heads(h: &[&str]) -> Vec<String> { h.iter().map(|x| x.to_string()).collect() }
fn cut(t: &str, n: usize) -> String { t.chars().take(n).collect() }
fn any<'a>(l: &[&'a str]) -> &'a str { l.iter().find(|x| !x.is_empty()).copied().unwrap_or("") }

/// 一樣的標註合併計數，照第一次出現的順序
fn count(l: &[Vec<Cell>]) -> Vec<(String, &Vec<Cell>, usize)> {
    let (mut at, mut o): (HashMap<String, usize>, Vec<(String, &Vec<Cell>, usize)>) = Default::default();
    for r in l { let k = format!("[{}]", r.iter().map(Cell::json).collect::<Vec<_>>().join(",")); match at.get(&k) { Some(&i) => o[i].2 += 1, None => { at.insert(k.clone(), o.len()); o.push((k, r, 1)) } } }
    o
}
pub fn build(files: &[File]) -> Built {
    let (mut sheets, mut sum, mut notes, mut chk): (Vec<Sheet>, Vec<(String, usize)>, Vec<String>, Vec<Vec<Cell>>) = Default::default();
    // 同一個圖號有兩個版次：最新的進清單，舊的只用來比差異
    let mut grp: Vec<(&str, Vec<(&str, &Form)>)> = vec![];
    for f in files { if let Kind::Form(m) = &f.kind { let k = any(&[&m.no, &f.name]); match grp.iter_mut().find(|g| g.0 == k) { Some(g) => g.1.push((&f.name, m)), None => grp.push((k, vec![(&f.name, m)])) } } }
    let (mut cur, mut old) = (vec![], vec![]);
    for (_, l) in &mut grp { l.sort_by(|a, b| b.1.date.cmp(&a.1.date)); cur.push(l[0]); for w in l.windows(2) { old.push((w[1].1, w[0].1)) } }
    if !cur.is_empty() { for (k, (name, head)) in FORM.iter().enumerate() {
        let mut rows = vec![];
        for (fname, f) in &cur { let mut c = count(&f.r[k]); c.sort_by(|a, b| cmp(a.1, b.1)); for (_, j, n) in c { let mut r = vec![s(any(&[&f.zone, &f.no, fname]))]; r.extend(j.iter().cloned()); r.push(Cell::N(n as f64)); rows.push(r) } }
        sum.push((name.to_string(), cur.iter().map(|f| f.1.r[k].len()).sum()));
        if !rows.is_empty() { let mut h = vec!["棟別／圖號"]; h.extend(*head); h.push("標註數"); sheets.push(Sheet { name: name.to_string(), head: heads(&h), rows }) }
    } }
    if !old.is_empty() {
        let mut rows = vec![];
        for (p, n) in &old { for (k, (name, _)) in FORM.iter().enumerate() {
            let mut m: BTreeMap<String, (&Vec<Cell>, [usize; 2])> = BTreeMap::new();
            for (i, f) in [p, n].iter().enumerate() { for (j, c, q) in count(&f.r[k]) { m.entry(j).or_insert((c, [0, 0])).1[i] = q } }
            for (c, [x, y]) in m.into_values() { if x != y { rows.push(vec![s(&n.no), s(&n.zone), s(name), c[0].clone(), s(&c[1..].iter().map(Cell::show).collect::<Vec<_>>().join(" / ")), s(&p.date), Cell::N(x as f64), s(&n.date), Cell::N(y as f64), s(if x == 0 { "新版才有" } else if y == 0 { "新版沒有" } else { "數量不同" })]) } }
        } }
        sum.push(("新舊版差異".into(), rows.len())); sheets.push(Sheet { name: "新舊版差異".into(), head: heads(&["圖號", "棟別", "類別", "編號", "尺寸／高程", "舊版日期", "舊版標註數", "新版日期", "新版標註數", "結果"]), rows });
    }
    for (name, f) in &cur { for b in &f.bad { chk.push(vec![s(name), s(""), s(&format!("認不出的標註：{b}"))]) } }
    let bars: Vec<(&str, &Rebar)> = files.iter().filter_map(|f| if let Kind::Rebar(r) = &f.kind { Some((f.name.as_str(), r)) } else { None }).collect();
    for (name, f) in &bars {
        let pre = if bars.len() > 1 { f.floor.as_str() } else { "" };
        let (oth, used): (Vec<&Row>, Vec<&Row>) = f.rows.iter().partition(|r| r.other);
        let mut gs: BTreeMap<String, Vec<&Row>> = BTreeMap::new(); for r in &used { gs.entry(format!("{}{}", r.z, if r.big { "大梁" } else { "小梁" })).or_default().push(r) }
        for (k, mut l) in gs { l.sort_by(|a, b| nat(&a.n, &b.n).then_with(|| nat(&num(a.x), &num(b.x)))); sheets.push(Sheet { name: cut(&format!("{pre}{k}"), 31), head: heads(&HEAD), rows: l.iter().map(|r| r.v.clone()).collect() }) }
        if !oth.is_empty() { let mut h = vec!["圖上標示樓層", "棟別"]; h.extend(HEAD); sheets.push(Sheet { name: cut(&format!("{pre}其他樓層的梁"), 31), head: heads(&h), rows: oth.iter().map(|r| { let mut v = vec![s(&r.fl), s(&r.z)]; v.extend(r.v.iter().cloned()); v }).collect() }) }
        sum.push((format!("{} 梁配筋", f.floor), used.len())); if !oth.is_empty() { sum.push(("其他樓層的梁（未計入）".into(), oth.len())) }
        for r in &used { for w in &r.warn { chk.push(vec![s(name), s(&r.n), s(w)]) } }
        notes.push("梁配筋：試用中，請抽查對圖再使用。圖上同編號的梁可能只畫一次，支數以平面圖為準。".into()); notes.push("梁配筋：兩端沒標的支數、箍筋間距，用中間的值補；搭接處固定填 10；帽蓋、搭接、Ldh 圖上沒有，留空。".into());
    }
    let (ext, ban) = (re(r"(?i)\.(dwg|dxf)$"), re(r"[\\/*?:\[\]]")); let mut text = false;
    for f in files { if let Kind::Text(r) = &f.kind { text = true; sheets.push(Sheet { name: cut(&ban.replace_all(&format!("文字_{}", ext.replace(&f.name, "")), " "), 28), head: heads(&["圖層", "文字", "X", "Y"]), rows: r.clone() }); sum.push((format!("{} 文字", f.name), r.len())) } }
    if text { notes.push("認不出構件的圖（例如剖面圖），只列出圖上全部文字和位置。".into()) }
    if !cur.is_empty() { notes.push("標註數是圖上標籤的個數，不等於實際支數，不能用來計價。".into()) }
    if !chk.is_empty() { sum.push(("要人工確認".into(), chk.len())); sheets.push(Sheet { name: "要人工確認".into(), head: heads(&["檔案", "編號", "原因"]), rows: chk }) }
    let mut seen = HashSet::new(); for h in &mut sheets { let (mut n, mut i) = (h.name.clone(), 2); while !seen.insert(n.to_lowercase()) { n = format!("{}_{i}", cut(&h.name, 28)); i += 1 } h.name = n }
    let mut rows: Vec<Vec<Cell>> = files.iter().map(|f| { let l: Vec<&str> = match &f.kind { Kind::Form(m) => vec![&f.name, &m.no, &m.zone, &m.date], _ => vec![&f.name] }; vec![s("檔案"), s(&l.into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join("　"))] }).collect();
    rows.extend(sum.iter().map(|x| vec![s(&format!("數量：{}", x.0)), Cell::N(x.1 as f64)])); rows.extend(notes.iter().map(|n| vec![s("注意"), s(n)]));
    sheets.insert(0, Sheet { name: "說明".into(), head: heads(&["項目", "內容"]), rows });
    Built { sheets, sum, notes }
}
/// 給網頁的摘要：數量、注意事項、要帶入後台的梁
pub fn summary(files: &[File], b: &Built) -> Value {
    let beams: Vec<Value> = files.iter().filter_map(|f| { let Kind::Rebar(r) = &f.kind else { return None }; let u = || r.rows.iter().filter(|r| !r.other);
        Some(json!({"name": f.name, "floor": r.floor, "rows": u().map(|r| json!({"block": cut(&r.z, 1), "big": r.big, "v": r.v.iter().map(Cell::value).collect::<Vec<_>>()})).collect::<Vec<_>>(),
            "warn": u().filter(|r| !r.warn.is_empty() || r.z.is_empty()).map(|r| format!("{}：{}", r.n, if r.warn.is_empty() { "分不出棟別".into() } else { r.warn.join("、") })).collect::<Vec<_>>()})) }).collect();
    json!({"sum": b.sum, "notes": b.notes, "beams": beams})
}
