#![allow(non_snake_case)]
//! 工地自檢網站的畫面。一頁一頁從 JavaScript 改寫過來；還沒改寫的頁面和資料由 host 接。
mod beam;
mod beamrule;
mod boards;
mod bulk;
mod cad;
mod compare;
mod dom;
mod home;
mod insp;
mod host;
mod lookup;
mod overlay;
mod part;
mod patrol;
mod pic;
mod plan;
mod read;
mod rules;
mod shell;
mod shots;
mod summary;
mod tools;
mod vision;
mod word;
mod words;
mod wordset;
#[cfg(feature = "wtest")] mod wtest;
use wasm_bindgen::prelude::*;

#[wasm_bindgen] pub fn start(base: &str) { cad::BASE.with(|b| *b.borrow_mut() = base.to_string()); }
#[wasm_bindgen] pub fn home() { home::draw() }
#[wasm_bindgen] pub fn tool() { tools::draw() }
#[wasm_bindgen] pub fn part() { part::draw() }
#[wasm_bindgen] pub fn pdet() { part::detail() }
#[wasm_bindgen] pub fn pmenu() { part::menu() }
#[wasm_bindgen] pub fn piss() { part::status() }
#[wasm_bindgen] pub fn popen(i: wasm_bindgen::JsValue) { part::open_js(&host::J(i)) }
#[wasm_bindgen] pub fn pgo(k: &str) { part::jump(k) }
#[wasm_bindgen] pub fn pdocx(b: wasm_bindgen::JsValue, two: bool) { part::docx(&b, two) }
#[wasm_bindgen] pub fn fill() { beam::draw() }
#[wasm_bindgen] pub fn sheet() { beam::sheet() }
#[wasm_bindgen] pub fn menu() { beam::menu() }
#[wasm_bindgen] pub fn paint() { beam::paint() }
#[wasm_bindgen] pub fn pick(id: &str, go: Option<bool>) { beam::pick(id, go.unwrap_or(false)) }
#[wasm_bindgen] pub fn home_() { beam::home() }
#[wasm_bindgen] pub fn detail() { beam::detail() }
#[wasm_bindgen] pub fn issues() { beam::issues() }
#[wasm_bindgen] pub fn sync() { beam::sync() }
#[wasm_bindgen] pub fn draft() { beam::draft() }
#[wasm_bindgen] pub fn live() { beam::live() }
#[wasm_bindgen] pub fn limPop(k: &str) { beam::warn(k) }
#[wasm_bindgen] pub fn nob(t: &str) { beam::nob(t) }
#[wasm_bindgen] pub fn bLive(d: wasm_bindgen::JsValue, a: wasm_bindgen::JsValue) -> wasm_bindgen::JsValue { host::arr(beamrule::live(&host::J(d), &host::J(a)).iter().map(beamrule::Off::js)) }
#[wasm_bindgen] pub fn fixBar(v: &str) -> String { rules::fix_bar(v) }
#[wasm_bindgen] pub fn partMeet(kind: &str, d: wasm_bindgen::JsValue, a: wasm_bindgen::JsValue) -> bool { rules::meet(kind, &host::J(d).str(), &host::J(a).str()) }
#[wasm_bindgen] pub fn pGap(f: wasm_bindgen::JsValue, d: wasm_bindgen::JsValue, a: wasm_bindgen::JsValue) -> String { rules::Item::of(&host::J(f)).gap(&host::J(d).str(), &host::J(a).str()) }
#[wasm_bindgen] pub fn bworkers() -> wasm_bindgen::JsValue { boards::workers().0 }
#[wasm_bindgen] pub fn bfind(im: wasm_bindgen::JsValue, ks: wasm_bindgen::JsValue) -> js_sys::Promise { boards::find(im, ks) }
#[wasm_bindgen] pub fn bulk() -> wasm_bindgen::JsValue { bulk::view().map_or(wasm_bindgen::JsValue::NULL, |e| dom::js(&e)) }
#[wasm_bindgen] pub fn bdraw() { bulk::draw() }
#[wasm_bindgen] pub fn bset() -> wasm_bindgen::JsValue { bulk::batch().0 }
#[wasm_bindgen] pub fn turn(im: wasm_bindgen::JsValue, d: f64) -> wasm_bindgen::JsValue { pic::turn(&host::J(im), d).0 }
#[wasm_bindgen] pub fn thumb(im: wasm_bindgen::JsValue, r: Option<f64>, max: Option<f64>) -> String { pic::thumb(&host::J(im), r.unwrap_or(0.0), max) }
#[wasm_bindgen] pub fn bigPic(u: wasm_bindgen::JsValue) { pic::big(&host::J(u)) }
#[wasm_bindgen] pub fn exifDay(f: wasm_bindgen::JsValue) -> wasm_bindgen::JsValue { host::later(async move { Ok(pic::exif(&host::J(f)).await.into()) }) }
#[wasm_bindgen] pub fn shrink(f: wasm_bindgen::JsValue, m: wasm_bindgen::JsValue, r: Option<f64>, d: Option<String>) -> wasm_bindgen::JsValue { host::later(async move { Ok(pic::shrink(host::J(f), m.is_truthy(), r.unwrap_or(0.0), d.unwrap_or_default()).await?.0) }) }
#[wasm_bindgen] pub fn ocr(b: String, _n: Option<f64>) -> wasm_bindgen::JsValue { host::later(async move { Ok(read::ocr(b).await?.0) }) }
#[wasm_bindgen] pub fn look(u: wasm_bindgen::JsValue) -> wasm_bindgen::JsValue { host::later(async move { Ok(read::look(&host::J(u)).await?.0) }) }
#[wasm_bindgen] pub fn readOne(u: wasm_bindgen::JsValue, bs: wasm_bindgen::JsValue, f: String) -> wasm_bindgen::JsValue { host::later(async move { Ok(read::one(host::J(u), host::J(bs), f).await?.0) }) }
#[wasm_bindgen] pub fn oxMix(a: wasm_bindgen::JsValue, c: wasm_bindgen::JsValue) -> wasm_bindgen::JsValue { read::mix(host::J(a).some(), host::J(c)).0 }
#[wasm_bindgen] pub fn photo() { shots::page() }
#[wasm_bindgen] pub fn upDraw() { shots::draw() }
#[wasm_bindgen] pub fn fileRow(r: wasm_bindgen::JsValue) -> wasm_bindgen::JsValue { dom::js(&word::file_row(host::J(r))) }
#[wasm_bindgen] pub fn chkDraw() { word::check_draw() }
#[wasm_bindgen] pub fn chkPhoto(b: wasm_bindgen::JsValue, u: wasm_bindgen::JsValue) -> wasm_bindgen::JsValue { word::check_photo(host::J(b), host::J(u)) }
#[wasm_bindgen] pub fn lapShow(b: wasm_bindgen::JsValue) { word::lap_show(host::J(b)) }
#[wasm_bindgen] pub fn pt() { patrol::draw() }
#[wasm_bindgen] pub fn insp() { insp::draw() }
#[wasm_bindgen] pub fn ineed(f: &str, force: Option<bool>) -> wasm_bindgen::JsValue { insp::need(f, force.unwrap_or(false)) }
#[wasm_bindgen] pub fn wordBtn(k: &str) -> wasm_bindgen::JsValue { dom::js(&wordset::button(k.into())) }
#[wasm_bindgen] pub fn wordOpen(k: &str) { wordset::open(k) }

