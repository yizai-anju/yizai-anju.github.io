//! 工具箱
use crate::{cad, dom::*, host::*, lookup, overlay, summary};

pub const LIST: [(&str, &str); 4] = [("bar", "鋼筋快查"), ("sum", "自檢總表"), ("over", "疊圖比對"), ("cad", "CAD 轉 Excel")];
pub fn draw() {
    let cur = gs("TOOL"); let bx = el("div").a("id", "toolBox").c("grid").css("gap:16px");
    El(find("main").unwrap()).fill((el("div").c("titlerow").k(txt("h1", "工具箱").c("h1")),
        el("div").c("row").css("gap:8px;flex-wrap:wrap").a("role", "group").a("aria-label", "工具").k(LIST.iter().map(|&(k, t)| btn("pill", move || { set("TOOL", k); draw() }).a("data-t", k).a("aria-pressed", if k == cur { "true" } else { "false" }).t(t)).collect::<Vec<_>>()), &bx));
    match cur.as_str() { "sum" => summary::draw(&bx), "over" => overlay::draw(&bx), "cad" => cad::draw(&bx), _ => lookup::draw(&bx) }
}
/// 還停在這個工具（讀資料回來時用）
pub fn here(k: &str) -> bool { gs("V") == "tool" && gs("TOOL") == k }
/// 樓層按鈕：有梁資料的樓層連梁一起換
pub fn floor_seg() -> El {
    let o: Vec<(String, String)> = floors().into_iter().map(|f| (f.clone(), f)).collect();
    seg(&o, &call("pf", &[]).str(), "樓層", |f| {
        set("PF", f);
        if has_beams(f) && gs("F") != f { let p = call("load", &[f.into(), f.into()]); wasm_bindgen_futures::spawn_local(async move { if p.wait().await.is_ok() && gs("V") == "tool" { draw() } }) } else { draw() }
    })
}
