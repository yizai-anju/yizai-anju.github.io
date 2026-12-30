/* 工具箱「CAD 轉 Excel」：圖檔只在這台手機或電腦裡讀，不會上傳。 */
(function () {
  if (typeof TOOLS === 'undefined' || typeof tool !== 'function' || TOOLS.some(function (t) { return t[0] === 'cad' })) return;
  var base = document.currentScript.src.replace(/[^/]*$/, ''), w = null, url = null, old = tool;
  TOOLS.push(['cad', 'CAD 轉 Excel']);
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
      };
      st.textContent = '準備讀圖程式…'; w.postMessage(L);
    };
    box.append(el('section', {class: 'card pad'}, el('h2', {class: 'section-title', text: 'CAD 轉 Excel'}), el('ul', {class: 'grid', css: 'gap:4px;margin:8px 0 16px'},
      ['軀體圖：列出梁、柱、版、門、窗、梁增築。', '同一張圖一起選新版和舊版，會多一頁「新舊版差異」。', '梁配筋施工圖：列出主筋、斷筋、箍筋、腹筋（試用中，請對圖再用）。', '圖檔只在這台手機或電腦裡讀，不會上傳。第一次要下載約 2 MB。'].map(function (t) { return el('li', {text: t}) })), btn, file, st, res));
  }
  tool = function () { if (TOOL !== 'cad') return old(); TOOL = 'bar'; old(); TOOL = 'cad'; document.querySelectorAll('#main [data-t],[data-t]').forEach(function (b) { b.setAttribute('aria-pressed', String(b.getAttribute('data-t') === 'cad')) }); var box = document.getElementById('toolBox'); box.replaceChildren(); pane(box) };
})();
