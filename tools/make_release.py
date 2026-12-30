"""깃허브에 올릴 파일을 `dist/올릴 것` 에 만들고 서명한다. 올리지는 않는다. 먼저 tools/build.py, tools/make_dist.py 를 한다.
    python -X utf8 tools/make_release.py
여러 프로그램이 함께 쓰는 파일이라 공용 원본에서 고치고 옮긴다.

여기 있는 파일을 모두 태그 v<버전> 의 릴리스에 올리면 쓰는 사람의 프로그램이 새 버전을 알아본다.
서명 열쇠는 저장소에 넣지 않는다. 있는 곳은 `git config sign.key <경로>` 로 이 컴퓨터에만 적어 둔다. 잃어버리면 이미 나간 프로그램은 업데이트되지 않는다.
"""
import hashlib, pathlib, re, subprocess, zipfile
from cryptography.hazmat.primitives import hashes, serialization
from cryptography.hazmat.primitives.asymmetric import ec
from cryptography.hazmat.primitives.asymmetric.utils import decode_dss_signature
R = pathlib.Path(__file__).resolve().parent.parent
KEY = pathlib.Path(subprocess.run(['git', 'config', 'sign.key'], cwd=R, capture_output=True, encoding='utf8').stdout.strip() or 'sign.pem')
_pairs = [tuple(x.strip() for x in l.split('=', 1)) for l in (R / 'release/app.txt').read_text('utf8').splitlines() if '=' in l]
APP = dict(p for p in _pairs if p[0] != 'file')
FILES = {(w := v.split(' ', 1))[0]: w[-1].strip() for k, v in _pairs if k == 'file'}      # 올릴 이름: dist 안의 자리
VERSION = re.search(r'^version = "(.+)"', (R / 'Cargo.toml').read_text('utf8'), re.M)[1]
DIST = R / 'dist' / APP['name']


def sign(version, date, files, id=APP['id']):
    k = serialization.load_pem_private_key(KEY.read_bytes(), None); n = k.public_key().public_numbers()
    assert (n.x.to_bytes(32, 'big') + n.y.to_bytes(32, 'big')).hex() == (R / 'release/key.pub').read_text().strip(), '열쇠가 프로그램에 든 것과 다름'
    body = f'{id} {version} {date}\n' + ''.join(f'{hashlib.sha256(b).hexdigest()} {len(b)} {f}\n' for f, b in files.items())
    r, s = decode_dss_signature(k.sign(body.encode(), ec.ECDSA(hashes.SHA256())))
    return (body + 'sig ' + (r.to_bytes(32, 'big') + s.to_bytes(32, 'big')).hex() + '\n').encode()


def make(to, version, date, files, id=APP['id']):
    to.mkdir(parents=True, exist_ok=True)
    for f, b in {**files, 'update.txt': sign(version, date, files, id)}.items(): (to / f).write_bytes(b)


if __name__ == '__main__':
    files = {f: (DIST / p).read_bytes() for f, p in FILES.items()}; exe = next(iter(FILES))
    assert files[exe] == (R / 'target/release' / APP['built']).read_bytes(), 'make_dist.py 를 먼저 하세요'
    assert str(pathlib.Path.home()).encode() not in files[exe], '실행 파일에 이 PC 의 폴더 이름이 있음 — tools/build.py 로 다시 빌드'
    to = R / 'dist/올릴 것'; make(to, VERSION, APP['date'], files)
    with zipfile.ZipFile(to / f'{APP["id"]}-{VERSION}.zip', 'w', zipfile.ZIP_DEFLATED) as z:
        for f, p in FILES.items(): z.writestr(f'{APP["id"]}/{p}', files[f])
    print(VERSION, APP['date'], *sorted(f'{p.name} {p.stat().st_size:,}' for p in to.iterdir()), sep='\n  ')
