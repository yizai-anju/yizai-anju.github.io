//! 白板照片：給頁面用的影像函式，運算在 rust/board
use crate::{dom::doc, host::*};
use board::{ctc::{self, Read}, paper::{self, Pic, Pix}, Quad};
use js_sys::Float32Array;
use std::cell::RefCell;
use wasm_bindgen::{prelude::*, Clamped, JsCast};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, ImageData};

/// 最近用過的照片像素：同一張會連續切很多塊
struct Kept { key: JsValue, d: Vec<u8>, w: usize, h: usize, s: f64 }
thread_local! { static KEPT: RefCell<Vec<Kept>> = const { RefCell::new(vec![]) }; }
fn bytes(v: &J) -> Vec<u8> { js_sys::Uint8Array::new(&v.g("buffer").0).to_vec() }
fn px(im: &JsValue, max: u32) -> J { call("pxOf", &[im.clone(), max.into()]) }
fn with<T>(im: &JsValue, f: impl FnOnce(&Pix) -> T) -> T {
    let o = J(im.clone()); if !o.g("_px").yes() { o.set("_px", px(im, 2400).0) } let p = o.g("_px");
    KEPT.with(|k| { let mut k = k.borrow_mut(); if let Some(i) = k.iter().position(|k| k.key == p.0) { let x = k.remove(i); k.push(x) } else { if k.len() > 1 { k.remove(0); } k.push(Kept { d: bytes(&p.g("d")), w: p.n("w") as usize, h: p.n("h") as usize, s: p.n("s"), key: p.0 }) } let k = k.last().unwrap(); f(&Pix { d: &k.d, w: k.w, h: k.h, s: k.s }) })
}
fn quad(q: &JsValue) -> Quad { let q = J(q.clone()); std::array::from_fn(|i| { let p = q.at(i as u32); [p.at(0).num(), p.at(1).num()] }) }
fn quad_js(q: &Quad) -> JsValue { arr(q.iter().map(|p| arr(*p))) }
fn canvas(p: &Pic) -> JsValue { let c: HtmlCanvasElement = doc().create_element("canvas").unwrap().unchecked_into(); c.set_width(p.w as u32); c.set_height(p.h as u32); if let (Ok(Some(g)), Ok(i)) = (c.get_context("2d"), ImageData::new_with_u8_clamped_array_and_sh(Clamped(&p.d), p.w as u32, p.h as u32)) { let _ = g.unchecked_into::<CanvasRenderingContext2d>().put_image_data(&i, 0.0, 0.0); } c.into() }
fn pixels(c: &JsValue) -> (Vec<u8>, usize, usize) { let c: &HtmlCanvasElement = c.unchecked_ref(); let (w, h) = (c.width(), c.height()); let g: CanvasRenderingContext2d = c.get_context("2d").unwrap().unwrap().unchecked_into(); (g.get_image_data(0.0, 0.0, f64::from(w), f64::from(h)).unwrap_throw().data().0, w as usize, h as usize) }
fn read_of(r: &J) -> Read { let f = |k: &str| r.g(k).0.dyn_into::<Float32Array>().map(|a| a.to_vec()).unwrap_or_default(); Read { p: f("P"), l: f("L"), mx: f("mx"), t: r.n("t") as usize, c: r.n("c") as usize } }

