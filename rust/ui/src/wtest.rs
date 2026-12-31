//! 測試用：讓瀏覽器直接呼叫文字規則，和原本的函式比對
use crate::{host::*, words::*};
use wasm_bindgen::prelude::*;
fn two(v: JsValue) -> Vec<Vec<String>> { J(v).list().iter().map(J::strs).collect() }
#[wasm_bindgen] pub fn w_board(t: &str, bs: JsValue, f: &str) -> JsValue { board(t, &J(bs).list(), f).0 }
#[wasm_bindgen] pub fn w_act(t: &str) -> JsValue { actual(t).0 }
#[wasm_bindgen] pub fn w_dist(a: &str, b: &str) -> f64 { dist(a, b) }
#[wasm_bindgen] pub fn w_clean(a: JsValue, col: bool) -> JsValue { arr(clean(&J(a).strs(), col)) }
#[wasm_bindgen] pub fn w_pick(l: JsValue, s: JsValue, want: i32) -> JsValue { pick(&J(l).strs(), &two(s), usize::try_from(want).ok()).map_or(JsValue::NULL, |m| { let o = crate::o! { p: m.p as f64, sure: m.sure }; o.set("two", arr(m.two.iter().map(|i| *i as f64))); o.0 }) }
#[wasm_bindgen] pub fn w_nums(l: JsValue, f: JsValue) -> JsValue { arr(nums(&J(l).strs(), &J(f)).into_iter().map(|v| v.to_string())) }
#[wasm_bindgen] pub fn w_secs(t: &str) -> JsValue { let o = obj(); for (k, v) in sections(t) { o.set(&k, arr(v)) } o.0 }
