//! 鋼筋快查：長度和彎鉤（圖號 S7-01）、查配筋、算重量
use crate::{dom::*, host::*, tools};
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::JsValue;

/// CNS 560 竹節鋼筋：號數、稱呼、直徑 mm、斷面積 cm²、單位重 kg/m
const REBAR: [(&str, &str, f64, f64, f64); 9] = [("#3", "D10", 9.53, 0.7133, 0.56), ("#4", "D13", 12.7, 1.267, 0.994), ("#5", "D16", 15.9, 1.986, 1.56), ("#6", "D19", 19.1, 2.865, 2.25), ("#7", "D22", 22.2, 3.871, 3.04), ("#8", "D25", 25.4, 5.067, 3.98), ("#9", "D29", 28.7, 6.469, 5.08), ("#10", "D32", 32.2, 8.143, 6.39), ("#11", "D36", 35.8, 10.07, 7.9)];
#[derive(Clone)] struct Len { m: String, b: String, c: f64, y: f64, lw: bool, ep: bool, ok: bool }
#[derive(Clone)] struct W { b: String, l: String, n: String }
#[derive(Default)] struct S { tab: Option<&'static str>, q: String, w: Vec<W>, len: Option<Len>, all: bool }
thread_local!(static ST: RefCell<S> = RefCell::default());
fn st<T>(f: impl FnOnce(&mut S) -> T) -> T { ST.with(|s| f(&mut s.borrow_mut())) }

pub fn draw(bx: &El) {
    let cur = st(|s| s.tab.unwrap_or("len"));
    let b = bx.clone().k(seg(&opts(&[("len", "長度、彎鉤"), ("find", "查配筋"), ("kg", "算重量")]), cur, "鋼筋快查", |x| { let t = match x { "find" => "find", "kg" => "kg", _ => "len" }; st(|s| s.tab = Some(t)); tools::draw() }));
    match cur { "find" => search(b), "kg" => weight(b), _ => length(b) }
}
fn table(rows: Vec<(&str, String)>) -> El { el("div").c("table-wrap").css("border-radius:16px").k(el("table").c("table std").k(el("tbody").k(rows.into_iter().filter(|r| !r.1.is_empty()).map(|r| el("tr").k((txt("td", r.0), txt("td", &r.1).c("num")))).collect::<Vec<_>>()))) }