#[wasm_bindgen] #[allow(clippy::too_many_arguments)] pub fn warp(im: JsValue, q: JsValue, x0: f64, y0: f64, x1: f64, y1: f64, ow: f64, oh: Option<f64>) -> JsValue {
    let oh = oh.filter(|h| *h != 0.0 && !h.is_nan()).unwrap_or_else(|| js_sys::Math::round(ow * (y1 - y0) / (x1 - x0) / 1.36)); canvas(&with(&im, |p| paper::warp(p, &quad(&q), [x0, y0, x1, y1], ow as usize, oh as usize)))
}
#[wasm_bindgen] pub fn inkCell(im: JsValue, q: JsValue, b: JsValue, pen: &str, h: f64, val: bool) -> JsValue {
    let b = J(b); let b: [f64; 4] = std::array::from_fn(|i| b.at(i as u32).num()); let ow = js_sys::Math::round(h * (b[2] - b[0]) / (b[3] - b[1]) * 1.41); let mut p = with(&im, |p| paper::warp(p, &quad(&q), b, ow as usize, h as usize));
    let raw = if val { canvas(&p) } else { JsValue::NULL }; let n = paper::ink(&mut p, pen == "b", val); let o = obj(); o.set("c", canvas(&p)); o.set("n", n); o.set("raw", raw); o.0
}
#[wasm_bindgen] pub fn paperQuad(im: JsValue) -> JsValue {
    let i = px(&im, 480); let d = bytes(&i.g("d")); let small = Pix { d: &d, w: i.n("w") as usize, h: i.n("h") as usize, s: i.n("s") };
    let Some(r) = with(&im, |p| paper::paper(&small, p)) else { return JsValue::NULL }; let o = obj(); o.set("q", quad_js(&r.q)); o.set("rot", r.rot); o.set("sure", r.sure); o.set("fit", r.fit); o.set("as", r.asp); o.0
}
#[wasm_bindgen] pub fn handRow(im: JsValue, q: JsValue) -> JsValue {
    let w = 2000.0; let h = js_sys::Math::round(w * (0.7 - 0.48) / (0.97 - 0.46) / 1.36) as usize; let s = with(&im, |p| paper::warp(p, &quad(&q), [0.46, 0.48, 0.97, 0.7], 2000, h)); let r = paper::hand_row(&s);
    let hand = |h: Option<paper::Hand>| h.map_or(JsValue::NULL, |h| { let o = obj(); o.set("rgb", canvas(&h.rgb)); o.set("bin", canvas(&h.bin)); o.set("gray", canvas(&h.gray)); o.set("n", h.n as f64); o.0 }); let o = obj(); o.set("lap", hand(r.lap)); o.set("ldh", hand(r.ldh)); o.set("lap0", r.lap0); o.set("ldh0", r.ldh0); o.set("strip", canvas(&s)); o.0
}
fn run_model(m: &str, x: &[f32], shape: [u32; 4]) -> JsValue { let p = call("oxRun", &[m.into(), Float32Array::from(x).into(), arr(shape)]); wasm_bindgen_futures::future_to_promise(async move { Ok(oxLog(p.wait().await?.0)) }).into() }
#[wasm_bindgen] pub fn oxHand(c: JsValue) -> JsValue { let (d, w, h) = pixels(&c); let (x, t) = paper::hand_in(&d, w, h); run_model("h", &x, [1, 1, 64, t as u32]) }
#[wasm_bindgen] pub fn oxText(c: JsValue) -> JsValue { let (d, w, _) = pixels(&c); let (x, t) = paper::text_in(&d, w); run_model("t", &x, [1, 3, 48, t as u32]) }
#[wasm_bindgen] pub fn oxLog(r: JsValue) -> JsValue { let r = J(r); let p: Float32Array = r.g("p").0.unchecked_into(); let (l, mx) = ctc::log(&p.to_vec(), r.n("t") as usize, r.n("c") as usize); let o = obj(); o.set("L", Float32Array::from(&l[..])); o.set("mx", Float32Array::from(&mx[..])); o.set("t", r.g("t").0); o.set("c", r.g("c").0); o.set("P", p); o.0 }
#[wasm_bindgen] pub fn oxSpot(r: JsValue, ws: JsValue, _ix: JsValue, t0: Option<f64>, t1: Option<f64>) -> f64 { let r = J(r); let t = r.n("t") as usize; let pick = |v: Option<f64>, d: usize| v.filter(|v| *v > 0.0).map_or(d, |v| v as usize); same(&r, |x| ctc::spot(x, &J(ws).strs(), pick(t0, 0), pick(t1, t))) }
#[wasm_bindgen] pub fn oxLike(r: JsValue, _ix: JsValue, s: &str) -> f64 { same(&J(r), |x| ctc::like(x, s)) }
#[wasm_bindgen] pub fn oxNum(r: JsValue, nx: JsValue, _ok: JsValue) -> JsValue { let r = J(r); let a = same(&r, |x| ctc::beam(x, nx == global("oxLapNx").0)); let Some(b) = a.first() else { return JsValue::NULL }; let o = obj(); o.set("v", b.0.as_str()); o.set("p", b.1); o.set("alt", a.get(1).map_or("", |x| &x.0)); o.set("g", same(&r, |x| ctc::like(x, &b.0))); o.0 }
#[wasm_bindgen] pub fn oxRead(r: JsValue) -> String { same(&J(r), ctc::text) }
/// 同一條字會拿去比幾百次，只搬一次資料
pub fn same<T>(r: &J, f: impl FnOnce(&Read) -> T) -> T { thread_local! { static LAST: RefCell<Option<(JsValue, Read)>> = const { RefCell::new(None) }; } LAST.with(|l| { let mut l = l.borrow_mut(); if !l.as_ref().is_some_and(|x| x.0 == r.0) { *l = Some((r.0.clone(), read_of(r))) } f(&l.as_ref().unwrap().1) }) }
/// 候選外框（測試用）
#[wasm_bindgen] pub fn board_frames(im: JsValue) -> Vec<f64> { let i = px(&im, 1400); let d = bytes(&i.g("d")); board::frames(&board::Photo { d: &d, w: i.n("w") as usize, h: i.n("h") as usize, w0: J(im.clone()).n("naturalWidth"), h0: J(im).n("naturalHeight") }) }
