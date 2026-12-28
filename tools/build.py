"""배포할 실행 파일을 빌드한다. 만든 PC 의 폴더 이름이 실행 파일에 남지 않게 하고, C 런타임을 함께 넣어 다른 PC 에서도 켜지게 한다.
    python -X utf8 tools/build.py
여러 프로그램이 함께 쓰는 파일이라 `글/app-kit` 에서 고치고 옮긴다.
"""
import os, pathlib, shutil, subprocess, sys
R = pathlib.Path(__file__).resolve().parent.parent
HOME = pathlib.Path.home()
cargo = shutil.which('cargo') or str(HOME / '.cargo/bin/cargo.exe')
flags = ['-Ctarget-feature=+crt-static', f'--remap-path-prefix={HOME / ".cargo"}=cargo', f'--remap-path-prefix={HOME / ".rustup"}=rustup', f'--remap-path-prefix={R}=src']
env = dict(os.environ, CARGO_ENCODED_RUSTFLAGS='\x1f'.join(flags), PATH=str(pathlib.Path(cargo).parent) + os.pathsep + os.environ['PATH'])
if r := subprocess.run([cargo, 'build', '--release', *sys.argv[1:]], cwd=R, env=env).returncode: sys.exit(r)
built = R / 'target/release' / next(l.split('=', 1)[1].strip() for l in (R / 'release/app.txt').read_text('utf8').splitlines() if l.startswith('built'))
if str(HOME).encode() in built.read_bytes() or HOME.as_posix().encode() in built.read_bytes(): sys.exit(f'{built.name} 에 {HOME} 이 남아 있습니다')
print(built.name, f'{built.stat().st_size:,}')
