/* CAD 轉 Excel：讀圖後的整理規則。純函式，網頁和測試共用。 */
const clean = s => String(s == null ? '' : s).replace(/\\[fHWACQTp][^;\\]*;/g, '').replace(/\\P/g, ' ').replace(/[{}]/g, '').replace(/%%[uUoO]/g, '').replace(/\\[LlOoKk]/g, '').replace(/\s+/g, ' ').trim();
const pos = e => e.insertionPoint || e.startPoint || {x: 0, y: 0};
const nat = (a, b) => String(a).localeCompare(String(b), 'en', {numeric: true, sensitivity: 'case'});
const cmp = (a, b) => { for (let i = 0; i < a.length; i++) { const c = nat(a[i], b[i]); if (c) return c } return 0 };
const near = (v, list, f) => list.reduce((m, o) => m && Math.abs(f(m) - v) <= Math.abs(f(o) - v) ? m : o, null);

export function texts(db, layer) {
  return db.entities.filter(e => (e.type === 'MTEXT' || e.type === 'TEXT') && (!layer || e.layer === layer)).map(e => ({t: clean(typeof e.text === 'string' ? e.text : e.text && e.text.text), x: pos(e).x, y: pos(e).y, layer: e.layer})).filter(o => o.t);
}
export function kindOf(db) {
  const n = {}; for (const e of db.entities) n[e.layer] = (n[e.layer] || 0) + 1;
  if (n.NBAR && n.TITLE) return 'rebar';
  if (n['S-BEAM-IDEN'] || n['S-COLS-IDEN']) return 'form';
  return 'text';
}

