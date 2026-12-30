"""진짜 창을 띄워 그 창의 그림을 읽어 검사한다.   python -X utf8 tests/window_check.py <빈 폴더> [부분 …]
부분: formats · mouse · full · dialog · assoc · start (없으면 모두). ffmpeg·numpy·Pillow 가 있어야 한다.
창에 메시지만 보내고 커서는 움직이지 않는다. 화면이 아니라 창에서 그림을 받으므로(PrintWindow) 보이지 않는 데스크톱에서 돌린다.
영상 가운데의 띠(빨강·8비트·파랑)로 몇 초 장면인지 읽는다."""
import ctypes, os, pathlib, statistics, subprocess, sys, time, winreg
import numpy as np
from ctypes import wintypes as W
from PIL import Image
ROOT = pathlib.Path(__file__).resolve().parent.parent
EXE = str(pathlib.Path(os.environ.get('SIMPLEPLAYER_EXE', ROOT / 'dist/심플재생기/SimplePlayer.exe')).resolve())
OUT = pathlib.Path(sys.argv[1]).resolve(); PARTS = sys.argv[2:] or ['formats', 'mouse', 'full', 'dialog', 'assoc', 'start']
DATA = OUT / 'data'; M = OUT / 'media'; SUB = M / '둘째 폴더'
for d in (DATA, M, SUB): d.mkdir(parents=True, exist_ok=True)
SET = DATA / '설정.txt'; REG = r'Software\SimplePlayerTest'
u, g, k = ctypes.WinDLL('user32'), ctypes.WinDLL('gdi32'), ctypes.WinDLL('kernel32')
u.SetProcessDpiAwarenessContext(ctypes.c_void_p(-4)); L, Z = ctypes.c_ssize_t, ctypes.c_size_t
for f, r, a in [(u.GetDC, W.HDC, [W.HWND]), (g.CreateCompatibleDC, W.HDC, [W.HDC]), (g.CreateCompatibleBitmap, W.HBITMAP, [W.HDC, W.INT, W.INT]), (g.SelectObject, W.HGDIOBJ, [W.HDC, W.HGDIOBJ]), (g.DeleteObject, W.BOOL, [W.HGDIOBJ]),
                (g.BitBlt, W.BOOL, [W.HDC] + [W.INT] * 4 + [W.HDC, W.INT, W.INT, W.DWORD]), (g.GetDIBits, W.INT, [W.HDC, W.HBITMAP, W.UINT, W.UINT, W.LPVOID, W.LPVOID, W.UINT]),
                (u.PrintWindow, W.BOOL, [W.HWND, W.HDC, W.UINT]), (u.SendMessageW, L, [W.HWND, W.UINT, Z, L]), (u.PostMessageW, W.BOOL, [W.HWND, W.UINT, Z, L]), (u.SetWindowPos, W.BOOL, [W.HWND, W.HWND] + [W.INT] * 4 + [W.UINT]), (u.GetWindowTextW, W.INT, [W.HWND, W.LPWSTR, W.INT]),
                (k.GlobalAlloc, ctypes.c_void_p, [W.UINT, Z]), (k.GlobalLock, ctypes.c_void_p, [ctypes.c_void_p]), (k.GlobalUnlock, W.BOOL, [ctypes.c_void_p])]: f.restype, f.argtypes = r, a
SCR = u.GetDC(None); MEM = g.CreateCompatibleDC(SCR); ENUM = ctypes.WINFUNCTYPE(ctypes.c_bool, W.HWND, W.LPARAM); bad = n_ok = 0

def check(name, ok, *more):
    global bad, n_ok; n_ok += bool(ok); bad += not ok; print('통과' if ok else '실패', name, *more, flush=True)
