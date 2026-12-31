//! 和頁面共用的資料、還沒改寫的函式
use js_sys::{Array, Function, Promise, Reflect};
use wasm_bindgen::{closure::Closure, JsCast, JsValue};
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
/// 呼叫頁面函式，出錯時拿到錯誤而不是中斷（給非同步的流程用）
pub fn attempt(f: &str, a: &[JsValue]) -> Result<J, JsValue> { global(f).0.dyn_into::<Function>()?.apply(&JsValue::NULL, &a.iter().collect::<Array>()).map(J) }
pub async fn api(a: &[JsValue]) -> Result<J, JsValue> { attempt("api", a)?.wait().await }
/// 把 Rust 函式交給 JavaScript 用
pub fn func(mut f: impl FnMut() -> JsValue + 'static) -> JsValue { Closure::<dyn FnMut() -> JsValue>::new(move || f()).into_js_value() }
pub fn go(f: impl FnOnce() + 'static) -> JsValue { Closure::once_into_js(f) }
pub fn arr<T: Into<JsValue>>(l: impl IntoIterator<Item = T>) -> JsValue { l.into_iter().map(Into::into).collect::<Array>().into() }
pub fn obj() -> J { J(js_sys::Object::new().into()) }
pub fn json(v: &J) -> String { js_sys::JSON::stringify(&v.0).ok().and_then(|s| s.as_string()).unwrap_or_default() }
/// 按鈕在做完之前不能再按
pub async fn busy(b: &JsValue, text: &str, f: impl std::future::Future<Output = Result<JsValue, JsValue>> + 'static) -> Result<J, JsValue> {
    let mut f = Some(f); let run = func(move || match f.take() { Some(f) => wasm_bindgen_futures::future_to_promise(f).into(), None => JsValue::UNDEFINED });
    attempt("busy", &[b.clone(), text.into(), run])?.wait().await
}
/// 開對話框，傳回關掉它的函式
pub fn modal(title: &str, sub: &str, body: JsValue) -> J { call("modal", &[title.into(), sub.into(), body]) }
pub fn run(f: &J) { if let Ok(f) = f.0.clone().dyn_into::<Function>() { if let Err(e) = f.call0(&JsValue::NULL) { wasm_bindgen::throw_val(e) } } }
/// 右上角的提示：0 一般、1 要注意、2 不符
pub fn toast(t: &str, bad: u8) { call("toast", &[t.into(), if bad == 0 { JsValue::UNDEFINED } else { f64::from(bad).into() }]); }
pub fn block() -> String { gs("B") }
pub fn pf() -> String { call("pf", &[]).str() }
/// 只留這一棟的
pub fn mine_of(l: &J) -> Vec<J> { let b = block(); l.list().into_iter().filter(|o| o.s("block") == b).collect() }
pub fn store_get(k: &str) -> Option<String> { web_sys::window()?.local_storage().ok()??.get_item(k).ok()? }
pub fn store_set(k: &str, v: &str) { if let Some(s) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) { let _ = s.set_item(k, v); } }
pub fn store_del(k: &str) { if let Some(s) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) { let _ = s.remove_item(k); } }
impl J {
    /// 呼叫物件的方法
    pub fn m(&self, k: &str, a: &[JsValue]) -> J { J(match self.g(k).0.dyn_into::<Function>() { Ok(f) => f.apply(&self.0, &a.iter().collect::<Array>()).unwrap_or_else(|e| wasm_bindgen::throw_val(e)), Err(_) => JsValue::UNDEFINED }) }
    pub fn none(&self) -> bool { self.0.is_null() || self.0.is_undefined() }
    /// 有值才給
    pub fn some(self) -> Option<J> { if self.yes() { Some(self) } else { None } }
    pub fn push(&self, v: impl Into<JsValue>) { self.0.unchecked_ref::<Array>().push(&v.into()); }
    /// 複製一份再補上欄位，和 Object.assign({}, a, …) 一樣
    pub fn copy(&self) -> J { let o = obj(); if self.0.is_object() { js_sys::Object::assign(o.0.unchecked_ref(), self.0.unchecked_ref()); } o }
    pub fn del(&self, k: &str) { let _ = Reflect::delete_property(self.0.unchecked_ref(), &k.into()); }
    pub fn has(&self, k: &str) -> bool { self.0.is_object() && Reflect::has(&self.0, &k.into()).unwrap_or(false) }
}
impl PartialEq for J { fn eq(&self, o: &J) -> bool { self.0 == o.0 } }
/// 物件：o!{ 名稱: 值, … }
#[macro_export] macro_rules! o { ($($k:ident : $v:expr),* $(,)?) => {{ let o = $crate::host::obj(); $(o.set(stringify!($k), $v);)* o }} }
/// 把 Rust 的非同步流程交給 JavaScript 等
pub fn later(f: impl std::future::Future<Output = Result<JsValue, JsValue>> + 'static) -> JsValue { wasm_bindgen_futures::future_to_promise(f).into() }
/// 一次最多 n 個同時做
pub async fn pool<F: std::future::Future<Output = Result<(), JsValue>> + 'static>(l: Vec<J>, n: usize, f: impl Fn(J) -> F + 'static) -> Result<(), JsValue> {
    let (n, q, f) = (n.min(l.len()), std::rc::Rc::new(std::cell::RefCell::new(l.into_iter())), std::rc::Rc::new(f));
    let w = arr((0..n).map(|_| { let (q, f) = (q.clone(), f.clone()); later(async move { loop { let x = q.borrow_mut().next(); let Some(x) = x else { return Ok(JsValue::UNDEFINED) }; f(x).await? } }) }));
    JsFuture::from(Promise::all(&w)).await.map(|_| ())
}
/// 一個 JavaScript 的 new
pub fn make(class: &str, a: &[JsValue]) -> J { J(Reflect::construct(global(class).0.unchecked_ref(), &a.iter().collect::<Array>()).unwrap_or_else(|e| wasm_bindgen::throw_val(e))) }
