"""쓸 파일만 `dist/심플재생기` 에 모은다. 먼저 tools/build.py 를 한다. 그 안의 설정.txt 는 건드리지 않는다."""
import hashlib, pathlib, shutil, subprocess, sys
R = pathlib.Path(__file__).resolve().parent.parent
if subprocess.run([sys.executable, '-X', 'utf8', R / 'tools/licenses.py', 'check']).returncode: sys.exit(1)
D = R / 'dist/심플재생기'
ENGINE = '02294dae539c811a4439e6947f057df43fec7efe2386ce84148e91939600520c'
if hashlib.sha256((R / 'engine/libmpv-2.dll').read_bytes()).hexdigest() != ENGINE: sys.exit('engine/libmpv-2.dll 이 정한 판이 아닙니다(engine/README.md)')
D.mkdir(parents=True, exist_ok=True)
for a, b in [('target/release/SimplePlayer.exe', 'SimplePlayer.exe'), ('engine/libmpv-2.dll', 'libmpv-2.dll'), ('engine/libmpv-LICENSE.txt', 'libmpv-LICENSE.txt'), ('LICENSE', 'LICENSE.txt'), ('release/THIRD-PARTY.txt', 'THIRD-PARTY.txt'), ('README.md', '읽어 주세요.md')]:
    if a.endswith('.dll') and (D / b).exists() and (D / b).stat().st_size == (R / a).stat().st_size and hashlib.sha256((D / b).read_bytes()).hexdigest() == ENGINE: continue
    shutil.copyfile(R / a, D / b)
print(D, *(p.name for p in sorted(D.iterdir())), sep='\n  ')
