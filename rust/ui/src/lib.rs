//! 工地自檢網站的畫面。一頁一頁從 JavaScript 改寫過來；還沒改寫的頁面和資料由 host 接。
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
