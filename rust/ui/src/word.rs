//! 照片表 Word：先整理舊照片、確認都填完，再產生和下載
use crate::{beam::by_id, compare::{self as cmp, *}, dom::*, host::*, o, pic, read, shots::{api_put, cmp_box, put, row_pic}};
use js_sys::Promise;
use std::rc::Rc;
use wasm_bindgen::{closure::Closure, JsCast, JsValue};
use wasm_bindgen_futures::spawn_local;

const NULL: JsValue = JsValue::NULL;
fn ident(b: &J) -> String { b.g("d").s("id") }
fn fresh(l: Vec<J>) -> Vec<J> { l.into_iter().map(|b| by_id(&ident(&b)).some().unwrap_or(b)).collect() }
fn fill(o: &J, l: &[J]) { let Ok(e) = o.0.clone().dyn_into::<web_sys::HtmlElement>() else { return }; El(e).fill(l.to_vec()) }
fn node(o: &J) -> &web_sys::Element { o.0.unchecked_ref() }

/// wb：空的是照片表，light 描寫版、blank 空白版白板
pub async fn docx(b: J, out: J, set_: Vec<J>, wb: &'static str) {
    let td = global("TD"); if td.yes() { return toast(&format!("照片還在整理（{}），做完會自動接著產生", td.s("textContent").replacen("整理照片 ", "", 1)), 1) } let mut l = fresh(set_); let mut done: Vec<J> = vec![];
    if wb != "blank" {
        let old: Vec<J> = l.iter().filter(|b| { let p = b.g("a").g("photos"); p.yes() && (p.strs().iter().any(|p| !p.is_empty() && !done_photo(p)) || p.at(2).yes() && !has_record(b)) }).cloned().collect(); if !old.is_empty() { if ask_fill(&old).await { done = tidy(old, &b, &out).await } l = fresh(l) }
        if l.iter().any(|b| !hoops(&b.g("d"), &b.g("a")).is_empty()) { fill(&out, &[J(js(&sub("修正箍筋號數…")))]); match fix_hoops(&l).await { Ok(n) => done.push(J(js(&el("div").c("notice ok").k((ic("check"), format!("已把 {n} 支的中間箍筋號數改回設計值（之前系統抄錯）。")))))), Err(e) => return toast(&format!("修正失敗：{}", msg(e)), 1) } l = fresh(l) }
    }
    if wb.is_empty() && !l.is_empty() { fill(&out, &done); match gate(&l).await { Some(y) => l = fresh(y), None => return } } if wb == "light" { l.retain(has_record) } let f = gs("F"); let ids: Vec<String> = l.iter().map(ident).collect(); let bad = if wb.is_empty() { l.iter().filter(|b| b.g("issues").n("length") > 0.0).count() } else { 0 }; fill(&out, &done);
    if ids.is_empty() { return toast(match wb { "light" => "這個範圍手機都還沒填，沒有實際值可以描，請用空白版", "blank" => "範圍內沒有梁", _ => "範圍內沒有已檢查的梁" }, 1) }
    let o2 = out.clone(); let r = busy(&b.0, &format!("產生中，共 {} 份…", ids.len().div_ceil(30)), async move { for x in ids.chunks(30) { let mut a: Vec<JsValue> = vec![if wb.is_empty() { "apiDocx" } else { "apiBoards" }.into(), f.as_str().into(), arr(x.iter().map(String::as_str))]; if !wb.is_empty() { a.push((wb == "light").into()) } let r = api(&a).await?; call("fileRow", &[r.0]).put(node(&o2)) } Ok(NULL) }).await; if let Err(e) = r { return toast(&format!("產生失敗：{}", msg(e)), 1) }
    let none: Vec<String> = if wb.is_empty() { l.iter().filter(|b| { let (a, d) = (b.g("a"), b.g("d")); a.yes() && (d.g("lapT").yes() || d.g("lapB").yes()) && nil(&a.s("lapT")) && nil(&a.s("lapB")) }).map(|b| format!("{}　{}", b.g("d").s("beam"), ident(b))).collect() } else { vec![] };
    ((!none.is_empty()).then(|| el("details").k((txt("summary", &format!("{} 支當作沒有搭接，Word 沒有列", none.len())), sub(&format!("如果其中有搭接的，請到填表補上再重新產生：{}", none.join("、"))).css("margin-top:8px")))), (bad > 0).then(|| notice("notice", &format!("其中 {bad} 支和設計不符或設計資料不全，請到「填表」的梁選單，按「不符設計」或「有缺漏」查看。")))).put(node(&out))
}
async fn fix_hoops(l: &[J]) -> Result<usize, JsValue> { let l: Vec<J> = l.iter().filter(|b| !hoops(&b.g("d"), &b.g("a")).is_empty()).cloned().collect(); let (n, f) = (l.len(), gs("F")); pool(l, 3, move |b| { let f = f.clone(); async move { let (d, o) = (b.g("d"), plain(&b.g("a"))); for k in hoops(&d, &b.g("a")) { o.set(k, d.g(k).0) } api_put(vec!["apiSave".into(), f.as_str().into(), d.g("id").0, o.0, "系統修正".into()]).await } }).await?; Ok(n) }
/// 等使用者在對話框裡選；直接關掉就停在這裡
struct Answer { wait: Promise, tell: Rc<dyn Fn(JsValue)> }
fn answer() -> Answer { let mut f = None; let wait = Promise::new(&mut |ok, _| f = Some(ok)); let f = f.unwrap(); Answer { wait, tell: Rc::new(move |v| { let _ = f.call1(&NULL, &v); }) } }
type End = Rc<std::cell::RefCell<J>>;
fn close(e: &End) { let f = e.borrow().clone(); run(&f) }
async fn ask_fill(l: &[J]) -> bool {
    let need = l.iter().filter(|b| !b.g("a").g("date").yes()).count(); let (end, asked): (End, _) = (Rc::new(std::cell::RefCell::new(J(NULL))), Rc::new(std::cell::Cell::new(false))); let m = el("span").c("vmsg"); let i = el("input").c("input").a("type", "date").a("id", "fillDay"); let d = global("day7"); if d.yes() { set_val(&i.0, &d.str()) } let a = answer(); let (t1, t2, e1, e2, i2, m2) = (a.tell.clone(), a.tell.clone(), end.clone(), end.clone(), i.0.clone(), m.0.clone());
    let skip = btn("btn btn-soft", move || { close(&e1); t1(false.into()) }).k("先不整理"); let ok = btn("btn btn-primary", move || { let v = val(&i2); if need > 0 && v.is_empty() && !asked.get() { asked.set(true); m2.set_text_content(Some("請選檢查日期，會填進紀錄並印在照片上。如果照片上都已經印有日期，再按一次就會自動讀。")); call("flash", &[i2.clone().into()]); return } if !v.is_empty() { set("day7", v) } close(&e2); let t = t2.clone(); call("named", &[go(move || t(true.into()))]); }).a("id", "bFill").k("整理後再產生");
    let e = modal("先整理之前上傳的照片？", &format!("有 {} 支還沒整理過", l.len()), js(&el("div").c("grid").css("gap:14px").k((txt("p", &format!("系統會把照片轉正、右下角補上日期，並重讀白板的搭接和 Ldh，把漏掉的補進去。手機填過的數字不會動，和白板不同的會列出來。每支只需要整理一次，約需 {} 分鐘，請不要關掉這一頁。", (l.len() as f64 / 9.0).ceil().max(1.0))), (need > 0).then(|| el("label").c("fl").k((format!("檢查日期（有 {need} 支的紀錄沒有日期）"), i, m))), el("div").css("display:flex;justify-content:flex-end;gap:8px;flex-wrap:wrap").k((skip, ok)))))); end.replace(e); J(a.wait.into()).wait().await.is_ok_and(|v| v.yes())
}
type Line = (String, String, String);
#[derive(Default)] struct Report { ok: usize, add: Vec<Line>, dif: Vec<Line>, chk: Vec<Line>, bad: Vec<Line>, nd: Vec<Line> }
/// 以前上傳的照片：轉正、補印日期、重讀搭接和 Ldh（整理過的檔案會記號 v2，不會重做）
async fn tidy(l: Vec<J>, b: &J, out: &J) -> Vec<J> {
    let (f, n) = (gs("F"), l.len()); let st = el("div").c("num").a("role", "status").t(&format!("整理照片 0 / {n} 支")); let last = b.g("lastChild"); let label = last.g("textContent").0; set("TD", js(&st)); fill(out, &[J(js(&st))]); b.set("disabled", true); let stay = Closure::<dyn FnMut(web_sys::Event)>::new(|e: web_sys::Event| { e.prevent_default(); J(e.into()).set("returnValue", "") }).into_js_value(); let w = web_sys::window().unwrap(); let _ = w.add_event_listener_with_callback("beforeunload", stay.unchecked_ref());
    let rep = Rc::new(std::cell::RefCell::new(Report::default())); let (r2, bs, s2, k) = (rep.clone(), global("beams"), st.0.clone(), Rc::new(std::cell::Cell::new(0))); let _ = pool(l, 3, move |b| { let (f, rep, bs, st, k) = (f.clone(), r2.clone(), bs.clone(), s2.clone(), k.clone()); async move { if let Err(e) = tidy_one(&b, &f, &bs, &rep).await { rep.borrow_mut().bad.push((ident(&b), format!("{}：{}", b.g("d").s("beam"), msg(e)), "photo".into())) } k.set(k.get() + 1); st.set_text_content(Some(&format!("整理照片 {} / {n} 支", k.get()))); Ok(()) } }).await;
    let _ = w.remove_event_listener_with_callback("beforeunload", stay.unchecked_ref()); set("TD", NULL); b.set("disabled", false); b.g("lastChild").set("textContent", label); let r = rep.take();
    let li = |a: &[Line]| el("ul").c("go").k(a.iter().map(|(id, t, k)| { let (id, k) = (id.clone(), k.clone()); el("li").k(lnk(t, move || { call("fixAt", &[id.as_str().into(), k.as_str().into()]); })) }).collect::<Vec<_>>()); let part = |c: &str, t: &str, a: &[Line]| (!a.is_empty()).then(|| el("div").c(c).k((ic("tri"), el("div").k((txt("b", t), li(a))))));
    [Some(el("div").c("notice ok").k((ic("check"), format!("已整理 {} 支：照片轉正、補上日期。", r.ok)))), part("notice", &format!("{} 支沒有日期，照片還沒轉正、沒印日期。再按一次「產生照片表 Word」，選好檢查日期就會一次補上：", r.nd.len()), &r.nd), (!r.add.is_empty()).then(|| el("details").k((txt("summary", &format!("從白板補上 {} 支的數字，請抽查", r.add.len())), li(&r.add)))), part("notice", "紀錄和白板不同，沒有改動。點一下去改：", &r.dif), part("notice", "要你看照片確認。點一下去填：", &r.chk), part("notice bad", "沒有整理好：", &r.bad)].into_iter().flatten().map(|e| J(js(&e))).collect()
}
fn jpeg(id: &str, s: &str, opt: J) -> Result<J, JsValue> { opt.set("type", "image/jpeg"); Ok(make("File", &[arr([crate::bulk::bytes(s)?]), format!("{id}.jpg").into(), opt.0])) }
async fn tidy_one(b: &J, f: &str, bs: &J, rep: &std::cell::RefCell<Report>) -> Result<(), JsValue> {
    let (id, d) = (ident(b), b.g("d")); let nm = d.s("beam"); let g = o! { id: id.as_str(), day: "", ids: arr::<JsValue>([]) }; let (jf, ji): (JsValue, JsValue) = (f.into(), id.as_str().into()); let mut us: Vec<J> = vec![]; let ph = b.g("a").g("photos").strs();
    for i in 0..3usize { let p = ph.get(i).cloned().unwrap_or_default(); if p.is_empty() || done_photo(&p) && !(i == 2 && !has_record(b)) { continue } let t = api(&["apiPhotoGet".into(), jf.clone(), ji.clone(), (i as f64).into()]).await?.str(); us.push(o! { f: jpeg(&id, &t, o! { lastModified: 0 })?.0, slot: i as f64, done: done_photo(&p) }) }
    let r = match us.iter().find(|u| u.n("slot") == 2.0) { Some(u) => attempt("readOne", &[u.0.clone(), bs.0.clone(), jf.clone()])?.wait().await?, None => J(NULL) }; if r.g("fail").yes() { return Err(js_sys::Error::new(&r.s("why")).into()) } g.set("day", r.s("day").replace('/', "-")); let ids = r.g("ids").strs(); let wrong = r.yes() && (r.g("other").yes() || r.g("slab").yes() || !ids.is_empty() && !ids.contains(&id) && by_id(&ids[0]).g("d").s("beam") != nm); let line = |t: String, k: &str| (id.clone(), t, k.to_string());
    if wrong { rep.borrow_mut().bad.push(line(format!("{nm}：第三張白板寫的不是這支梁"), "photo")) } else if r.yes() {
        g.set("raw", r.g("act").0); let v = vote(&d, &r.g("act"), None); g.set("read", v.copy().0); g.set("val", v.0); g.set("crop", r.g("crop").0); global("chk").set(&call("dkey", &[b.0.clone()]).str(), o! { rd: o! { ids: arr([id.as_str()]), act: g.g("read").0, crop: r.g("crop").0 }.0 }.0); let (had, c, w) = (has_record(b), cmp::result(&g), record(&g));
        if changed(&g, &w) { let was = values(&b.g("a")); api_put(vec!["apiSave".into(), jf.clone(), ji.clone(), w.0.clone(), global("who").0]).await?; let mut p = rep.borrow_mut(); if had { let ch: Vec<&(&str, &str)> = HAND.iter().filter(|(k, _)| { let v = w.s(k); !nil(&v) && v != "？" && was.s(k) != v }).collect(); if let Some(x) = ch.first() { p.add.push(line(format!("{nm} {}", ch.iter().map(|(k, n)| format!("{n} {}", w.s(k))).collect::<Vec<_>>().join("、")), x.0)) } } else { p.add.push(line(format!("{nm} 搭接 {}{}", if nil(&w.s("lapT")) { "無".into() } else { format!("{}/{}", w.s("lapT"), w.s("lapB")) }, if nil(&w.s("ldh")) { String::new() } else { format!("、Ldh {}", w.s("ldh")) }), "lapT")) } }
        let mut p = rep.borrow_mut(); for x in c.g("diff").list() { p.dif.push(line(format!("{nm} {}：紀錄 {}、白板讀到 {}", x.s("n"), x.s("rec"), x.s("pic")), &x.s("k"))) } for (k, n) in HAND { if w.s(k) == "？" { let v = g.g("val").s(k); p.chk.push(line(format!("{nm} {n}{}", if nil(&v) { "：有寫但讀不到".into() } else { format!("：可能是 {v}") }), k)) } }
    }
    for u in &us { if u.g("q").0.is_undefined() { read::look(u).await?; } } read::align(&us); let day = day_of(&g); let day = if day.is_empty() { by_id(&id).g("a").s("date") } else { day };
    // 沒有日期就先不動照片，等日期填好再一起轉正、印日期
    if day.is_empty() { rep.borrow_mut().nd.push(line(nm, "date")); return Ok(()) } let (pr, who) = (g.g("day").yes(), global("who").0);
    for u in &us { if u.g("done").yes() { continue } let deg = pic::rot(u); let mut a: Vec<JsValue> = vec!["apiPhoto".into(), jf.clone(), ji.clone(), u.g("slot").0]; if deg == 0.0 && pr { a.extend(["".into(), 0.into(), 0.into()]) } else { let x = attempt("shrink", &[u.g("f").0, if pr { deg.into() } else { true.into() }, deg.into(), day.as_str().into()])?.wait().await?; a.extend([pic::b64(&x.s("url")).into(), x.g("w").0, x.g("h").0]) } a.extend([who.clone(), "v2".into()]); api_put(a).await? } rep.borrow_mut().ok += 1; Ok(())
}

