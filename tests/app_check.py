"""진짜 프로그램을 띄워 눌러 본다.   python -X utf8 tests/app_check.py <빈 작업 폴더>"""
import atexit, ctypes, json, os, pathlib, socket, subprocess, sys, time, urllib.request
from playwright.sync_api import sync_playwright
from sample import make
R = pathlib.Path(__file__).resolve().parent.parent; EXE = R / 'target/release/WinDic.exe'
W = pathlib.Path(sys.argv[1]).resolve(); W.mkdir(parents=True, exist_ok=True); S = make(W / '사전')
good = bad = 0
def check(name, ok, got=''):
    global good, bad; good += bool(ok); bad += not ok; print('  ' if ok else '✗ ', name, '' if ok else f'→ {got}')
def until(f, sec=8):
    end = time.time() + sec
    while time.time() < end:
        try:
            v = f()
            if v: return v
        except Exception: pass
        time.sleep(.05)
    try: return f()
    except Exception as e: return None

class App:
    def __init__(self, data, *args):
        s = socket.socket(); s.bind(('127.0.0.1', 0)); port = s.getsockname()[1]; s.close()
        env = dict(os.environ, WINDIC_DATA=str(data), WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=f'--remote-debugging-port={port} --mute-audio')
        self.t = time.time(); self.p = subprocess.Popen([str(EXE), *map(str, args)], env=env)
        atexit.register(lambda p=self.p: p.poll() is None and subprocess.run(['taskkill', '/T', '/F', '/PID', str(p.pid)], capture_output=True))
        up = lambda: 'tauri' in urllib.request.urlopen(f'http://127.0.0.1:{port}/json', timeout=1).read().decode()
        assert until(up, 20), '창이 뜨지 않음'
        def page():
            b = P.chromium.connect_over_cdp(f'http://127.0.0.1:{port}', timeout=2000)
            return next(p for c in b.contexts for p in c.pages if 'tauri' in p.url)
        self.pg = until(page, 20)
        self.pg.wait_for_selector('#q'); self.ready = time.time() - self.t
    def words(self): return self.pg.eval_on_selector_all('#list div', 'e=>e.map(x=>x.textContent)')
    def heads(self): return self.pg.eval_on_selector_all('#view h3', 'e=>e.map(x=>x.textContent)')
    def frame(self, i=0):
        h = self.pg.query_selector_all('#view iframe'); f = h[i].content_frame(); f.wait_for_load_state(); return f
    def type(self, t): self.pg.fill('#q', t)
    def look(self, w): self.type(w); self.pg.press('#q', 'Enter'); until(lambda: self.pg.title().startswith(w)); time.sleep(.25)
    def close(self):
        # 창을 닫는 것과 똑같이 끝낸다. 최소화되어 있어도 되도록 창을 직접 찾는다.
        u = ctypes.windll.user32
        def f(h, _):
            p = ctypes.c_ulong(); t = ctypes.create_unicode_buffer(200); u.GetWindowThreadProcessId(h, ctypes.byref(p)); u.GetWindowTextW(h, t, 200)
            if p.value == self.p.pid and '윈딕' in t.value: u.PostMessageW(h, 0x10, 0, 0)
            return True
        u.EnumWindows(ctypes.WINFUNCTYPE(ctypes.c_bool, ctypes.c_void_p, ctypes.c_void_p)(f), 0)
        try: self.p.wait(8)
        except subprocess.TimeoutExpired: subprocess.run(['taskkill', '/T', '/F', '/PID', str(self.p.pid)], capture_output=True); return False
        return True