use host::J;
use wasm_bindgen::JsValue as V;
#[wasm_bindgen] pub fn bboxes() -> V { plan::boxes().0 }
#[wasm_bindgen] pub fn bays(f: &str) -> V { host::arr(plan::bays(f).into_iter().map(|b| b.0)) }
#[wasm_bindgen] pub fn bayList(l: V) -> V { host::arr(plan::bay_list(&J(l).list()).into_iter().map(|b| b.0)) }
#[wasm_bindgen] pub fn bayBox(b: V) -> V { host::arr(plan::bay_box(&J(b))) }
#[wasm_bindgen] pub fn colBox(x: f64, y: f64) -> V { host::arr(plan::col_box(x, y)) }
#[wasm_bindgen] pub fn placeAt(x: f64, y: f64) -> String { plan::place(x, y) }
#[wasm_bindgen] pub fn blockAt(x: f64) -> String { plan::block_at(x).into() }
#[wasm_bindgen] pub fn tgBox(tg: V, f: &str) -> V { plan::target(&J(tg).str(), f).unwrap_or(V::NULL) }
#[wasm_bindgen] pub fn near(x: f64, y: f64, f: &str, m: Option<f64>) -> V { plan::near(x, y, f, m).0 }
#[wasm_bindgen] pub fn blk(p: V) -> V { dom::js(&plan::block_el(&J(p))) }
#[wasm_bindgen] pub fn planBox(o: V) -> V { plan::frame(J(o)).0 }
#[wasm_bindgen] pub fn plan1(f: String) { plan::fetch(f) }
#[wasm_bindgen] pub fn fsBtns(p: V, up: V, down: V) -> V { let (p, up, down) = (J(p), J(up), J(down)); plan::full(move || { use wasm_bindgen::JsCast; p.0.dyn_ref::<js_sys::Function>()?.call0(&V::NULL).ok()?.dyn_into().ok() }, move || host::run(&up), move || host::run(&down)) }
#[wasm_bindgen] pub fn fsEnd() { plan::full_end() }
#[wasm_bindgen] pub fn nearHit(sh: V, e: V) { use wasm_bindgen::JsCast; plan::near_hit(sh.unchecked_ref(), &J(e)) }
#[wasm_bindgen] pub fn toast(m: V, bad: V) { let b = J(bad); shell::toast_(&J(m).str(), if b.0 == V::from(2.0) { 2 } else { b.yes() as u8 }) }
#[wasm_bindgen] pub fn busy(b: V, t: String, f: V) -> V { shell::busy_(J(b), t, J(f)) }
#[wasm_bindgen] pub fn modal(t: V, s: V, b: V, keep: Option<bool>) -> V { shell::dialog(&J(t).str(), &J(s).str(), J(b), keep.unwrap_or(false)) }
#[wasm_bindgen] pub fn askVoid(t: &str, x: &str, f: V) { shell::ask_void(t, x, J(f)) }
#[wasm_bindgen] pub fn leave(f: V) { shell::leave_(J(f)) }
#[wasm_bindgen] pub fn askName(f: V) { shell::ask_name(J(f)) }
#[wasm_bindgen] pub fn head() { shell::head() }
#[wasm_bindgen] pub fn phPills() -> V { dom::js(&shell::photo_kinds()) }
#[wasm_bindgen] pub fn xpicks(t: &str) -> V { shell::picks(t) }
#[wasm_bindgen] pub fn xwait(t: &str) { shell::wait(t) }
#[wasm_bindgen] pub fn xout(k: &str) -> V { shell::out(k) }
#[wasm_bindgen] pub fn xlog(id: V) -> V { dom::js(&shell::log(J(id))) }
#[wasm_bindgen] pub fn sfail(b: V, e: V, t: Option<String>) { shell::failed(J(b), e, &t.unwrap_or_default()) }
#[wasm_bindgen] pub fn flash(n: V) { use wasm_bindgen::JsCast; shell::blink(n.unchecked_ref()) }
#[wasm_bindgen] pub fn tipBar() -> V { shell::tip().map_or(V::NULL, |e| dom::js(&e)) }
#[wasm_bindgen] pub fn toDet(n: V) { use wasm_bindgen::JsCast; shell::to_detail(n.unchecked_ref()) }
#[wasm_bindgen] pub fn big(n: &str, s: &str) { shell::show_big(n, s) }
#[wasm_bindgen] pub fn lookX(u: V, ks: V) -> V { host::later(async move { Ok(shell::upright(J(u), J(ks)).await?.0) }) }
#[wasm_bindgen] pub fn shotBox(l: V, h: V, g: V, ks: V) -> V { shell::shots(J(l), J(h), J(g), J(ks)).0 }
#[wasm_bindgen] pub fn shotGet(t: String, id: V) -> V { shell::shot_get(t, J(id)) }
#[wasm_bindgen] pub fn pboard() -> V { part::board().map_or(V::NULL, |e| dom::js(&e)) }
