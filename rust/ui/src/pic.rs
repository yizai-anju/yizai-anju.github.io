//! 照片：轉向、縮圖、拍攝日期、上傳前縮小
use crate::{dom::doc, host::*, o, vision::warp, words};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;

pub fn n(v: f64) -> JsValue { v.into() }
pub fn round(v: f64) -> f64 { js_sys::Math::round(v) }
/// 新的畫布和畫筆
pub fn canvas(w: f64, h: f64) -> (J, J) { let c = J(doc().create_element("canvas").unwrap().into()); c.set("width", w); c.set("height", h); let g = c.m("getContext", &["2d".into()]); (c, g) }
/// 畫圖；a 是 drawImage 後面的數字
pub fn paint(g: &J, im: &J, a: &[f64]) { let mut l = vec![im.0.clone()]; l.extend(a.iter().map(|v| n(*v))); g.m("drawImage", &l); }
pub fn smooth(g: &J) { g.set("imageSmoothingQuality", "high") }
pub fn jpg(c: &J, q: f64) -> String { c.m("toDataURL", &["image/jpeg".into(), n(q)]).str() }
pub fn b64(url: &str) -> String { url.split(',').nth(1).unwrap_or("").into() }
pub async fn sleep(ms: f64) { let p = js_sys::Promise::new(&mut |ok, _| { let _ = web_sys::window().unwrap().set_timeout_with_callback_and_timeout_and_arguments_0(&ok, ms as i32); }); let _ = JsFuture::from(p).await; }