/* ---- 軀體圖：梁、柱、版、門、窗、增築 ---- */
export function form(db) {
  const T = l => texts(db, l), bad = [], r = {b: [], c: [], s: [], d: [], w: [], o: []};
  const B = T('S-BEAM-IDEN');
  for (let i = 0; i < B.length; i++) {
    const t = B[i].t; let m = t.match(/^([A-Za-z]+\d[\w'-]*)_? ?(\d+)x(\d+)(?: ([+-]\d+(?:\.\d+)?))?$/);
    if (m) { r.b.push([m[1].replace(/_$/, ''), +m[2], +m[3], m[4] ? +m[4] : '']); continue }
    if (/^樑[側上]增築$/.test(t)) {
      let j = i + 1, low = ''; while (j < B.length && j < i + 5 && !/^W=/.test(B[j].t)) low += B[j++].t;
      m = B[j] && B[j].t.match(/^W=(\d+)[,.]H=(\d+)$/); if (m) { r.o.push([t + low, +m[1], +m[2]]); i = j } else bad.push(t);
    } else bad.push(t);
  }
  const G = T('S-GRID-IDEN'), L = db.entities.filter(e => e.type === 'LINE' && e.layer === 'S-GRID');
  const ax = (re, flat, k) => { const ls = L.filter(l => Math.abs(l.startPoint[flat] - l.endPoint[flat]) < 1); return G.filter(g => re.test(g.t)).map(g => { const l = near(g[k], ls, o => o.startPoint[k]); return {t: g.t, v: l ? l.startPoint[k] : g[k]} }) };
  const X = ax(/^X\d+$/, 'y', 'y'), Y = ax(/^Y\d+'?$/, 'x', 'x'), C = T('S-COLS-IDEN');
  for (let i = 0; i < C.length; i++) {
    const m = C[i + 1] && C[i + 1].t.match(/^(\d+)x(\d+)$/);
    if (!m || /^\d+x/.test(C[i].t)) { bad.push(C[i].t); continue }
    const a = near(C[i].y, X, o => o.v), b = near(C[i].x, Y, o => o.v);
    r.c.push([C[i].t, +m[1], +m[2], a && Math.abs(a.v - C[i].y) < 100 ? a.t : '', b && Math.abs(b.v - C[i].x) < 100 ? b.t : '']); i++;
  }
  for (const [k, l] of [['d', 'A-DOOR-IDEN'], ['w', 'A-GLAZ-IDEN']]) {
    const t = T(l).map(o => o.t);
    for (let i = 0; i < t.length;) {
      const m = t[i].match(/^([\d.]+)x ?([\d.]+)$/), f = m && (t[i + 2] || '').match(/^FL([+-][\d.]+)$/);
      if (f) { r[k].push([t[i + 1], +m[1], +m[2], +f[1]]); i += 3 } else bad.push(t[i++]);
    }
  }
  const s = T('A-FLOR-IDEN').map(o => o.t);
  for (let i = 0; i < s.length;) {
    const h = s[i].match(/^\+?(-?[\d.]+)$/), m = h && (s[i + 2] || '').match(/^(\w+)\(([\d.]+)\)$/);
    if (m) { r.s.push([m[1], +m[2], +h[1]]); i += 3 } else bad.push(s[i++]);
  }
  const tt = T('G-ANNO-TTLB').map(o => o.t), all = tt.join(' ');
  return {kind: 'form', r, bad, no: (all.match(/\bC\d+F-\d+\b/) || [''])[0], date: (all.match(/\b20\d\d\/\d\d\/\d\d\b/) || [''])[0], zone: (r.c[0] && /^C[AB]/.test(r.c[0][0])) ? r.c[0][0][1] + '棟' : ''};
}

/* ---- 梁配筋施工圖：只讀設計部分，26 欄 ---- */
const HEAD = ['梁編號', '位置X', 'Y', '主筋上層號數', '支數左', '中', '右', '主筋下層號數', '支數左', '中', '右', '上層斷筋左', '右', '下層斷筋左', '右', '箍筋號數', '搭接處', '箍筋間距左', '中', '右', '帽蓋交錯配置', '帽蓋90°置樓板側', '腹筋號數', '支數', '搭接：', '主筋入柱(梁)Ldh：'];
export function rebar(db) {
  const titles = texts(db, 'TITLE').map(o => { const m = o.t.match(/^(.*?)\s*(C?[BGbg]\d+[a-z]?(?:-\d+)?) ?\((\d+)[xX](\d+)\)/); return m && {x: o.x, y: o.y, fl: m[1], n: m[2], size: m[3] + 'x' + m[4], st: [], bars: [], cut: [], warn: []} }).filter(Boolean);
  const dims = l => db.entities.filter(e => e.type === 'DIMENSION' && e.layer === l && e.subDefinitionPoint1 && e.subDefinitionPoint2).map(e => { const a = e.subDefinitionPoint1.x, b = e.subDefinitionPoint2.x; return {lo: Math.min(a, b), hi: Math.max(a, b), x: (a + b) / 2, y: (e.definitionPoint || e.textPoint).y, t: clean(e.text), v: e.measurement || Math.abs(a - b)} });
  /* 上下兩支畫得很近時，上緣到上面那支的圖名為止 */
  for (const t of titles) t.top = Math.min(t.y + 320, ...titles.filter(u => u.y > t.y + 100 && Math.abs(u.x - t.x) < 600).map(u => u.y + 15));
  const row = (x, y, reach, low = 30) => titles.filter(t => y > t.y + low && y < t.top && Math.abs(x - t.x) < reach);
  /* 梁跨由自己的箍筋標註決定 */
  for (const d of dims('NBAR')) { const m = d.t.match(/(?:^|-)(\d*#\d+@\d+)/); if (!m) continue; const t = near(d.x, row(d.x, d.y, 700), o => o.x); if (t) t.st.push({...d, s: m[1]}) }
  for (const t of titles) if (t.st.length) { t.lo = Math.min(...t.st.map(d => d.lo)); t.hi = Math.max(...t.st.map(d => d.hi)); t.mid = t.st.reduce((s, d) => s + d.y, 0) / t.st.length }
  const out = (t, x) => x < t.lo ? t.lo - x : x > t.hi ? x - t.hi : 0;
  const own = (x, y, low) => row(x, y, 900, low).filter(t => t.st.length && out(t, x) <= 60).sort((a, b) => out(a, x) - out(b, x) || Math.abs(a.x - x) - Math.abs(b.x - x))[0];
  for (const o of texts(db, 'NBAR')) { const m = o.t.match(/^(\d+)-(#\d+)( ?\(?E\.?F\.?\)?)?$/i), t = m && own(o.x, o.y); if (t) t.bars.push({n: +m[1], b: m[2], web: !!m[3], x: o.x, y: o.y}) }
  for (const d of dims('DIMS')) { if (d.v < 20) continue; const t = own(d.x, d.y, 15); if (t) t.cut.push(d) }
  const rl = []; for (const e of db.entities) if (e.layer === 'RBAR') { const p = e.type === 'LINE' ? [e.startPoint, e.endPoint] : e.vertices || []; for (let i = 1; i < p.length; i++) if (Math.abs(p[i].y - p[i - 1].y) < 1 && Math.abs(p[i].x - p[i - 1].x) > 20) rl.push({lo: Math.min(p[i].x, p[i - 1].x), hi: Math.max(p[i].x, p[i - 1].x), y: p[i].y}) }
  const grid = texts(db, 'S-GRID-IDEN').filter(o => /^[XY]?\d+'?$/.test(o.t)), ok = texts(db).filter(o => o.t === 'OK');
  /* A／B 棟：x 方向的大空隙分兩群，有 B7-0 或 G0-1 這種小號的是 B 棟 */
  const xs = titles.map(t => t.x).sort((a, b) => a - b); let cutX = null, gap = 8000; for (let i = 1; i < xs.length; i++) if (xs[i] - xs[i - 1] > gap) { gap = xs[i] - xs[i - 1]; cutX = (xs[i] + xs[i - 1]) / 2 }
  const isB = t => /^C?(B\d+-\d|G\d-\d+)$/.test(t.n), nL = titles.filter(t => cutX != null && t.x < cutX && isB(t)).length, nR = titles.filter(t => cutX != null && t.x > cutX && isB(t)).length;
  for (const t of titles) t.z = cutX == null ? '' : (t.x < cutX) === (nL >= nR) ? 'B棟' : 'A棟';
  /* 梁串與 OK：OK 在圖框左下，離第一支梁約 (2800, 1500)；1 對 1，由近到遠；整張沒有 OK 就用大小寫分大小梁 */
  const key = t => t.n.replace(/^C/, '').match(/^[A-Za-z]+\d+/)[0], ch = [];
  for (const t of [...titles].sort((a, b) => a.x - b.x)) { const c = ch.find(c => { const l = c[c.length - 1]; return Math.abs(l.y - t.y) <= 60 && t.x - l.x <= 1000 && key(l) === key(t) }); c ? c.push(t) : ch.push([t]) }
  const pr = []; ok.forEach((o, i) => ch.forEach((c, j) => { const d = Math.hypot(c[0].x - o.x - 2800, c[0].y - o.y - 1500); if (d < 1300) pr.push([d, i, j]) })); pr.sort((a, b) => a[0] - b[0]); const uo = {}, uc = {};
  for (const [, i, j] of pr) if (!uo[i] && !uc[j]) uo[i] = uc[j] = 1;
  ch.forEach((c, j) => c.forEach(t => t.big = Object.keys(uc).length ? !!uc[j] : /^C?[BG]/.test(t.n)));
  const rows = titles.map(t => {
    if (!t.st.length) { t.warn.push('找不到箍筋標註，整支沒有讀'); return {t, v: [t.n, ...Array(25).fill('')]} }
    const w = t.hi - t.lo, side = x => { const f = (x - t.lo) / w; return f < 1 / 3 ? 0 : f > 2 / 3 ? 2 : 1 };
    const bar = (up, name) => {
      const L = t.bars.filter(b => !b.web && (b.y > t.mid) === up), q = [0, 1, 2].map(s => L.filter(b => side(b.x) === s).sort((a, b) => b.y - a.y).map(b => b.n).join('+')), nb = [...new Set(L.map(b => b.b))];
      if (!L.length) t.warn.push(name + '沒讀到'); else if (!q[1]) t.warn.push(name + '中間沒讀到'); if (nb.length > 1) t.warn.push(name + '有兩種號數 ' + nb.join('、'));
      return {own: q.slice(), v: [nb[0] || '', q[0] || q[1], q[1], q[2] || q[1]]};
    };
    const U = bar(true, '上層主筋'), D = bar(false, '下層主筋'), S = ['', '', '']; for (const d of t.st) S[side(d.x)] = d.s;
    if (t.st.length === 1) S.fill(t.st[0].s); else { if (!S[1]) t.warn.push('箍筋中間沒讀到'); S[0] = S[0] || S[1]; S[2] = S[2] || S[1] }
    const half = x => x < (t.lo + t.hi) / 2 ? 0 : 1, rnd = v => Math.round(v), cu = ['', ''], cd = ['', ''];
    const up = t.cut.filter(d => d.y > t.mid), top = Math.max(...up.map(d => d.y)); for (const d of up) if (top - d.y < 10) cu[half(d.x)] = rnd(d.v);
    for (const d of t.cut.filter(d => d.y < t.mid)) cd[half(d.x)] = rnd(d.v);
    const rb = rl.filter(l => l.y < t.mid && l.y > t.y + 30 && l.hi > t.lo - 60 && l.lo < t.hi + 60), rlow = Math.min(...rb.map(l => l.y)), c = (t.lo + t.hi) / 2;
    [0, 1].forEach(h => { if (cd[h] !== '' || !D.own[h * 2] || !D.own[1]) return; const g = rb.filter(l => l.y - rlow < 3 && !(l.lo < c && l.hi > c) && l.hi - l.lo <= .6 * w && half((l.lo + l.hi) / 2) === h).map(l => l.hi - l.lo); if (g.length) cd[h] = rnd(Math.max(...g)) });
    const web = t.bars.filter(b => b.web), m = t.n.replace(/^C/, '').match(/^([BGbg])(\d+)/), gl = grid.filter(o => o.y < t.y && o.y > t.y - 300), a = near(t.lo, gl, o => o.x), b = near(t.hi, gl, o => o.x);
    let span = ''; if (a && b && a !== b && Math.abs(a.x - t.lo) < 200 && Math.abs(b.x - t.hi) < 200) { const g = [a, b].map(o => o.t.replace(/^[XY]/, '')); g.sort((p, q) => (parseFloat(p) - (/'/.test(p) ? .5 : 0)) - (parseFloat(q) - (/'/.test(q) ? .5 : 0))); span = g.join('-') }
    const xB = /b/i.test(m[1]);
    return {t, v: [t.n, xB ? m[2] : span, xB ? span : m[2], ...U.v, ...D.v, ...cu, ...cd, (S[1] || S[0]).replace(/^\d*(#\d+)@.*/, '$1'), 10, ...S, '', '', web.length ? web[0].b : '', web.length ? web.reduce((s, b) => s + b.n * 2, 0) : '', '', '']};
  });
  /* 圖名前面的樓層：最多的單一樓層就是這張圖的樓層；其他如 2F-13F、3F,6F,9F,12F 要包含它才算 */
  const lv = s => { const m = s.match(/^(R)?(\d+)F$/); return m ? +m[2] + (m[1] ? 100 : 0) : null }, cnt = {}; for (const t of titles) if (lv(t.fl) != null) cnt[t.fl] = (cnt[t.fl] || 0) + 1;
  const floor = Object.keys(cnt).sort((a, b) => cnt[b] - cnt[a])[0] || '', f = lv(floor);
  const has = s => { const p = s.split(/[\s,、]+/).filter(Boolean).map(q => q.split(/[-~～]/).map(lv)); return !p.length || p.some(q => q.includes(null)) || p.some(q => f >= q[0] && f <= q[q.length - 1]) };
  for (const t of titles) t.other = f != null && !has(t.fl);
  return {kind: 'rebar', rows, floor, okN: ok.length};
}

/* ---- 組成 Excel 分頁 ---- */
const count = L => { const m = new Map(); for (const r of L) { const k = JSON.stringify(r); m.set(k, (m.get(k) || 0) + 1) } return m };
const FORM = [['b', '梁', ['梁編號', '寬(cm)', '高(cm)', '標示高程(cm)']], ['c', '柱', ['柱編號', '寬(cm)', '深(cm)', 'X軸', 'Y軸']], ['s', '版', ['版編號', '厚度(cm)', '標示高程(cm)']], ['d', '門', ['門編號', '寬(cm)', '高(cm)', '離FL(cm)']], ['w', '窗', ['窗編號', '寬(cm)', '高(cm)', '離FL(cm)']], ['o', '梁增築', ['種類', 'W(cm)', 'H(cm)']]];
export function build(files) {
  const sheets = [], sum = [], notes = [], chk = [], F = files.filter(f => f.kind === 'form'), R = files.filter(f => f.kind === 'rebar'), O = files.filter(f => f.kind === 'text');
  /* 同一個圖號有兩個版次：最新的進清單，舊的只用來比差異 */
  const g = {}; for (const f of F) (g[f.no || f.name] = g[f.no || f.name] || []).push(f);
  const cur = [], old = []; for (const k in g) { g[k].sort((a, b) => a.date < b.date ? 1 : -1); cur.push(g[k][0]); for (let i = 1; i < g[k].length; i++) old.push([g[k][i], g[k][i - 1]]) }
  if (F.length) for (const [k, name, head] of FORM) {
    const rows = []; for (const f of cur) for (const [j, n] of [...count(f.r[k])].map(([j, n]) => [JSON.parse(j), n]).sort((a, b) => cmp(a[0], b[0]))) rows.push([f.zone || f.no || f.name, ...j, n]);
    const total = cur.reduce((s, f) => s + f.r[k].length, 0); sum.push([name, total]); if (rows.length) sheets.push({name, head: ['棟別／圖號', ...head, '標註數'], rows});
  }
  if (old.length) {
    const rows = []; for (const [p, n] of old) for (const [k, name] of FORM) { const a = count(p.r[k]), b = count(n.r[k]); for (const j of [...new Set([...a.keys(), ...b.keys()])].sort()) { const x = a.get(j) || 0, y = b.get(j) || 0; if (x !== y) { const v = JSON.parse(j); rows.push([n.no, n.zone, name, v[0], v.slice(1).join(' / '), p.date, x, n.date, y, x ? y ? '數量不同' : '新版沒有' : '新版才有']) } } }
    sheets.push({name: '新舊版差異', head: ['圖號', '棟別', '類別', '編號', '尺寸／高程', '舊版日期', '舊版標註數', '新版日期', '新版標註數', '結果'], rows}); sum.push(['新舊版差異', rows.length]);
  }
  for (const f of cur) for (const b of f.bad) chk.push([f.name, '', '認不出的標註：' + b]);
  for (const f of R) {
    const pre = R.length > 1 ? f.floor : '', G = {}, use = f.rows.filter(r => !r.t.other), oth = f.rows.filter(r => r.t.other); for (const r of use) (G[(r.t.z || '') + (r.t.big ? '大梁' : '小梁')] = G[(r.t.z || '') + (r.t.big ? '大梁' : '小梁')] || []).push(r);
    for (const k of Object.keys(G).sort()) sheets.push({name: (pre + k).slice(0, 31), head: HEAD, rows: G[k].sort((a, b) => cmp([a.t.n, a.t.x], [b.t.n, b.t.x])).map(r => r.v)});
    if (oth.length) sheets.push({name: (pre + '其他樓層的梁').slice(0, 31), head: ['圖上標示樓層', '棟別', ...HEAD], rows: oth.map(r => [r.t.fl, r.t.z, ...r.v])});
    sum.push([f.floor + ' 梁配筋', use.length]); if (oth.length) sum.push(['其他樓層的梁（未計入）', oth.length]); for (const r of use) for (const w of r.t.warn) chk.push([f.name, r.t.n, w]);
    notes.push('梁配筋：試用中，請抽查對圖再使用。圖上同編號的梁可能只畫一次，支數以平面圖為準。', '梁配筋：兩端沒標的支數、箍筋間距，用中間的值補；搭接處固定填 10；帽蓋、搭接、Ldh 圖上沒有，留空。');
  }
  for (const f of O) { sheets.push({name: ('文字_' + f.name.replace(/\.(dwg|dxf)$/i, '')).replace(/[\\/*?:[\]]/g, ' ').slice(0, 28), head: ['圖層', '文字', 'X', 'Y'], rows: f.rows}); sum.push([f.name + ' 文字', f.rows.length]) }
  if (O.length) notes.push('認不出構件的圖（例如剖面圖），只列出圖上全部文字和位置。');
  if (F.length) notes.push('標註數是圖上標籤的個數，不等於實際支數，不能用來計價。');
  if (chk.length) { sheets.push({name: '要人工確認', head: ['檔案', '編號', '原因'], rows: chk}); sum.push(['要人工確認', chk.length]) }
  const seen = {}; for (const s of sheets) { let n = s.name, i = 2; while (seen[n.toLowerCase()]) n = s.name.slice(0, 28) + '_' + i++; seen[n.toLowerCase()] = 1; s.name = n }
  sheets.unshift({name: '說明', head: ['項目', '內容'], rows: [...files.map(f => ['檔案', [f.name, f.no, f.zone, f.date].filter(Boolean).join('　')]), ...sum.map(s => ['數量：' + s[0], s[1]]), ...notes.map(n => ['注意', n])]});
  return {sheets, sum, notes, chk: chk.length};
}
export function read(db, name) {
  const k = kindOf(db); if (k === 'form') { const f = form(db); if (Object.values(f.r).some(a => a.length)) return {...f, name} }
  if (k === 'rebar') return {...rebar(db), name};
  return {kind: 'text', name, rows: texts(db).sort((a, b) => nat(a.layer, b.layer) || b.y - a.y || a.x - b.x).slice(0, 60000).map(o => [o.layer, o.t, Math.round(o.x * 10) / 10, Math.round(o.y * 10) / 10])};
}

/* ---- 寫 .xlsx（不壓縮的 zip） ---- */
const CT = (() => { const t = new Uint32Array(256); for (let n = 0; n < 256; n++) { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xEDB88320 ^ c >>> 1 : c >>> 1; t[n] = c >>> 0 } return t })();
const crc = b => { let c = ~0; for (let i = 0; i < b.length; i++) c = CT[(c ^ b[i]) & 255] ^ c >>> 8; return ~c >>> 0 };
const esc = s => String(s).replace(/[\x00-\x08\x0b\x0c\x0e-\x1f]/g, '').replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
const col = i => i < 26 ? String.fromCharCode(65 + i) : col(Math.floor(i / 26) - 1) + String.fromCharCode(65 + i % 26);
export function xlsx(sheets) {
  const X = '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>', M = 'http://schemas.openxmlformats.org/spreadsheetml/2006/main', RN = 'http://schemas.openxmlformats.org/officeDocument/2006/relationships', P = 'http://schemas.openxmlformats.org/package/2006/', files = [];
  const cell = (v, r, c, h) => v === '' || v == null ? '' : typeof v === 'number' && isFinite(v) ? `<c r="${col(c)}${r}"${h ? ' s="1"' : ''}><v>${v}</v></c>` : `<c r="${col(c)}${r}" t="inlineStr"${h ? ' s="1"' : ''}><is><t xml:space="preserve">${esc(v)}</t></is></c>`;
  const wid = s => [...String(s == null ? '' : s)].reduce((n, c) => n + (c > '\u2e80' ? 2 : 1), 0);
  sheets.forEach((s, i) => { const all = [s.head, ...s.rows], n = s.head.length; files.push([`xl/worksheets/sheet${i + 1}.xml`, `${X}<worksheet xmlns="${M}"><sheetViews><sheetView workbookViewId="0"${i ? '' : ' tabSelected="1"'}><pane ySplit="1" topLeftCell="A2" activePane="bottomLeft" state="frozen"/></sheetView></sheetViews><cols>${s.head.map((h, c) => `<col min="${c + 1}" max="${c + 1}" width="${Math.min(70, Math.max(6, ...all.slice(0, 400).map(r => wid(r[c]))) + 2)}" customWidth="1"/>`).join('')}</cols><sheetData>${all.map((r, k) => `<row r="${k + 1}">${r.map((v, c) => cell(v, k + 1, c, !k)).join('')}</row>`).join('')}</sheetData><autoFilter ref="A1:${col(n - 1)}${all.length}"/></worksheet>`]) });
  files.push(['[Content_Types].xml', `${X}<Types xmlns="${P}content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml"/>${sheets.map((s, i) => `<Override PartName="/xl/worksheets/sheet${i + 1}.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>`).join('')}</Types>`],
    ['_rels/.rels', `${X}<Relationships xmlns="${P}relationships"><Relationship Id="rId1" Type="${RN}/officeDocument" Target="xl/workbook.xml"/></Relationships>`],
    ['xl/workbook.xml', `${X}<workbook xmlns="${M}" xmlns:r="${RN}"><sheets>${sheets.map((s, i) => `<sheet name="${esc(s.name)}" sheetId="${i + 1}" r:id="rId${i + 1}"/>`).join('')}</sheets></workbook>`],
    ['xl/_rels/workbook.xml.rels', `${X}<Relationships xmlns="${P}relationships">${sheets.map((s, i) => `<Relationship Id="rId${i + 1}" Type="${RN}/worksheet" Target="worksheets/sheet${i + 1}.xml"/>`).join('')}<Relationship Id="rIdS" Type="${RN}/styles" Target="styles.xml"/></Relationships>`],
    ['xl/styles.xml', `${X}<styleSheet xmlns="${M}"><fonts count="2"><font><sz val="11"/><name val="Microsoft JhengHei"/></font><font><b/><sz val="11"/><color rgb="FFFFFFFF"/><name val="Microsoft JhengHei"/></font></fonts><fills count="3"><fill><patternFill patternType="none"/></fill><fill><patternFill patternType="gray125"/></fill><fill><patternFill patternType="solid"><fgColor rgb="FF00555E"/></patternFill></fill></fills><borders count="1"><border/></borders><cellStyleXfs count="1"><xf/></cellStyleXfs><cellXfs count="2"><xf xfId="0"/><xf xfId="0" fontId="1" fillId="2" applyFont="1" applyFill="1"/></cellXfs><cellStyles count="1"><cellStyle name="Normal" xfId="0" builtinId="0"/></cellStyles></styleSheet>`]);
  const en = new TextEncoder(), parts = [], cd = []; let off = 0, cs = 0;
  const hd = (sig, len, w) => { const b = new Uint8Array(len), v = new DataView(b.buffer); v.setUint32(0, sig, true); for (const [o, n, x] of w) n === 2 ? v.setUint16(o, x, true) : v.setUint32(o, x, true); return b };
  for (const [n, t] of files) {
    const nb = en.encode(n), d = en.encode(t), c = crc(d);
    parts.push(hd(0x04034b50, 30, [[4, 2, 20], [6, 2, 0x800], [12, 2, 33], [14, 4, c], [18, 4, d.length], [22, 4, d.length], [26, 2, nb.length]]), nb, d);
    cd.push(hd(0x02014b50, 46, [[4, 2, 20], [6, 2, 20], [8, 2, 0x800], [14, 2, 33], [16, 4, c], [20, 4, d.length], [24, 4, d.length], [28, 2, nb.length], [42, 4, off]]), nb); off += 30 + nb.length + d.length; cs += 46 + nb.length;
  }
  parts.push(...cd, hd(0x06054b50, 22, [[8, 2, files.length], [10, 2, files.length], [12, 4, cs], [16, 4, off]]));
  const res = new Uint8Array(off + cs + 22); let o = 0; for (const p of parts) { res.set(p, o); o += p.length } return res;
}
