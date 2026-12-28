"""쓸 파일만 `dist/윈딕` 에 모은다. 먼저 tools/build.py 를 한다. 이미 있는 data 폴더는 건드리지 않는다."""
import subprocess, sys, pathlib, shutil
R = pathlib.Path(__file__).resolve().parent.parent
if subprocess.run([sys.executable, '-X', 'utf8', R / 'tools/licenses.py', 'check']).returncode: sys.exit(1)
D = R / 'dist/윈딕'
D.mkdir(parents=True, exist_ok=True)
for a, b in [('target/release/WinDic.exe', 'WinDic.exe'), ('LICENSE', 'LICENSE.txt'), ('release/THIRD-PARTY.txt', 'THIRD-PARTY.txt'), ('README.md', '읽어 주세요.md')]:
    shutil.copyfile(R / a, D / b)
print(D, *sorted(p.relative_to(D).as_posix() for p in D.rglob('*') if p.is_file()), sep='\n  ')
