#![allow(non_snake_case)]
//! 工地自檢網站的畫面。一頁一頁從 JavaScript 改寫過來；還沒改寫的頁面和資料由 host 接。
mod beam;
mod beamrule;
mod boards;
mod cad;
mod dom;
mod home;
mod host;
mod lookup;
mod overlay;
mod part;
mod rules;
mod summary;
mod tools;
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
