"""진짜 큰 사전으로 속도와 메모리를 잰다.  python -X utf8 tests/real_check.py <작업 폴더> <낱말,낱말> <mdx>…"""
import pathlib, statistics, subprocess, sys, time
R = pathlib.Path(__file__).resolve().parent; argv = sys.argv[:]; sys.argv = argv[:2]; sys.path.insert(0, str(R))
exec((R / 'app_check.py').read_text('utf-8').split('with sync_playwright()')[0].replace('__file__', repr(str(R / 'app_check.py'))))
def memory(pid):
    ps = "$a=Get-CimInstance Win32_Process|select ProcessId,ParentProcessId,Name,PrivatePageCount;$w=@(%d);do{$n=$w.Count;$w=@($w+($a|?{$w -contains $_.ParentProcessId}).ProcessId|sort -Unique)}while($w.Count -gt $n);($a|?{$w -contains $_.ProcessId}|measure PrivatePageCount -Sum).Sum/1MB" % pid
    return float(subprocess.run(['powershell', '-NoProfile', '-Command', ps], capture_output=True, text=True).stdout)
data = W / 'data'
with sync_playwright() as P:
    for turn in ('처음', '다시'):
        a = App(data, *(argv[3:] if turn == '처음' else [])); t = a.t
        until(lambda: a.pg.evaluate("dicts.length>0&&dicts.every(d=>d.ready||d.error)"), 60); print(f'{turn}: 창 {a.ready:.2f}초 · 사전까지 {time.time() - t:.2f}초 · 메모리 {memory(a.p.pid):.0f}MB')
        if turn == '처음': a.close()
    for w in argv[2].split(','):
        ms = a.pg.evaluate("async w=>{const r=[];for(let i=1;i<=w.length;i++){const t=performance.now();await invoke('search',{q:w.slice(0,i)});r.push(Math.round(performance.now()-t))}return r}", w)
        t = time.time(); a.look(w); f = a.frame(); print(f'「{w}」 글자마다 찾기 {ms}ms · 풀이 {time.time() - t - .25:.2f}초 · {a.heads()} · 높이', a.pg.eval_on_selector_all('#view iframe', 'e=>e.map(x=>x.clientHeight)'), f'· 메모리 {memory(a.p.pid):.0f}MB')
        a.pg.screenshot(path=str(W / f'{w}.png'))
    a.pg.evaluate("theme='dark';paint()"); time.sleep(.5); a.pg.screenshot(path=str(W / '어둡게.png'))
    n = a.pg.evaluate("new Promise(r=>{const v=document.getElementById('view');let n=0,worst=0,l=performance.now();const s=l;const f=t=>{worst=Math.max(worst,t-l);l=t;v.scrollTop+=120;n++;t-s<3000?requestAnimationFrame(f):r([Math.round(n/3),Math.round(worst)])};requestAnimationFrame(f)})")
    print('어두운 화면에서 내려 보기: 1초에', n[0], '장면, 가장 길게 멈춘 시간', n[1], 'ms'); a.close()
