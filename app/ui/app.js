const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const $ = id => document.getElementById(id);
const ORIGIN = 'http://dict.localhost';

const TEXT = {
  ko: {
    app: '윈딕', find: '낱말 찾기', back: '뒤로 (Alt+←)', forward: '앞으로 (Alt+→)', menu: '설정',
    dicts: '사전', addFile: '파일 넣기', addFolder: '폴더 넣기', theme: '화면', system: '윈도 설정대로', light: '밝게', dark: '어둡게',
    size: '크기', close: '닫기', up: '위로', down: '아래로', remove: '목록에서 빼기',
    welcome: '사전을 넣어 주세요', welcomeSub: 'MDict 사전 파일(mdx)을 이 창에 끌어다 놓거나 단추로 고르세요. 그림·소리 파일(mdd)은 같은 폴더에 있으면 함께 열립니다.',
    opening: '여는 중… 큰 사전은 처음에 몇 초 걸립니다', words: n => `낱말 ${n.toLocaleString()}개`,
    helpCheck: '체크를 끄면 찾을 때 빠집니다. 목록에는 남아 있어 언제든 다시 켤 수 있습니다.',
    helpOrder: '위에 있는 사전의 풀이가 먼저 나옵니다.',
    helpRemove: '목록에서 뺍니다. 사전 파일은 지워지지 않습니다. 같은 이름의 새 파일로 덮어쓸 때는 먼저 ✕로 빼 주세요.',
    helpAdd: '사전 파일(mdx)이나 폴더를 이 창에 끌어다 놓아도 들어갑니다. 켜 둔 채로 넣고 뺄 수 있습니다.',
    ask: '사전에 든 인터넷 주소를 브라우저에서 열까요?', openWeb: '열기', cancel: '취소',
    results: '찾기', stars: '즐겨찾기', history: '기록', toc: '목차',
    starOn: w => `「${w}」 즐겨찾기에 넣기 (Ctrl+D)`, starOff: w => `「${w}」 즐겨찾기에서 빼기 (Ctrl+D)`,
    noStars: '낱말을 보다가 위의 별을 누르면 여기에 모입니다.', noHistory: '본 낱말이 여기에 남습니다.', drop: '여기서 빼기',
    about: '정보', aboutNew: v => `정보 — 새 버전 ${v} 있음`, menuNew: v => `설정 — 새 버전 ${v} 있음`,
    by: '만든 사람: 조경래\nMDict 사전(mdx·mdd)을 그대로 여는 사전 프로그램.\n광고와 제휴 프로그램이 없고 사용 기록을 모으지 않습니다.',
    daily: '하루에 한 번 새 버전 확인(깃허브에 접속합니다)', checked: d => `마지막으로 확인한 날: ${d}`, checkNow: '새 버전 확인', getNow: '받아서 바꾸기',
    checking: '확인하는 중입니다…', getting: '받는 중입니다…', newest: '지금 버전이 가장 새 버전입니다.',
    found: (v, d, now) => `새 버전 ${v} (${d})이 나왔습니다. 지금 버전은 ${now}입니다. 받아서 바꾸면 프로그램이 다시 켜집니다.`,
    fail: { net: n => `깃허브에 접속하지 못했습니다(${n}).`, fake: () => '받은 파일의 서명이 맞지 않아 쓰지 않았습니다.', write: e => `파일을 바꾸지 못했습니다. 지금 버전은 그대로입니다. ${e}`, reopen: () => '새 버전으로 바꿨습니다. 프로그램을 닫았다가 다시 열어 주세요.' },
    clear: '기록 모두 지우기', clearAsk: '기록을 모두 지울까요?', clearSub: '즐겨찾기는 그대로 남습니다.', clearYes: '지우기',
    none: '찾는 말이 없습니다', near: '찾는 말이 없어 가까운 낱말을 보입니다', silent: '소리를 틀 수 없습니다',
    io: '파일을 열 수 없습니다. 옮기거나 지우지 않았는지 살펴 주세요', bad: '망가졌거나 MDict 사전이 아닌 파일입니다', locked: '등록 번호가 있어야 열리는 사전이라 열 수 없습니다', version: '아직 읽지 못하는 새 형식(MDict 3)입니다',
  },
  en: {
    app: 'WinDic', find: 'Look up', back: 'Back (Alt+←)', forward: 'Forward (Alt+→)', menu: 'Settings',
    dicts: 'Dictionaries', addFile: 'Add files', addFolder: 'Add folder', theme: 'Theme', system: 'Same as Windows', light: 'Light', dark: 'Dark',
    size: 'Zoom', close: 'Close', up: 'Move up', down: 'Move down', remove: 'Remove from list',
    welcome: 'Add a dictionary', welcomeSub: 'Drop MDict files (.mdx) here or pick them with the buttons. Images and sounds (.mdd) in the same folder open along with them.',
    opening: 'Opening… large dictionaries take a few seconds the first time', words: n => `${n.toLocaleString()} entries`,
    helpCheck: 'Uncheck to leave a dictionary out of searches. It stays in the list, so you can turn it back on any time.',
    helpOrder: 'Results from dictionaries higher in the list come first.',
    helpRemove: 'Takes the dictionary off the list. The file itself is not deleted. Do this before you overwrite a dictionary with a new file of the same name.',
    helpAdd: 'You can also drop .mdx files or folders on this window. No restart is needed.',
    ask: 'Open this web address from the dictionary in your browser?', openWeb: 'Open', cancel: 'Cancel',
    results: 'Results', stars: 'Favorites', history: 'History', toc: 'Contents',
    starOn: w => `Add “${w}” to favorites (Ctrl+D)`, starOff: w => `Remove “${w}” from favorites (Ctrl+D)`,
    noStars: 'Click the star above while reading an entry to keep it here.', noHistory: 'Words you open are listed here.', drop: 'Remove from this list',
    about: 'About', aboutNew: v => `About — version ${v} is out`, menuNew: v => `Settings — version ${v} is out`,
    by: 'By Cho Kyoung Rae\nOpens MDict dictionaries (mdx, mdd) as they are.\nNo ads, no bundled software, no usage data.',
    daily: 'Check for a new version once a day (connects to GitHub)', checked: d => `Last checked: ${d}`, checkNow: 'Check now', getNow: 'Download and update',
    checking: 'Checking…', getting: 'Downloading…', newest: 'You have the newest version.',
    found: (v, d, now) => `Version ${v} (${d}) is out. You have ${now}. WinDic restarts after the update.`,
    fail: { net: n => `Could not reach GitHub (${n}).`, fake: () => 'The signature did not match, so the download was not used.', write: e => `Could not replace the files. Your version is unchanged. ${e}`, reopen: () => 'Updated. Please close WinDic and open it again.' },
    clear: 'Clear history', clearAsk: 'Clear all history?', clearSub: 'Your favorites will stay.', clearYes: 'Clear',
    none: 'Nothing found', near: 'No match. Showing the closest words', silent: 'Cannot play this sound',
    io: 'Cannot open the file. It may have been moved or deleted', bad: 'The file is damaged or is not an MDict dictionary', locked: 'This dictionary needs a registration code and cannot be opened', version: 'This newer format (MDict 3) is not supported yet',
  },
};
const T = TEXT[navigator.language.startsWith('ko') ? 'ko' : 'en'];

