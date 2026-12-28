// 사전 내용 안에서 돈다 — 높이를 알리고, 누른 링크와 단축키를 바깥 화면에 넘긴다.
(() => {
  const tell = m => parent.postMessage(m, '*');
  const audio = /\.(mp3|wav|ogg|oga|opus|m4a|aac|spx)$/i;
  const decode = s => { try { return decodeURIComponent(s); } catch { return s; } };
  let playing;

  function play(name) {
    playing?.pause();
    playing = new Audio(name.replace(/^[\/\\.]+/, '').split(/[\/\\]/).map(p => encodeURIComponent(decode(p))).join('/'));
    playing.play().catch(() => tell({ silent: true }));
  }

  function jump(id) {
    id = decode(id);
    const at = document.getElementById(id) || document.getElementsByName(id)[0];
    if (at) tell({ y: at.getBoundingClientRect().top });
  }

  addEventListener('click', e => {
    const a = e.target.closest?.('a[href], area[href]');
    if (!a) return;
    const href = (a.getAttribute('href') || '').trim();
    if (/^javascript:/i.test(href)) return;
    e.preventDefault();
    const m = /^([a-z][a-z0-9+.-]*):(?:\/\/)?(.*)$/is.exec(href);
    const kind = m ? m[1].toLowerCase() : '';
    if (kind === 'http' || kind === 'https') return tell({ open: href });
    if (kind === 'sound') return play(m[2]);
    if (kind && kind !== 'entry' && kind !== 'bword' && kind !== 'mdict') return;
    const to = m ? m[2] : href;
    if (!to) return;
    if (to[0] === '#') return jump(to.slice(1));
    if (!kind && audio.test(to)) return play(to);
    // 낱말에 든 # 은 살리고, 뒤에 붙은 위치만 뗀다.
    const cut = to.lastIndexOf('#');
    tell({ go: decode(cut > 0 ? to.slice(0, cut) : to).replace(/\/$/, ''), full: decode(to) });
  });

  addEventListener('keydown', e => {
    const ctrl = e.ctrlKey && !e.altKey, k = e.key;
    if (k === 'Escape' || k === 'F5' || (e.altKey && /^Arrow(Left|Right)$/.test(k)) || (ctrl && /^[lkrd=+\-0]$/i.test(k))) {
      e.preventDefault();
      tell({ key: k, ctrl, alt: e.altKey });
    }
  });
  addEventListener('mouseup', e => { if (e.button === 3 || e.button === 4) { e.preventDefault(); tell({ key: e.button === 3 ? 'ArrowLeft' : 'ArrowRight', alt: true }); } });
  addEventListener('wheel', e => { if (e.ctrlKey) { e.preventDefault(); tell({ key: e.deltaY < 0 ? '=' : '-', ctrl: true }); } }, { passive: false });
  addEventListener('message', e => {
    if (e.source !== parent) return;
    if ('dark' in e.data) document.documentElement.classList.toggle('wd-dark', e.data.dark);
    if (heads[e.data.jump]) tell({ y: heads[e.data.jump].getBoundingClientRect().top });
  });

  // 고른 글은 글자만 복사한다. 한글이나 워드에 붙일 때 사전의 글꼴·색·표가 따라가지 않는다.
  addEventListener('copy', e => {
    const text = getSelection().toString().replace(/\u00a0/g, ' ').replace(/ *\n[ \n]*/g, '\r\n').trim();
    if (!text || /^(input|textarea)$/i.test(document.activeElement?.tagName)) return;
    e.clipboardData.setData('text/plain', text);
    e.preventDefault();
    e.stopImmediatePropagation();
  }, true);

  // 목차 — 보이는 제목만 모아 알리고, 바깥 화면에서 고르면 그 높이를 알린다.
  let heads = [], sent = '[]';
  const contents = () => {
    heads = [...document.querySelectorAll('h1,h2,h3,h4,h5,h6')].filter(h => h.getClientRects().length && h.textContent.trim()).slice(0, 500);
    const toc = heads.map(h => [+h.tagName[1], h.textContent.trim().replace(/\s+/g, ' ').slice(0, 120)]), now = JSON.stringify(toc);
    if (now !== sent) { sent = now; tell({ toc }); }
  };

  let last = 0;
  const measure = () => {
    if (!document.body || !innerWidth) return; // 접어 둔 틀은 재지 않는다
    contents();
    const h = Math.ceil(Math.max(document.documentElement.getBoundingClientRect().height, document.body.scrollHeight))
      + (document.documentElement.scrollWidth > innerWidth ? 16 : 0);
    if (h !== last) tell({ height: last = h });
  };
  addEventListener('DOMContentLoaded', () => { new ResizeObserver(measure).observe(document.body); measure(); });
  addEventListener('load', measure);
})();
