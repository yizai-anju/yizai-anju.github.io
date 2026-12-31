//! 和頁面共用的資料、還沒改寫的函式
use js_sys::{Array, Function, Promise, Reflect};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;

/// 一個 JavaScript 的值；讀不到就是空的，不會出錯
#[derive(Clone)] pub struct J(pub JsValue);
fn text(v: &JsValue) -> String { if v.is_null() || v.is_undefined() { String::new() } else { v.as_string().unwrap_or_else(|| js_sys::JsString::from(js_sys::Object::from(v.clone()).to_string()).into()) } }
impl J {
    pub fn g(&self, k: &str) -> J { J(if self.0.is_object() { Reflect::get(&self.0, &k.into()).unwrap_or(JsValue::UNDEFINED) } else { JsValue::UNDEFINED }) }
    pub fn at(&self, i: u32) -> J { J(if self.0.is_object() { Reflect::get_u32(&self.0, i).unwrap_or(JsValue::UNDEFINED) } else { JsValue::UNDEFINED }) }
    pub fn set(&self, k: &str, v: impl Into<JsValue>) { let _ = Reflect::set(&self.0, &k.into(), &v.into()); }
    pub fn str(&self) -> String { text(&self.0) }
    pub fn s(&self, k: &str) -> String { self.g(k).str() }
    pub fn n(&self, k: &str) -> f64 { self.g(k).num() }
    pub fn num(&self) -> f64 { self.0.as_f64().or_else(|| self.0.as_string().and_then(|s| s.trim().parse().ok())).unwrap_or(f64::NAN) }
    pub fn yes(&self) -> bool { self.0.is_truthy() }
    pub fn list(&self) -> Vec<J> { if Array::is_array(&self.0) { Array::from(&self.0).iter().map(J).collect() } else { vec![] } }
    pub fn strs(&self) -> Vec<String> { self.list().iter().map(J::str).collect() }
    pub fn keys(&self) -> Vec<String> { if self.0.is_object() { js_sys::Object::keys(self.0.unchecked_ref()).iter().map(|k| text(&k)).collect() } else { vec![] } }
    /// 等 Promise 的結果
    pub async fn wait(self) -> Result<J, JsValue> { JsFuture::from(Promise::resolve(&self.0)).await.map(J) }
}
pub fn global(k: &str) -> J { J(js_sys::global().into()).g(k) }
pub fn set(k: &str, v: impl Into<JsValue>) { J(js_sys::global().into()).set(k, v) }
pub fn call(f: &str, a: &[JsValue]) -> J { J(match global(f).0.dyn_into::<Function>() { Ok(f) => f.apply(&JsValue::NULL, &a.iter().collect::<Array>()).unwrap_or_else(|e| wasm_bindgen::throw_val(e)), Err(_) => JsValue::UNDEFINED }) }
pub fn gs(k: &str) -> String { global(k).str() }
/// 錯誤訊息的白話寫法
pub fn msg(e: JsValue) -> String { call("msg", &[e]).str() }
/// 可以選的樓層：固定的幾層，加上有梁資料的
pub fn floors() -> Vec<String> { let mut l = global("XF").strs(); for f in global("floors").strs() { if !l.contains(&f) { l.push(f) } } l }
pub fn has_beams(f: &str) -> bool { global("floors").strs().iter().any(|x| x == f) }
/// 梁的檢查狀態：n 未檢查、i 有缺漏、x 不符、k 完成
pub fn stat(b: &J) -> char { if b.g("a").yes() { issues(b) } else { 'n' } }
/// 柱、版、模板紀錄的檢查狀態
pub fn pst(r: &J) -> char { if r.yes() { issues(r) } else { 'n' } }
fn issues(r: &J) -> char { let l = r.g("issues").list(); if l.is_empty() { 'k' } else if l.iter().any(|i| i.at(0).str() == "不符") { 'x' } else { 'i' } }
pub fn loc(b: &J) -> String { let (p, d) = (b.g("a").s("place"), b.g("d")); if !p.is_empty() { return p } let (x, y, s) = (d.s("x"), d.s("y"), d.s("side")); if x.is_empty() || y.is_empty() { "位置未定".into() } else { format!("Line X{x}/Line Y{y}{}{s}", if s.is_empty() { "" } else { " " }) } }
