//! 畫面元件：建立 DOM、接事件
use crate::host::{self, J};
use wasm_bindgen::{closure::Closure, JsCast, JsValue};
use web_sys::{Element, Event, HtmlElement, Node};

pub fn doc() -> web_sys::Document { web_sys::window().unwrap().document().unwrap() }
pub fn find(q: &str) -> Option<HtmlElement> { doc().query_selector(q).ok().flatten().map(|e| e.unchecked_into()) }

#[derive(Clone)] pub struct El(pub HtmlElement);
pub fn el(t: &str) -> El { El(doc().create_element(t).unwrap().unchecked_into()) }
pub fn txt(t: &str, s: &str) -> El { el(t).t(s) }
/// 按鈕一律 type="button"，不會送出表單
pub fn btn(class: &str, f: impl FnMut() + 'static) -> El { let b = el("button").a("type", "button").on("click", f); if class.is_empty() { b } else { b.c(class) } }
/// 圖示：線條圖沿用頁面上的 ICON
pub fn ic(n: &str) -> Node {
    let t = doc().create_element("template").unwrap();
    t.set_inner_html(&format!(r#"<svg class="lucide" aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">{}</svg>"#, host::global("ICON").s(n)));
    J(t.into()).g("content").g("firstChild").0.unchecked_into()
}
impl El {
    pub fn c(self, v: &str) -> Self { self.0.set_class_name(v); self }
    pub fn t(self, v: &str) -> Self { self.0.set_text_content(Some(v)); self }
    pub fn css(self, v: &str) -> Self { self.0.style().set_css_text(v); self }
    pub fn a(self, k: &str, v: &str) -> Self { let _ = self.0.set_attribute(k, v); self }
    pub fn flag(self, k: &str, on: bool) -> Self { if on { self.a(k, "") } else { self } }
    pub fn on(self, ev: &str, mut f: impl FnMut() + 'static) -> Self { self.on_ev(ev, move |_| f()) }
    pub fn on_ev(self, ev: &str, f: impl FnMut(Event) + 'static) -> Self { let c = Closure::<dyn FnMut(Event)>::new(f).into_js_value(); J(self.0.clone().into()).set(&format!("on{ev}"), c); self }
    pub fn k(self, k: impl Kid) -> Self { k.put(&self.0); self }
    /// 換掉全部內容
    pub fn fill(&self, k: impl Kid) { self.0.set_text_content(None); k.put(&self.0) }
}
pub trait Kid { fn put(self, to: &Element); }
impl Kid for El { fn put(self, to: &Element) { let _ = to.append_child(&self.0); } }
impl Kid for &El { fn put(self, to: &Element) { let _ = to.append_child(&self.0); } }
impl Kid for Node { fn put(self, to: &Element) { let _ = to.append_child(&self); } }
impl Kid for &str { fn put(self, to: &Element) { let _ = to.append_child(&doc().create_text_node(self)); } }
impl Kid for String { fn put(self, to: &Element) { self.as_str().put(to) } }
impl<T: Kid> Kid for Option<T> { fn put(self, to: &Element) { if let Some(k) = self { k.put(to) } } }
impl<T: Kid> Kid for Vec<T> { fn put(self, to: &Element) { for k in self { k.put(to) } } }
macro_rules! tuple { ($($n:ident)+) => { #[allow(non_snake_case)] impl<$($n: Kid),+> Kid for ($($n,)+) { fn put(self, to: &Element) { let ($($n,)+) = self; $($n.put(to);)+ } } } }
impl Kid for () { fn put(self, _: &Element) {} }
tuple!(A B); tuple!(A B C); tuple!(A B C D); tuple!(A B C D E); tuple!(A B C D E F); tuple!(A B C D E F G); tuple!(A B C D E F G H);

pub fn seg(opts: &[(String, String)], v: &str, label: &str, on: impl Fn(&str) + Clone + 'static) -> El {
    el("div").c("seg").a("role", "group").a("aria-label", label).k(opts.iter().map(|(k, t)| { let (on, x) = (on.clone(), k.clone()); btn("", move || on(&x)).a("aria-pressed", if k == v { "true" } else { "false" }).t(t) }).collect::<Vec<_>>())
}
pub fn opts(l: &[(&str, &str)]) -> Vec<(String, String)> { l.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() }
pub fn card(title: &str) -> El { el("section").c("card pad").k(txt("h2", title).c("section-title")) }
pub fn sub(t: &str) -> El { txt("p", t).c("sub") }
pub fn notice(class: &str, t: &str) -> El { el("div").c(class).k((ic("tri"), t)) }
pub fn value(e: &El) -> String { J(e.0.clone().into()).s("value") }
pub fn js(e: &El) -> JsValue { e.0.clone().into() }
/// JavaScript 那邊給的元件：單一個、一串，或沒有
impl Kid for J { fn put(self, to: &Element) { if js_sys::Array::is_array(&self.0) { for k in self.list() { k.put(to) } } else if let Ok(n) = self.0.dyn_into::<Node>() { let _ = to.append_child(&n); } } }
/// 元件目前的值
pub fn val(e: &HtmlElement) -> String { J(e.clone().into()).s("value") }
pub fn set_val(e: &HtmlElement, v: &str) { J(e.clone().into()).set("value", v) }
pub fn trimmed(e: &HtmlElement) -> String { js_trim(&val(e)) }
pub fn js_trim(v: &str) -> String { js_sys::JsString::from(v).trim().into() }
/// 開關一個 class
pub fn mark(e: &HtmlElement, class: &str, on: bool) { let _ = e.class_list().toggle_with_force(class, on); }
/// 右下角的文字連結
pub fn lnk(t: &str, f: impl FnMut() + 'static) -> El { btn("lnk", f).t(t) }