def grab(win, x, y, w, h):
    """창 `win` 이 그린 것에서 화면 자리 x, y 의 w×h."""
    q = W.RECT(); u.GetWindowRect(win, ctypes.byref(q)); W0, H0 = q.right - q.left, q.bottom - q.top; x -= q.left; y -= q.top; b = g.CreateCompatibleBitmap(SCR, W0, H0); old = g.SelectObject(MEM, b); u.PrintWindow(win, MEM, 2); g.SelectObject(MEM, old)
    head = (ctypes.c_byte * 40).from_buffer_copy(np.array([40, W0, -H0], '<i4').tobytes() + np.array([1, 32], '<i2').tobytes() + bytes(24)); o = np.empty((H0, W0, 4), 'u1')
    g.GetDIBits(MEM, b, 0, H0, o.ctypes.data, head, 0); g.DeleteObject(b); return o[y:y + h, x:x + w, 2::-1]
def name(f, h): b = ctypes.create_unicode_buffer(400); f(h, b, 400); return b.value
cls, title = lambda h: name(u.GetClassNameW, h), lambda h: name(u.GetWindowTextW, h)
def tops(pid, c):
    o = []
    def f(h, _):
        p = W.DWORD(); u.GetWindowThreadProcessId(h, ctypes.byref(p))
        if p.value == pid and cls(h) == c and u.IsWindowVisible(h): o.append(h)
        return True
    u.EnumWindows(ENUM(f), 0); return o
def wait(f, sec=6):
    t = time.perf_counter()
    while time.perf_counter() - t < sec:
        v = f()
        if v: return v
        time.sleep(.01)
def cursor(): p = W.POINT(); u.GetCursorPos(ctypes.byref(p)); return p.x, p.y
def reg(path, value=''):
    try:
        with winreg.OpenKey(winreg.HKEY_CURRENT_USER, path) as h: return winreg.QueryValueEx(h, value)[0]
    except OSError: return None

