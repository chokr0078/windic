"""실행 파일에 들어간 남의 부품(크레이트)의 라이선스 글을 모아 `release/THIRD-PARTY.txt` 를 만든다. 부품을 더하거나 올렸을 때 돌린다.
    python -X utf8 tools/licenses.py            python -X utf8 tools/licenses.py check     지금 부품과 맞는지만 보기
여러 프로그램이 함께 쓰는 파일이라 `글/app-kit` 에서 고치고 옮긴다.
"""
import json, pathlib, re, shutil, subprocess, sys
R = pathlib.Path(__file__).resolve().parent.parent
cargo = shutil.which('cargo') or str(pathlib.Path.home() / '.cargo/bin/cargo.exe')
run = lambda *a: subprocess.run([cargo, *a], cwd=R, capture_output=True, text=True, encoding='utf8', check=True).stdout
T = 'x86_64-pc-windows-msvc'
used = {tuple(l.split(' ')[:2]) for l in run('tree', '-e', 'normal', '--target', T, '--prefix', 'none', '--workspace').splitlines() if l}
packs = [p for p in json.loads(run('metadata', '--format-version', '1', '--filter-platform', T))['packages'] if p['source'] and (p['name'], 'v' + p['version']) in used]
texts, none = {}, []      # 라이선스 글: 그 글을 쓰는 부품들
for p in sorted(packs, key=lambda p: (p['name'].lower(), p['version'])):
    d = pathlib.Path(p['manifest_path']).parent; who = f'{p["name"]} {p["version"]} ({p["license"]})'
    fs = sorted(f for f in d.iterdir() if f.is_file() and re.match(r'(?i)(licen[sc]e|copying|copyright|notice|unlicense)', f.name))
    if not fs: none.append(f'{who} — {", ".join(p["authors"]) or p["repository"]}  {p["repository"] or ""}')
    for f in fs: texts.setdefault('\n'.join(l.rstrip() for l in f.read_text('utf8', 'replace').strip().splitlines()), []).append(who)
line = '\n\n' + '=' * 72 + '\n'
out = 'This program contains the open-source components below.\n실행 파일에 들어 있는 공개 부품과 그 라이선스입니다.\n'
if none: out += line + '라이선스 글이 따로 들어 있지 않은 부품 (license as declared by its author)\n\n' + '\n'.join(none)
for t, who in texts.items(): out += line + '\n'.join(dict.fromkeys(who)) + '\n' + '-' * 72 + '\n' + t
out += '\n'; f = R / 'release/THIRD-PARTY.txt'
if sys.argv[1:] == ['check']: sys.exit(0 if f.exists() and f.read_text('utf8') == out else 'release/THIRD-PARTY.txt 가 지금 부품과 다름 — tools/licenses.py 를 돌릴 것')
f.write_text(out, 'utf8', newline='\n'); print(f'부품 {len(packs)} · 글 {len(texts)} · 글이 없는 부품 {len(none)} · {len(out):,}자')
