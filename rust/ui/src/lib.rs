//! 工地自檢網站的畫面。一頁一頁從 JavaScript 改寫過來；還沒改寫的頁面和資料由 host 接。
mod cad;
mod dom;
mod home;
mod host;
mod lookup;
mod overlay;
mod summary;
mod tools;
use wasm_bindgen::prelude::*;

#[wasm_bindgen] pub fn start(base: &str) { cad::BASE.with(|b| *b.borrow_mut() = base.to_string()); }
#[wasm_bindgen] pub fn home() { home::draw() }
#[wasm_bindgen] pub fn tool() { tools::draw() }
