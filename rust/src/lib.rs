//! CAD 轉 Excel：讀圖後的判讀規則和 .xlsx 產出。DWG／DXF 由 libredwg 解開後，把用得到的文字、線、標註交進來。
mod build;
mod draw;
mod form;
mod rebar;
mod xlsx;
use draw::{Db, File};

struct App { files: Vec<File>, out: Vec<u8>, json: Vec<u8> }
static mut APP: App = App { files: Vec::new(), out: Vec::new(), json: Vec::new() };
#[allow(static_mut_refs)]
fn app() -> &'static mut App { unsafe { &mut APP } } // 網頁背景程式只有一條執行緒

#[no_mangle] pub extern "C" fn alloc(n: usize) -> *mut u8 { Box::leak(vec![0u8; n].into_boxed_slice()).as_mut_ptr() }
/// # Safety
/// p 必須是 alloc(n) 給的位址
#[no_mangle] pub unsafe extern "C" fn release(p: *mut u8, n: usize) { drop(Box::from_raw(std::ptr::slice_from_raw_parts_mut(p, n))) }
#[no_mangle] pub extern "C" fn reset() { let a = app(); a.files.clear(); a.out.clear(); a.json.clear(); }
/// 加一份圖：JSON {name, layers, texts, lines, dims, polys}；成功傳回 1
/// # Safety
/// p、n 必須是寫好的 alloc 區塊
#[no_mangle] pub unsafe extern "C" fn add(p: *const u8, n: usize) -> i32 {
    match serde_json::from_slice(std::slice::from_raw_parts(p, n)) { Ok(v) => { app().files.push(draw::read(&Db::new(&v))); 1 } Err(_) => 0 }
}
#[no_mangle] pub extern "C" fn finish() { let a = app(); let b = build::build(&a.files); a.out = xlsx::write(&b.sheets); a.json = build::summary(&a.files, &b).to_string().into_bytes(); }
#[no_mangle] pub extern "C" fn out_ptr() -> *const u8 { app().out.as_ptr() }
#[no_mangle] pub extern "C" fn out_len() -> usize { app().out.len() }
#[no_mangle] pub extern "C" fn json_ptr() -> *const u8 { app().json.as_ptr() }
#[no_mangle] pub extern "C" fn json_len() -> usize { app().json.len() }
