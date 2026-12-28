"""정보 창과 업데이트를 진짜 창으로 검사한다. 받는 곳은 시험 폴더라 인터넷에 나가지 않는다.   python -X utf8 tests/update_check.py <빈 폴더>
먼저 tools/make_dist.py 를 하고, 서명 열쇠(글/app-key)가 있어야 한다. dist 의 사본으로 하므로 쓰던 프로그램은 바뀌지 않는다."""
import hashlib, pathlib, re, shutil, sys
R = pathlib.Path(__file__).resolve().parent; sys.path[:0] = [str(R), str(R.parent / 'tools')]
exec((R / 'app_check.py').read_text('utf-8').split('with sync_playwright()')[0].replace('__file__', repr(str(R / 'app_check.py'))))
import make_release as rel
HOME, NEW, D = W / 'app', W / 'release', W / 'data'; NEW.mkdir(); shutil.copytree(rel.DIST, HOME, ignore=shutil.ignore_patterns('data')); EXE = HOME / 'WinDic.exe'; os.environ['APPKIT_RELEASE'] = str(NEW)
exe, *_, readme = rel.FILES; today = time.strftime('%Y-%m-%d')
def state(): return {p.name: hashlib.sha256(p.read_bytes()).hexdigest() for p in HOME.iterdir() if p.is_file()}
def saved(): return json.loads((D / 'settings.json').read_text('utf-8'))
def offer(version, change=(), id=rel.APP['id']):
    for p in NEW.iterdir(): p.unlink()
    rel.make(NEW, version, '2027-01-03', {f: (HOME / p).read_bytes() + (b'\0' if f in change else b'') for f, p in rel.FILES.items()}, id)
first = state()
with sync_playwright() as P:
    a = App(D); pg = a.pg; errs = []; pg.on('pageerror', lambda e: errs.append(str(e))); T = lambda s: pg.eval_on_selector(s, 'e=>e.textContent')
    def show(): pg.click('#menu'); pg.click('#aboutOpen'); pg.wait_for_selector('#about[open]')
    def go(): pg.click('#update'); until(lambda: not pg.eval_on_selector('#update', 'e=>e.disabled')); return T('#news')
    show(); check('버전과 날짜', T('#version') == f"{rel.VERSION} ({rel.APP['date']})", T('#version')); check('라이선스와 부품', 'Cho Kyoung Rae' in T('#license') and 'Tauri' in T('#license')); check('올린 것이 없으면 새 버전도 없음', '가장 새 버전' in go(), T('#news')); check('확인한 날', today in T('#checked'))
    pg.evaluate("theme='dark';paint()"); pg.screenshot(path=str(W / '1 정보.png'))
    offer(rel.VERSION); check('같은 버전이면 새 버전이 아님', '가장 새 버전' in go()); offer('9.0.0', id='OtherApp'); check('다른 프로그램의 것은 쓰지 않음', '서명이 맞지 않아' in go(), T('#news'))
    offer('9.0.0'); t = NEW / 'update.txt'; t.write_bytes(t.read_bytes().replace(b'9.0.0', b'9.0.1')); check('고친 글은 쓰지 않음', '서명이 맞지 않아' in go(), T('#news'))
    pg.click('#daily'); check('확인 끔', until(lambda: saved()['update_daily'] is False)); offer('9.0.0', [exe, readme]); check('새 버전을 알림', '9.0.0' in go() and T('#update') == '받아서 바꾸기', T('#news')); check('톱니바퀴에 점', pg.query_selector('#menu.news')); pg.screenshot(path=str(W / '2 새 버전.png')); time.sleep(.4); check('누르기 전에는 그대로', state() == first)
    b = (NEW / readme).read_bytes(); (NEW / readme).write_bytes(b[:-1] + b'x'); check('망가진 파일은 쓰지 않음', '서명이 맞지 않아' in go() and state() == first, T('#news')); (NEW / readme).write_bytes(b)
    k = ctypes.WinDLL('kernel32'); k.CreateFileW.restype = ctypes.c_void_p; k.CloseHandle.argtypes = [ctypes.c_void_p]; hold = k.CreateFileW(str(HOME / rel.FILES[readme]), 0x80000000, 1, None, 3, 0, None); n = go(); k.CloseHandle(hold); check('바꾸다 실패하면 모두 되돌림', '그대로입니다' in n and state() == first, n)
    check('화면 오류 없음', not errs, errs); find = lambda: [int(x) for x in re.findall(r'"(\d+)"', subprocess.run(['powershell', '-NoProfile', '-Command', f"Get-Process WinDic -EA 0 | ? Path -eq '{EXE}' | % {{ '\"' + $_.Id + '\"' }}"], capture_output=True, text=True).stdout)]
    pg.click('#update'); check('옛 프로그램이 끝남', until(lambda: a.p.poll() is not None, 15)); ids = until(find); time.sleep(2); now = state(); check('새 프로그램이 켜짐', ids and ids[0] != a.p.pid, ids); check('둘만 바뀌고 나머지는 그대로', {f for f in now if now[f] != first.get(f)} == {rel.FILES[exe], rel.FILES[readme]} and now.keys() == first.keys(), now.keys() ^ first.keys())
    a.p = type('N', (), dict(pid=ids[0], wait=lambda s, t: until(lambda: not find(), t) or (_ for _ in ()).throw(subprocess.TimeoutExpired('', t))))(); check('새 프로그램도 잘 닫힘', a.close())
    s = saved(); check('설정이 남음', s['update_noticed'] == '9.0.0' and s['theme'] == 'system', s); s.update(update_daily=True, update_checked='2020-01-01', update_noticed=''); (D / 'settings.json').write_text(json.dumps(s), 'utf-8')
    offer('9.1.0', [exe]); a = App(D); pg = a.pg; check('하루 한 번 스스로 확인해 점으로 알림', until(lambda: pg.query_selector('#menu.news') and '9.1.0' in pg.get_attribute('#menu', 'title')), pg.get_attribute('#menu', 'title')); check('날짜와 버전을 적음', saved()['update_checked'] == today and saved()['update_noticed'] == '9.1.0'); show(); check('정보에서 바로 받을 수 있음', T('#update') == '받아서 바꾸기'); check('닫힘', a.close())
    s = saved(); s.update(update_daily=False, update_checked='2020-01-01', update_noticed=''); (D / 'settings.json').write_text(json.dumps(s), 'utf-8'); a = App(D); time.sleep(1.5); check('꺼 두면 스스로 확인하지 않음', saved()['update_checked'] == '2020-01-01' and not a.pg.query_selector('#menu.news')); a.close()
print(f'\n통과 {good} · 실패 {bad}'); sys.exit(bool(bad))
