"""mdict-utils(따로 만들어진 도구)로 읽은 것과 우리 엔진이 읽은 것을 비교한다.
    python -X utf8 tests/compare.py                      시험용 작은 사전 모두
    python -X utf8 tests/compare.py <mdx> [표본 수]        진짜 사전에서 표본
"""
import os, pathlib, random, subprocess, sys, tempfile
from mdict_utils.reader import MDX
R = pathlib.Path(__file__).resolve().parent.parent; MD = R / 'target/release/examples/md.exe'
def ours(p, words): 
    r = subprocess.run([str(MD), str(R / 'target/tmp/idx'), str(p), *words], capture_output=True); assert r.returncode == 0, r.stdout.decode('utf-8', 'replace'); return r.stdout.decode('utf-8', 'surrogatepass')
def norm(k, v): return k.decode('utf-8').strip(), v.decode('utf-8').rstrip('\0\r\n').replace('\r', ' ').replace('\n', ' ')
bad = 0
if len(sys.argv) == 1:
    for p in sorted((R / 'target/tmp/formats/mdx').glob('*.mdx')):
        if 'lzo' in p.name or '걸침' in p.name: print('건너뜀(비교 도구가 읽지 못하는 짜임)', p.name); continue
        want = sorted(norm(k, v) for k, v in MDX(str(p)).items()); want = [(k, v) for k, v in want if not v.startswith('@@@LINK=')]
        got = sorted((a[1], a[2]) for a in (l.split('\t') for l in ours(p, ['!all']).splitlines()) if a[0] == a[1])
        ok = sorted(set(want)) == sorted(set(got)); bad += not ok; print('같음' if ok else '다름', p.name, len(want), len(got))
else:
    import itertools
    m = MDX(sys.argv[1]); n = int(sys.argv[2]) if len(sys.argv) > 2 else 300
    keys = list(m._key_list); print('제목 수', len(keys))
    random.seed(5); at = sorted(random.sample(range(len(keys)), n)); want = {}
    f = open(sys.argv[1], 'rb'); pick = {keys[i][0]: keys[i][1].decode('utf-8') for i in at}
    # 표본의 원문은 도구의 블록 읽기로 직접 꺼낸다
    import struct, zlib, bisect
    f.seek(m._record_block_offset); num = lambda: struct.unpack('>Q', f.read(8))[0]
    nb, _, il, _ = num(), num(), num(), num(); info = [(num(), num()) for _ in range(nb)]; base = f.tell(); plain = [0]; pos = [base]
    for c, d in info: plain.append(plain[-1] + d); pos.append(pos[-1] + c)
    offs = [k[0] for k in keys]; out = subprocess.run
    same = diff = link = 0
    for i in at:
        a = offs[i]; z = next((o for o in offs[i + 1:] if o > a), plain[-1]); j = bisect.bisect_right(plain, a) - 1; f.seek(pos[j]); b = zlib.decompress(f.read(info[j][0])[8:]); t = b[a - plain[j]:z - plain[j]]
        want[keys[i][1].decode('utf-8').strip()] = t.decode('utf-8', 'replace').rstrip('\0\r\n')
    ws = list(want)
    r = ours(sys.argv[1], ['=' + w for w in ws]).split('\x01\n')
    for w, g in zip(ws, r):
        if want[w].startswith('@@@LINK='): link += 1
        elif want[w] in g.split('\x02'): same += 1
        else: diff += 1; print('다름', w, repr(want[w][:80]), repr(g[:80])) if diff < 4 else None
    print(f'같음 {same} · 다름 {diff} · 넘겨주기 {link}'); bad = diff
sys.exit(bool(bad))
