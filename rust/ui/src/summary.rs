//! 自檢總表：每層每棟完成多少
use crate::{dom::*, host::*, tools};
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{JsCast, JsValue};

type Cnt = Option<[usize; 3]>; // 完成、應檢查、不符
#[derive(Clone)] struct Row { f: String, b: String, c: Vec<Cnt>, pt: usize }
thread_local!(static DONE: RefCell<Option<(Vec<Row>, String)>> = const { RefCell::new(None) });
#[derive(Clone)] struct Ui { tb: El, st: El, go: El, dl: El, k: Rc<Vec<(String, String, bool)>> }

fn show(u: &Ui, rows: &[Row]) {
    let mut hd: Vec<String> = ["樓層", "棟別", "梁"].iter().map(|x| x.to_string()).collect(); hd.extend(u.k.iter().map(|k| k.1.clone())); hd.push("巡查待改善".into());
    let c = |x: &Cnt| x.map_or("—".to_string(), |x| format!("{}／{}", x[0], x[1]));
    u.tb.fill(el("table").c("table std sumt").k((el("thead").k(el("tr").k(hd.iter().map(|t| txt("th", t)).collect::<Vec<_>>())), el("tbody").k(rows.iter().map(|r| el("tr").k((txt("td", &r.f), txt("td", &r.b),
        r.c.iter().map(|x| txt("td", &format!("{}{}", c(x), x.filter(|x| x[2] > 0).map_or(String::new(), |x| format!("（{} 不符）", x[2])))).c(match x { Some(x) if x[1] > 0 && x[0] == x[1] => "num okc", Some(x) if x[2] > 0 => "num badc", _ => "num" })).collect::<Vec<_>>(),
        txt("td", &r.pt.to_string()).c(if r.pt > 0 { "num badc" } else { "num" })))).collect::<Vec<_>>()))));
    let mut csv = vec![hd.join(",")]; csv.extend(rows.iter().map(|r| { let mut v = vec![r.f.clone(), r.b.clone()]; v.extend(r.c.iter().map(c)); v.push(r.pt.to_string()); v.join(",") }));
    let o = web_sys::BlobPropertyBag::new(); o.set_type("text/csv");
    let url = web_sys::Blob::new_with_str_sequence_and_options(&js_sys::Array::of1(&format!("\u{feff}{}", csv.join("\r\n")).into()), &o).and_then(|b| web_sys::Url::create_object_url_with_blob(&b)).unwrap_or_default();
    u.dl.fill(el("a").c("btn btn-soft").a("id", "uCsv").a("href", &url).a("download", &format!("自檢總表_{}.csv", call("today", &[]).str())).k((ic("download"), "存成表格")))
}
fn count(l: &[J], st: impl Fn(&J) -> char, n: usize) -> Cnt { if n == 0 { None } else { Some([l.iter().filter(|r| st(r) == 'k').count(), n, l.iter().filter(|r| st(r) == 'x').count()]) } }
async fn work(u: Ui, fl: Vec<String>, out: Rc<RefCell<Vec<Row>>>) -> Result<(), JsValue> {
    for (i, f) in fl.iter().enumerate() {
        u.st.0.set_text_content(Some(&format!("讀取 {f}（{} / {}）", i + 1, fl.len())));
        let a = |n: &str| call("api", &[n.into(), f.as_str().into()]);
        let (p, t, cur) = (a("apiParts"), a("apiPts"), gs("F") == *f); let b = if !has_beams(f) { J(JsValue::NULL) } else if cur { global("beams") } else { a("apiLoad") };
        let r = J(js_sys::Promise::all(&js_sys::Array::of3(&p.0, &t.0, &b.0)).into()).wait().await?; let (p, t, b) = (r.at(0), r.at(1), r.at(2));
        let bays = if b.yes() { call("bayList", &[b.0.clone()]) } else { call("bays", &[f.as_str().into()]) }.list(); let (cols, list, beams) = (p.g("cols").list(), p.g("list").list(), b.list());
        for bl in ["A棟", "B棟"] {
            let m: Vec<J> = beams.iter().filter(|x| x.g("d").s("block") == bl).cloned().collect(); let mut c = vec![count(&m, stat, m.len())];
            c.extend(u.k.iter().map(|k| { let n = if k.2 { &cols } else { &bays }.iter().filter(|x| x.s("block") == bl).count(); let q: Vec<J> = list.iter().filter(|x| x.s("block") == bl && x.s("kind") == k.0).cloned().collect(); count(&q, pst, n) }));
            out.borrow_mut().push(Row { f: f.clone(), b: bl.into(), c, pt: t.list().iter().filter(|o| o.s("block") == bl && o.s("st") == "待改善").count() })
        }
        show(&u, &out.borrow())
    }
    Ok(())
}
fn run(u: &Ui) {
    if let Some((r, t)) = DONE.with(|d| d.borrow().clone()) { show(u, &r); u.st.0.set_text_content(Some(&format!("{t} 的數字。完成／應檢查。"))); return }
    let (u, out) = (u.clone(), Rc::new(RefCell::new(vec![])));
    wasm_bindgen_futures::spawn_local(async move {
        let (u2, o2) = (u.clone(), out.clone());
        let job = wasm_bindgen::closure::Closure::once_into_js(move || -> JsValue { wasm_bindgen_futures::future_to_promise(async move { work(u2, floors(), o2).await.map(|_| JsValue::UNDEFINED) }).unchecked_into() });
        match call("busy", &[js(&u.go), "計算中…".into(), job]).wait().await {
            Ok(_) => { let t: String = js_sys::Date::new_0().to_time_string().into(); DONE.with(|d| *d.borrow_mut() = Some((out.borrow().clone(), t.chars().take(5).collect()))); if tools::here("sum") { run(&u) } }
            Err(e) => u.st.0.set_text_content(Some(&format!("計算中斷：{}", msg(e)))),
        }
    })
}
pub fn draw(bx: &El) {
    let p = global("PART"); let k = p.keys().into_iter().filter(|k| p.g(k).s("by") != "free").map(|k| { let x = p.g(&k); (k, x.s("t"), x.s("by") == "col") }).collect();
    let u = Ui { tb: el("div").c("table-wrap sumw").css("border-radius:16px;margin-top:12px").a("tabindex", "0").a("aria-label", "各樓層完成情形，可以左右滑"), st: el("p").c("sub").a("role", "status"), go: el("button").c("btn btn-soft").a("type", "button").a("id", "uGo").k("重新計算"), dl: el("span"), k: Rc::new(k) };
    let u2 = u.clone(); let _ = u.go.clone().on("click", move || { DONE.with(|d| *d.borrow_mut() = None); run(&u2) });
    let _ = bx.clone().k(card("各樓層完成情形").k((&u.st, &u.tb, el("div").c("row").css("gap:8px;margin-top:12px").k((&u.go, &u.dl)))));
    run(&u)
}