let dicts = [], theme = 'system', zoom = 1;
let words = [], at = -1;            // 왼쪽 목록과 고른 줄
let past = [], here = -1;           // 본 낱말들과 지금 위치
let kind = 'find', kept = { stars: [], history: [] }; // 왼쪽 목록에 보이는 것과, 자료 폴더에 남긴 낱말
let turn = 0, showTurn = 0;         // 늦게 온 답을 버리기 위한 번호

const el = (tag, props, ...kids) => { const e = Object.assign(document.createElement(tag), props); e.append(...kids); return e; };
const usable = () => dicts.some(d => d.on && d.ready);
function title(t) { document.title = t; window.__TAURI__.window.getCurrentWindow().setTitle(t); }
let toastTimer;
function toast(text) { $('toast').textContent = text; $('toast').classList.add('on'); clearTimeout(toastTimer); toastTimer = setTimeout(() => $('toast').classList.remove('on'), 2200); }

// ── 찾기 ──
async function search() {
  const q = $('q').value.trim(), mine = ++turn;
  setKind('find');
  document.body.classList.remove('reading');
  const r = q ? await invoke('search', { q }) : { words: [], near: false };
  if (mine !== turn) return;
  words = r.words; at = -1;
  const rows = words.map((w, i) => el('div', { textContent: w, title: w, onclick: () => choose(i) }));
  if (r.near) rows.unshift(el('p', { textContent: T.near }));
  if (q && !words.length && usable()) rows.push(el('p', { textContent: T.none }));
  $('list').replaceChildren(...rows);
  $('list').scrollTop = 0;
}

