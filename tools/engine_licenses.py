"""재생 엔진 `libmpv-2.dll` 과 그 안에 든 부품들의 라이선스·소스 안내 `engine/libmpv-LICENSE.txt` 를 만든다. 엔진을 바꿨을 때 돌린다.
    python -X utf8 tools/engine_licenses.py <받아 둘 폴더>
부품은 `engine/parts.txt`(이름·주소·버전). 저마다 그 버전의 라이선스 원문을 받아 같은 글은 한 번만 싣는다. 그 폴더에 받은 것이 있으면 다시 받지 않는다.
프로그램의 업데이트가 글 파일을 1MB 까지만 받으므로 넘으면 멈춘다.
"""
import concurrent.futures as cf, io, json, os, pathlib, re, subprocess, sys, tarfile, urllib.request
R = pathlib.Path(__file__).resolve().parent.parent; C = pathlib.Path(sys.argv[1]).resolve(); C.mkdir(parents=True, exist_ok=True)
NAME = re.compile(r'(?i)^(docs/ftl\.txt|(un)?licen[sc]e([._-][^/]*)?|copying([._-][^/]*)?|copyright|notice([._-][^/]*)?|patents([._-][^/]*)?)$')
SKIP = re.compile(r'(?i)(\.cfg$|BUILDTOOLS|pngsuite|LICENSE\.images|notestdata|greatest)')
get = lambda u: urllib.request.urlopen(urllib.request.Request(u, headers={'User-Agent': 'license-collector'}), timeout=60).read()


def fetch(part):
    name, url, rev, *more = part; f = C / f'{name}-{rev.replace("/", "_")[:20]}.json'
    if f.exists(): return json.loads(f.read_text('utf8'))
    if url == 'crate':
        with tarfile.open(fileobj=io.BytesIO(get(f'https://static.crates.io/crates/{name}/{name}-{rev}.crate'))) as t:
            files = {p: t.extractfile(m).read().decode('utf8', 'replace') for m in t if m.isfile() and NAME.match(p := m.name.split('/', 1)[1])}
    elif 'svn.' in url: files = {'COPYING': get(f'{url}/COPYING?p={rev[1:]}').decode('utf8', 'replace')}
    else:
        d = C / f'git-{name}'; d.mkdir(exist_ok=True)
        g = lambda *a: subprocess.run(['git', '-C', str(d), *a], capture_output=True, check=True, timeout=200, env={**os.environ, 'GIT_TERMINAL_PROMPT': '0'}).stdout.decode('utf8', 'replace')
        g('init', '-q'); g('config', 'remote.origin.url', url)
        g('config', 'remote.origin.promisor', 'true'); g('config', 'remote.origin.partialclonefilter', 'blob:none')
        g('fetch', '-q', '--depth', '1', '--filter=blob:none', 'origin', rev)
        paths = g('ls-tree', '-r', '--name-only', 'FETCH_HEAD').splitlines()
        files = {p: g('show', f'FETCH_HEAD:{p}') for p in paths if (NAME.match(p) and not SKIP.search(p)) or p in more}
        assert not (lost := set(more) - set(files)), f'{name}: {lost} 없음'
    f.write_text(json.dumps(files), 'utf8'); return files


def kind(t):
    """전문이 긴 라이선스는 글자가 조금씩 달라도 한 번만 싣는다."""
    s = ' '.join(t.split()); n = len(s)
    for k, mark, lo, hi in [('LGPL-3.0', 'GNU LESSER GENERAL PUBLIC LICENSE Version 3', 6500, 8000), ('GPL-3.0', 'GNU GENERAL PUBLIC LICENSE Version 3', 30000, 36000), ('LGPL-2.1', 'GNU LESSER GENERAL PUBLIC LICENSE Version 2.1', 22000, 28000),
                            ('LGPL-2.0', 'GNU LIBRARY GENERAL PUBLIC LICENSE Version 2', 21000, 27000), ('GPL-2.0', 'GNU GENERAL PUBLIC LICENSE Version 2', 15000, 18500), ('MPL-2.0', 'Mozilla Public License Version 2.0', 14000, 17000), ('Apache-2.0', 'Apache License Version 2.0, January 2004', 9000, 11500)]:
        if mark.lower() in s[:400].lower() and lo < n < hi: return k
    return s


parts = [l.split() for l in (R / 'engine/parts.txt').read_text('utf8').splitlines() if l and l[0] != '#']
def tried(part):
    try: return fetch(part)
    except Exception as e: return f'{part[0]}: {(getattr(e, "stderr", None) or str(e).encode()).decode("utf8", "replace").strip()[-200:]}'


with cf.ThreadPoolExecutor(12) as ex: got = list(ex.map(tried, parts))
if bad := [g for g in got if isinstance(g, str)]: sys.exit('받지 못한 부품 — 다시 돌리면 나머지만 받는다\n' + '\n'.join(bad))
texts = {}      # 라이선스 글: (원문, 쓰는 부품들)
for (name, _, rev, *_), files in zip(parts, got):
    if not files: print('라이선스 글 없음:', name)
    for p, t in files.items():
        if p.endswith('.h'): t = re.search(r'/\*.*?\*/', t, re.S)[0]
        k = kind(t)
        if k == 'GPL-2.0' and name != 'zvbi': continue      # 함께 든 전문일 뿐, 우리는 LGPL 이나 다른 조건으로 받는다
        if len(k) > 40 or k in ('LGPL-3.0', 'GPL-3.0', 'LGPL-2.1', 'LGPL-2.0', 'GPL-2.0', 'MPL-2.0', 'Apache-2.0'): texts.setdefault(k, ('\n'.join(l.rstrip() for l in t.strip().splitlines()), []))[1].append(f'{name}: {p}')
assert {'LGPL-3.0', 'GPL-3.0', 'LGPL-2.1'} <= set(texts)
src = lambda u, n, v: f'https://crates.io/crates/{n}/{v}' if u == 'crate' else u
order = sorted(texts, key=lambda k: (k not in ('LGPL-3.0', 'GPL-3.0'), len(k) > 12)); line = '\n\n' + '=' * 72 + '\n'
out = (R / 'engine/libmpv-notice.txt').read_text('utf8').rstrip() + '\n\n' + '\n'.join(f'{n}  {v}\n    {src(u, n, v)}' for n, u, v, *_ in parts)
for k in order: out += line + '\n'.join(texts[k][1]) + '\n' + '-' * 72 + '\n' + texts[k][0]
out += '\n'; assert len(out.encode()) < 1 << 20, f'{len(out.encode()):,}바이트 — 1MB 를 넘음'
(R / 'engine/libmpv-LICENSE.txt').write_text(out, 'utf8', newline='\n'); print(f'부품 {len(parts)} · 글 {len(texts)} · {len(out.encode()):,}바이트'); print([k for k in order if len(k) < 13])
