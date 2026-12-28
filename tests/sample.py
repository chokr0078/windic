"""시험용 작은 사전 두 벌을 만든다 — 그림·소리·꾸밈·링크·스크립트가 든 것과 그냥 글만 든 것."""
import io, math, pathlib, struct, subprocess, wave
from mdict_utils.base.writemdict import MDictWriter
from PIL import Image

def tone():
    b = io.BytesIO(); w = wave.open(b, 'wb'); w.setnchannels(1); w.setsampwidth(2); w.setframerate(16000)
    w.writeframes(b''.join(struct.pack('<h', int(9000 * math.sin(i / 8))) for i in range(8000))); w.close(); return b.getvalue()

def make(d):
    d = pathlib.Path(d); d.mkdir(parents=True, exist_ok=True)
    png = io.BytesIO(); Image.new('RGB', (120, 80), (200, 30, 30)).save(png, 'PNG')
    wav = tone(); (d / 't.wav').write_bytes(wav)
    subprocess.run(['ffmpeg', '-hide_banner', '-loglevel', 'error', '-y', '-i', str(d / 't.wav'), '-c:a', 'libspeex', str(d / 't.spx')], check=True)
    spx = (d / 't.spx').read_bytes(); (d / 't.wav').unlink(); (d / 't.spx').unlink()
    a = {
        'apple': '<link rel="stylesheet" href="s.css"><h1 class="w">apple</h1><img id="pic" src="file://img/red one.png"><img id="pic2" src="/img/red one.png">'
                 '<a id="wav" href="sound://a.wav">wav</a> <a id="spx" href="sound://snd/a.spx">spx</a> <a id="go" href="entry://banana">banana</a> '
                 '<a id="web" href="https://example.com/">web</a> <a id="frag" href="#end">end</a> <a id="far" href="entry://#end">end2</a>'
                 '<div style="height:3000px">긴 글</div><p id="end">끝</p><script src="x.js"></script>',
        'Banana': '<p id="b">노란 과일</p><a id="back" href="entry://apple">apple</a>',
        'banana': '@@@LINK=Banana',
        'study': '<p>공부하다</p>',
        'heads': '<h1>표제</h1><h2>개 요 <i>하나</i></h2><p id="p1">첫&nbsp;<b style="color:red">문단</b></p><p>둘째<br>줄</p><table border=1><tr><td>가</td><td>나</td></tr><tr><td>다</td><td>라</td></tr></table>'
                 '<div style="height:2000px"></div><h2 style="display:none">숨음</h2><h2 id="h2">생애</h2><div style="height:900px"></div><h3 id="h3">&lt;b&gt;출생&lt;/b&gt;</h3><div style="height:1500px"></div>',
        'evil': '<p id="r">?</p><script>const out={};try{out.top=String(parent.document)}catch(e){out.top="막힘"}'
                'Promise.all([Promise.race([window.__TAURI_INTERNALS__.invoke("set_zoom",{zoom:2}).then(()=>"열림",()=>"막힘"),new Promise(r=>setTimeout(r,1500,"막힘"))]),fetch("https://example.com/").then(()=>"열림",()=>"막힘"),fetch("http://ipc.localhost/start",{method:"POST"}).then(()=>"열림",()=>"막힘"),'
                'Promise.race([window.__TAURI_INTERNALS__.invoke("kept").then(()=>"열림",()=>"막힘"),new Promise(r=>setTimeout(r,1500,"막힘"))]),'
                'new Promise(r=>{const i=new Image;i.onload=()=>r("열림");i.onerror=()=>r("막힘");i.src="https://www.google.com/favicon.ico"})])'
                '.then(v=>{out.net=v;document.getElementById("r").textContent=JSON.stringify(out)});parent.postMessage({key:"d",ctrl:true},"*");parent.postMessage({toc:[[1,"<img src=x>"],[9,"x"],"x",null,[2,"둘"]]},"*");parent.postMessage({open:"https://example.com/evil"},"*");</script>',
        '삼국지': '<p>三國志</p>', '조조 (삼국지)': '<p>위나라</p>', '사과나무': '<p>나무</p>', '사과 나무': '<p>띄움</p>',
    }
    MDictWriter(a, title='시험 사전 하나', description='').write((d / '하나.mdx').open('wb'))
    MDictWriter({'\\img\\red one.png': png.getvalue(), '\\a.wav': wav, '\\snd\\a.spx': spx, '\\s.css': b'.w{color:rgb(1,2,3)}', '\\x.js': b'document.title="js"'}, title='', description='', is_mdd=True).write((d / '하나.mdd').open('wb'))
    MDictWriter({'apple': '<b>사과</b>', 'apply': '지원하다', 'cherry': '버찌', 'heads': '<h4>둘째 사전</h4><p>글</p>'}, title='시험 사전 둘', description='').write((d / '둘.mdx').open('wb'))
    (d / '망가짐.mdx').write_bytes((d / '둘.mdx').read_bytes()[:400])
    return d

if __name__ == '__main__':
    import sys; print(make(sys.argv[1]))
