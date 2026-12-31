/* 判讀和 Excel 產出用 Rust 寫（原始碼在 rust/），這裡只負責把圖上用得到的東西交過去、把結果拿回來。 */
const P = e => e.insertionPoint || e.startPoint || {x: 0, y: 0}, en = new TextEncoder(), de = new TextDecoder();
export function pack(db, name) {
  const layers = new Set(), o = {name, texts: [], lines: [], dims: [], polys: []};
  for (const e of db.entities) {
    const l = e.layer; layers.add(l);
    if (e.type === 'TEXT' || e.type === 'MTEXT') { const t = typeof e.text === 'string' ? e.text : e.text && e.text.text, p = P(e); if (t != null) o.texts.push([l, String(t), p.x, p.y]) }
    else if (e.type === 'DIMENSION') { const a = e.subDefinitionPoint1, b = e.subDefinitionPoint2; if (a && b) o.dims.push([l, String(e.text == null ? '' : e.text), a.x, b.x, (e.definitionPoint || e.textPoint).y, e.measurement || 0]) }
    else if (e.type === 'LINE' && l === 'S-GRID') o.lines.push([l, e.startPoint.x, e.startPoint.y, e.endPoint.x, e.endPoint.y]);
    if (l === 'RBAR') o.polys.push((e.type === 'LINE' ? [e.startPoint, e.endPoint] : e.vertices || []).map(p => [p.x, p.y]));
  }
  o.layers = [...layers]; return o;
}
export async function load(bytes) {
  let X; const str = (p, n) => de.decode(new Uint8Array(X.memory.buffer, p, n)), col = new Intl.Collator('en', {numeric: true, sensitivity: 'case'});
  X = (await WebAssembly.instantiate(await bytes, {env: {nat: (a, an, b, bn) => col.compare(str(a, an), str(b, bn))}})).instance.exports;
  return files => {
    X.reset();
    for (const f of files) { const b = en.encode(JSON.stringify(f)), p = X.alloc(b.length); new Uint8Array(X.memory.buffer, p, b.length).set(b); const ok = X.add(p, b.length); X.release(p, b.length); if (!ok) throw new Error('add') }
    X.finish(); const r = JSON.parse(str(X.json_ptr(), X.json_len())); r.x = new Uint8Array(X.memory.buffer, X.out_ptr(), X.out_len()).slice(); X.reset(); return r;
  };
}
