import {LibreDwg, Dwg_File_Type} from './libredwg-web.js';
import {pack, load} from './rust.js';
let L = null, run = null;
/* 平常用 Rust 版整理；手機跑不動時改用原本的 JavaScript 版，結果一樣 */
async function tidy(dbs) {
  try {
    run = run || await load(fetch(new URL('cadread.wasm', import.meta.url)).then(r => { if (!r.ok) throw new Error('wasm'); return r.arrayBuffer() }));
    return {...run(dbs.map(([db, name]) => pack(db, name))), by: 'rust'};
  } catch (e) {
    run = null; const {read, build, xlsx} = await import('./core.js'), out = dbs.map(([db, name]) => read(db, name)), r = build(out);
    const beams = out.filter(f => f.kind === 'rebar').map(f => ({name: f.name, floor: f.floor, rows: f.rows.filter(r => !r.t.other).map(r => ({block: (r.t.z || '')[0] || '', big: !!r.t.big, v: r.v})), warn: f.rows.filter(r => !r.t.other && (r.t.warn.length || !r.t.z)).map(r => r.t.n + '：' + (r.t.warn.join('、') || '分不出棟別'))}));
    return {sum: r.sum, notes: r.notes, beams, x: xlsx(r.sheets), by: 'js'};
  }
}
onmessage = async ev => {
  try {
    postMessage({s: '準備讀圖程式…'});
    L = L || await LibreDwg.create(new URL('.', import.meta.url).href.replace(/\/$/, ''));
    const out = [], bad = [];
    for (const [i, f] of ev.data.entries()) {
      postMessage({s: `讀圖中 ${i + 1}／${ev.data.length}：${f.name}`});
      let d = null;
      try {
        const buf = await f.arrayBuffer();
        d = L.dwg_read_data(buf, /\.dxf$/i.test(f.name) ? Dwg_File_Type.DXF : Dwg_File_Type.DWG);
        if (d == null) throw 0;
        const db = L.convert(d); if (!db.entities.length) throw 0; out.push([db, f.name]);
      } catch (e) { bad.push(f.name) }
      if (d != null) try { L.dwg_free(d) } catch (e) {}
    }
    if (!out.length) return postMessage({e: '讀不出這個檔案：' + bad.join('、') + '。請確認是 DWG 或 DXF，或用 CAD 另存成 2018 版 DWG 再試。'});
    const {sum, notes, beams, x, by} = await tidy(out);
    postMessage({ok: 1, by, beams, sum, notes, bad, x, name: 'CAD轉Excel_' + out[0][1].replace(/\.(dwg|dxf)$/i, '') + (out.length > 1 ? `_等${out.length}份` : '') + '.xlsx'}, [x.buffer]);
  } catch (e) { postMessage({e: '讀圖程式沒有載入成功，請確認網路後再試。'}) }
};
