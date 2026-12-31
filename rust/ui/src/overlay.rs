//! 疊圖比對：各層平面圖已經對到同一個座標，直接疊
use crate::{dom::*, host::*};
use std::cell::RefCell;
use wasm_bindgen::{Clamped, JsCast, JsValue};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, HtmlImageElement, ImageData};

#[derive(Clone)] struct S { a: String, b: String, diff: bool, p: String, z: u32 }
thread_local!(static ST: RefCell<S> = RefCell::new(S { a: "12F".into(), b: "13F".into(), diff: true, p: "50".into(), z: 1 }));
fn st() -> S { ST.with(|s| s.borrow().clone()) }
fn put(f: impl FnOnce(&mut S)) { ST.with(|s| f(&mut s.borrow_mut())) }
#[derive(Clone)] struct Ui { inn: El, key: El, deep: El, md: El, zm: El }
fn op(p: &str) -> String { (p.parse::<f64>().unwrap_or(50.0) / 100.0).to_string() }

async fn image(f: String) -> Result<HtmlImageElement, JsValue> {
    let plans = global("plans"); let mut s = plans.s(&f);
    if s.is_empty() { let b = call("api", &["apiPlan".into(), f.as_str().into()]).wait().await?.str(); s = if b.is_empty() { "none".into() } else { format!("data:image/png;base64,{b}") }; plans.set(&f, s.as_str()) }
    if s == "none" { return Err(js_sys::Error::new("這一層沒有平面圖").into()) }
    let i: HtmlImageElement = el("img").0.unchecked_into(); i.set_src(&s);
    J(i.decode().into()).wait().await.map_err(|_| JsValue::from(js_sys::Error::new("平面圖打不開")))?; Ok(i)
}
fn canvas(w: u32, h: u32) -> Result<(HtmlCanvasElement, CanvasRenderingContext2d), JsValue> { let c: HtmlCanvasElement = el("canvas").0.unchecked_into(); c.set_width(w); c.set_height(h); let g = c.get_context("2d")?.ok_or("canvas")?.unchecked_into(); Ok((c, g)) }
/// 兩張圖的線：只有 a 有＝紅、只有 b 有＝藍、都有＝灰。差兩個像素以內算同一條線
fn compare(im: &[HtmlImageElement; 2]) -> Result<HtmlCanvasElement, JsValue> {
    let w = 2600usize; let h = (w as f64 * im[0].natural_height() as f64 / im[0].natural_width() as f64).round() as usize;
    let mut dk = vec![]; for i in im {
        let (_, g) = canvas(w as u32, h as u32)?; g.set_fill_style_str("#fff"); g.fill_rect(0.0, 0.0, w as f64, h as f64); J(g.clone().into()).set("imageSmoothingQuality", "high"); g.draw_image_with_html_image_element_and_dw_and_dh(i, 0.0, 0.0, w as f64, h as f64)?;
        dk.push(g.get_image_data(0.0, 0.0, w as f64, h as f64)?.data().0.chunks_exact(4).map(|p| 255 - p[0].min(p[1]).min(p[2])).collect::<Vec<u8>>())
    }
    let near = |v: &[u8], x: usize, y: usize| (y.saturating_sub(2)..(y + 3).min(h)).any(|j| v[j * w + x.saturating_sub(2)..j * w + (x + 3).min(w)].iter().any(|&d| d > 40));
    let mut o = vec![255u8; w * h * 4];
    for y in 0..h { for x in 0..w { let i = y * w + x; let (p, q) = (dk[0][i] > 55, dk[1][i] > 55); if !p && !q { continue }
        let c = match (p || near(&dk[0], x, y), q || near(&dk[1], x, y)) { (true, true) => [150, 150, 150], (true, false) => [217, 45, 32], _ => [21, 112, 239] }; o[i * 4..i * 4 + 3].copy_from_slice(&c) } }
    let (c, g) = canvas(w as u32, h as u32)?; g.put_image_data(&ImageData::new_with_u8_clamped_array_and_sh(Clamped(&o), w as u32, h as u32)?, 0.0, 0.0)?; Ok(c)
}
fn paint(u: &Ui) {
    let o = st(); let _ = u.inn.0.style().set_property("width", &format!("{}%", o.z * 100)); u.deep.0.set_hidden(o.diff); u.inn.fill(sub("讀取平面圖…").a("role", "status"));
    if o.diff { u.key.fill([(format!("{} 才有", o.a), "#d92d20"), (format!("{} 才有", o.b), "#1570ef"), ("兩層都有".into(), "#777")].map(|x| el("span").k((el("i").css(&format!("--c:{}", x.1)), x.0))).to_vec()) } else { u.key.fill(txt("span", &format!("下面是 {}，上面是 {}", o.a, o.b))) }
    let u = u.clone();
    wasm_bindgen_futures::spawn_local(async move {
        let r = async { Ok::<_, JsValue>([image(o.a.clone()).await?, image(o.b.clone()).await?]) }.await; let n = st(); if n.a != o.a || n.b != o.b || n.diff != o.diff { return }
        let r = r.and_then(|im| if o.diff { compare(&im).map(|c| vec![El(c.unchecked_into())]) } else { Ok(vec![el("img").a("src", &im[0].src()).a("alt", &format!("{} 平面圖", o.a)), el("img").c("top").a("src", &im[1].src()).a("alt", &format!("{} 平面圖", o.b)).css(&format!("opacity:{}", op(&n.p)))]) });
        match r { Ok(k) => u.inn.fill(k), Err(e) => u.inn.fill(notice("notice bad", &msg(e))) }
    })
}
fn bars(u: &Ui) {
    let o = st(); let (a, b) = (u.clone(), u.clone());
    u.md.fill(seg(&opts(&[("c", "標出差異"), ("t", "透明疊圖")]), if o.diff { "c" } else { "t" }, "比對方式", move |v| { put(|s| s.diff = v == "c"); bars(&a); paint(&a) }));
    u.zm.fill(seg(&opts(&[("1", "1×"), ("2", "2×"), ("4", "4×")]), &o.z.to_string(), "放大", move |v| { put(|s| s.z = v.parse().unwrap_or(1)); bars(&b); let _ = b.inn.0.style().set_property("width", &format!("{}%", st().z * 100)); }))
}
pub fn draw(bx: &El) {
    let o = st(); let rng = el("input").a("type", "range").a("min", "0").a("max", "100").a("value", &o.p).a("aria-label", "上面那張的透明度"); let inn = el("div").c("ovi");
    let (r, i) = (rng.clone(), inn.clone()); let rng = rng.on("input", move || { put(|s| s.p = value(&r)); if let Ok(Some(t)) = i.0.query_selector(".top") { let _ = t.unchecked_into::<web_sys::HtmlElement>().style().set_property("opacity", &op(&st().p)); } });
    let u = Ui { inn: inn.clone(), key: el("div").c("key sub").css("margin-top:8px"), deep: el("label").c("fl").css("min-width:200px").k(("第二張深淺", rng)), md: el("div"), zm: el("div") };
    let pick = |first: bool, t: &str, v: &str| { let s = el("select").c("input").a("aria-label", t).k(global("XF").strs().iter().map(|f| txt("option", f).a("value", f)).collect::<Vec<_>>()); J(js(&s)).set("value", v); let (e, u) = (s.clone(), u.clone()); el("label").c("fl").k((t, s.on("change", move || { let v = value(&e); put(|s| if first { s.a = v } else { s.b = v }); paint(&u) }))) };
    bars(&u);
    let _ = bx.clone().k(card("兩層平面圖疊在一起看").k((el("div").c("row").css("gap:12px;margin:10px 0;flex-wrap:wrap;align-items:end").k((pick(true, "第一張", &o.a), pick(false, "第二張", &o.b), &u.md, &u.zm, &u.deep)), el("div").c("ovw").k(inn), &u.key)));
    paint(&u)
}