function mark(i) {
  const rows = $('list').querySelectorAll('div');
  rows[at]?.classList.remove('on');
  at = i;
  rows[at]?.classList.add('on');
  rows[at]?.scrollIntoView({ block: 'nearest' });
}

function choose(i) { mark(i); open(); }
// 즐겨찾기나 기록에서 열면 찾기 칸도 그 낱말로 맞춘다.
function open() { if (kind !== 'find') $('q').value = words[at]; return go(words[at]); }

let later;
function step(d) {
  if (!words.length) return;
  mark(Math.max(0, Math.min(words.length - 1, at + d)));
  clearTimeout(later);
  later = setTimeout(open, 120);
}

async function enter() {
  const q = $('q').value.trim();
  if (!q) return;
  clearTimeout(later);
  if (at >= 0) return open();
  if (await go(q, true)) return;
  await search();
  if (words.length) choose(0);
}

// ── 즐겨찾기와 기록 ──
function setKind(k) {
  kind = k;
  for (const b of $('kinds').children) b.classList.toggle('on', b.dataset.kind === k);
}

function showKept(k) {
  turn++; // 늦게 온 찾기 결과가 덮지 않게
  clearTimeout(later);
  const stay = k === kind ? $('list').scrollTop : 0;
  setKind(k);
  document.body.classList.remove('reading');
  words = kept[k]; at = -1;
  const drop = w => k === 'stars' ? keep('star', { word: w, on: false }) : keep('forget', { word: w });
  const rows = words.map((w, i) => el('div', { className: 'kept', title: w, onclick: () => choose(i) }, el('span', { textContent: w }),
    el('button', { title: T.drop, tabIndex: -1, onclick: async e => { e.stopPropagation(); await drop(w); showKept(k); } })));
  if (!words.length) rows.push(el('p', { textContent: k === 'stars' ? T.noStars : T.noHistory }));
  else if (k === 'history') rows.push(el('button', { className: 'clear', textContent: T.clear, onclick: () => ask(T.clearAsk, T.clearSub, T.clearYes, async () => { await keep('forget', {}); showKept(k); }) }));
  $('list').replaceChildren(...rows);
  $('list').scrollTop = stay;
  const now = words.indexOf(past[here]?.word);
  if (now >= 0) mark(now);
}

let queue = Promise.resolve(); // 답이 뒤바뀌어 와도 새 목록이 남게 차례로 부른다
function keep(command, args) { return queue = queue.then(() => invoke(command, args)).then(k => { kept = k; buttons(); }, () => {}); }

async function star() {
  const word = past[here]?.word;
  if (!word) return;
  await keep('star', { word, on: !kept.stars.includes(word) });
  if (kind === 'stars') { const read = document.body.classList.contains('reading'); showKept(kind); document.body.classList.toggle('reading', read); }
}

// 화살표로 훑고 지나간 낱말은 남기지 않으려고 잠깐 머문 것만 적는다.
// 보고 있는 기록 목록은 다시 세우지 않는다 — 고를 때마다 차례가 바뀌면 다음 것을 누르기 어렵다.
let visiting;
function visit(word) { clearTimeout(visiting); visiting = setTimeout(() => keep('visit', { word }), 600); }

// ── 보기 ──
async function go(word, quiet) {
  if (past[here]?.word === word && $('view').querySelector('iframe')) { document.body.classList.add('reading'); return true; }
  const hits = await show(word, 0, quiet);
  if (!hits) return false;
  past = [...past.slice(0, here + 1), { word, top: 0 }].slice(-200);
  here = past.length - 1;
  buttons();
  visit(word);
  return true;
}

async function show(word, top, quiet) {
  const mine = ++showTurn;
  const hits = await invoke('lookup', { word });
  if (mine !== showTurn) return hits.length;
  if (!hits.length) { if (!quiet) toast(`${T.none}: ${word}`); return 0; }
  if (past[here]) past[here].top = $('view').scrollTop;
  tocs = new Map; contents();
  const dark = isDark() ? '&dark=1' : '';
  $('view').replaceChildren(...hits.flatMap(h => {
    const f = el('iframe', { title: h.title, loading: 'lazy' });
    f.setAttribute('sandbox', 'allow-scripts allow-same-origin');
    f.src = `${ORIGIN}/${h.id}/?w=${encodeURIComponent(word)}${dark}`;
    return [el('h3', { textContent: h.title, onclick: e => e.currentTarget.classList.toggle('shut') }), f];
  }));
  document.body.classList.add('reading');
  title(`${word} — ${T.app}`);
  $('view').scrollTop = 0;
  wanted = top;
  return hits.length;
}
let wanted = 0; // 뒤로 갔을 때 보던 높이. 내용이 그만큼 길어지면 옮긴다.