/* ---- 查配筋 ---- */
fn search(bx: El) {
    let f = call("pf", &[]).str();
    let q = el("input").c("input").a("id", "tq").a("type", "search").a("value", &st(|s| s.q.clone())).a("placeholder", "梁或柱編號，例 B7-1、g2、CA12").a("autocomplete", "off").a("autocapitalize", "off").a("aria-label", "梁或柱編號");
    let out = el("div").c("grid bks").a("id", "tqOut");
    let run = { let (q, out, f) = (q.clone(), out.clone(), f.clone()); Rc::new(move || { let v = value(&q); st(|s| s.q = v.clone()); found(&out, &f, &v) }) };
    let r = run.clone(); let q = q.on("input", move || r());
    if !global("XD").g("parts").g(&f).yes() { let (r, f2, p) = (run.clone(), f.clone(), call("xneed", &[f.as_str().into()])); wasm_bindgen_futures::spawn_local(async move { let _ = p.wait().await; if tools::here("bar") && call("pf", &[]).str() == f2 { r() } }) }
    let _ = bx.k(card("查配筋").k((el("div").c("row").css("gap:8px;margin:10px 0;flex-wrap:wrap").k(tools::floor_seg()), q, &out)));
    run()
}
fn found(out: &El, f: &str, q: &str) {
    let x = global("XD").g("parts").g(f); let k: String = q.to_uppercase().chars().filter(|c| !c.is_whitespace()).collect();
    if k.is_empty() { return out.fill(sub(&format!("{f}{}", if has_beams(f) { " 有梁和柱的配筋資料。" } else { " 有柱的配筋資料，梁的資料還沒匯入這一層。" }))) }
    let cur = gs("F") == f;
    // 有完全相同的編號就只列那一支
    let pick = |l: Vec<J>, name: &dyn Fn(&J) -> String, id: &dyn Fn(&J) -> bool| -> Vec<J> { let l: Vec<J> = l.into_iter().filter(|b| name(b).to_uppercase().starts_with(&k) || id(b)).collect(); if l.iter().any(|b| name(b).to_uppercase() == k) { l.into_iter().filter(|b| name(b).to_uppercase() == k).collect() } else { l } };
    let bm = pick(if cur { global("beams").list() } else { vec![] }, &|b| b.g("d").s("beam"), &|b| b.g("d").s("id") == k);
    let cl = pick(x.g("cols").list(), &|c| c.s("name"), &|_| false); let n = bm.len() + cl.len();
    if n == 0 { return out.fill(sub(&if !cur && has_beams(f) || !x.yes() { "資料讀取中".into() } else { format!("找不到「{}」", q.trim()) })) }
    let head = |t: String| txt("b", &t).css("font-size:16px;color:var(--ink)");
    let cols: Vec<El> = cl.iter().take(12).map(|c| { let d = c.g("d"); el("div").c("svr").k((head(format!("{}　{}　X{}/Y{}", c.s("name"), c.s("block"), c.s("gx"), c.s("gy"))), table(vec![("主筋", d.s("main")), ("圍束區箍筋", d.s("co")), ("一般區箍筋", d.s("ti")), ("彎鉤長度 #4", "≧ 11.5 公分".into()), ("保護層", "≧ 4 公分".into()), ("第一箍距版上", "≦ 5 公分".into())]))) }).collect();
    let beams: Vec<El> = bm.iter().take(12).map(|b| {
        let d = b.g("d"); let g = |k: &str| d.s(k); let or = |v: String| if v.is_empty() { "無".to_string() } else { v };
        let cut = |l: &str, r: &str| if g(l).is_empty() && g(r).is_empty() { String::new() } else { format!("左 {}、右 {} 公分", or(g(l)), or(g(r))) };
        let bar = |b: &str, p: &str| format!("{}　左 {}、中 {}、右 {} 支", g(b), g(&format!("{p}L")), g(&format!("{p}M")), g(&format!("{p}R")));
        let (bl, id) = (g("block"), g("id"));
        el("div").c("svr").k((head(format!("{}　{}　{}", g("beam"), g("block"), loc(b))), table(vec![("上層筋", bar("topBar", "t")), ("下層筋", bar("botBar", "b")), ("箍筋 cm", format!("左 {}、中 {}、右 {}", g("sL"), g("sM"), g("sR"))), ("腹筋", if g("webBar").is_empty() { String::new() } else { format!("{}　{} 支", g("webBar"), g("webN")) }), ("上層斷筋", cut("tcL", "tcR")), ("下層斷筋", cut("bcL", "bcR")), ("搭接長度", format!("頂層 ≧ {}、下層 ≧ {} 公分", g("lapT"), g("lapB"))), ("主筋入柱 Ldh", format!("≧ {} 公分", g("ldh"))), ("帽蓋", g("cap"))]),
            btn("tool", move || { set("B", bl.as_str()); call("save_", &[]); call("fixAt", &[id.as_str().into()]); }).css("justify-self:start").k((ic("clip"), "打開這支梁的自檢"))))
    }).collect();
    out.fill((cols, beams, if n > 12 { Some(sub(&format!("符合的有 {n} 筆，請輸入完整編號"))) } else { None }))
}

