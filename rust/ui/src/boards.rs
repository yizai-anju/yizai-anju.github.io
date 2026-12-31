//! 找自檢板：在背景執行緒跑（cad/board-worker.js 載入同一份程式），畫面才不會卡住
use crate::host::*;
use crate::part::later;
use js_sys::{Float32Array, Function, Promise, Uint8Array};
use std::{cell::RefCell, collections::VecDeque};
use wasm_bindgen::{prelude::*, JsCast};
use web_sys::{MessageEvent, Worker};

thread_local! { static TPL: RefCell<Vec<(String, board::Tpl)>> = const { RefCell::new(vec![]) }; }
/// 收下一種板子的樣板
#[wasm_bindgen] pub fn board_tpl(k: &str, t: &Float32Array) { TPL.with(|l| l.borrow_mut().push((k.into(), board::Tpl::new(&t.to_vec(), k != "續接")))) }
/// 照片（縮過的）裡最像的板子；ks 是可能的種類
#[wasm_bindgen] pub fn board_find(d: &Uint8Array, w: usize, h: usize, w0: f64, h0: f64, ks: JsValue) -> JsValue {
    let d = d.to_vec(); let ks = J(ks).strs();
    TPL.with(|l| {
        let mut l = l.borrow_mut(); let mut t = vec![]; for k in &ks { if let Some(i) = l.iter().position(|x| x.0 == *k) { t.push(l.remove(i)) } } let (names, tpl): (Vec<String>, Vec<board::Tpl>) = t.into_iter().unzip();
        let r = board::find(&board::Photo { d: &d, w, h, w0, h0 }, &tpl);
        let r = r.map_or(JsValue::NULL, |r| { let o = obj(); o.set("k", names[r.k].as_str()); o.set("q", arr(r.q.iter().map(|p| arr(*p)))); o.set("c", r.c); o.set("s", r.s); o.set("c2", r.c2); o.set("rot", r.rot); o.0 }); l.extend(names.into_iter().zip(tpl)); r
    })
}

/* 排隊：一條執行緒一次找一張；背景執行緒不能用就在原地找 */
struct Job { im: J, ks: JsValue, ok: Function, no: Function }
struct Line { w: Worker, up: bool, dead: bool, job: Option<Job> }
#[derive(Default)] struct Pool { on: bool, lines: Vec<Line>, wait: VecDeque<Job>, here: bool }
thread_local! { static POOL: RefCell<Pool> = RefCell::default(); }
fn pool<T>(f: impl FnOnce(&mut Pool) -> T) -> T { POOL.with(|p| f(&mut p.borrow_mut())) }

/// 開背景執行緒；BW 給還沒改寫的頁面看有幾條
pub fn workers() -> J {
    if pool(|p| std::mem::replace(&mut p.on, true)) { return global("BW") }
    let cores = global("navigator").n("hardwareConcurrency"); let n = ((if cores > 0.0 { cores } else { 2.0 }) - 1.0).clamp(1.0, 4.0) as usize;
    let o = obj(); o.set("L", js_sys::Array::new()); o.set("q", js_sys::Array::new()); o.set("n", n as f64); o.set("ok", false); set("BW", o.0.clone());
    let src = global("TPL"); let t = obj(); for k in src.keys() { t.set(&k, src.g(&k).g("t").0) } let m = obj(); m.set("tpl", t.0);
    let op = web_sys::WorkerOptions::new(); op.set_type(web_sys::WorkerType::Module); let url = crate::cad::BASE.with(|b| format!("{}board-worker.js", b.borrow()));
    for i in 0..n {
        let Ok(w) = Worker::new_with_options(&url, &op) else { continue }; let _ = w.post_message(&m.0);
        w.set_onmessage(Some(Closure::<dyn FnMut(MessageEvent)>::new(move |e: MessageEvent| { let d = J(e.data()); if d.g("up").yes() { pool(|p| p.lines[i].up = true) } else if let Some(j) = pool(|p| p.lines[i].job.take()) { let er = d.s("er"); let _ = if er.is_empty() { j.ok.call1(&JsValue::NULL, &d.g("r").0) } else { j.no.call1(&JsValue::NULL, &js_sys::Error::new(&er).into()) }; } next() }).into_js_value().unchecked_ref()));
        w.set_onerror(Some(Closure::<dyn FnMut(web_sys::Event)>::new(move |e: web_sys::Event| { e.prevent_default(); pool(|p| { if let Some(l) = p.lines.get_mut(i) { l.dead = true; if let Some(j) = l.job.take() { p.wait.push_front(j) } } }); next() }).into_js_value().unchecked_ref()));
        pool(|p| p.lines.push(Line { w, up: false, dead: false, job: None }))
    }
    later(12_000, || { pool(|p| if !p.lines.iter().any(|l| l.up) { for l in &mut p.lines { l.dead = true } }); next() }); o
}
fn next() {
    loop {
        if pool(|p| p.wait.is_empty()) { return }
        if pool(|p| p.lines.iter().all(|l| l.dead)) { if !pool(|p| std::mem::replace(&mut p.here, true)) { later(20, here) } return }
        let Some(i) = pool(|p| p.lines.iter().position(|l| l.up && !l.dead && l.job.is_none())) else { return }; let Some(j) = pool(|p| p.wait.pop_front()) else { return };
        match small(&j) { Ok(m) => pool(|p| { let b = m.g("b").0; let _ = p.lines[i].w.post_message_with_transfer(&m.0, &arr([b])); p.lines[i].job = Some(j) }), Err(e) => { let _ = j.no.call1(&JsValue::NULL, &e); } }
    }
}
/// 照片縮到 1400 以內
fn small(j: &Job) -> Result<J, JsValue> { let i = attempt("pxOf", &[j.im.0.clone(), 1400.into()])?; let m = obj(); m.set("W", j.im.g("naturalWidth").0); m.set("H", j.im.g("naturalHeight").0); m.set("w", i.g("w").0); m.set("h", i.g("h").0); m.set("b", i.g("d").g("buffer").0); m.set("ks", j.ks.clone()); Ok(m) }
fn here() {
    pool(|p| p.here = false); let Some(j) = pool(|p| p.wait.pop_front()) else { return };
    if TPL.with(|l| l.borrow().is_empty()) { let t = global("TPL"); for k in t.keys() { board_tpl(&k, t.g(&k).g("t").0.unchecked_ref()) } }
    match small(&j) { Ok(m) => { let r = board_find(&Uint8Array::new(&m.g("b").0), m.n("w") as usize, m.n("h") as usize, m.n("W"), m.n("H"), j.ks.clone()); let _ = j.ok.call1(&JsValue::NULL, &r); } Err(e) => { let _ = j.no.call1(&JsValue::NULL, &e); } } next()
}
pub fn find(im: JsValue, ks: JsValue) -> Promise { Promise::new(&mut |ok, no| { workers(); pool(|p| p.wait.push_back(Job { im: J(im.clone()), ks: ks.clone(), ok, no })); next() }) }