async function travel(d) {
  const to = past[here + d];
  if (!to) return;
  clearTimeout(visiting);
  if (await show(to.word, to.top)) { here += d; $('q').value = to.word; buttons(); }
}
function buttons() {
  $('back').disabled = here < 1; $('forward').disabled = here >= past.length - 1;
  const word = past[here]?.word, on = kept.stars.includes(word);
  $('star').disabled = !word;
  $('star').classList.toggle('on', on);
  $('star').title = word ? (on ? T.starOff : T.starOn)(word) : T.stars;
}

// ── 목차 ── 제목이 둘 이상일 때만 단추가 나온다.
let tocs = new Map, tocOpen = false; // 틀마다 [[단계, 제목]…]
function contents() {
  const has = [...tocs.values()].reduce((n, t) => n + t.length, 0) > 1;
  $('toc').hidden = !has;
  $('toc').classList.toggle('on', tocOpen);
  $('contents').hidden = !has || !tocOpen;
  if ($('contents').hidden) return;
  const frames = [...$('view').querySelectorAll('iframe')];
  $('contents').replaceChildren(...frames.flatMap(f => {
    const list = tocs.get(f) || [], least = Math.min(...list.map(h => h[0])), head = f.previousElementSibling;
    const to = move => { head.classList.remove('shut'); wanted = 0; move(); if (innerWidth <= 900) { tocOpen = false; contents(); } };
    const rows = list.map(([level, text], i) => {
      const a = el('a', { textContent: text, onclick: () => to(() => f.contentWindow.postMessage({ jump: i }, ORIGIN)) });
      a.style.paddingLeft = `${10 + (level - least) * 14}px`;
      return a;
    });
    // 아래쪽 사전은 다가가야 열리므로 아직 제목을 모를 수 있다. 사전 이름은 늘 보인다.
    return frames.length > 1 ? [el('b', { textContent: f.title, onclick: () => to(() => { $('view').scrollTop += f.getBoundingClientRect().top - head.offsetHeight - $('view').getBoundingClientRect().top; }) }), ...rows] : rows;
  }));
}

function welcome() {
  if ($('view').querySelector('iframe')) return;
  if (usable()) return $('view').replaceChildren();
  const busy = dicts.some(d => d.on && !d.ready && !d.error);
  $('view').replaceChildren(el('div', { className: 'empty' }, ...(busy ? [T.opening] : [
    el('b', { textContent: T.welcome }), T.welcomeSub,
    el('p', {}, el('button', { textContent: T.addFile, onclick: () => invoke('pick', { folder: false }) }), ' ', el('button', { textContent: T.addFolder, onclick: () => invoke('pick', { folder: true }) })),
  ])));
}

// 사전 내용이 보낸 말. 남이 만든 스크립트가 보낼 수도 있어 하나씩 가려 듣는다.
addEventListener('message', async e => {
  if (e.origin !== ORIGIN || !e.data) return;
  const f = [...$('view').querySelectorAll('iframe')].find(f => f.contentWindow === e.source), m = e.data;
  if (!f) return;
  if (Number.isFinite(m.height)) {
    f.style.height = `${Math.min(Math.max(m.height, 24), 2e6)}px`;
    if (wanted && $('view').scrollHeight >= wanted + $('view').clientHeight) { $('view').scrollTop = wanted; wanted = 0; }
  } else if (Number.isFinite(m.y)) {
    $('view').scrollTop += f.getBoundingClientRect().top + m.y - $('view').getBoundingClientRect().top - 40;
  } else if (Array.isArray(m.toc)) {
    tocs.set(f, m.toc.slice(0, 500).filter(h => h?.[0] >= 1 && h[0] <= 6 && typeof h[1] === 'string').map(h => [h[0], h[1].slice(0, 120)]));
    contents();
  } else if (typeof m.go === 'string') {
    const ok = m.full && m.full !== m.go && await go(m.full, true);
    if (ok || await go(m.go)) $('q').value = past[here].word;
  } else if (typeof m.open === 'string') {
    askWeb(m.open);
  } else if (m.silent) toast(T.silent);
  else if (/^d$/i.test(m.key) && !(document.activeElement === f && navigator.userActivation.isActive)) return; // 사전이 멋대로 별을 붙이고 떼지 못하게
  else if (typeof m.key === 'string') shortcut({ key: m.key, ctrlKey: !!m.ctrl, altKey: !!m.alt });
});