/* ---- 算重量 ---- */
fn weight(bx: El) {
    st(|s| if s.w.is_empty() { s.w.push(W { b: "#4".into(), l: String::new(), n: String::new() }) });
    let (wt, tot) = (el("div").c("grid").css("gap:8px;margin-top:12px"), el("p").c("hbig num").a("id", "wTot").css("margin-top:12px"));
    rows(&wt, &tot); let (w, t) = (wt.clone(), tot.clone());
    let more = btn("tool", move || { st(|s| { let b = s.w[s.w.len() - 1].b.clone(); s.w.push(W { b, l: String::new(), n: String::new() }) }); rows(&w, &t) }).css("margin-top:8px").k("再加一列");
    let _ = bx.k((card("算重量").k((&wt, more, &tot)), card("鋼筋號數").k((el("div").c("table-wrap").css("border-radius:16px;margin-top:10px").k(el("table").c("table std").k((el("thead").k(el("tr").k(["號數", "稱呼", "直徑 mm", "斷面積 cm²", "單位重 kg/m"].map(|t| txt("th", t)).to_vec())),
        el("tbody").k(REBAR.iter().map(|r| el("tr").k([r.0.to_string(), r.1.into(), r.2.to_string(), r.3.to_string(), r.4.to_string()].map(|v| txt("td", &v).c("num")).to_vec())).collect::<Vec<_>>())))), sub("依 CNS 560 標稱值。").css("margin-top:8px")))));
}
fn total(wt: &El, tot: &El) {
    let n = |t: &str| { let v = J(t.into()).num(); if v.is_nan() { 0.0 } else { v } };
    let k: Vec<f64> = st(|s| s.w.iter().map(|r| REBAR.iter().find(|x| x.0 == r.b).map_or(0.0, |x| x.4) * n(&r.l) * n(&r.n)).collect()); let s: f64 = k.iter().sum();
    let fix = |v: f64, d: u8| js_sys::Number::from(v).to_fixed(d).map(String::from).unwrap_or_default();
    tot.0.set_text_content(Some(&format!("合計 {}", if s >= 1000.0 { format!("{} 公噸", fix(s / 1000.0, 3)) } else { format!("{} 公斤", fix(s, 1)) })));
    if let Ok(l) = wt.0.query_selector_all(".wk") { for (i, v) in k.iter().enumerate() { if let Some(e) = l.item(i as u32) { e.set_text_content(Some(&format!("{} kg", fix(*v, 1)))) } } }
}
fn rows(wt: &El, tot: &El) {
    let w = st(|s| s.w.clone()); let many = w.len() > 1;
    wt.fill(w.iter().enumerate().map(|(i, r)| {
        let sel = el("select").c("input").a("aria-label", "號數").k(REBAR.iter().map(|x| txt("option", x.0).a("value", x.0)).collect::<Vec<_>>()); J(js(&sel)).set("value", r.b.as_str());
        let (e, a, b) = (sel.clone(), wt.clone(), tot.clone()); let sel = sel.on("change", move || { st(|s| s.w[i].b = value(&e)); total(&a, &b) });
        let inp = |v: &str, p: &str, len: bool| { let x = el("input").c("input num").a("inputmode", "decimal").a("value", v).a("placeholder", p).a("aria-label", p); let (e, a, b) = (x.clone(), wt.clone(), tot.clone()); x.on("input", move || { let v = value(&e); st(|s| if len { s.w[i].l = v } else { s.w[i].n = v }); total(&a, &b) }) };
        let (a, b) = (wt.clone(), tot.clone());
        el("div").c("wrow").k((sel, inp(&r.l, "長度 m", true), inp(&r.n, "支數", false), el("span").c("wk num"), if many { Some(btn("tool", move || { st(|s| { s.w.remove(i); }); rows(&a, &b) }).a("aria-label", "刪除這列").k(ic("trash"))) } else { None }))
    }).collect::<Vec<_>>());
    total(wt, tot)
}

