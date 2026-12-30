import {LibreDwg, Dwg_File_Type} from './libredwg-web.js';
import {read, build, xlsx} from './core.js';
let L = null;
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
        const db = L.convert(d); if (!db.entities.length) throw 0; out.push(read(db, f.name));
      } catch (e) { bad.push(f.name) }
      if (d != null) try { L.dwg_free(d) } catch (e) {}
    }
    if (!out.length) return postMessage({e: '讀不出這個檔案：' + bad.join('、') + '。請確認是 DWG 或 DXF，或用 CAD 另存成 2018 版 DWG 再試。'});
    const r = build(out), x = xlsx(r.sheets);
    postMessage({ok: 1, sum: r.sum, notes: r.notes, bad, x, name: 'CAD轉Excel_' + out[0].name.replace(/\.(dwg|dxf)$/i, '') + (out.length > 1 ? `_等${out.length}份` : '') + '.xlsx'}, [x.buffer]);
  } catch (e) { postMessage({e: '讀圖程式沒有載入成功，請確認網路後再試。'}) }
};