class Win:
    def __init__(self, *a, front=True, **env):
        self.t = time.perf_counter(); self.p = subprocess.Popen([EXE, *map(str, a)], env=dict(os.environ, SIMPLEPLAYER_DATA=str(DATA), SIMPLEPLAYER_REG=REG, **env))
        self.h = wait(lambda: tops(self.p.pid, 'SimplePlayer'))[0]; self.d = u.GetDpiForWindow(self.h) / 96
        if front: u.SetWindowPos(self.h, W.HWND(-1), 0, 0, 0, 0, 0x13)
    def area(self): r = W.RECT(); u.GetClientRect(self.h, ctypes.byref(r)); p = W.POINT(0, 0); u.ClientToScreen(self.h, ctypes.byref(p)); return p.x, p.y, r.right, r.bottom
    def second(self, at=.47):
        x, y, w, h = self.area(); p = grab(self.h, x, y + int(h * at), w, 1)[0].astype(int); R, G, B = p.T
        a, b = np.flatnonzero((R > 150) & (G < 100) & (B < 100)), np.flatnonzero((B > 150) & (R < 100) & (G < 100))
        if len(a) < w * .03 or len(b) < w * .03 or b[0] - a[-1] < w * .2: return None
        v = [G[int(a[-1] + (b[0] - a[-1]) * (i + .5) / 8)] for i in range(8)]; return None if any(70 < t < 180 for t in v) else sum((t > 180) << i for i, t in enumerate(v))
    def msg(self, m, x, y=None, wp=0): h = self.area()[3]; u.PostMessageW(self.h, m, wp, (int(y if y is not None else h - 14 * self.d) & 0xFFFF) << 16 | int(x) & 0xFFFF)
    def rest(self, x, y=None):
        """커서가 그 자리에 있을 때 숨기는 때가 되면 재생바가 남는가. 보이지 않는 데스크톱에는 커서가 없어 윈도가 곧 「나갔다」고 알리므로, 그 알림보다 앞에 처리되도록 두 가지를 잇달아 넣는다."""
        h = self.area()[3]; p = (int(y if y is not None else h - 14 * self.d) & 0xFFFF) << 16 | int(x) & 0xFFFF; u.PostMessageW(self.h, 0x200, 0, p); u.PostMessageW(self.h, 0x113, 2, 0); time.sleep(.2); return self.bar_seen()
    def click(self, x, y=None): self.msg(0x201, x, y, 1); self.msg(0x202, x, y)
    def key(self, v): u.PostMessageW(self.h, 0x100, v, 0)
    def wheel(self, n): u.PostMessageW(self.h, 0x20A, (120 * n & 0xFFFF) << 16, 0)
    def at(self, t, length=20): return 40 * self.d + t / length * (self.area()[2] - 168 * self.d)      # 재생바에서 t 초의 자리
    def snd(self, dx): return self.area()[2] - (128 - dx) * self.d                                       # 스피커 왼쪽 끝에서 dx
    def bar(self): x, y, w, h = self.area(); b = int(29 * self.d); return grab(self.h, x, y + h - b, w, b)
    def bar_seen(self): b = self.bar(); s = b[len(b) // 2 + int(6 * self.d), -int(8 * self.d)]; return bool((abs(s.astype(int) - 0x21) < 6).all())
    def volume(self): b = self.bar(); r = b[len(b) // 2 - int(6 * self.d)][int(-94 * self.d - 4 * self.d):].astype(int).min(axis=1); w = np.flatnonzero(r > 230); return None if not len(w) else round((w.mean() / self.d - 4) / .8)
    def drop(self, path): d = np.array([20, 0, 0, 0, 1], '<i4').tobytes() + (str(path) + '\0\0').encode('utf-16le'); m = k.GlobalAlloc(0x2042, len(d)); ctypes.memmove(k.GlobalLock(m), d, len(d)); k.GlobalUnlock(m); u.PostMessageW(self.h, 0x233, m, 0)
    def shot(self, n): x, y, w, h = self.area(); i = Image.fromarray(grab(self.h, x, y, w, h).copy()); i.thumbnail((1000, 700)); i.save(OUT / f'{n}.png')
    def dialog(self, sec=6): d = wait(lambda: tops(self.p.pid, '#32770'), sec); time.sleep(.7); return d and d[0]
    def close(self):
        u.PostMessageW(self.h, 0x10, 0, 0)
        try: return self.p.wait(6)
        except subprocess.TimeoutExpired: self.p.kill(); return '닫히지 않음'

BASE = dict(mp4='-c:v libx264 -pix_fmt yuv420p', mkv='-c:v libx264 -pix_fmt yuv420p10le', mov='-c:v prores_ks', webm='-c:v libvpx-vp9 -deadline realtime -cpu-used 8 -b:v 1M', avi='-c:v mpeg4 -q:v 4 -c:a mp3', wmv='-c:v wmv2 -q:v 4 -c:a wmav2', ts='-c:v mpeg2video -q:v 4 -c:a mp2', mpg='-c:v mpeg1video -q:v 4 -c:a mp2', flv='-c:v flv1 -q:v 4 -c:a mp3 -ar 44100', m4v='-c:v libx265 -pix_fmt yuv420p10le -tag:v hvc1 -x265-params log-level=error -f mp4')
KIND = dict(mp4='H.264', mkv='H.264 10비트', mov='ProRes', webm='VP9', avi='MPEG-4', wmv='WMV', ts='MPEG-2', mpg='MPEG-1', flv='FLV', m4v='HEVC 10비트')
def film(ext): return M / f'영상 {ext} (시험) & 100%.{ext}'
def make():
    X, Y = 'iw', 'ih*.4'; V = f"drawbox=x=0:y={Y}:w={X}*.1:h=ih*.2:color=red:t=fill,drawbox=x={X}*.9:y={Y}:w={X}*.11:h=ih*.2:color=blue:t=fill,drawbox=x={X}*.1:y={Y}:w={X}*.8:h=ih*.2:color=black:t=fill" + ''.join(f",drawbox=x={X}*.1*{i + 1}:y={Y}:w={X}*.1:h=ih*.2:color=white:t=fill:enable='mod(floor((t+.001)/{2 ** i}),2)'" for i in range(8))
    ps = [subprocess.Popen(['ffmpeg', '-hide_banner', '-loglevel', 'error', '-y', '-f', 'lavfi', '-i', 'testsrc2=s=640x360:r=25:d=20', '-f', 'lavfi', '-i', 'sine=f=330:r=48000:d=20', '-vf', V, *o.split(), '-g', '50', '-shortest', str(film(e))]) for e, o in BASE.items() if not film(e).exists() or not film(e).stat().st_size]
    for p in ps: p.wait()
    film('mp4').with_suffix('.smi').write_bytes('<SAMI><HEAD><STYLE><!-- .KRCC {Name:한국어; lang:ko-KR;} --></STYLE></HEAD><BODY><SYNC Start=0><P Class=KRCC><font color="yellow">노란 자막</font><br>둘째 문장, 뷁햏<SYNC Start=9000><P Class=KRCC>흰 자막</BODY></SAMI>'.encode('cp949'))
    (M / '따로 놓는 자막.srt').write_text('1\n00:00:00,000 --> 00:00:20,000\n따로 놓은 자막\n', 'utf-8'); (M / '깨진 영상.mp4').write_bytes(os.urandom(300000))
    c = SUB / '다른 영상.mp4'; c.exists() or c.write_bytes(film('mp4').read_bytes())

def formats():
    for e in BASE:
        SET.unlink(missing_ok=True); w = Win(film(e)); a = wait(lambda: w.second() is not None, 4); s = w.second(); time.sleep(.2); w.click(w.at(12.5)); time.sleep(.7); b = w.second(); check(f'{KIND[e]}({e}) 열고 이동', a and b in (12, 13), s, b); w.close()
    w = Win(M / '깨진 영상.mp4'); time.sleep(1.2); w.shot('깨진 영상'); w.drop(film('mp4')); check('깨진 영상 뒤에 다른 영상', wait(lambda: w.second() is not None, 4)); w.shot('자막'); w.drop(M / '따로 놓는 자막.srt'); time.sleep(.6); check('자막을 놓아도 영상은 그대로', title(w.h) == film('mp4').name); w.shot('따로 놓은 자막'); check('닫힘', w.close() == 0)
def mouse():
    SET.unlink(missing_ok=True); w = Win(); time.sleep(.8); w.shot('빈 창'); check('처음 소리 100', w.volume() == 100, w.volume()); w.drop(film('mp4')); check('빈 창에 놓기', wait(lambda: w.second() is not None, 4)); check('제목', title(w.h) == film('mp4').name)
    w.msg(0x201, w.at(2), wp=1); [(w.msg(0x200, w.at(t / 2), wp=1), time.sleep(.02)) for t in range(4, 25)]; time.sleep(.3); s = w.second(); check('끄는 동안 따라옴(키프레임)', s in (10, 11, 12), s); w.msg(0x202, w.at(15.5)); time.sleep(.4); s = w.second(); check('놓은 곳으로 이동', s in (15, 16), s)
    w.key(0x20); time.sleep(.3); a = w.second(); time.sleep(1.3); check('스페이스로 멈춤', a == w.second()); w.key(0x25); time.sleep(.4); s = w.second(); check('← 5초', s in (a - 5, a - 4), a, s); w.key(0x27); time.sleep(.4); check('→ 5초', w.second() in (a, a + 1)); w.shot('멈춤'); w.key(0x20)
    w.click(w.area()[2] / 2, 100); time.sleep(.3); check('영상을 한 번 누르면 그대로', w.second() in (a, a + 1, a + 2))
    w.click(w.snd(74)); time.sleep(.6); check('소리 막대 50', w.volume() == 50, w.volume()); w.click(w.snd(17)); time.sleep(.3); check('음소거', w.volume() == 0); w.wheel(-1); time.sleep(.2); check('음소거 중 줄여도 음소거', w.volume() == 0); w.wheel(1); time.sleep(.2); check('키우면 풀림', w.volume() == 50, w.volume())
    w.msg(0x201, w.snd(60), wp=1); w.msg(0x200, w.snd(-300), wp=1); w.msg(0x202, w.snd(-300)); time.sleep(.6); check('막대 밖까지 끌면 0', w.volume() == 0); w.click(w.snd(98)); time.sleep(.6); check('소리 80 저장', '소리=80' in SET.read_text('utf-8'), w.volume())
    w.click(w.at(19.2)); time.sleep(1.8); a = w.second(); w.shot('끝'); w.key(0x20); time.sleep(.5); check('끝에서 스페이스로 처음부터', a in (19, 20) and w.second() in (0, 1), a, w.second()); w.click(w.at(19.2)); time.sleep(1.6); w.click(w.at(5.2)); time.sleep(1.5); check('끝난 뒤 되돌리면 재생', w.second() in (6, 7), w.second())
    w.wheel(-1); check('바퀴 뒤 곧바로 닫음', w.close() == 0 and '소리=75' in SET.read_text('utf-8')); w = Win(); time.sleep(.6); check('다시 켜면 소리 75', w.volume() in (74, 75, 76), w.volume()); w.close()
    w = Win(film('mp4')); time.sleep(1); w.click(w.snd(17)); check('음소거하고 곧바로 닫음', w.close() == 0 and '음소거=켬' in SET.read_text('utf-8') and '소리=75' in SET.read_text('utf-8')); w = Win(film('mp4')); time.sleep(1); check('다시 켜도 음소거', w.volume() == 0, w.volume()); w.shot('음소거로 다시 켬')
    w.click(w.snd(17)); time.sleep(.5); check('풀면 앞의 크기', w.volume() in (74, 75, 76) and '음소거=끔' in SET.read_text('utf-8'), w.volume()); w.close()
def full():
    w = Win(film('mp4')); wait(lambda: w.second() is not None, 4); a = w.area(); x, y = a[2] // 2, a[3] // 3
    w.msg(0x203, x, y, 1); time.sleep(.6); b = w.area(); check('두 번 눌러 전체 화면', (b[2], b[3]) == (u.GetSystemMetrics(0), u.GetSystemMetrics(1)), b); check('재생바가 잠깐 보임', w.bar_seen()); c0 = cursor(); time.sleep(2.3); moved = cursor() != c0; check('2초 뒤 숨음', not w.bar_seen(), '(진짜 커서가 움직여 다시 해야 함)' if moved else ''); w.shot('전체 화면(숨음)')
    w.msg(0x200, x + 9, y + 9); time.sleep(.3); check('마우스를 움직이면 보임', w.bar_seen()); w.click(w.at(14.5)); time.sleep(.5); s = w.second(); check('전체 화면에서 이동', s in (14, 15), s); w.shot('전체 화면(보임)')
    check('재생바 위에 있으면 숨지 않음', any(w.rest(w.at(6)) for _ in range(5))); check('영상 위에 있으면 숨음', not any(w.rest(x + i, y) for i in range(5))); w.msg(0x200, x, y); c0 = cursor(); time.sleep(2.6); moved = cursor() != c0; check('벗어나면 숨음', not w.bar_seen(), '(진짜 커서가 움직여 다시 해야 함)' if moved else ''); w.click(w.at(3)); time.sleep(.4); check('숨은 재생바는 눌리지 않음', w.second() not in (3, 4), w.second())
    w.key(0x1B); time.sleep(.6); check('Esc 로 되돌아옴', w.area() == a, w.area()); check('재생바 보임', w.bar_seen()); w.msg(0x203, w.at(8), wp=1); w.msg(0x202, w.at(8)); time.sleep(.5); check('재생바를 두 번 눌러도 전체 화면이 아님', w.area() == a); u.ShowWindow(w.h, 6); time.sleep(.4); u.ShowWindow(w.h, 9); time.sleep(.6); check('작게 내렸다 되돌림', w.area() == a and w.second() is not None); check('닫힘', w.close() == 0)
def kids(d): o = []; f = ENUM(lambda c, _: o.append(c) or True); u.EnumChildWindows(d, f, 0); return o
def dialog():
    f = SUB / '다른 영상.mp4'; w = Win(f); wait(lambda: w.second() is not None, 4); w.close(); check('마지막 폴더 기억', f'폴더={SUB}' in SET.read_text('utf-8')); check('영상 이름은 적지 않음', f.name not in SET.read_text('utf-8'))
    w = Win(); time.sleep(.8); w.click(20 * w.d); d = w.dialog(); check('열기 창이 뜸', d)
    if d:
        e = [c for c in kids(d) if cls(c) == 'Edit' and u.IsWindowVisible(c)]; b = ctypes.create_unicode_buffer(f.name); u.SendMessageW(e[0], 0xC, 0, ctypes.addressof(b)); time.sleep(.3); u.PostMessageW(d, 0x111, 1, 0)
        check('마지막 폴더에서 이름만으로 열림', wait(lambda: w.second() is not None, 4) and title(w.h) == f.name); w.click(20 * w.d); d = w.dialog(); u.PostMessageW(d, 0x111, 2, 0); time.sleep(.5); a = w.second(); time.sleep(1.2); check('취소하면 보던 영상 계속', w.second() > a)
    w.close(); SET.write_text('소리=abc\n폴더=Q:\\없는 폴더\n', 'utf-8'); w = Win(); time.sleep(.6); check('망가진 설정이면 소리 100', w.volume() == 100); w.click(20 * w.d); d = w.dialog(); check('없는 폴더여도 열기 창', d); d and u.PostMessageW(d, 0x111, 2, 0); time.sleep(.4); w.close(); check('찌꺼기 없음', not list(DATA.glob('*.tmp')))
def assoc():
    r = subprocess.run([EXE, '--register'], env=dict(os.environ, SIMPLEPLAYER_REG=REG)).returncode; c = reg(REG + r'\Classes\SimplePlayer.Video\shell\open\command'); check('시험 키에 등록', r == 0 and c == f'"{EXE}" "%1"', c); check('형식', reg(REG + r'\SimplePlayer\Capabilities\FileAssociations', '.mkv') == 'SimplePlayer.Video' and reg(REG + r'\Classes\.mp4\OpenWithProgids', 'SimplePlayer.Video') == '')
    with winreg.CreateKey(winreg.HKEY_CURRENT_USER, REG + r'\Classes\.mp4\OpenWithProgids') as h: winreg.SetValueEx(h, '남의 것', 0, 1, '')
    r = subprocess.run([EXE, '--unregister'], env=dict(os.environ, SIMPLEPLAYER_REG=REG)).returncode; check('해제하면 우리 것만 지움', r == 0 and reg(REG + r'\Classes\SimplePlayer.Video\shell\open\command') is None and reg(REG + r'\RegisteredApplications', 'SimplePlayer') is None and reg(REG + r'\Classes\.mp4\OpenWithProgids', 'SimplePlayer.Video') is None and reg(REG + r'\Classes\.mp4\OpenWithProgids', '남의 것') == '')
    def wipe(p):
        with winreg.OpenKey(winreg.HKEY_CURRENT_USER, p, 0, winreg.KEY_ALL_ACCESS) as h:
            while True:
                try: s = winreg.EnumKey(h, 0)
                except OSError: break
                wipe(p + '\\' + s)
        winreg.DeleteKey(winreg.HKEY_CURRENT_USER, p)
    assert REG == r'Software\SimplePlayerTest'; wipe(REG)
def start():
    v = []
    for i in range(6): w = Win(film('mp4')); wait(lambda: w.second() is not None, 5); v.append(time.perf_counter() - w.t); w.close(); time.sleep(.3)
    m = statistics.median(v[1:]); check('첫 화면 1초 안', m < 1, f'{m * 1000:.0f}ms')
make()
for p in PARTS: print('—', p); globals()[p]()
print(f'\n통과 {n_ok} · 실패 {bad}'); sys.exit(bool(bad))