/* ---- 長度、彎鉤：數字在頁面的 S7 表，這裡只算倍數 ---- */
fn grade(y: f64) -> &'static str { if y == 2800.0 { "SD280" } else if y == 4200.0 { "SD420W" } else { "SD490W" } }
fn made(b: &str, y: f64) -> bool { if y == 2800.0 { b == "#3" } else if y == 5000.0 { global("S7").g("big").g("hi").strs().iter().any(|x| x == b) } else { true } }
struct L7 { ld: f64, ldt: f64, ls: f64, lst: f64, ldh: f64 }
fn s7(q: &Len, b: &str) -> L7 { let v = call("s7", &[q.m.as_str().into(), b.into(), q.c.into(), q.y.into()]); let n = |k: &str| v.g(k).0.as_f64().unwrap_or(0.0); L7 { ld: n("Ld"), ldt: n("LdT"), ls: n("Ls"), lst: n("LsT"), ldh: n("Ldh") } }
fn up(x: f64, k: f64) -> String { (x * k - 1e-9).ceil().to_string() }
fn fig(k: char) -> El {
    let p = match k { 'a' => ["M146 16H56A26 26 0 0 0 30 42", "M30 42V90"], 'b' => ["M146 16H52A20 20 0 0 0 52 56", "M52 56H96"], _ => ["M146 16H56A22 22 0 0 0 40.4 53.6", "M40.4 53.6L72 85"] };
    let w = el("span").c("rqf").a("aria-hidden", "true"); w.0.set_inner_html(&format!(r##"<svg viewBox="0 0 150 96" fill="none" stroke-width="7" stroke-linecap="round" stroke-linejoin="round"><path d="{}" stroke="#8a9496"/><path d="{}" stroke="var(--brand-500)"/></svg>"##, p[0], p[1])); w
}
fn length(bx: El) {
    if st(|s| s.len.is_none()) {
        let mut q = Len { m: "梁".into(), b: "#10".into(), c: 280.0, y: 4200.0, lw: false, ep: false, ok: true };
        let raw = call_store("rq"); if let Ok(o) = js_sys::JSON::parse(&raw) { let o = J(o); let (m, b) = (o.s("m"), o.s("b")); if fc().contains(&o.n("c")) && ["柱", "梁", "版", "牆"].contains(&m.as_str()) && REBAR.iter().any(|r| r.0 == b) { q.m = m; q.b = b; q.c = o.n("c"); q.y = o.n("y") } }
        st(|s| s.len = Some(q));
    }
    let (l, r) = (el("section").c("card pad rqc").a("id", "rqIn"), el("div").c("grid").a("id", "rqOut").css("gap:14px"));
    let _ = bx.k(el("div").c("rq").k((&l, &r))); show(&l, &r)
}
fn call_store(k: &str) -> String { let s = global("store"); J(js_sys::Function::from(s.g("get").0).call1(&s.0, &k.into()).unwrap_or(JsValue::NULL)).str() }
fn fc() -> Vec<f64> { global("S7FC").list().iter().map(J::num).collect() }
fn change(l: &El, r: &El, f: impl FnOnce(&mut Len)) {
    let mut q = st(|s| s.len.clone().unwrap()); f(&mut q); if !made(&q.b, q.y) { q.y = 4200.0 }
    let o = J(js_sys::Object::new().into()); o.set("m", q.m.as_str()); o.set("b", q.b.as_str()); o.set("c", q.c); o.set("y", q.y);
    let s = global("store"); let _ = js_sys::Function::from(s.g("set").0).call2(&s.0, &"rq".into(), &js_sys::JSON::stringify(&o.0).map(JsValue::from).unwrap_or(JsValue::NULL));
    st(|s| s.len = Some(q)); show(l, r)
}
fn show(l: &El, r: &El) {
    let q = st(|s| s.len.clone().unwrap()); let i = REBAR.iter().position(|x| x.0 == q.b).unwrap(); let b = REBAR[i]; let v = s7(&q, &q.b);
    let k1 = (if q.lw { 1.3 } else { 1.0 }) * (if q.ep { 1.2 } else { 1.0 }); let k2 = k1 * (if q.ok { 1.0 } else { 1.3 }); let top = q.m == "梁" || q.m == "版"; let none = v.ls == 0.0; let hi = q.y == 5000.0;
    // 左邊：條件
    let grp = |t: &str, sb: &str, list: Vec<(String, String, String, bool)>, cur: String, key: char, cls: &str| {
        el("div").c("rqg").k((el("h3").c("h3").k((t, if sb.is_empty() { None } else { Some(txt("small", sb)) })), el("div").c(&format!("rqb {cls}")).a("role", "group").a("aria-label", t).k(list.into_iter().map(|(x, name, small, off)| {
            let (a, c, id) = (l.clone(), r.clone(), format!("{key}{x}")); let (on, tag) = (x == cur, id.clone());
            btn("", move || { let x = x.clone(); change(&a, &c, |q| match key { 'm' => q.m = x, 'b' => q.b = x, 'c' => q.c = x.parse().unwrap_or(280.0), _ => q.y = x.parse().unwrap_or(4200.0) }); if let Some(n) = find(&format!("#rqIn [data-r=\"{tag}\"]")) { let o = J(js_sys::Object::new().into()); o.set("preventScroll", true); let _ = js_sys::Function::from(J(n.clone().into()).g("focus").0).call1(&n, &o.0); } })
                .a("data-r", &id).a("aria-pressed", if on { "true" } else { "false" }).flag("disabled", off).k((txt("b", &name), if small.is_empty() { None } else { Some(txt("small", &small)) }))
        }).collect::<Vec<_>>())))
    };
    let chk = |k: &'static str, t: &str, sb: &str, on: bool| { let (a, c) = (l.clone(), r.clone()); let i = el("input").a("type", "checkbox").a("data-r", k).flag("checked", on); let e = i.clone(); el("label").c("rqk").k((i.on("change", move || { let v = J(js(&e)).g("checked").yes(); change(&a, &c, |q| match k { "lw" => q.lw = v, "ep" => q.ep = v, _ => q.ok = v }) }), el("span").k((txt("b", t), txt("small", sb))))) };
    let t = |s: &str| s.to_string();
    l.fill((grp("用在哪裡", "", ["柱", "梁", "版", "牆"].iter().map(|x| (t(x), t(x), t(""), false)).collect(), q.m.clone(), 'm', "c4"), grp("鋼筋號數", "", REBAR.iter().map(|r| (t(r.0), t(r.1), t(r.0), false)).collect(), q.b.clone(), 'b', "c5"),
        grp("混凝土強度 fc'", "kgf/cm²，看結構圖一般說明", fc().iter().map(|c| (c.to_string(), c.to_string(), t(""), false)).collect(), q.c.to_string(), 'c', "c6"),
        grp("鋼筋強度 fy", "kgf/cm²", [2800.0, 4200.0, 5000.0].iter().map(|&y| (y.to_string(), t(grade(y)), y.to_string(), !made(&q.b, y))).collect(), q.y.to_string(), 'y', "c3"),
        el("details").c("rqd").flag("open", q.lw || q.ep).k((txt("summary", "特殊條件（一般不用改）"), chk("lw", "輕質混凝土", "長度 × 1.3", q.lw), chk("ep", "鋼筋有塗環氧樹脂", "長度 × 1.2", q.ep)))));
    // 右邊：結果
    let val = |t: &str, x: f64, k: f64, hot: bool| el("div").c(if hot { "rqv hot" } else { "rqv" }).k((txt("span", t), if x > 0.0 { el("p").k((txt("b", &up(x, k)).c("num"), " 公分")) } else { el("p").k(txt("b", "—")) }, txt("small", &if x == 0.0 { "圖上沒有".into() } else if k > 1.0 { format!("圖上 {x} × {}", (k * 100.0).round() / 100.0) } else { format!("約 {} db", (x * 10.0 / b.2).round()) }).c("num")));
    let card = |c: &str, t: &str, s: &str| el("article").c(&format!("card pad rqa {c}")).k(el("h3").c("section-title").k((t, if s.is_empty() { None } else { Some(txt("small", s)) })));
    let first = |x: f64, d: f64| if x == 0.0 { 0.0 } else if hi { (x / 1.3).ceil().max(30.0) } else { d.max(30.0) }; let (a, at) = (first(v.ls, v.ld), first(v.lst, v.ldt));
    let head = txt("p", &format!("{}　{}（{}）　直徑 {} mm　fc' {}　fy {}", q.m, b.1, q.b, b.2, q.c, q.y)).c("rqs num").a("role", "status");
    let miss = if none { Some(notice("notice", &format!("S7-01 上沒有「{}」用 {}、fy {}{} 的伸展和搭接長度，請問設計單位。彎鉤還是查得到。", q.m, q.b, q.y, if hi && q.c < 280.0 { format!("、fc' {}", q.c) } else { String::new() }))) } else { None };
    let two = |x: f64, xt: f64| el("div").c("rq2").k((val("一般", x, k1, false), if top { Some(val("頂層筋", xt, k1, true)) } else { None }));
    let c1 = if none { None } else { Some(card("c1", "受拉伸展長度 Ld", "直的鋼筋錨定進去的長度").k(two(v.ld, v.ldt))) };
    let c2 = if none { None } else { Some(card("c2", "受拉搭接長度（乙級）", "圖說沒有特別註明就用這個").k((two(v.ls, v.lst),
        txt("p", &format!("甲級搭接：一般 {}{} 公分。{}", up(a, k1), if at > 0.0 { format!("、頂層 {}", up(at, k1)) } else { String::new() }, if q.m == "柱" { "要柱筋應力不超過 0.5 fy、同一斷面搭接不到 50%，而且錯開至少 Ld，並經設計單位確認。" } else { "要配筋量是需要量的兩倍以上、同一處搭接不到 50%，並經設計單位確認。" })).c("sub num"),
        if q.m == "梁" && i >= 4 { Some(txt("p", &format!("梁筋保護層 4 公分以上、搭接處淨間距大於 2 db，而且位置符合圖 S1.02 時，可以除以 1.25：一般 {}、頂層 {} 公分。", up(v.ls / 1.25, k1), up(v.lst / 1.25, k1))).c("sub num")) } else { None }))) };
    let note = if top && !none { Some(txt("p", &format!("頂層筋：水平鋼筋下面一次澆置的混凝土超過 30 公分，例如梁的上層筋。{}", if q.m == "版" { "版厚 30 公分以下用「一般」。" } else { "" })).c("sub rqn")) } else { None };
    let odd = q.y == 4200.0 && q.c == 210.0 && (q.b == "#10" || q.b == "#11");
    let c3 = card("c3", "彎鉤伸展長度 Ldh", "從柱面量到彎鉤外緣").k((el("div").c("rq2 one").k(val(if q.ok { "標準" } else { "保護層不夠" }, v.ldh, k2, !q.ok)), chk("ok", "側面保護層大於 6.5 公分，90° 尾段在圍束區內、保護層大於 5 公分", "沒做到就取消勾選，長度 × 1.3", q.ok), if odd { Some(notice("notice", "圖上這個數字比 fc' 245 的還短，照理應該更長，請先問設計單位再用。")) } else { None }));
    let h = global("S7").g("hook").g(&q.b).strs(); let stir = h.len() > 5;
    let hook = |t: &str, k: char, n: [usize; 3], on: bool| el("div").c("rqh").k((fig(k), el("div").k((txt("b", t), if on { vec![el("p").k(("直線段 ", txt("b", &h[n[0]]).c("num"), " 公分")), txt("p", &format!("整個彎鉤 {} 公分　彎曲內徑 {} 公分", h[n[2]], h[n[1]])).c("sub num")] } else { vec![sub("圖上沒有這個號數")] }))));
    let c4 = card("c4", "標準彎鉤", "直線段是彎完後那一段；整個彎鉤從外緣量到端點").k(el("div").c("rqhs").k((hook("主筋 90°", 'a', [0, 2, 3], true), hook("主筋 180°", 'b', [1, 2, 4], true), hook("箍筋 90°", 'a', [5, 7, 8], stir), hook("箍筋 135°", 'c', [6, 7, 9], stir))));
    let far = "也不能小於粗粒料的 1.33 倍"; let big = i >= 4;
    let c5 = card("c5", "保護層與間距", "").k(el("div").c("table-wrap").css("border-radius:16px;margin-top:10px").k(el("table").c("table std").k(el("tbody").k([("梁、柱保護層", t("≧ 4 公分"), "量到箍筋外緣"), ("版保護層", t(if big { "≧ 4 公分" } else { "≧ 2 公分" }), if big { "D22 以上照 S7-01 用 4 公分" } else { "D22 以上要 4 公分" }), ("梁、版鋼筋淨距", format!("≧ {} 公分", (b.2.ceil() / 10.0).max(2.5)), far), ("柱、牆鋼筋淨距", format!("≧ {} 公分", ((b.2 * 1.5).ceil() / 10.0).max(4.0)), far), ("兩層筋上下淨距", t("≧ 2.5 公分"), "上下要對齊，不能錯開"), ("版、牆主筋間距", t("≧ 10 公分"), "心到心，用這張表的條件")]
        .into_iter().map(|x| el("tr").k((el("td").k((txt("b", x.0), txt("div", x.2).c("sub"))), txt("td", &x.1).c("num rqx")))).collect::<Vec<_>>()))));
    let mut hd = vec!["號數"]; if top { hd.extend(["Ld 一般", "Ld 頂層", "搭接 一般", "搭接 頂層", "Ldh"]) } else { hd.extend(["Ld", "搭接", "Ldh"]) }
    let all = el("details").c("card pad rqd").a("id", "rqAll").flag("open", st(|s| s.all)); let e = all.clone(); let all = all.on("toggle", move || { let o = J(js(&e)).g("open").yes(); st(|s| s.all = o) }).k((txt("summary", &format!("全部號數對照表（{}、fc' {}、fy {}）", q.m, q.c, q.y)), el("div").css("overflow-x:auto;margin-top:10px").k(el("table").c("table rqt").k((el("thead").k(el("tr").k(hd.iter().map(|t| txt("th", t)).collect::<Vec<_>>())),
        el("tbody").k(REBAR.iter().map(|r| { let x = s7(&q, r.0); let c = |v: f64, k: f64| txt("td", &if v > 0.0 { up(v, k) } else { "—".into() }).c("num"); let on = |v: f64| if top { Some(c(v, k1)) } else { None }; el("tr").c(if r.0 == q.b { "on" } else { "" }).k((txt("td", r.0).c("num"), c(x.ld, k1), on(x.ldt), c(x.ls, k1), on(x.lst), c(x.ldh, k2))) }).collect::<Vec<_>>()))))));
    r.fill((head, miss, c1, c2, (note, c3, c4, c5, all, txt("p", "長度抄自億載安居圖號 S7-01「錨錠與標準彎鉤詳圖」（2024/09/04），單位公分。圖面改版或現場情況不同時，以最新圖說和設計單位為準。").c("sub rqn"))))
}
