/* 工具箱「CAD 轉 Excel」：圖檔只在這台手機或電腦裡讀，不會上傳；梁配筋施工圖讀出的梁資料會寫進後台。 */
(function () {
  if (typeof TOOLS === 'undefined' || typeof tool !== 'function' || TOOLS.some(function (t) { return t[0] === 'cad' })) return;
  var base = document.currentScript.src.replace(/[^/]*$/, ''), w = null, url = null, old = tool;
  TOOLS.push(['cad', 'CAD 轉 Excel']);
  function names(t, L) { return L && L.length ? el('p', {text: t + L.length + ' 支：' + L.join('、')}) : null }
  function kids(L) { return L.filter(Boolean) }
  function send(f, box) { // 一份梁配筋施工圖：沒有梁資料的樓層直接建立，有的只列差異
    var st = el('p', {role: 'status', class: 'cadUp'}), more = el('div', {class: 'grid', css: 'gap:8px'}); box.append(el('section', {class: 'grid', css: 'gap:8px;border-top:1px solid var(--grey-200);padding-top:12px'}, el('h3', {text: '帶入後台'}), st, more));
    var go = function (rep) {
      more.replaceChildren(); if (!who) { st.textContent = '填姓名後就會帶入後台。'; more.replaceChildren(el('button', {class: 'btn', type: 'button', text: '填姓名', css: 'justify-self:start', onclick: function () { go(rep) }})) }
      named(function () {
        more.replaceChildren(); st.textContent = '帶入後台中：' + f.floor + 'L 梁 ' + f.rows.length + ' 支…';
        api('apiCadImport', f.floor, f.rows, !!rep, who).then(function (r) { return r.st === 'have' ? diff(r) : done(r) }).catch(function (e) {
          st.textContent = '沒有帶入後台：' + (e && e.message || e || '連線失敗'); more.replaceChildren(el('button', {class: 'btn', type: 'button', text: '再試一次', onclick: function () { go(rep) }}));
        });
      });
    }, done = function (r) {
      st.textContent = '已帶入後台：' + f.floor + 'L 梁 ' + r.n + ' 支（' + Object.keys(r.seq).map(function (b) { return b + '棟 ' + r.seq[b] }).join('、') + '）。';
      more.replaceChildren.apply(more, kids([el('button', {class: 'btn btn-primary', type: 'button', text: '看 ' + f.floor + 'L 梁', css: 'justify-self:start', onclick: function () { PF = f.floor; PLV = 1; var p = load(f.floor); if (p) p.then(function () { view('fill') }) }}),
        names('圖上只畫一次、照' + (r.src || '平面圖') + '補足 ', r.add), names('位置要自己填 ', r.nopos), names('帽蓋要自己選 ', r.nocap), names((r.from || '') + 'L 有、這張圖沒有畫 ', r.miss), r.from ? el('p', {text: '位置和帽蓋參考 ' + r.from + 'L 同編號的梁，配筋都來自這張圖。'}) : null]));
      return api('apiFloors').then(function (x) { floors = x }).catch(function () {});
    }, diff = function (r) {
      st.textContent = f.floor + 'L 已經有 ' + r.n + ' 支梁' + (r.why ? '（' + r.why + '）' : '') + '，沒有改動。' + (r.diff.length || r.less.length || r.more.length ? '和這張圖不同的地方：' : '配筋和這張圖都相同。');
      more.replaceChildren.apply(more, kids([r.diff.length ? el('ul', {class: 'grid', css: 'gap:6px'}, r.diff.map(function (d) { return el('li', {}, el('b', {text: d[0]}), el('span', {text: '　' + d[1].map(function (x) { return x[0] + '：網站 ' + (x[1] || '空白') + '，圖 ' + (x[2] || '空白') }).join('；')})) })) : null,
        r.less.length ? el('p', {text: '網站有、圖上沒有或較少：' + r.less.join('、')}) : null, r.more.length ? el('p', {text: '圖上有、網站沒有或較少：' + r.more.join('、')}) : null,
        r.why || !(r.diff.length || r.less.length || r.more.length) ? null : el('button', {class: 'btn', type: 'button', text: '用這張圖換掉 ' + f.floor + 'L 的梁資料', css: 'justify-self:start', onclick: function () { go(true) }})]));
    };
    if (!f.floor || !f.rows.length) { st.textContent = '沒有帶入後台：讀不出樓層或梁。'; return }
    if (f.warn.length) { st.textContent = '還沒帶入後台，這幾支先對圖：'; more.replaceChildren(el('p', {text: f.warn.join('；')}), el('button', {class: 'btn', type: 'button', text: '對過了，帶入後台', css: 'justify-self:start', onclick: function () { go() }})); return }
    go();
  }
  function pane(box) {
    var file = el('input', {type: 'file', multiple: '', id: 'cadFile', 'aria-label': '選 CAD 檔', css: 'display:none'}), st = el('p', {id: 'cadSt', role: 'status', css: 'margin-top:12px'}), res = el('div', {id: 'cadRes', class: 'grid', css: 'gap:12px;margin-top:12px'}),
      btn = el('button', {class: 'btn btn-primary', type: 'button', text: '選 DWG／DXF（可多選）', onclick: function () { file.click() }});
    file.onchange = function () {
      var L = [].slice.call(file.files); file.value = ''; if (!L.length) return;
      res.replaceChildren(); var no = L.filter(function (f) { return !/\.(dwg|dxf)$/i.test(f.name) });
      if (no.length) { st.textContent = '只能選 .dwg 或 .dxf。壓縮檔請先解開：' + no.map(function (f) { return f.name }).join('、'); return }
      btn.disabled = true; if (!w) w = new Worker(base + 'worker.js', {type: 'module'});
      w.onerror = function () { w = null; btn.disabled = false; st.textContent = '讀圖程式沒有載入成功，請確認網路後再試。' };
      w.onmessage = function (ev) {
        var m = ev.data; if (m.s) { st.textContent = m.s; return } btn.disabled = false; if (m.e) { st.textContent = m.e; return }
        st.textContent = '讀好了' + (m.bad.length ? '，這幾份讀不出來：' + m.bad.join('、') : '。');
        if (url) URL.revokeObjectURL(url); url = URL.createObjectURL(new Blob([m.x], {type: 'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet'}));
        res.replaceChildren(el('ul', {class: 'grid', css: 'gap:6px'}, m.sum.map(function (s) { return el('li', {css: 'display:flex;justify-content:space-between;gap:12px;border-bottom:1px solid var(--grey-200);padding:4px 0'}, el('span', {text: s[0]}), el('b', {class: 'num', text: String(s[1])})) })),
          el('a', {class: 'btn btn-primary', id: 'cadDl', href: url, download: m.name, css: 'text-decoration:none;justify-self:start', text: '下載 Excel'}), el('div', {class: 'grid', css: 'gap:4px'}, m.notes.map(function (n) { return el('p', {text: n}) })));
        var up = el('div', {id: 'cadUp', class: 'grid', css: 'gap:12px'}), seen = {}; res.prepend(up);
        m.beams.forEach(function (f) { if (seen[f.floor]) { up.append(el('p', {text: f.name + '：同一層一次只帶入一份，請分開選。'})); return } seen[f.floor] = 1; send(f, up) });
      };
      st.textContent = '準備讀圖程式…'; w.postMessage(L);
    };
    box.append(el('section', {class: 'card pad'}, el('h2', {class: 'section-title', text: 'CAD 轉 Excel'}), el('ul', {class: 'grid', css: 'gap:4px;margin:8px 0 16px'},
      ['軀體圖：列出梁、柱、版、門、窗、梁增築。', '同一張圖一起選新版和舊版，會多一頁「新舊版差異」。', '梁配筋施工圖：讀出主筋、斷筋、箍筋、腹筋，自動帶入後台的梁資料（試用中，請對圖）。', '已經有梁資料的樓層不會被改掉，只列出和圖不同的地方。', '圖檔只在這台手機或電腦裡讀，不會上傳。第一次要下載約 2 MB。'].map(function (t) { return el('li', {text: t}) })), btn, file, st, res));
  }
  tool = function () { if (TOOL !== 'cad') return old(); TOOL = 'bar'; old(); TOOL = 'cad'; document.querySelectorAll('#main [data-t],[data-t]').forEach(function (b) { b.setAttribute('aria-pressed', String(b.getAttribute('data-t') === 'cad')) }); var box = document.getElementById('toolBox'); box.replaceChildren(); pane(box) };
})();
/* 首頁不放 3D 大樓模型：平面圖移到卡片區，電腦上佔左邊兩列。照片表的模型不變。 */
(function () {
  if (typeof homeV !== 'function' || typeof b3card !== 'function') return;
  var home = homeV, card = b3card;
  document.head.append(el('style', {text: '@media(min-width:1024px){.hgrid>.hplan{grid-row:span 2}}'}));
  homeV = function () {
    b3card = function () { return el('span', {hidden: ''}) };
    try { home() } finally { b3card = card }
    var r = document.querySelector('#main .b3row,.b3row'), g = document.querySelector('.hgrid'), p = r && r.querySelector('section'); if (!p || !g) return;
    p.classList.add('hplan'); g.prepend(p); r.remove();
  };
  if (V === 'home' && document.querySelector('.b3row')) draw();
})();
/* Rust 版畫面（原始碼在 rust/ui）：載入後換掉上面的首頁和工具箱；載入失敗或出錯就繼續用 JavaScript 版。 */
(function () {
  if (typeof homeV !== 'function' || typeof tool !== 'function' || !window.WebAssembly) return;
  var base = document.currentScript.src.replace(/cad\/[^/]*$/, ''), oh = homeV, ot = tool;
  import(base + 'app/siteui.js').then(function (m) {
    return m.default({module_or_path: base + 'app/siteui_bg.wasm'}).then(function () {
      m.start(base + 'cad/');
      var use = function (rs, js) { return function () { if (window.UI !== 'rust') return js.apply(this, arguments); try { return rs.apply(null, arguments) } catch (e) { window.UI = 'js'; window.UIERR = e; if (window.console) console.warn('Rust 畫面出錯，改用原本的版本', e); return js.apply(this, arguments) } } };
      document.head.append(el('style', {text: '@media(min-width:1024px){.hgrid>.hplan{grid-row:span 2}}'}));
      window.UI = 'rust'; homeV = use(m.home, oh); tool = use(m.tool, ot);
      ['part', 'pdet', 'pmenu', 'piss', 'popen', 'pgo', 'pdocx', 'fill', 'nob', 'sheet', 'menu', 'paint', 'pick', 'home_', 'detail', 'issues', 'sync', 'draft', 'live', 'limPop', 'bLive', 'fixBar', 'partMeet', 'pGap', 'bworkers', 'bfind', 'warp', 'inkCell', 'paperQuad', 'handRow', 'oxHand', 'oxText', 'oxLog', 'oxSpot', 'oxLike', 'oxNum', 'oxRead', 'turn', 'thumb', 'bigPic', 'exifDay', 'shrink', 'ocr', 'look', 'readOne', 'oxMix', 'bulk', 'bdraw', 'bset', 'photo', 'upDraw', 'fileRow', 'chkDraw', 'chkPhoto', 'lapShow', 'pt', 'insp', 'ineed', 'wordBtn', 'wordOpen', 'bboxes', 'bays', 'bayList', 'bayBox', 'colBox', 'placeAt', 'blockAt', 'tgBox', 'near', 'blk', 'planBox', 'plan1', 'fsBtns', 'fsEnd', 'nearHit', 'toast', 'busy', 'modal', 'askVoid', 'leave', 'askName', 'head', 'phPills', 'xpicks', 'xwait', 'xout', 'xlog', 'sfail', 'flash', 'tipBar', 'toDet', 'big', 'lookX', 'shotBox', 'shotGet', 'pboard'].forEach(function (k) { if (typeof window[k] === 'function') window[k] = use(m[k], window[k]) });
    });
  }).catch(function (e) { window.UI = 'js'; window.UIERR = e });
})();