with sync_playwright() as P:
    data = W / f'data{int(time.time())}'
    a = App(data); pg = a.pg; errs = []; pg.on('pageerror', lambda e: errs.append(str(e))); pg.on('console', lambda m: errs.append(m.text) if m.type == 'error' and 'dict.localhost' not in m.text else None)
    check('사전이 없으면 넣으라고 알림', until(lambda: pg.query_selector('.empty button')))
    pg.evaluate("p=>window.__TAURI__.event.emit('tauri://drag-drop',{paths:[p],position:{x:0,y:0}})", str(S))
    check('폴더를 끌어다 놓으면 셋이 들어옴', until(lambda: pg.eval_on_selector_all('#dicts li', 'e=>e.length') == 3))
    until(lambda: pg.evaluate("dicts.every(d=>d.ready||d.error)"))
    check('망가진 사전은 이유를 보임', pg.eval_on_selector_all('#dicts .bad', 'e=>e.length') == 1)
    pg.click('#menu'); pg.screenshot(path=str(W / '설정.png')); pg.click('#close')
    # 하나를 맨 위로 — 순서가 결과에 그대로 나온다
    order = lambda: pg.eval_on_selector_all('#dicts b', 'e=>e.map(x=>x.textContent)')
    while order().index('시험 사전 하나'): i = order().index('시험 사전 하나'); pg.evaluate(f"document.querySelectorAll('#dicts li')[{i}].querySelectorAll('button')[0].click()"); time.sleep(.3)
    check('사전 차례 바꾸기', order()[0] == '시험 사전 하나', order())

    a.type('app'); check('두 사전에서 함께 찾기', until(lambda: a.words() == ['apple', 'apply']), a.words())
    a.type('국지'); check('가운데 낱말도 찾기', until(lambda: a.words()[:1] == ['삼국지'] and '조조 (삼국지)' in a.words()), a.words())
    a.type('조조삼국지'); check('띄어쓰기·괄호가 달라도 찾기', until(lambda: a.words() == ['조조 (삼국지)']), a.words())
    a.type('사과나무'); check('친 것과 똑같은 낱말이 맨 위', until(lambda: a.words() == ['사과나무', '사과 나무']), a.words())
    a.type('studying'); check('없는 꼴은 가까운 낱말', until(lambda: a.words() == ['study']), a.words())
    a.type('zzz'); check('없으면 없다고', until(lambda: pg.query_selector('#list p') and not a.words()))
    a.type('app'); until(lambda: len(a.words()) == 2); pg.press('#q', 'ArrowDown'); pg.press('#q', 'ArrowDown')
    check('화살표로 고르면 바로 보임', until(lambda: pg.title().startswith('apply')), pg.title())

    a.look('apple'); check('두 사전의 풀이를 차례로', a.heads() == ['시험 사전 하나', '시험 사전 둘'], a.heads())
    f = a.frame(); size = lambda i: f.evaluate(f"document.getElementById('{i}').naturalWidth")
    check('그림(file://)', until(lambda: size('pic') == 120)); check('그림(/로 시작)', until(lambda: size('pic2') == 120))
    check('사전의 꾸밈', until(lambda: f.evaluate("getComputedStyle(document.querySelector('.w')).color") == 'rgb(1, 2, 3)'))
    check('사전의 스크립트', until(lambda: f.evaluate('document.title') == 'js'))
    check('틀 높이가 글에 맞음', until(lambda: pg.query_selector('#view iframe').bounding_box()['height'] > 3000))
    top = lambda: pg.evaluate("document.getElementById('view').scrollTop")
    pg.screenshot(path=str(W / '밝게.png'))
    f.evaluate("window.__p=[];const o=Audio.prototype.play;HTMLMediaElement.prototype.play=function(){const r=o.call(this);r.then(()=>__p.push(['재생',this.src,this.duration]),e=>__p.push(['실패',this.src,String(e)]));return r};0")
    f.click('#wav'); f.click('#spx'); played = until(lambda: len(f.evaluate('__p')) >= 2 and f.evaluate('__p')) or f.evaluate('__p')
    check('소리 틀기(wav·spx)', len(played) == 2 and played[1][0] == '재생' and .4 < played[1][2] < .7, played)
    f.click('#web'); until(asks0 := lambda: pg.evaluate("document.getElementById('ask').open")); pg.click('#askYes'); check('링크는 묻고 나서 엶', until(lambda: (data / 'opened.txt').read_text() == 'https://example.com/')); (data / 'opened.txt').unlink(missing_ok=True)
    f.click('#frag'); check('글 안 위치로 가기', until(lambda: top() > 2000), top())
    pg.evaluate("document.getElementById('view').scrollTop=0"); f.click('#far'); check('entry://# 위치로 가기', until(lambda: top() > 2000), top())
    pg.evaluate("document.getElementById('view').scrollTop=500"); f.evaluate("document.getElementById('go').click()")
    check('링크로 다른 낱말', until(lambda: pg.title().startswith('banana')), pg.title())
    check('넘겨주기', until(lambda: '노란 과일' in a.frame().inner_text('body')))
    pg.keyboard.press('Alt+ArrowLeft'); check('뒤로', until(lambda: pg.title().startswith('apple')), pg.title())
    check('뒤로 가면 보던 높이로', until(lambda: abs(top() - 500) < 5), top())
    pg.click('#forward'); check('앞으로', until(lambda: pg.title().startswith('banana')), pg.title())

    width = pg.evaluate('innerWidth'); errs2 = list(errs); a.look('evil'); f = a.frame(); r = json.loads(until(lambda: f.inner_text('#r') != '?' and f.inner_text('#r')) or '{}')
    check('사전이 프로그램을 못 건드림', r.get('top') == '막힘' and r['net'][0] == '막힘' and pg.evaluate('innerWidth') == width and json.loads((data / 'settings.json').read_text('utf-8'))['zoom'] == 1, r)
    check('사전이 인터넷에 못 나감', r.get('net') == ['막힘'] * 5, r)
    errs[:] = errs2  # 막힌 접속을 알리는 말은 오류가 아니다
    opened = data / 'opened.txt'; asks = lambda: pg.evaluate("document.getElementById('ask').open")
    check('사전이 멋대로 연 주소는 묻기만 함', until(asks) and pg.inner_text('#url') == 'https://example.com/evil' and not opened.exists())
    check('사전이 멋대로 별을 붙이지 못함', pg.evaluate('kept.stars.length') == 0 and not (data / 'favorites.json').exists())
    check('사전이 꾸민 목차는 글자로만', pg.evaluate("[...tocs.values()][0]") == [[1, '<img src=x>'], [2, '둘']], pg.evaluate("[...tocs.values()]"))
    pg.keyboard.press('Enter'); check('Enter 를 눌러도 취소', until(lambda: not asks()) and not opened.exists())
    st = pg.evaluate("fetch('http://dict.localhost/~/../../x').then(()=>1,()=>0)"); check('창 화면도 밖을 못 부름', st == 0); errs[:] = errs2

    # 서식 없이 복사 — 진짜 클립보드를 건드리지 않고 복사할 때 담기는 것만 본다
    a.look('banana'); check('제목이 없으면 목차 단추가 없음', not pg.is_visible('#toc'))
    a.look('heads'); f = a.frame(); copied = lambda sel: f.evaluate("s=>{const r=document.createRange(),d=new DataTransfer(),a=document.querySelectorAll(s);r.setStart(a[0],0);r.setEndAfter(a[a.length-1]);getSelection().removeAllRanges();getSelection().addRange(r);const e=new ClipboardEvent('copy',{clipboardData:d,bubbles:true,cancelable:true});document.body.dispatchEvent(e);getSelection().removeAllRanges();return [e.defaultPrevented,[...d.types],d.getData('text/plain')]}", sel)
    got = copied('p, table'); check('글자만 복사', got == [True, ['text/plain'], '첫 문단\r\n둘째\r\n줄\r\n가\t나\r\n다\t라'], got)
    # 목차
    toc = lambda: pg.eval_on_selector_all('#contents > *', 'e=>e.map(x=>x.textContent)')
    check('목차는 눌러야 열림', until(lambda: pg.is_visible('#toc')) and not pg.is_visible('#contents')); pg.click('#toc')
    check('보이는 제목만 사전마다', until(lambda: toc() == ['시험 사전 하나', '표제', '개 요 하나', '생애', '<b>출생</b>', '시험 사전 둘', '둘째 사전'] or toc() == ['시험 사전 하나', '표제', '개 요 하나', '생애', '<b>출생</b>', '시험 사전 둘']), toc())
    gap = lambda s, i=0: pg.query_selector_all('#view iframe')[i].bounding_box()['y'] + a.frame(i).evaluate("s=>document.querySelector(s).getBoundingClientRect().top", s) - pg.query_selector('#view').bounding_box()['y']
    pg.click('#contents a:nth-of-type(3)'); check('누르면 그 제목으로', until(lambda: 20 < gap('#h2') < 60), gap('#h2')); time.sleep(.2); pg.screenshot(path=str(W / '목차.png'))
    pg.click('#view h3'); time.sleep(.3); check('사전을 접어도 목차는 남음', '생애' in toc(), toc()); pg.click('#contents a:nth-of-type(4)'); check('접은 사전은 펴고 감', until(lambda: 20 < gap('#h3') < 60), gap('#h3'))
    pg.click('#contents b:nth-of-type(2)'); check('사전 이름을 누르면 그 사전으로', until(lambda: pg.query_selector_all('#view h3')[1].bounding_box()['y'] < pg.evaluate('innerHeight')) and until(lambda: '둘째 사전' in toc()), toc())
    a.look('banana'); check('다른 낱말로 가면 목차가 비움', not pg.is_visible('#contents')); a.look('heads'); check('열어 둔 목차는 다시 나옴', until(lambda: pg.is_visible('#contents')))
    size = pg.viewport_size or pg.evaluate('({width:innerWidth,height:innerHeight})'); pg.set_viewport_size({'width': 420, 'height': 640}); seen = lambda: [pg.is_visible(s) for s in ('#side', '#view', '#contents')]
    one = seen(); pg.click('#q'); check('좁은 창은 글과 목록을 번갈아 보이고 목차가 목록을 가리지 않음', one == [False, True, True] and seen() == [True, False, False], [one, seen()])
    pg.press('#q', 'Enter'); pg.evaluate("dicts=[];window.__TAURI__.event.emit('dicts')"); until(lambda: pg.evaluate('dicts.length')); time.sleep(.3)
    check('사전이 열렸다는 알림이 늦게 와도 보던 글이 그대로', seen()[:2] == [False, True], seen()); pg.set_viewport_size(size); time.sleep(.3)
    pg.click('#toc'); check('다시 누르면 닫힘', not pg.is_visible('#contents'))

    # 즐겨찾기와 기록
    lit = lambda s: pg.eval_on_selector(s, "e=>e.classList.contains('on')")
    saved = lambda n: json.loads((data / f'{n}.json').read_text('utf-8')); row = lambda i: pg.query_selector_all('#list div')[i]
    a.look('apple'); pg.click('#star'); check('별을 누르면 저장', until(lambda: saved('favorites') == ['apple']) and lit('#star'))
    a.look('사과나무'); check('다른 낱말에는 별이 꺼짐', not lit('#star')); pg.keyboard.press('Control+d'); check('Ctrl+D', until(lambda: saved('favorites') == ['사과나무', 'apple']), saved('favorites'))
    a.frame().click('body'); pg.keyboard.press('Control+d'); check('본문을 누른 뒤에도 Ctrl+D', until(lambda: saved('favorites') == ['apple']), saved('favorites')); pg.keyboard.press('Control+d'); until(lambda: len(saved('favorites')) == 2)
    pg.click('#kinds [data-kind=stars]'); check('즐겨찾기 목록', a.words() == ['사과나무', 'apple'], a.words()); row(1).click()
    check('목록에서 열기', until(lambda: pg.title().startswith('apple')) and pg.input_value('#q') == 'apple'); pg.screenshot(path=str(W / '즐겨찾기.png'))
    row(1).hover(); row(1).query_selector('button').click(); check('✕로 빼기', until(lambda: a.words() == ['사과나무'] and saved('favorites') == ['사과나무']) and not lit('#star'), a.words())
    a.look('cherry'); time.sleep(.8); check('치면 찾기로 돌아옴', a.words() == ['cherry'] and lit('#kinds [data-kind=find]'), a.words())
    a.type('app'); until(lambda: len(a.words()) == 2); pg.press('#q', 'ArrowDown'); time.sleep(.3); pg.press('#q', 'ArrowDown'); time.sleep(1)
    h = saved('history'); check('본 낱말이 새것부터, 스쳐 간 것은 빼고', h[:2] == ['apply', 'cherry'] and len(h) == len(set(h)), h)
    pg.click('#kinds [data-kind=history]'); check('기록 목록', a.words() == h, a.words()); row(1).click(); time.sleep(1)
    check('기록에서 열어도 보던 차례는 그대로', a.words() == h and saved('history')[:2] == ['cherry', 'apply']); pg.screenshot(path=str(W / '기록.png'))
    row(0).hover(); row(0).query_selector('button').click(); check('기록 하나 지우기', until(lambda: 'apply' not in saved('history') and 'apply' not in a.words()))
    pg.click('#list .clear'); pg.click('#askNo'); check('모두 지우기는 묻고 나서', len(saved('history')) > 1); pg.click('#list .clear'); pg.click('#askYes'); check('기록 모두 지우기', until(lambda: saved('history') == [] and not a.words()) and saved('favorites') == ['사과나무'])
    pg.click('#kinds [data-kind=find]')

    pg.evaluate("theme=document.getElementById('theme').value='dark';document.getElementById('theme').dispatchEvent(new Event('change'))")
    a.look('apple'); f = a.frame(); check('어두운 화면', until(lambda: 'invert' in f.evaluate("getComputedStyle(document.documentElement).filter"))); time.sleep(.3); pg.screenshot(path=str(W / '어둡게.png'))
    pg.keyboard.press('Control+='); check('크게 보기', until(lambda: pg.evaluate("document.getElementById('zoom').value") == '110%'))
    pg.click('#menu'); pg.click('#dicts li:nth-child(1) input'); check('끈 사전은 찾지 않음', until(lambda: pg.evaluate("dicts[0].on===false"))); pg.click('#close'); time.sleep(.3)
    a.look('cherry'); a.look('apple'); check('끈 뒤에는 하나만', a.heads() == ['시험 사전 둘'], a.heads())
    check('화면 오류 없음', not errs, errs[:3]); check('닫기', a.close())

    s = json.loads((data / 'settings.json').read_text('utf-8')); check('설정이 남음', s['theme'] == 'dark' and s['zoom'] == 1.1 and len(s['dicts']) == 3, s)
    (data / 'history.json').write_text('{망가짐', 'utf-8'); b = App(data, 'cherry'); check('실행할 때 받은 낱말 찾기', until(lambda: b.pg.title().startswith('cherry')), b.pg.title())
    check('켜자마자 본문도 어두움', 'invert' in b.frame().evaluate('getComputedStyle(document.documentElement).filter') and b.frame().evaluate('getComputedStyle(document.body).paddingLeft') == '18px')
    b.pg.click('#kinds [data-kind=stars]'); check('다시 켜도 즐겨찾기가 남음', b.words() == ['사과나무'], b.words()); check('망가진 기록은 따로 남겨 둠', (data / 'history.bad.json').read_text('utf-8') == '{망가짐')
    check('다시 켜도 차례·켬이 그대로', b.pg.evaluate("dicts.map(d=>d.on)")[0] is False); print(f'   켜는 시간 {b.ready:.2f}초')
    # 설정 창의 설명대로 되는지 — 목록에 있으면 같은 이름으로 덮어쓸 수 없고, ✕로 빼면 된다.
    pg = b.pg; until(lambda: pg.evaluate("dicts.every(d=>d.ready||d.error)")); two = S / '둘.mdx'; copy = two.read_bytes()
    row = lambda: pg.query_selector_all('#dicts li')[pg.evaluate("dicts.findIndex(d=>d.title==='시험 사전 둘')")]
    def over():
        try: two.write_bytes(copy); return True
        except OSError: return False
    pg.click('#menu'); check('설명이 네 가지 다 보임', pg.eval_on_selector_all('#help dd', 'e=>e.filter(x=>x.offsetHeight&&x.textContent).length') == 4); pg.screenshot(path=str(W / '설명.png'))
    row().query_selector('input').click(); time.sleep(.4); check('체크만 끄면 덮어쓸 수 없음', not over())
    row().query_selector_all('button')[2].click(); check('✕로 빼면 덮어쓸 수 있음', until(over))
    pg.evaluate("p=>window.__TAURI__.event.emit('tauri://drag-drop',{paths:[p],position:{x:0,y:0}})", str(two))
    check('켜 둔 채로 다시 넣기', until(lambda: pg.evaluate("dicts.some(d=>d.title==='시험 사전 둘'&&d.ready&&d.on)"))); b.close()
print(f'\n통과 {good} · 실패 {bad}'); sys.exit(bool(bad))