/// 欄位說明 → 填表的哪一格；名稱要和後端的檢查說明一致
const PLACE: [(&str, &str); 34] = [("檢查日期", "date"), ("檢查人", "inspector"), ("位置說明", "place"), ("上層號數", "topBar"), ("上層左支數", "tL"), ("上層中支數", "tM"), ("上層右支數", "tR"), ("下層號數", "botBar"), ("下層左支數", "bL"), ("下層中支數", "bM"), ("下層右支數", "bR"), ("腹筋號數", "webBar"), ("腹筋支數", "webN"), ("上層斷筋左", "tcL"), ("上層斷筋右", "tcR"), ("下層斷筋左", "bcL"), ("下層斷筋右", "bcR"), ("搭接頂層", "lapT"), ("搭接下層", "lapB"), ("主筋入柱Ldh", "ldh"), ("90°彎鉤", "hook90"), ("135°彎鉤", "hook135"), ("保護層", "cover"), ("箍筋間距左", "sL"), ("箍筋間距中", "sM"), ("箍筋間距右", "sR"), ("第一箍距柱", "first"), ("搭接處箍筋間距", "lapHoop"), ("帽蓋設計值", ""), ("帽蓋", "cap"), ("照片1", "ph0"), ("照片2", "ph1"), ("照片3", "ph2"), ("缺失說明", "note")];
fn place(t: &str) -> &'static str { PLACE.iter().chain(&[("主筋：", "c_m"), ("箍筋：", "c_s")]).find(|p| t.starts_with(p.0)).map_or("", |p| p.1) }
fn issues(b: &J, t: &str) -> Vec<String> { b.g("issues").list().iter().filter(|i| i.at(0).str() == t).map(|i| i.at(1).str()).filter(|x| t != "缺" || !place(x).is_empty()).collect() }
/// Word 只收填完的梁；不收就帶去填
async fn gate(l: &[J]) -> Option<Vec<J>> {
    let (no, yes): (Vec<J>, Vec<J>) = l.iter().cloned().partition(|b| !issues(b, "缺").is_empty()); let of: Vec<J> = yes.iter().filter(|b| !issues(b, "不符").is_empty()).cloned().collect(); if no.is_empty() && of.is_empty() { return Some(l.to_vec()) } let a = answer(); let sent = Rc::new(std::cell::Cell::new(false)); let end: End = Rc::new(std::cell::RefCell::new(J(NULL))); let miss = !no.is_empty();
    let fix = { let (t, sent) = (a.tell.clone(), sent.clone()); move |id: String, k: &'static str| { sent.set(true); t(NULL); call("fixAt", &[id.into(), k.into()]); } };
    let rows = |l: &[J], t: &str| el("ul").c("go").k(l.iter().map(|b| { let i = issues(b, t); let (id, k, fix) = (ident(b), place(&i[0]), fix.clone()); let text = if i.len() > 8 { "還沒填".into() } else { format!("{}{}", i.iter().take(4).map(|x| match x.strip_prefix("照片") { Some(r) if r.starts_with(|c: char| c.is_ascii_digit()) => format!("照片 {}", &r[1..]), _ => x.clone() }).collect::<Vec<_>>().join("、"), if i.len() > 4 { format!("…等 {} 項", i.len()) } else { String::new() }) }; el("li").k(btn("lnk", move || fix(id.clone(), k)).k((txt("b", &format!("{}　{}　", b.g("d").s("beam"), ident(b))), text))) }).collect::<Vec<_>>());
    let n = yes.len(); let ok = (n > 0).then(|| { let (t, sent, end) = (a.tell.clone(), sent.clone(), end.clone()); btn(if miss { "btn btn-soft" } else { "btn btn-primary" }, move || if !sent.replace(true) { close(&end); t(true.into()) }).a("id", "gOk").k(if miss { format!("只產生填完的 {n} 支") } else { "數字沒錯，照樣產生".into() }) }); let first = if miss { &no[0] } else { &of[0] }; let (id, k, f2) = (ident(first), place(&issues(first, if miss { "缺" } else { "不符" })[0]), fix.clone()); let go_ = btn(if miss { "btn btn-primary" } else { "btn btn-soft" }, move || f2(id.clone(), k)).a("id", "gGo").k(if miss { "去填第一支" } else { "去看第一支" });
    let e = modal(&if miss { format!("還不能產生，有 {} 支沒填完", no.len()) } else { format!("有 {} 支和設計不符", of.len()) }, if miss { "點一下會跳到要填的那一欄" } else { "數字確定沒錯才產生" }, js(&el("div").c("grid").css("gap:12px").a("id", "gate").k((miss.then(|| rows(&no, "缺")), (!of.is_empty()).then(|| el("div").c("notice bad").k((ic("tri"), el("div").k((txt("b", "和設計不符："), rows(&of, "不符")))))), el("div").css("display:flex;justify-content:flex-end;gap:8px;flex-wrap:wrap").k((ok, go_)))))); end.replace(e);
    // 直接把對話框關掉，等於不產生
    if let Some(ov) = find(".overlay:last-of-type") { let (t, sent) = (a.tell.clone(), sent); let look = Closure::<dyn FnMut(JsValue, web_sys::MutationObserver)>::new(move |_, m: web_sys::MutationObserver| if !ov.is_connected() { m.disconnect(); if !sent.replace(true) { t(NULL) } }).into_js_value(); if let Ok(m) = web_sys::MutationObserver::new(look.unchecked_ref()) { let i = web_sys::MutationObserverInit::new(); i.set_child_list(true); let _ = m.observe_with_options(&doc().body().unwrap(), &i); } } J(a.wait.into()).wait().await.is_ok_and(|v| v.yes()).then_some(yes)
}
/// 產生好的 Word：檔案由網站直接給，開得到網址的人都能下載，不用登入 Google
pub fn file_row(r: J) -> El {
    let u = r.s("unit"); let slot = el("span"); let bx = el("div").c("grid").css("gap:4px").k((txt("b", &format!("{}（{} {}）", r.s("name"), r.s("count"), if u.is_empty() { "支" } else { &u })).css("overflow-wrap:anywhere"), &slot)); fetch_file(r, Rc::new(std::cell::RefCell::new((slot, vec![])))); bx
}
type Got = Rc<std::cell::RefCell<(El, Vec<JsValue>)>>;
fn swap(g: &Got, e: El) { let old = std::mem::replace(&mut g.borrow_mut().0, e.clone()); let _ = old.0.replace_with_with_node_1(&e.0); }
fn fetch_file(r: J, g: Got) {
    spawn_local(async move {
        let n = (r.n("size") / 6e6).ceil().max(1.0) as usize; let run = async { loop { let i = g.borrow().1.len(); if i >= n { break } swap(&g, txt("span", &format!("準備下載中{}…", if n > 1 { format!(" {}／{n}", i + 1) } else { String::new() })).c("sub").a("role", "status")); let mut k = 0.0; let s = loop { match api(&["apiFile".into(), r.g("id").0, (i as f64).into()]).await { Ok(s) => break s.str(), Err(e) if k > 1.0 => return Err(e), Err(_) => { pic::sleep(1500.0 * (k + 1.0)).await; k += 1.0 } } }; let b = crate::bulk::bytes(&s)?; g.borrow_mut().1.push(b) } Ok::<(), JsValue>(()) };
        match run.await { Ok(()) => { let b = make("Blob", &[arr(g.borrow().1.clone()), o! { type: "application/vnd.openxmlformats-officedocument.wordprocessingml.document" }.0]); let url = web_sys::Url::create_object_url_with_blob(b.0.unchecked_ref()).unwrap_or_default(); swap(&g, el("a").c("btn btn-soft").css("justify-self:start;color:var(--brand-700)").a("download", &r.s("name")).a("target", "_self").a("href", &url).k((ic("download"), "下載 Word"))) } Err(e) => { let (r2, g2) = (r.clone(), g.clone()); swap(&g, el("div").c("grid").css("gap:6px;justify-items:start").k((sub_span(&format!("Word 已經產生好，但下載沒有準備成功：{}", msg(e))), btn("btn btn-soft", move || fetch_file(r2.clone(), g2.clone())).k("再試一次")))) } }
    })
}
fn sub_span(t: &str) -> El { txt("span", t).c("sub").css("color:var(--bad-500)") }

/* 填表頁：貼第三張（箍筋）時核對；改數字會馬上重新比 */
fn key(b: &J) -> String { call("dkey", &[b.0.clone()]).str() }
pub fn check_draw() {
    let r = global("R"); let Ok(bx) = r.g("cmp").0.dyn_into::<web_sys::HtmlElement>() else { return }; let bx = El(bx); let b = by_id(&gs("C")); let k = if b.yes() { global("chk").g(&key(&b)) } else { J(NULL) }; let rd = k.g("rd"); if let Ok(p) = r.g("lapPic").0.dyn_into::<web_sys::HtmlElement>() { El(p).fill(if k.yes() && !k.g("wrong").yes() && rd.g("crop").yes() { row_pic(&rd.g("crop")) } else if b.yes() { row_pic(&global("lapC").g(&key(&b))) } else { None }) } bx.fill(()); if !k.yes() { return }
    if k.g("busy").yes() { return sub("正在核對照片裡的白板…").put(&bx.0) } if rd.g("fail").yes() { return sub(&format!("照片沒有核對成功：{}", rd.s("why").replacen("判讀失敗：", "", 1))).css("color:var(--clay-700)").put(&bx.0) } let w = k.s("wrong"); if !w.is_empty() { el("div").c("notice bad").k((ic("tri"), txt("b", &format!("這張可能貼錯梁：{w}，沒有比對")))).put(&bx.0) } else { cmp_box(&compare(&b.g("d"), &crate::beam::read(), &rd.g("act"), |_| true), &rd.g("crop"), &k.g("fresh").strs()).put(&bx.0) }
}
pub fn check_photo(b: J, u: J) -> JsValue {
    let (key, k) = (key(&b), o! { busy: true }); global("chk").set(&key, k.0.clone()); check_draw(); let bs = global("beams").0; later(async move { let d = b.g("d"); let r = attempt("readOne", &[u.0, bs, d.g("floor").0])?.wait().await?; if global("chk").g(&key) != k { return Ok(NULL) } k.set("busy", false); k.set("rd", r.0.clone()); if !r.g("act").yes() { r.set("act", obj().0) } let ids = r.g("ids").strs();
        if r.g("other").yes() || r.g("slab").yes() { k.set("wrong", if r.g("slab").yes() { "白板是樓板，不是梁".into() } else { format!("白板寫 {}L {}", r.s("floor"), r.s("name")) }) } else if !ids.is_empty() && !ids.contains(&d.s("id")) { let x = by_id(&ids[0]); k.set("wrong", format!("白板寫「{}」{}", if x.yes() { x.g("d").s("beam") } else { r.s("name") }, if ids.len() == 1 { format!("（{}）", ids[0]) } else { String::new() })) } else if !r.g("fail").yes() { k.set("fresh", arr(bring(&b, &r.g("act")))) } if gs("V") == "fill" { check_draw() } Ok(NULL) })
}
/// 還空著的搭接、Ldh 直接帶入照片讀到的；手機填過的不動
fn bring(b: &J, act: &J) -> Vec<String> {
    let d = b.g("d"); if gs("C") != d.s("id") || gs("V") != "fill" { return vec![] } let v = vote(&d, act, None); let un = !b.g("a").g("inspector").yes(); let inp = |k: &str| call("inp", &[k.into()]); let mut a = vec![];
    for (k, n) in HAND { let i = inp(k); if !i.yes() || !d.g(k).yes() { continue } let ldh = k == "ldh"; let now = i.s("value"); let now = js_trim(&now); if !(now.is_empty() || ldh && un && now == d.s("ldh")) || ldh && inp("ldhNA").g("checked").yes() { continue } let x = v.s(k); if !x.is_empty() && sane(&std_of(&d, k), &x) && !v.g("_weak").g(k).yes() { a.push(format!("{n} {x}")); i.set("value", x) } else if ldh && act.g("_ldh0").yes() { inp("ldhNA").set("checked", true); a.push("Ldh 沒有".into()) } else if !ldh && act.g("_lap0").yes() { i.set("value", "0"); a.push(format!("{n} 沒有")) } } if !a.is_empty() { crate::beam::sync(); crate::beam::draft() } a
}
/// 要看白板才能填的欄位：把已上傳的第三張抓回來，放大搭接那一列給人對
pub fn lap_show(b: J) {
    let r = global("R"); let p = r.g("lapPic"); let Ok(e) = p.0.dyn_into::<web_sys::HtmlElement>() else { return }; if !b.yes() || e.child_element_count() > 0 || global("lapC").g(&key(&b)).yes() || !b.g("a").g("photos").at(2).yes() { return } El(e).fill(sub("載入白板照片…")); let (id, k) = (ident(&b), key(&b));
    spawn_local(async move { let run = async { let s = api(&["apiPhotoGet".into(), b.g("d").g("floor").0, id.as_str().into(), 2.into()]).await?.str(); let u = o! { f: jpeg(&id, &s, obj())?.0 }; let im = read::look(&u).await?; let q = u.g("q"); global("lapC").set(&k, if q.yes() && q.n("fit") > 0.6 { read::crops(&im, &q.g("q")) } else { let w = pic::thumb(&im, pic::rot(&u), Some(1400.0)); o! { s: w.as_str(), f: w.as_str(), h: w.as_str() }.0 }); if gs("C") == id && gs("V") == "fill" { call("chkDraw", &[]); } Ok::<(), JsValue>(()) }; if run.await.is_err() && gs("C") == id { if let Ok(p) = global("R").g("lapPic").0.dyn_into::<web_sys::HtmlElement>() { El(p).fill(()) } } }); let _ = put;
}