// 누른 링크인지 사전의 스크립트가 꾸민 것인지 구별할 수 없다. 주소에 찾은 낱말을 실어 보낼 수도 있어 꼭 물어본다.
function askWeb(url) {
  if (/^https?:\/\//i.test(url) && !document.querySelector('dialog[open]')) ask(T.ask, url, T.openWeb, () => invoke('open_url', { url }));
}
function ask(head, text, yes, act) {
  $('askTitle').textContent = head; $('url').textContent = text; $('askYes').textContent = yes;
  $('askYes').onclick = () => { $('ask').close(); act(); };
  $('ask').showModal();
}

// ── 사전과 설정 ──
async function refresh() {
  dicts = await invoke('dicts');
  const save = gone => invoke('arrange', { list: dicts.map(d => [d.id, d.on]), gone }).then(refresh).then(() => { if (kind === 'find') search(); });
  const move = (i, d) => { [dicts[i], dicts[i + d]] = [dicts[i + d], dicts[i]]; save(); };
  $('dicts').replaceChildren(...dicts.map((d, i) => {
    const note = d.error ? el('small', { className: 'bad', textContent: T[d.error[0]], title: d.error[1] })
      : el('small', { textContent: d.ready ? [T.words(d.words), ...d.notes].join(' · ') : T.opening });
    const btn = (t, label, off, f) => el('button', { className: 'small', textContent: t, title: label, disabled: off, onclick: f });
    return el('li', { title: d.path },
      el('label', {}, el('input', { type: 'checkbox', checked: d.on, onchange: e => { d.on = e.target.checked; save(); } }), el('span', {}, el('b', { textContent: d.title }), note)),
      btn('↑', T.up, !i, () => move(i, -1)), btn('↓', T.down, i === dicts.length - 1, () => move(i, 1)), btn('✕', T.remove, false, () => { dicts.splice(i, 1); save(d.id); }));
  }));
  welcome();
}

// ── 정보와 새 버전 ── 새 버전은 톱니바퀴의 점으로만 알리고, 누르기 전에는 받지 않는다.
const PARTS = `Tauri · WRY · TAO — MIT / Apache 2.0
encoding_rs — (MIT / Apache 2.0) + BSD 3-Clause
lzokay-native, oxideav-speex, quick-xml, rfd — MIT
cssparser, dtoa-short, option-ext, selectors — MPL 2.0
ICU4X — Unicode 3.0
Microsoft Edge WebView2
그 밖의 부품과 라이선스 전문 — THIRD-PARTY.txt`;
let info;
async function news() {
  info = await invoke('about');
  const v = info.waiting;
  $('menu').classList.toggle('news', !!v);
  $('menu').title = v ? T.menuNew(v) : T.menu;
  $('aboutOpen').textContent = v ? T.aboutNew(v) : T.about;
  $('version').textContent = `${info.version} (${info.date})`;
  $('license').textContent = `${info.license.replace(/\r/g, '').trim().replace(/([^\n])\n(?=[^\n])/g, '$1 ')}\n\n────────\n\n${PARTS}`;
  $('daily').checked = info.daily;
  $('checked').textContent = info.checked ? T.checked(info.checked) : '';
  $('news').textContent = info.found ? T.found(...info.found, info.version) : '';
  $('update').textContent = info.found ? T.getNow : T.checkNow;
}
async function renew() {
  const get = !!info.found;
  $('update').disabled = true;
  $('news').textContent = get ? T.getting : T.checking;
  try {
    await invoke(get ? 'update_now' : 'check_update');
    if (get) return; // 곧 창이 닫힌다
    await news();
    if (!info.found) $('news').textContent = T.newest;
  } catch (e) { $('news').textContent = Array.isArray(e) ? T.fail[e[0]](e[1]) : String(e); }
  $('update').disabled = false;
}

const system = matchMedia('(prefers-color-scheme: dark)');
const isDark = () => theme === 'dark' || (theme === 'system' && system.matches);
function paint() {
  document.documentElement.classList.toggle('dark', isDark());
  for (const f of $('view').querySelectorAll('iframe')) f.contentWindow?.postMessage({ dark: isDark() }, ORIGIN);
}
function setZoom(z) { zoom = Math.round(Math.max(.5, Math.min(3, z)) * 10) / 10; $('zoom').value = `${Math.round(zoom * 100)}%`; invoke('set_zoom', { zoom }); }

function shortcut(e) {
  const k = e.key;
  if (e.altKey && k === 'ArrowLeft') travel(-1);
  else if (e.altKey && k === 'ArrowRight') travel(1);
  else if (e.ctrlKey && /^[lk]$/i.test(k)) $('q').select(), $('q').focus();
  else if (e.ctrlKey && /^d$/i.test(k)) star();
  else if (e.ctrlKey && (k === '=' || k === '+')) setZoom(zoom + .1);
  else if (e.ctrlKey && k === '-') setZoom(zoom - .1);
  else if (e.ctrlKey && k === '0') setZoom(1);
  else if (k === 'Escape' && !document.querySelector('dialog[open]')) $('q').select(), $('q').focus();
  else if (k !== 'F5' && !(e.ctrlKey && /^r$/i.test(k))) return; // 새로 고침은 막는다
  e.preventDefault?.();
}
addEventListener('keydown', shortcut);
addEventListener('mouseup', e => { if (e.button === 3 || e.button === 4) { e.preventDefault(); travel(e.button === 3 ? -1 : 1); } });
addEventListener('wheel', e => { if (e.ctrlKey) { e.preventDefault(); setZoom(zoom + (e.deltaY < 0 ? .1 : -.1)); } }, { passive: false });

$('q').oninput = search;
$('q').onkeydown = e => {
  if (e.isComposing) return;
  if (e.key === 'Enter') enter();
  else if (e.key === 'ArrowDown') step(1);
  else if (e.key === 'ArrowUp') step(-1);
  else if (e.key === 'PageDown') $('view').scrollBy(0, $('view').clientHeight * .9);
  else if (e.key === 'PageUp') $('view').scrollBy(0, -$('view').clientHeight * .9);
  else return;
  e.preventDefault();
};
$('back').onclick = () => travel(-1);
$('forward').onclick = () => travel(1);
$('star').onclick = star;
$('toc').onclick = () => { tocOpen = !tocOpen; contents(); };
for (const b of $('kinds').children) b.onclick = () => { if (b.dataset.kind === 'find') search(); else showKept(b.dataset.kind); $('q').focus(); };
$('q').onclick = () => document.body.classList.remove('reading'); // 좁은 창에서 목록으로 돌아온다
$('menu').onclick = () => $('panel').showModal();
$('askNo').onclick = () => $('ask').close();
$('close').onclick = () => $('panel').close();
$('aboutOpen').onclick = async () => { await news(); $('panel').close(); $('about').showModal(); };
$('aboutClose').onclick = () => $('about').close();
$('daily').onchange = e => invoke('set_daily', { on: e.target.checked });
$('update').onclick = renew;
$('panel').onclick = e => { if (e.target === $('panel')) $('panel').close(); };
$('addFile').onclick = () => invoke('pick', { folder: false });
$('addFolder').onclick = () => invoke('pick', { folder: true });
$('theme').onchange = e => { theme = e.target.value; paint(); invoke('set_theme', { theme }); };
$('smaller').onclick = () => setZoom(zoom - .1);
$('bigger').onclick = () => setZoom(zoom + .1);
system.onchange = paint;

(async () => {
  document.documentElement.lang = T === TEXT.ko ? 'ko' : 'en';
  title(T.app);
  for (const e of document.querySelectorAll('[data-t]')) e.textContent = T[e.dataset.t];
  for (const id of ['back', 'forward', 'menu', 'toc']) $(id).title = T[id];
  $('q').placeholder = T.find;
  await listen('dicts', async () => { const had = usable(); await refresh(); if (!had && usable() && kind === 'find' && $('q').value && !$('view').querySelector('iframe')) search(); });
  await listen('news', () => { if (!$('update').disabled) news(); });
  await listen('word', e => { $('q').value = e.payload; search().then(enter); });
  await listen('tauri://drag-drop', e => invoke('add', { paths: e.payload.paths }));
  const s = await invoke('start');
  kept = await invoke('kept'); buttons(); await news();
  theme = $('theme').value = s.theme; zoom = s.zoom; $('zoom').value = `${Math.round(zoom * 100)}%`;
  paint();
  await refresh();
  const w = window.__TAURI__.window.getCurrentWindow();
  await w.show(); await w.setFocus(); $('q').focus();
  if (s.word) {
    $('q').value = s.word;
    for (let i = 0; i < 100 && dicts.some(d => d.on && !d.ready && !d.error); i++) await new Promise(r => setTimeout(r, 100));
    search().then(enter);
  }
})();