pub fn turn(im: &J, deg: f64) -> J {
    let deg = (deg % 360.0 + 360.0) % 360.0; if deg == 0.0 { return im.clone() } let (w, h) = (im.n("naturalWidth"), im.n("naturalHeight")); let (cw, ch) = if deg % 180.0 != 0.0 { (h, w) } else { (w, h) };
    let (c, g) = canvas(cw, ch); c.set("naturalWidth", cw); c.set("naturalHeight", ch); g.m("translate", &[n(cw / 2.0), n(ch / 2.0)]); g.m("rotate", &[n(deg * std::f64::consts::PI / 180.0)]); paint(&g, im, &[-w / 2.0, -h / 2.0]); c
}
/// 小圖：一次匯入上百張時，畫面只放小圖，手機才不會當掉
pub fn thumb(im: &J, rot: f64, max: Option<f64>) -> String { let t = turn(im, rot); let (w, h) = (t.n("naturalWidth"), t.n("naturalHeight")); let s = (max.unwrap_or(360.0) / w.max(h)).min(1.0); let (c, g) = canvas(round(w * s), round(h * s)); smooth(&g); paint(&g, &t, &[0.0, 0.0, c.n("width"), c.n("height")]); jpg(&c, if max.is_some() { 0.85 } else { 0.7 }) }
pub fn rot(u: &J) -> f64 { let r = u.n("rot"); if r.is_nan() { 0.0 } else { r } }
pub async fn load(f: J) -> Result<J, JsValue> { attempt("loadImg", &[f.0])?.wait().await }
pub fn big(u: &J) {
    let th = u.s("th"); let i = crate::dom::el("img").a("src", &if th.is_empty() { u.s("url") } else { th }).a("alt", &u.g("f").s("name")); modal(&u.g("f").s("name"), "", crate::dom::js(&crate::dom::el("div").c("pics big").k(&i))); let u = u.clone();
    wasm_bindgen_futures::spawn_local(async move { if let Ok(im) = load(u.g("f")).await { let _ = i.0.set_attribute("src", &thumb(&im, rot(&u), Some(1600.0))); } })
}
/// 相機寫在照片裡的拍攝日期，例如 2026/01/02；沒有就空的
pub async fn exif(f: &J) -> String {
    let Ok(b) = f.m("slice", &[n(0.0), n(262144.0)]).m("arrayBuffer", &[]).wait().await else { return String::new() }; let v = js_sys::Uint8Array::new(&b.0).to_vec(); taken(&v).unwrap_or_default()
}
fn taken(v: &[u8]) -> Option<String> {
    let n16 = |o: usize, le: bool| { let b: [u8; 2] = v.get(o..o + 2)?.try_into().ok()?; Some(u32::from(if le { u16::from_le_bytes(b) } else { u16::from_be_bytes(b) })) }; let n32 = |o: usize, le: bool| { let b: [u8; 4] = v.get(o..o + 4)?.try_into().ok()?; Some(if le { u32::from_le_bytes(b) } else { u32::from_be_bytes(b) }) };
    let mut o = 2usize; if n16(0, false)? != 0xFFD8 { return None }
    while o + 10 < v.len() {
        let (m, len) = (n16(o, false)?, n16(o + 2, false)? as usize);
        if m == 0xFFE1 && n32(o + 4, false)? == 0x4578_6966 {
            let t = o + 10; let le = n16(t, false)? == 0x4949; let tag = |d: u32, id: u32| -> Option<u32> { let d = t + d as usize; for i in 0..n16(d, le)? as usize { let e = d + 2 + i * 12; if n16(e, le)? == id { return n32(e + 8, le) } } Some(0) };
            let sub = tag(n32(t + 4, le)?, 0x8769)?; let p = if sub != 0 { tag(sub, 0x9003)? } else { 0 }; if p == 0 { return None } let s: String = v.get(t + p as usize..t + p as usize + 10)?.iter().map(|b| *b as char).collect(); return (words::test(&s, r"^\d{4}:\d\d:\d\d$") && s.as_str() > "1990").then(|| s.replace(':', "/"))
        }
        if m & 0xFF00 != 0xFF00 || m == 0xFFDA { return None } o += 2 + len
    }
    None
}
/// 上傳前縮小、轉正、加上日期
pub async fn shrink(f: J, mark: bool, deg: f64, day0: String) -> Result<J, JsValue> {
    let day = exif(&f).await; let src = make("Image", &[]); let url = web_sys::Url::create_object_url_with_blob(f.0.unchecked_ref())?; let s2 = src.clone(); let u2 = url.clone();
    let p = js_sys::Promise::new(&mut |ok, no| { s2.set("onload", ok); s2.set("onerror", go(move || { let _ = no.call1(&JsValue::NULL, &js_sys::Error::new("無法讀取這張照片，請改用 JPG")); })); s2.set("src", u2.as_str()); }); let r = JsFuture::from(p).await; let _ = web_sys::Url::revoke_object_url(&url); r?;
    // 沒有拍攝日期時，剛拍的照片（檔案時間在 5 分鐘內）以檔案時間為準
    let mut day = if day.is_empty() && js_sys::Date::now() - f.n("lastModified") < 3e5 && words::test(&f.s("name").to_lowercase(), r"^image\.jpe?g$") { call("today", &[]).str().replace('-', "/") } else { day }; let given = day.is_empty() && !day0.is_empty();
    let im = turn(&src, deg); let (iw, ih) = (im.n("naturalWidth"), im.n("naturalHeight")); let s = (1280.0 / iw.max(ih)).min(1.0); let (w, h) = (round(iw * s), round(ih * s)); let (c, g) = canvas(w, h); paint(&g, &im, &[0.0, 0.0, w, h]); if given { day = day0.replace('-', "/") }
    if !day.is_empty() && mark { let z = round(w.max(h) / 28.0); g.set("font", format!("{z}px sans-serif")); g.set("textAlign", "right"); g.set("lineWidth", z / 7.0); g.set("strokeStyle", "rgba(0,0,0,.65)"); g.set("fillStyle", "#fff"); for k in ["strokeText", "fillText"] { g.m(k, &[day.as_str().into(), n(w - z * 0.7), n(h - z * 0.7)]); } }
    Ok(o! { url: jpg(&c, 0.82), w: w, h: h, day: day, given: given })
}
/// 攤平的一塊，直接變成圖檔文字
pub fn flat(im: &J, q: &J, b: [f64; 4], w: f64, k: f64) -> String { jpg(&J(warp(im.0.clone(), q.0.clone(), b[0], b[1], b[2], b[3], w, None)), k) }
