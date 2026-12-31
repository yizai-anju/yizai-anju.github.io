//! CAD 轉 Excel：圖檔只在這台手機或電腦裡讀，不會上傳；梁配筋施工圖讀出的梁資料會寫進後台。
use crate::{dom::*, host::*};
use std::cell::RefCell;
use wasm_bindgen::{closure::Closure, JsCast};
use web_sys::{MessageEvent, Worker};

thread_local! { pub static BASE: RefCell<String> = const { RefCell::new(String::new()) }; static W: RefCell<Option<Worker>> = const { RefCell::new(None) }; static URL: RefCell<String> = const { RefCell::new(String::new()) }; }
fn say(e: &El, t: &str) { e.0.set_text_content(Some(t)) }
fn names(t: &str, l: Vec<String>) -> Option<El> { if l.is_empty() { None } else { Some(txt("p", &format!("{t}{} 支：{}", l.len(), l.join("、")))) } }
#[derive(Clone)] struct Up { f: String, rows: J, n: usize, st: El, more: El }

pub fn draw(bx: &El) {
    let file = el("input").a("type", "file").a("multiple", "").a("id", "cadFile").a("aria-label", "選 CAD 檔").css("display:none"); let (st, res) = (el("p").a("id", "cadSt").a("role", "status").css("margin-top:12px"), el("div").a("id", "cadRes").c("grid").css("gap:12px;margin-top:12px"));
    let e = file.clone(); let pick = btn("btn btn-primary", move || e.0.click()).t("選 DWG／DXF（可多選）");
    let (e, s, r, b) = (file.clone(), st.clone(), res.clone(), pick.clone());
    let file = file.on("change", move || { let i = J(js(&e)); let l = js_sys::Array::from(&i.g("files").0); i.set("value", ""); if l.length() > 0 { read(&l, &s, &r, &b) } });
    let tips = ["軀體圖：列出梁、柱、版、門、窗、梁增築。", "同一張圖一起選新版和舊版，會多一頁「新舊版差異」。", "梁配筋施工圖：讀出主筋、斷筋、箍筋、腹筋，自動帶入後台的梁資料（試用中，請對圖）。", "已經有梁資料的樓層不會被改掉，只列出和圖不同的地方。", "圖檔只在這台手機或電腦裡讀，不會上傳。第一次要下載約 2 MB。"];
    let _ = bx.clone().k(card("CAD 轉 Excel").k((el("ul").c("grid").css("gap:4px;margin:8px 0 16px").k(tips.map(|t| txt("li", t)).to_vec()), pick, file, st, res)));
}
fn read(l: &js_sys::Array, st: &El, res: &El, b: &El) {
    const FAIL: &str = "讀圖程式沒有載入成功，請確認網路後再試。"; res.fill(Vec::<El>::new());
    let no: Vec<String> = l.iter().map(|f| J(f).s("name")).filter(|n| { let n = n.to_lowercase(); !n.ends_with(".dwg") && !n.ends_with(".dxf") }).collect();
    if !no.is_empty() { return say(st, &format!("只能選 .dwg 或 .dxf。壓縮檔請先解開：{}", no.join("、"))) }
    let w = W.with(|w| w.borrow().clone()).or_else(|| { let o = web_sys::WorkerOptions::new(); o.set_type(web_sys::WorkerType::Module); let w = Worker::new_with_options(&BASE.with(|b| format!("{}worker.js", b.borrow())), &o).ok(); W.with(|s| *s.borrow_mut() = w.clone()); w });
    let Some(w) = w else { return say(st, FAIL) };
    J(js(b)).set("disabled", true); let (s, r, b2) = (st.clone(), res.clone(), b.clone());
    w.set_onmessage(Some(Closure::<dyn FnMut(MessageEvent)>::new(move |e: MessageEvent| { let m = J(e.data()); if m.g("s").yes() { return say(&s, &m.s("s")) } J(js(&b2)).set("disabled", false); if m.g("e").yes() { say(&s, &m.s("e")) } else { done(&m, &s, &r) } }).into_js_value().unchecked_ref()));
    let (s, b2) = (st.clone(), b.clone()); w.set_onerror(Some(Closure::<dyn FnMut()>::new(move || { W.with(|w| *w.borrow_mut() = None); J(js(&b2)).set("disabled", false); say(&s, FAIL) }).into_js_value().unchecked_ref()));
    say(st, "準備讀圖程式…"); let _ = w.post_message(l);
}
fn done(m: &J, st: &El, res: &El) {
    let bad = m.g("bad").strs(); say(st, &if bad.is_empty() { "讀好了。".into() } else { format!("讀好了，這幾份讀不出來：{}", bad.join("、")) });
    let o = web_sys::BlobPropertyBag::new(); o.set_type("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet");
    let url = web_sys::Blob::new_with_u8_array_sequence_and_options(&js_sys::Array::of1(&m.g("x").0), &o).and_then(|b| web_sys::Url::create_object_url_with_blob(&b)).unwrap_or_default();
    URL.with(|u| { let old = u.replace(url.clone()); if !old.is_empty() { let _ = web_sys::Url::revoke_object_url(&old); } });
    let up = el("div").a("id", "cadUp").c("grid").css("gap:12px");
    res.fill((&up, el("ul").c("grid").css("gap:6px").k(m.g("sum").list().iter().map(|s| el("li").css("display:flex;justify-content:space-between;gap:12px;border-bottom:1px solid var(--grey-200);padding:4px 0").k((txt("span", &s.at(0).str()), txt("b", &s.at(1).str()).c("num")))).collect::<Vec<_>>()),
        el("a").c("btn btn-primary").a("id", "cadDl").a("href", &url).a("download", &m.s("name")).css("text-decoration:none;justify-self:start").t("下載 Excel"), el("div").c("grid").css("gap:4px").k(m.g("notes").strs().iter().map(|n| txt("p", n)).collect::<Vec<_>>())));
    let mut seen = vec![]; for f in m.g("beams").list() { let fl = f.s("floor"); if seen.contains(&fl) { let _ = up.clone().k(txt("p", &format!("{}：同一層一次只帶入一份，請分開選。", f.s("name")))); } else { seen.push(fl); send(&f, &up) } }
}
/// 一份梁配筋施工圖：沒有梁資料的樓層直接建立，有的只列差異
fn send(f: &J, bx: &El) {
    let u = Up { f: f.s("floor"), rows: f.g("rows"), n: f.g("rows").list().len(), st: el("p").a("role", "status").c("cadUp"), more: el("div").c("grid").css("gap:8px") };
    let _ = bx.clone().k(el("section").c("grid").css("gap:8px;border-top:1px solid var(--grey-200);padding-top:12px").k((txt("h3", "帶入後台"), &u.st, &u.more)));
    let warn = f.g("warn").strs();
    if u.f.is_empty() || u.n == 0 { say(&u.st, "沒有帶入後台：讀不出樓層或梁。") } else if !warn.is_empty() { say(&u.st, "還沒帶入後台，這幾支先對圖："); let v = u.clone(); u.more.fill((txt("p", &warn.join("；")), btn("btn", move || go(&v, false)).css("justify-self:start").t("對過了，帶入後台"))) } else { go(&u, false) }
}
fn go(u: &Up, rep: bool) {
    u.more.fill(Vec::<El>::new()); if gs("who").is_empty() { say(&u.st, "填姓名後就會帶入後台。"); let v = u.clone(); u.more.fill(btn("btn", move || go(&v, rep)).css("justify-self:start").t("填姓名")) }
    let u = u.clone();
    call("named", &[Closure::once_into_js(move || {
        u.more.fill(Vec::<El>::new()); say(&u.st, &format!("帶入後台中：{}L 梁 {} 支…", u.f, u.n)); let p = call("api", &["apiCadImport".into(), u.f.as_str().into(), u.rows.0.clone(), rep.into(), gs("who").into()]);
        wasm_bindgen_futures::spawn_local(async move { match p.wait().await { Ok(r) if r.s("st") == "have" => differ(&u, &r), Ok(r) => added(&u, &r), Err(e) => { say(&u.st, &format!("沒有帶入後台：{}", msg(e))); let v = u.clone(); u.more.fill(btn("btn", move || go(&v, rep)).t("再試一次")) } } })
    })]);
}
fn added(u: &Up, r: &J) {
    let q = r.g("seq"); say(&u.st, &format!("已帶入後台：{}L 梁 {} 支（{}）。", u.f, r.s("n"), q.keys().iter().map(|b| format!("{b}棟 {}", q.s(b))).collect::<Vec<_>>().join("、")));
    let (f, from, src) = (u.f.clone(), r.s("from"), r.s("src"));
    u.more.fill((btn("btn btn-primary", move || { set("PF", f.as_str()); set("PLV", 1); let p = call("load", &[f.as_str().into()]); if p.yes() { wasm_bindgen_futures::spawn_local(async move { if p.wait().await.is_ok() { call("view", &["fill".into()]); } }) } }).css("justify-self:start").t(&format!("看 {}L 梁", u.f)),
        names(&format!("圖上只畫一次、照{}補足 ", if src.is_empty() { "平面圖" } else { &src }), r.g("add").strs()), names("位置要自己填 ", r.g("nopos").strs()), names("帽蓋要自己選 ", r.g("nocap").strs()), names(&format!("{from}L 有、這張圖沒有畫 "), r.g("miss").strs()),
        if from.is_empty() { None } else { Some(txt("p", &format!("位置和帽蓋參考 {from}L 同編號的梁，配筋都來自這張圖。"))) }));
    let p = call("api", &["apiFloors".into()]); wasm_bindgen_futures::spawn_local(async move { if let Ok(f) = p.wait().await { set("floors", f.0) } })
}
fn differ(u: &Up, r: &J) {
    let (d, less, more, why) = (r.g("diff").list(), r.g("less").strs(), r.g("more").strs(), r.s("why")); let any = !d.is_empty() || !less.is_empty() || !more.is_empty(); let or = |v: String| if v.is_empty() { "空白".to_string() } else { v };
    say(&u.st, &format!("{}L 已經有 {} 支梁{}，沒有改動。{}", u.f, r.s("n"), if why.is_empty() { String::new() } else { format!("（{why}）") }, if any { "和這張圖不同的地方：" } else { "配筋和這張圖都相同。" }));
    let v = u.clone();
    u.more.fill((if d.is_empty() { None } else { Some(el("ul").c("grid").css("gap:6px").k(d.iter().map(|d| el("li").k((txt("b", &d.at(0).str()), txt("span", &format!("　{}", d.at(1).list().iter().map(|x| format!("{}：網站 {}，圖 {}", x.at(0).str(), or(x.at(1).str()), or(x.at(2).str()))).collect::<Vec<_>>().join("；")))))).collect::<Vec<_>>())) },
        if less.is_empty() { None } else { Some(txt("p", &format!("網站有、圖上沒有或較少：{}", less.join("、")))) }, if more.is_empty() { None } else { Some(txt("p", &format!("圖上有、網站沒有或較少：{}", more.join("、")))) },
        if !why.is_empty() || !any { None } else { Some(btn("btn", move || go(&v, true)).css("justify-self:start").t(&format!("用這張圖換掉 {}L 的梁資料", u.f))) }))
}
