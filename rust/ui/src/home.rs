//! 首頁
use crate::{dom::*, host::*};
use wasm_bindgen::JsValue;

const ST: [(char, &str, &str); 4] = [('n', "未檢查", "var(--grey-800)"), ('i', "有缺漏", "var(--chart-orange)"), ('x', "不符設計", "var(--bad-400)"), ('k', "已完成", "var(--ok-500)")];
fn color(s: char) -> &'static str { ST.iter().find(|x| x.0 == s).unwrap().2 }
/// 有做就至少 1%，全部做完才會是 100%
fn pct(d: usize, n: usize) -> String { format!("{}%", if n == 0 || d == 0 { 0.0 } else if d >= n { 100.0 } else { (d as f64 / n as f64 * 100.0).round().clamp(1.0, 99.0) }) }
fn view(v: &str) { call("view", &[v.into()]); }

fn sec(id: &str, t: &str, big: &str, sub: Vec<Result<El, String>>, bar: Option<f64>, btns: Vec<El>) -> El {
    let p = if sub.is_empty() { None } else { let mut p = el("p").c("sub num"); for s in sub { p = match s { Ok(e) => p.k(e), Err(t) => p.k(t) } } Some(p) };
    el("section").c("card pad hcard").a("id", id).k((txt("h2", t).c("section-title"), txt("p", big).c("num hbig"),
        bar.map(|b| el("div").c("prog").a("aria-hidden", "true").css("margin:2px 0 0").k(el("i").css(&format!("width:{b}%")))), p,
        el("div").c("row").css("gap:8px;margin-top:auto;padding-top:6px").k(btns)))
}
fn go(t: &str, v: &'static str, main: bool) -> El { btn(if main { "btn btn-primary" } else { "btn btn-soft" }, move || view(v)).t(t) }

pub fn draw() {
    let f = call("pf", &[]).str(); let s = |v: &str| JsValue::from_str(v);
    let u = call("upF", &[s(&f)]).str(); let hu = floors().contains(&u); let hp = if hu { &u } else { &f };
    let (xd, xe, ie, block) = (global("XD"), global("XE"), global("IE"), gs("B"));
    let bm = has_beams(&u) && gs("F") == u;
    let part = global("PART"); let is_l = |k: &str| call("isL", &[s(k)]).yes();
    let fk = |k: &str| if !is_l(k) { f.clone() } else if hu { u.clone() } else { String::new() };
    let beams = if bm { global("beams").list() } else { vec![] };
    let mine: Vec<&J> = beams.iter().filter(|b| b.g("d").s("block") == block).collect();
    let nb = |c: char| mine.iter().filter(|b| stat(b) == c).count();
    let x = xd.g("parts").g(&f);
    // 這一層的兩張平面圖（11F、12F）合在一起算
    let pair = |k: &str| -> Option<Vec<(J, String)>> { let a = xd.g(k); if !a.g(&f).yes() { return None } let mut l: Vec<(J, String)> = a.g(&f).list().into_iter().map(|o| (o, f.clone())).collect(); if hu { l.extend(a.g(&u).list().into_iter().map(|o| (o, u.clone()))) } l.retain(|o| o.0.s("block") == block); Some(l) };
    let pts = pair("pts"); let open: Vec<&(J, String)> = pts.iter().flatten().filter(|o| o.0.s("st") == "待改善").collect();
    let fu = if hu { format!("{f}、{u}") } else { f.clone() };

    // 平面圖：長條是梁、方塊是柱
    let to = if bm { "" } else { "柱" };
    let mut map = btn("hmap", move || if to.is_empty() { view("fill") } else { set("KIND", to); view("part") }).a("aria-label", &format!("打開 {f} {block} 平面圖"));
    let p = global("plans").g(hp);
    if p.yes() && p.str() != "none" {
        let mk = |b: &J, c: &str, off: bool, k: &str| { let v: Vec<f64> = b.list().iter().map(J::num).collect(); el("i").c(&format!("mk {k}{}", if off { " off" } else { "" })).css(&format!("left:{}%;top:{}%;width:{}%;height:{}%;--c:{c}", v[0] + v[2] / 2.0, v[1] + v[3] / 2.0, v[2], v[3])) };
        let mut sh = el("span").c("sheet").css("display:block").k(el("img").a("src", &p.str()).a("alt", ""));
        if bm { let bb = call("bboxes", &[]); for b in &beams { let d = b.g("d"); let r = bb.g(&d.s("id")); if r.yes() { sh = sh.k(mk(&r, color(stat(b)), d.s("block") != block, "")) } } }
        if x.yes() {
            let (gx, gy, rec) = (global("GX"), global("GY"), x.g("list").list());
            for c in x.g("cols").list() { let (n, b) = (c.s("name"), c.s("block")); let r = rec.iter().find(|r| r.s("kind") == "柱" && r.s("name") == n && r.s("block") == b); let bx = call("colBox", &[gy.g(&c.s("gy")).0, gx.g(&c.s("gx")).0]); sh = sh.k(mk(&bx, color(r.map_or('n', pst)), b != block, "")) }
        }
        for (o, of) in &open { let b = call("tgBox", &[o.g("tg").0, s(of)]); if b.yes() { sh = sh.k(mk(&b, "var(--bad-500)", false, "bay")) } sh = sh.k(el("i").c("dot pt").css(&format!("left:{}%;top:{}%", o.s("x"), o.s("y")))) }
        map = map.k(sh)
    } else { map = map.k(txt("span", if p.str() == "none" { "這一層沒有平面圖" } else { "平面圖讀取中" }).c("sub pad").css("display:block")) }
    let key = el("div").c("key sub").css("padding:0 16px 14px").k((ST.iter().map(|x| el("span").k((el("i").css(&format!("--c:{}", x.2)), x.1))).collect::<Vec<_>>(), el("span").k((el("i").c("rd"), "巡查待改善")), txt("span", &format!("長條是 {}梁，方塊是 {f} 柱", if hu { format!("{u}L ") } else { String::new() }))));
    let plan = el("section").c("card hplan").css("overflow:hidden").k((map, key));

    let beam = if bm {
        let left = [('x', "和設計不符"), ('i', "還沒填完"), ('n', "未檢查")].iter().filter(|c| nb(c.0) > 0).map(|&(c, t)| Ok(btn("lnk hst", move || { call("fillBy", &[c.to_string().into()]); }).k(format!("{t} {} 支", nb(c))))).collect();
        sec("hBeam", &format!("梁鋼筋自檢　{u}L"), &format!("已完成 {}／{} 支", nb('k'), mine.len()), left, Some(if mine.is_empty() { 0.0 } else { nb('k') as f64 / mine.len() as f64 * 100.0 }), vec![go("填表", "fill", true), btn("btn btn-soft", || { set("PHK", "梁"); view("photo") }).t("照片表")])
    } else { sec("hBeam", "梁鋼筋自檢", &format!("還沒有 {} 的梁資料", if u == "PRF" { "屋突頂".into() } else { format!("{u}L") }), vec![Err(format!("有資料的樓層：{}", global("floors").strs().iter().map(|x| format!("{x}L")).collect::<Vec<_>>().join("、")))], None, vec![]) };

    let rows: Vec<El> = part.keys().into_iter().map(|k| {
        let (p, g) = (part.g(&k), fk(&k)); let ready = !g.is_empty() && xd.g("parts").g(&g).yes();
        let all = if ready { call("pall", &[s(&k), s(&g)]).list() } else { vec![] }; let (n, d) = (all.len(), all.iter().filter(|i| pst(&i.g("rec")) == 'k').count());
        let draft = p.g("draft").yes(); let kk = k.clone();
        let tag = if draft { Some(txt("span", "試用中").c("try")) } else if !g.is_empty() { Some(txt("span", &call("flr", &[s(&g), s(&k)]).str()).c("kfl num")) } else { None };
        btn("kbtn", move || { set("KIND", kk.as_str()); view("part") }).k((txt("b", &p.s("t")).k(tag), if !g.is_empty() && !ready && xe.g(&g).yes() { Some(txt("span", "讀取失敗").c("sub")) } else { None },
            if draft { None } else { Some(el("span").c("kpr").k((el("i").c("kbar").k(el("i").css(&format!("width:{}%", if n > 0 { d as f64 / n as f64 * 100.0 } else { 0.0 }))), txt("span", &if g.is_empty() { "—".into() } else if ready { pct(d, n) } else { "…".into() }).c("num")))) }))
    }).collect();
    let parts = el("section").c("card pad hcard").a("id", "hPart").k((txt("h2", "柱、版、模板").c("section-title"), el("div").c("krow").k(rows)));

    let insp = { let l = pair("insp"); let n = |t: &str| l.iter().flatten().filter(|r| r.0.g("chk").s("st") == t).count(); let (bx, un, all) = (n("有缺失"), n("未完成"), l.as_ref().map_or(0, |l| l.len()));
        let big = if l.is_none() { if ie.g(&f).yes() { "讀取失敗".into() } else { "讀取中".into() } } else if bx > 0 { format!("有缺失 {bx} 份") } else { format!("查驗紀錄 {all} 份") };
        let sb = if l.is_none() { vec![] } else { vec![Err(format!("{}{}", if bx > 0 { format!("共 {all} 份") } else { "柱、牆、梁、版鋼筋、混凝土澆置".into() }, if un > 0 { format!("　還沒填完 {un} 份") } else { String::new() }))] };
        sec("hInsp", &format!("監造查驗　{fu}"), &big, sb, None, vec![go(if all > 0 { "打開查驗表" } else { "開始查驗" }, "insp", true)]) };
    let walk = { let (big, sb) = match &pts { Some(l) => (format!("待改善 {} 項", open.len()), vec![Err(format!("已改善 {} 項", l.len() - open.len()))]), None => (if xe.g(&f).yes() { "讀取失敗" } else { "讀取中" }.into(), vec![]) }; sec("hPt", &format!("平面圖巡查　{fu}"), &big, sb, None, vec![go("打開平面圖", "pt", true)]) };
    let tools = el("section").c("card pad hcard").a("id", "hTool").k((txt("h2", "工具箱").c("section-title"), el("div").c("row").css("gap:8px;flex-wrap:wrap;margin-top:4px").k(crate::tools::LIST.iter().map(|&(k, t)| btn("btn btn-soft", move || { set("TOOL", k); view("tool") }).t(t)).collect::<Vec<_>>())));

    let main = El(find("main").unwrap());
    main.fill((call("tipBar", &[]).0.dyn_into_node(), call("xpicks", &[s(&format!("億載安居　{f} {block}"))]).0.dyn_into_node(), el("div").c("hgrid").k((plan, beam, parts, insp, walk, tools))));

    // 還沒讀到的資料，讀完會重畫
    if !x.yes() { call("xneed", &[s(&f)]); }
    if hu && !xd.g("parts").g(&u).yes() { call("xneed", &[s(&u)]); }
    for g in [Some(&f), if hu { Some(&u) } else { None }].into_iter().flatten() { if !xd.g("insp").g(g).yes() && !ie.g(g).yes() { call("ineed", &[s(g)]); } }
    if p.0.is_undefined() || p.0.is_null() { call("plan1", &[s(hp)]); }
}
trait AsNode { fn dyn_into_node(self) -> Option<web_sys::Node>; }
impl AsNode for JsValue { fn dyn_into_node(self) -> Option<web_sys::Node> { use wasm_bindgen::JsCast; self.dyn_into().ok() } }
