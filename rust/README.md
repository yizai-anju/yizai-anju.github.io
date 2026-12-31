工地自檢網站的 Rust 原始碼。
- cad：CAD 轉 Excel 的判讀和 .xlsx 產出，編譯成 cad/cadread.wasm
- ui：網站畫面，編譯成 app/（wasm-bindgen 0.2.100，--target web）

cargo build --release --target wasm32-unknown-unknown
wasm-bindgen --target web --no-typescript --out-dir ../app target/wasm32-unknown-unknown/release/siteui.wasm
cp target/wasm32-unknown-unknown/release/cadread.wasm ../cad/
