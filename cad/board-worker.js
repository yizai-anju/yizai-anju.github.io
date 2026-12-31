// 背景執行緒：找自檢板（Rust，原始碼在 rust/board）
import init, {board_tpl, board_find} from '../app/siteui.js';
const ready = init({module_or_path: new URL('../app/siteui_bg.wasm', import.meta.url)});
onmessage = async e => {
  const m = e.data; await ready;
  if (m.tpl) { for (const k of Object.keys(m.tpl)) board_tpl(k, m.tpl[k]); return postMessage({up: 1}) }
  let r = null, er = ''; try { r = board_find(new Uint8Array(m.b), m.w, m.h, m.W, m.H, m.ks) } catch (x) { er = String(x) } postMessage({r, er});
};
ready.catch(e => { throw e });
