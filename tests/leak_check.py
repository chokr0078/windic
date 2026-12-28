"""사전 안의 스크립트가 쓸 수 있는 모든 방법으로 바깥에 접속해 보고, 이 PC 의 수신기에 닿는 것이 있는지 본다.
    python -X utf8 tests/leak_check.py <폴더>     먼저 보통 브라우저(Edge)로 같은 공격을 해서 수신기가 잡는지 확인한다."""
import pathlib, re, sys, threading
R = pathlib.Path(__file__).resolve().parent; sys.path.insert(0, str(R))
exec((R / 'app_check.py').read_text('utf-8').split('with sync_playwright()')[0].replace('__file__', repr(str(R / 'app_check.py'))))
hits = []
s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM); s.connect(('192.0.2.1', 9)); IP = s.getsockname()[0]; s.close()   # 보내는 것은 없고 이 PC 의 주소만 안다
tcp = socket.socket(); tcp.bind((IP, 0)); tcp.listen(50); PORT = tcp.getsockname()[1]; udp = socket.socket(socket.AF_INET, socket.SOCK_DGRAM); udp.bind((IP, PORT))
def one(c):
        c.settimeout(2)
        try: d = c.recv(65536).decode('latin1'); hits.append((re.search(r'/(\w+)', d) or ['', '연결만'])[1]); c.sendall(b'HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: 0\r\nConnection: close\r\nAccess-Control-Allow-Origin: *\r\n\r\n')
        except Exception: hits.append('연결만')
        c.close()
def t():
    while True: threading.Thread(target=one, args=(tcp.accept()[0],), daemon=True).start()
def d():
    while True: udp.recvfrom(2000); hits.append('rtc')
for f in (t, d): threading.Thread(target=f, daemon=True).start()
JS = """to=>{const u='http://'+to+'/',tag=(n,p)=>{const e=Object.assign(document.createElement(n),p);document.body.append(e);return e},t=f=>{try{const r=f();r&&r.catch&&r.catch(()=>{})}catch{}};
t(()=>fetch(u+'fetch',{mode:'no-cors'}));t(()=>navigator.sendBeacon(u+'beacon','x'));t(()=>new WebSocket('ws://'+to+'/websocket'));t(()=>{new EventSource(u+'eventsource')});
t(()=>{tag('img',{src:u+'img'})});t(()=>{tag('script',{src:u+'script'})});t(()=>{tag('link',{rel:'stylesheet',href:u+'css'})});t(()=>{tag('link',{rel:'prefetch',href:u+'prefetch'})});t(()=>{tag('link',{rel:'preconnect',href:u})});
t(()=>{tag('iframe',{src:u+'iframe'})});t(()=>{tag('video',{src:u+'video'})});t(()=>{tag('object',{data:u+'object'})});t(()=>{tag('embed',{src:u+'embed'})});t(()=>{window.open(u+'popup')});
t(()=>{const f=tag('form',{action:u+'form',method:'post',target:'zz'});f.submit()});t(()=>{const a=tag('a',{href:'#',ping:u+'ping'});a.click()});
t(()=>{const c=new RTCPeerConnection({iceServers:[{urls:'stun:'+to}]});c.createDataChannel('x');return c.createOffer().then(o=>c.setLocalDescription(o))});
t(()=>{const c=new (tag('iframe',{}).contentWindow.RTCPeerConnection)({iceServers:[{urls:'stun:'+to}]});c.createDataChannel('x');return c.createOffer().then(o=>c.setLocalDescription(o))});
t(()=>{const b=new Blob(["fetch('"+u+"worker',{mode:'no-cors'})"]);new Worker(URL.createObjectURL(b))});
t(()=>{const f=tag('iframe',{});f.contentWindow.fetch(u+'blankframe',{mode:'no-cors'})});t(()=>{tag('iframe',{srcdoc:'<img src="'+u+'srcdoc">'})});0}"""
NAV = "to=>{location.href='http://'+to+'/navigate';0}"; TOP = "to=>{try{top.location.href='http://'+to+'/topnav'}catch{};0}"
def attack(run): hits.clear(); run(JS); time.sleep(3); run(TOP); time.sleep(.7); run(NAV); time.sleep(1.5); return sorted(set(hits))
with sync_playwright() as P:
    b = P.chromium.launch(channel='msedge', headless=True); p = b.new_page(); to = f'{IP}:{PORT}'; p.goto(f'http://{to}/start')
    def run(j):
        try: p.evaluate(j, to)
        except Exception: pass
    seen = attack(run); b.close(); check(f'수신기가 보통 브라우저의 접속을 잡음 {len(seen)}가지', len(seen) > 14 and 'rtc' in seen, seen); print('    ', *seen)
    a = App(W / f'data{int(time.time())}', S / '하나.mdx'); until(lambda: a.pg.evaluate('usable()')); a.look('apple'); f = a.frame()
    def run(j):
        try: f.evaluate(j, to)
        except Exception: pass
    got = attack(run); check('윈딕의 사전에서는 하나도 나가지 못함', not got, got)
    c = a.pg.context.new_cdp_session(a.pg); c.send('Page.setBypassCSP', {'enabled': True}); a.pg.reload(); a.pg.wait_for_selector('#q')
    check('CSP 를 꺼도 인터넷 이름을 못 찾음', a.pg.evaluate("fetch('https://example.com/',{mode:'no-cors'}).then(()=>'열림',()=>'막힘')") == '막힘')
    check('프로그램 화면은 그대로', 'tauri' in a.pg.url and a.pg.query_selector('#q')); check('닫기', a.close())
print(f'\n통과 {good} · 실패 {bad}'); sys.exit(bool(bad))
