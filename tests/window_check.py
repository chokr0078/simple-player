"""진짜 창을 띄워 그 창의 그림을 읽어 검사한다.   python -X utf8 tests/window_check.py <빈 폴더> [부분 …]
부분: formats · mouse · sub · more · series · speed · tracks · full · dialog · assoc · start (없으면 모두). ffmpeg·numpy·Pillow 가 있어야 한다.
창에 메시지만 보내고 커서는 움직이지 않는다. 화면이 아니라 창에서 그림을 받으므로(PrintWindow) 보이지 않는 데스크톱에서 돌린다.
영상 가운데의 띠(빨강·8비트·파랑)로 몇 초 장면인지 읽는다."""
import ctypes, os, pathlib, statistics, subprocess, sys, time, winreg
import numpy as np
from ctypes import wintypes as W
from PIL import Image
ROOT = pathlib.Path(__file__).resolve().parent.parent
EXE = str(pathlib.Path(os.environ.get('SIMPLEPLAYER_EXE', ROOT / 'dist/심플재생기/SimplePlayer.exe')).resolve())
OUT = pathlib.Path(sys.argv[1]).resolve(); PARTS = sys.argv[2:] or ['formats', 'mouse', 'sub', 'more', 'series', 'speed', 'tracks', 'full', 'dialog', 'assoc', 'start']
DATA = OUT / 'data'; M = OUT / 'media'; SUB = M / '둘째 폴더'
for d in (DATA, M, SUB): d.mkdir(parents=True, exist_ok=True)
SET = DATA / '설정.txt'; REG = r'Software\SimplePlayerTest'
u, g, k = ctypes.WinDLL('user32'), ctypes.WinDLL('gdi32'), ctypes.WinDLL('kernel32')
u.SetProcessDpiAwarenessContext(ctypes.c_void_p(-4)); L, Z = ctypes.c_ssize_t, ctypes.c_size_t
for f, r, a in [(u.GetDC, W.HDC, [W.HWND]), (g.CreateCompatibleDC, W.HDC, [W.HDC]), (g.CreateCompatibleBitmap, W.HBITMAP, [W.HDC, W.INT, W.INT]), (g.SelectObject, W.HGDIOBJ, [W.HDC, W.HGDIOBJ]), (g.DeleteObject, W.BOOL, [W.HGDIOBJ]),
                (g.BitBlt, W.BOOL, [W.HDC] + [W.INT] * 4 + [W.HDC, W.INT, W.INT, W.DWORD]), (g.GetDIBits, W.INT, [W.HDC, W.HBITMAP, W.UINT, W.UINT, W.LPVOID, W.LPVOID, W.UINT]),
                (u.PrintWindow, W.BOOL, [W.HWND, W.HDC, W.UINT]), (u.SendMessageW, L, [W.HWND, W.UINT, Z, L]), (u.PostMessageW, W.BOOL, [W.HWND, W.UINT, Z, L]), (u.SetWindowPos, W.BOOL, [W.HWND, W.HWND] + [W.INT] * 4 + [W.UINT]), (u.GetWindowTextW, W.INT, [W.HWND, W.LPWSTR, W.INT]), (u.GetMenuItemCount, W.INT, [W.HMENU]), (u.GetMenuState, W.UINT, [W.HMENU, W.UINT, W.UINT]), (u.GetMenuStringW, W.INT, [W.HMENU, W.UINT, W.LPWSTR, W.INT, W.UINT]),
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
    def wheel(self, n, unit=120): u.PostMessageW(self.h, 0x20A, (unit * n & 0xFFFF) << 16, 0)
    def ctrl(self, v):
        """Ctrl 을 누른 채 글쇠. 이 창의 글쇠 상태만 바꾼다."""
        me, it = k.GetCurrentThreadId(), u.GetWindowThreadProcessId(self.h, None); on = (ctypes.c_ubyte * 256)(); on[0x11] = 0x80
        ok = u.AttachThreadInput(me, it, True) and u.SetKeyboardState(on); self.key(v); time.sleep(.3); u.SetKeyboardState((ctypes.c_ubyte * 256)()); u.AttachThreadInput(me, it, False); time.sleep(.3); return ok
    def at(self, t, length=20): return 40 * self.d + t / length * (self.area()[2] - (168 + 42 * (title(self.h) == film('mp4').name)) * self.d)      # 재생바에서 t 초의 자리. 자막이 있는 영상은 버튼만큼 짧다
    def sub_button(self): b = self.bar(); return all(bool((abs(b[2, -int(n * self.d)].astype(int) - 0x3A) < 6).all()) for n in (128, 170))
    def words(self): x, y, w, h = self.area(); return grab(self.h, x, y + int(h * .7), w, int(h * .2)).astype(int)      # 자막이 나오는 부분
    def menu(self, want):
        """메뉴를 열어 `want` 가 든 항목을 고른다. 항목을 모두 돌려준다."""
        for _ in range(6):
            u.PostMessageW(self.h, 0x205, 0, 100 << 16 | 100); m = wait(lambda: tops(self.p.pid, '#32768'), 2)
            if not m: continue
            time.sleep(.3); hm = W.HMENU(u.SendMessageW(m[0], 0x1E1, 0, 0)); s = []
            for i in range(u.GetMenuItemCount(hm)): b = ctypes.create_unicode_buffer(300); u.GetMenuStringW(hm, i, b, 300, 0x400); s.append(b.value)
            n = next((i for i, v in enumerate(v for v in s if v) if want in v), None)
            for v in [0x1B] if n is None else [0x28] * (n + 1) + [0x0D]: u.PostMessageW(m[0], 0x100, v, 0); time.sleep(.08)
            time.sleep(.4); return s
        return []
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
X, Y = 'iw', 'ih*.4'; V = f"drawbox=x=0:y={Y}:w={X}*.1:h=ih*.2:color=red:t=fill,drawbox=x={X}*.9:y={Y}:w={X}*.11:h=ih*.2:color=blue:t=fill,drawbox=x={X}*.1:y={Y}:w={X}*.8:h=ih*.2:color=black:t=fill" + ''.join(f",drawbox=x={X}*.1*{i + 1}:y={Y}:w={X}*.1:h=ih*.2:color=white:t=fill:enable='mod(floor((t+.001)/{2 ** i}),2)'" for i in range(8))
def make():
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
def sub():
    said = lambda: SET.read_text('utf-8') if SET.exists() else ''; same = lambda a, b: abs(a - b).max() < 12; SET.unlink(missing_ok=True)
    w = Win(film('mp4')); wait(lambda: w.second() is not None, 4); w.key(0x20); time.sleep(.6); a = w.words(); check('자막이 있으면 버튼이 있음', w.sub_button()); w.shot('자막 켬')
    w.click(w.snd(-21)); time.sleep(.5); b = w.words(); check('누르면 자막이 사라짐', not same(a, b) and '자막=끔' in said()); check('버튼은 남음', w.sub_button()); w.shot('자막 끔'); w.click(w.snd(-21)); time.sleep(.5); check('다시 누르면 나옴', same(a, w.words()) and '자막=켬' in said())
    s = w.menu('자막 끄기'); check('메뉴로 끔', '자막 끄기' in s and same(b, w.words()) and '자막=끔' in said(), s); s = w.menu('자막 켜기'); check('메뉴로 켬', '자막 켜기' in s and same(a, w.words()) and '자막=켬' in said(), s)
    v = w.volume(); w.click(w.snd(-21)); check('끄고 곧바로 닫음', w.close() == 0 and '자막=끔' in said() and v == 100, v)
    w = Win(film('mp4')); wait(lambda: w.second() is not None, 4); w.key(0x20); time.sleep(.6); a = w.words(); w.click(w.snd(-21)); time.sleep(.5); b = w.words(); check('다시 켜도 꺼져 있고 누르면 나옴', not same(a, b) and '자막=켬' in said())
    w.click(w.snd(-21)); time.sleep(.3); w.drop(M / '따로 놓는 자막.srt'); time.sleep(.7); check('끈 채로 자막 파일을 놓으면 켜짐', not same(a, w.words()) and '자막=켬' in said()); w.shot('끈 뒤에 놓은 자막')
    w.drop(film('avi')); wait(lambda: title(w.h) == film('avi').name and w.second() is not None, 4); time.sleep(.5); check('자막이 없으면 버튼도 메뉴도 없음', not w.sub_button() and not any('자막' in x for x in w.menu('없는 항목'))); w.shot('자막 없음'); check('닫힘', w.close() == 0)
    e = M / '들어 있는 자막.mkv'; subprocess.run(['ffmpeg', '-loglevel', 'error', '-y', '-i', str(film('avi')), '-i', str(M / '따로 놓는 자막.srt'), '-map', '0', '-map', '1', '-c', 'copy', '-disposition:s:0', 'default', str(e)], check=True)
    w = Win(e); wait(lambda: w.second() is not None, 4); w.key(0x20); time.sleep(.6); a = w.words(); c = w.sub_button(); w.click(w.snd(-21)); time.sleep(.5); check('영상 안에 든 자막도 끔', c and not same(a, w.words())); w.close()
def more():
    # 자막 말고는 아래쪽이 늘 검은 80초 영상. 하나는 기본 표시 없는 한국어 자막만, 하나는 영어(기본)와 한국어.
    ff = lambda *a: subprocess.run(['ffmpeg', '-loglevel', 'error', '-y', *map(str, a)], check=True); long, one, two = M / '긴 영상.mkv', M / '긴 하나.mkv', M / '긴 둘.mkv'
    ff('-f', 'lavfi', '-i', 'color=black:s=640x360:r=10:d=80', '-vf', V, '-c:v', 'libx264', '-pix_fmt', 'yuv420p', '-g', '10', long)
    for n, t in (('ko', '한국어 자막'), ('en', 'English words')): (M / f'{n}.srt').write_text(f'1\n00:00:00,000 --> 00:01:20,000\n{t}\n', 'utf-8')
    ff('-i', long, '-i', M / 'ko.srt', '-map', 0, '-map', 1, '-c', 'copy', '-metadata:s:s:0', 'language=kor', '-disposition:s:0', 0, one)
    ff('-i', long, '-i', M / 'en.srt', '-i', M / 'ko.srt', '-map', 0, '-map', 1, '-map', 2, '-c', 'copy', '-metadata:s:s:0', 'language=eng', '-metadata:s:s:1', 'language=kor', '-disposition:s:0', 'default', '-disposition:s:1', 0, two)
    said = lambda: SET.read_text('utf-8') if SET.exists() else ''; same = lambda a, b: abs(a - b).max() < 12; SET.unlink(missing_ok=True)
    def put(f): w.drop(f); wait(lambda: title(w.h) == f.name and w.second() is not None, 4); time.sleep(.5)
    w = Win(one); wait(lambda: w.second() is not None, 4); time.sleep(.4); ko = w.words(); check('기본 표시가 없는 자막도 나옴', w.sub_button() and ko.max() > 200); check('하나뿐이면 다음 자막이 없음', not any('다음 자막' in x for x in w.menu('없는 항목')))
    put(two); check('영어가 기본이어도 한국어 먼저', same(ko, w.words())); s = w.menu('다음 자막'); en = w.words(); check('다음 자막', '다음 자막(지금 2/2)' in s and not same(ko, en) and en.max() > 200, s); w.shot('다음 자막')
    w.click(w.snd(-21)); time.sleep(.4); off = w.words(); w.menu('다음 자막'); check('끈 채로 다음 자막이면 켜짐', off.max() < 60 and same(ko, w.words()) and '자막=켬' in said()); w.menu('다음 자막'); put(one); put(two); check('다른 영상을 열면 다시 한국어부터', same(ko, w.words()))
    w.key(0x20); time.sleep(.2); a = w.second(); ok = w.ctrl(0x27); b = w.second(); check('Ctrl+→ 30초', ok and b - a in (29, 30, 31), a, b); w.ctrl(0x25); check('Ctrl+← 30초', w.second() in (a - 1, a, a + 1), w.second()); w.key(0x27); time.sleep(.4); check('그냥 → 는 5초', w.second() - a in (4, 5, 6), w.second())
    w.click(57 * w.d); time.sleep(.5); q = w.bar(); m = len(q) // 2; x = int(57 * w.d); n = int(5 * w.d); check('손잡이 위의 시간 글자가 보임', any(q[m - n:m + n, i].max(axis=1).min() < 90 and q[2, i].min() > 240 for i in range(x - 4, x + 5))); Image.fromarray(q.copy()).save(OUT / '손잡이.png')
    v = w.volume(); [w.wheel(-1, 30) for _ in range(3)]; time.sleep(.2); c = w.volume(); w.wheel(-1, 30); time.sleep(.2); check('잘게 나뉜 바퀴는 넷에 한 단계', (v, c, w.volume()) == (100, 100, 95), v, c, w.volume()); w.wheel(-1, 240); time.sleep(.2); check('두 단계를 한꺼번에', w.volume() == 85, w.volume())
    w.key(0x1B); time.sleep(.5); check('창 상태의 Esc 는 닫지 않음', w.p.poll() is None and title(w.h) == two.name); d = M / '폴더'; d.mkdir(exist_ok=True); w.drop(d); time.sleep(.6); check('빈 폴더를 놓아도 보던 영상 그대로', title(w.h) == two.name and w.second() is not None and '폴더=' + str(M) in said() and w.sub_button())
    w.click(w.snd(-21)); time.sleep(.3); w.drop(M / '깨진 영상.mp4'); time.sleep(.8); w.drop(M / 'ko.srt'); time.sleep(.4); check('열지 못한 영상에 놓은 자막은 무시', '자막=끔' in said() and title(w.h) == '깨진 영상.mp4'); check('닫힘', w.close() == 0)
    w = Win(); time.sleep(.6); t = title(w.h); q = w.bar(); w.drop(M / 'ko.srt'); time.sleep(.5); w.drop(d); time.sleep(.5); check('빈 창에 놓은 자막과 빈 폴더는 무시', title(w.h) == t and same(q.astype(int), w.bar().astype(int)), t); w.close()
    w = Win(one, SIMPLEPLAYER_SIZE='300x200', APPKIT_LANG='en'); time.sleep(.9); w.key(0x20); w.key(0x28); time.sleep(.3); a = w.bar(); time.sleep(1.4); b = w.bar(); w.msg(0x200, w.at(1, 80)); c = w.bar(); o = np.concatenate([a, b, c]); Image.fromarray(o.copy()).save(OUT / '좁은 창.png'); w.close()
def series():
    d, e = M / '차례로', M / '번호'; [x.mkdir(exist_ok=True) for x in (d, e)]; subprocess.run(['ffmpeg', '-loglevel', 'error', '-y', '-i', str(film('avi')), '-t', '4', '-c', 'copy', str(M / '짧은.avi')], check=True); b = (M / '짧은.avi').read_bytes()
    for n in ('가 첫째.avi', '나 다른 이름.avi', '라 마지막.avi'): (d / n).write_bytes(b)
    (d / '다 깨진 것.mp4').write_bytes(os.urandom(50000)); (d / '메모.txt').write_text('영상이 아님', 'utf-8')
    for n in ('a1.avi', 'a2.avi', 'a10.avi', 'b3.avi'): (e / n).write_bytes(b)
    (e / 'a2.srt').write_text('1\n00:00:00,000 --> 00:00:04,000\n둘째 편\n', 'utf-8'); SET.unlink(missing_ok=True); said = lambda: SET.read_text('utf-8') if SET.exists() else ''
    def button(): q = w.bar(); return bool((abs(q[2, int(74 * w.d) - 1].astype(int) - 0x3A) < 6).all())
    def now(n, sec=8): return bool(wait(lambda: title(w.h) == n, sec)) and bool(wait(lambda: w.second() is not None, 3))
    w = Win(); time.sleep(.6); w.drop(d); check('폴더를 놓으면 첫 영상', now('가 첫째.avi')); time.sleep(.3); check('다음 버튼이 있음', button()); w.shot('다음 버튼'); check('끝나면 이름이 달라도 다음', now('나 다른 이름.avi')); check('폴더 기억', f'폴더={d}' in said())
    w.click(57 * w.d); check('다음 버튼으로 넘어가고 깨진 것은 건너뜀', now('라 마지막.avi', 3)); time.sleep(.3); check('마지막이면 버튼이 없음', not button()); time.sleep(5); check('마지막에서 멈춤', title(w.h) == '라 마지막.avi' and w.second() in (3, 4), w.second())
    w.drop(e / 'a1.avi'); now('a1.avi'); time.sleep(.3); check('파일 하나만 놓으면 이어 보지 않음', not button()); time.sleep(5); check('끄면 끝에서 멈춤', title(w.h) == 'a1.avi'); s = w.menu('연속 재생'); time.sleep(.2); check('메뉴로 켬', any('연속 재생' in x for x in s) and '연속 재생=켬' in said() and button(), s); w.close()
    w = Win(e / 'a1.avi'); check('다시 켜도 켜져 있음', now('a1.avi') and button()); w.key(0x0D); time.sleep(.4); check('끝나면 a2', now('a2.avi')); time.sleep(.4); check('전체 화면 그대로, 자막도 함께', w.area()[3] == u.GetSystemMetrics(1) and w.words().max() > 200); w.key(0x1B); time.sleep(.4); check('a3 이 없으면 버튼이 없음', w.sub_button() and not button()); time.sleep(5); check('a10·b3 으로 가지 않음', title(w.h) == 'a2.avi')
    w.drop(d); now('가 첫째.avi'); w.key(0x20); w.key(0x22); a = now('나 다른 이름.avi', 3); w.key(0x20); w.key(0x22); b = now('라 마지막.avi', 3); w.key(0x22); time.sleep(.4); check('PgDn 으로 다음, 마지막이면 그대로', a and b and title(w.h) == '라 마지막.avi')
    w.key(0x21); a = now('나 다른 이름.avi', 3); w.key(0x20); time.sleep(.3); s = w.menu('이전 영상'); b = now('가 첫째.avi', 3); w.key(0x20); time.sleep(.3); w.key(0x21); time.sleep(.4); check('PgUp 은 깨진 것을 건너 이전, 처음이면 그대로', a and b and title(w.h) == '가 첫째.avi', s); check('메뉴에 글쇠 표시', '다음 영상\tPgDn' in s and '이전 영상\tPgUp' in s)
    w.drop(e / 'a1.avi'); now('a1.avi'); w.key(0x20); time.sleep(.3); [w.key(0x27) or time.sleep(.2) for _ in range(2)]; time.sleep(.8); check('멈춰 두면 넘어가지 않음', title(w.h) == 'a1.avi'); w.menu('연속 재생'); check('메뉴로 끔', '연속 재생=끔' in said() and not button()); check('닫힘', w.close() == 0)
def speed():
    SET.unlink(missing_ok=True); w = Win(film('avi')); wait(lambda: w.second() is not None, 4); center = lambda: int((w.bar()[:, int(w.area()[2] * .4):int(w.area()[2] * .6)].min(axis=2) > 200).sum())
    def rate(sec=3): a, t = w.second(), time.perf_counter(); wait(lambda: w.second() != a); a, t = w.second(), time.perf_counter(); time.sleep(sec); b = w.second(); wait(lambda: w.second() != b); return (w.second() - a) / (time.perf_counter() - t)
    r = rate(2); check('보통 속도', .85 < r < 1.15, round(r, 2)); w.click(w.at(1)); [w.key(0xDD) for _ in range(12)]; time.sleep(.3); check('안내가 나옴', center() > 20); w.shot('속도 안내'); r = rate(); check('] 를 여러 번이면 두 배에서 멈춤', 1.8 < r < 2.2, round(r, 2))
    w.drop(film('ts')); wait(lambda: title(w.h) == film('ts').name and w.second() is not None); r = rate(); check('다음 영상에서도 그대로', 1.8 < r < 2.2, round(r, 2)); w.key(0x08); time.sleep(.2); w.click(w.at(1)); time.sleep(.5); r = rate(2); check('Backspace 로 보통 속도', .85 < r < 1.15, round(r, 2))
    w.click(w.at(1)); [w.key(0xDB) for _ in range(9)]; r = rate(4); check('[ 를 여러 번이면 절반에서 멈춤', .42 < r < .58, round(r, 2))
    w.menu('재생 속도'); m = wait(lambda: (lambda t: t if len(t) > 1 else None)(tops(w.p.pid, '#32768')), 3) or []; s = []
    for h in m:
        hm = W.HMENU(u.SendMessageW(h, 0x1E1, 0, 0)); v = []
        for i in range(u.GetMenuItemCount(hm)): b = ctypes.create_unicode_buffer(300); u.GetMenuStringW(hm, i, b, 300, 0x400); v.append(b.value)
        if '빠르게\t]' in v: s = v
    check('메뉴의 재생 속도', s == ['빠르게\t]', '느리게\t[', '', '0.5배', '0.8배', '보통 속도\tBackspace', '1.2배', '1.5배', '2배'], s)
    if s: [(u.PostMessageW(m[0], 0x100, v, 0), time.sleep(.08)) for v in [0x26, 0x0D]]; time.sleep(.3); w.click(w.at(1)); time.sleep(.4); r = rate(); check('메뉴에서 2배', 1.8 < r < 2.2, round(r, 2))
    check('속도는 적지 않음', '속도' not in SET.read_text('utf-8') and w.close() == 0); w = Win(film('avi')); wait(lambda: w.second() is not None, 4); r = rate(2); check('다시 켜면 보통 속도', .85 < r < 1.15, round(r, 2)); w.close()
def tracks():
    d = M / '음성'; d.mkdir(exist_ok=True); one, two, plain = d / '편 1.mkv', d / '편 2.mkv', d / '하나뿐.mkv'; ff = lambda *a: subprocess.run(['ffmpeg', '-loglevel', 'error', '-y', *map(str, a)], check=True)
    for n, t in (('ko', '한국어 자막'), ('en', 'English words')): (M / f'{n} 10초.srt').write_text(f'1\n00:00:10,000 --> 00:00:14,000\n{t}\n', 'utf-8')
    for f, sec in ((one, 40), (two, 20)):
        ff('-f', 'lavfi', '-i', f'color=black:s=640x360:r=10:d={sec}', '-f', 'lavfi', '-i', f'sine=f=330:r=48000:d={sec}', '-f', 'lavfi', '-i', f'sine=f=880:r=48000:d={sec}', '-i', M / 'ko 10초.srt', '-i', M / 'en 10초.srt', '-map', 0, '-map', 1, '-map', 2, '-map', 3, '-map', 4, '-vf', V, '-c:v', 'libx264', '-pix_fmt', 'yuv420p', '-g', '10', '-c:a', 'flac', '-c:s', 'srt',
           '-metadata:s:a:0', 'language=kor', '-metadata:s:a:0', 'title=더빙 & 해설', '-metadata:s:a:1', 'language=eng', '-metadata:s:s:0', 'language=kor', '-metadata:s:s:1', 'language=eng', '-disposition:a:0', 'default', '-disposition:a:1', 0, f)
    ff('-i', two, '-map', '0:v', '-map', '0:a:0', '-map', '0:s:0', '-c', 'copy', plain)
    SET.write_text('연속 재생=켬\n', 'utf-8'); same = lambda a, b: abs(a - b).max() < 12; look = lambda f: bool(wait(lambda: title(w.h) == f.name and w.second() is not None, 5)) and not time.sleep(.5)
    def pick(parent, item=None):
        """메뉴 `parent` 의 아래 메뉴를 열어 `item` 이 든 항목을 고른다. (글, 고른 표시)를 돌려준다."""
        top = w.menu(parent); m = wait(lambda: (lambda t: t if len(t) > 1 else None)(tops(w.p.pid, '#32768')), 2) or []; o = []
        for h in m:
            hm = W.HMENU(u.SendMessageW(h, 0x1E1, 0, 0)); v = []
            for i in range(u.GetMenuItemCount(hm)): b = ctypes.create_unicode_buffer(300); u.GetMenuStringW(hm, i, b, 300, 0x400); v.append((b.value, bool(u.GetMenuState(hm, i, 0x400) & 8)))
            if [x for x, _ in v] == top: root = h
            else: o = v
        n = next((i for i, x in enumerate(x for x, _ in o if x) if item and item in x), None)
        if m: [(u.PostMessageW(root, 0x100, v, 0), time.sleep(.08)) for v in ([0x1B, 0x1B] if n is None else [0x28] * n + [0x0D])]; time.sleep(.4)
        return o
    left = lambda t, L: 74 * w.d + t / L * (w.area()[2] - (168 + 34 + 42) * w.d)
    w = Win(one); look(one); s = pick('음성'); check('음성 메뉴', s == [('다음 음성\tA', False), ('', False), ('1. 한국어 — 더빙 && 해설', True), ('2. 영어', False)], s); s = pick('음성', '2. 영어'); w.shot('음성 안내'); s = pick('음성'); check('메뉴로 고름', [c for _, c in s] == [False, False, False, True], s)
    w.key(0x41); time.sleep(.3); s = pick('음성'); check('A 로 다음 음성', s[2][1] and not s[3][1], s); w.key(0x41); w.menu('다음 자막'); w.click(57 * w.d); look(two); s = pick('음성'); t = w.menu('없는 항목'); check('다음 편에서도 고른 음성과 자막', s[3][1] and '다음 자막(지금 2/2)' in t, s, t)
    w.drop(two); time.sleep(.3); look(two); s = pick('음성'); t = w.menu('없는 항목'); check('따로 열면 처음 것부터', s[2][1] and '다음 자막(지금 1/2)' in t, s, t); w.drop(plain); look(plain); t = w.menu('없는 항목'); check('하나뿐이면 음성 메뉴가 없음', not any('음성' in x for x in t), t)
    w.drop(one); look(one); w.key(0x20); w.click(left(9.7, 40)); time.sleep(.6); a = w.words(); w.key(0xBC); time.sleep(.4); b = w.words(); t = w.menu('없는 항목'); check(', 로 자막이 0.5초 빨라짐', a.max() < 60 and b.max() > 200 and '자막 싱크(지금 -0.5초)' in t, t); w.shot('자막 싱크')
    w.key(0xBF); time.sleep(.4); check('/ 로 원래대로', same(a, w.words())); w.click(left(10.3, 40)); time.sleep(.6); b = w.words(); s = pick('자막 싱크', '늦게'); time.sleep(.3); check('메뉴로 0.5초 늦게', b.max() > 200 and w.words().max() < 60 and [x for x, _ in s] == ['0.5초 빠르게\t,', '0.5초 늦게\t.', '원래대로\t/'], s)
    pics = DATA / '사진/심플재생기'; [x.unlink() for x in pics.glob('*.png')]; w.key(0xBF); time.sleep(.3); w.key(0x53); a = wait(lambda: sorted(pics.glob('*.png'))); time.sleep(.5); w.shot('장면 저장'); w.click(w.snd(-21)); time.sleep(.3); w.click(left(11.3, 40)); time.sleep(.6); w.menu('장면 저장'); b = wait(lambda: len(x := sorted(pics.glob('*.png'))) == 2 and x); time.sleep(.5)
    if a and b:
        i, j = (np.asarray(Image.open(x).convert('RGB')).astype(int) for x in (a[0], next(x for x in b if x not in a))); r = a[0].read_bytes(); n, kinds = 8, []
        while n < len(r): kinds.append(r[n + 4:n + 8].decode()); n += 12 + int.from_bytes(r[n:n + 4], 'big')
        check('본래 크기로 저장, 켠 자막만 들어감', i.shape == j.shape == (360, 640, 3) and i[270:].max() > 200 and j[270:].max() < 60, i.shape, a[0].name); check('그림에 숨은 글이 없음', not {'tEXt', 'zTXt', 'iTXt', 'eXIf'} & set(kinds), sorted(set(kinds)))
    else: check('장면 저장', False, a, b)
    w.drop(M / '깨진 영상.mp4'); time.sleep(.8); w.key(0x53); time.sleep(.4); check('열지 못한 영상은 저장하지 않음', len(list(pics.glob('*.png'))) == 2 and not any('장면' in x for x in w.menu('없는 항목'))); check('닫힘', w.close() == 0)
    p = OUT / 'out.wav'; w = Win(one, SIMPLEPLAYER_OPTS=f'ao=pcm;ao-pcm-file={p.as_posix()}'); wait(lambda: title(w.h) == one.name, 3); time.sleep(.4); w.key(0x41); ok = wait(lambda: title(w.h) == two.name, 45); time.sleep(3); w.close(); r = p.read_bytes(); bits = int.from_bytes(r[34:36], 'little'); ch = int.from_bytes(r[22:24], 'little'); a = np.nan_to_num(np.frombuffer(r[68:68 + (len(r) - 68) // 8 * 8], {16: '<i2', 32: '<f4'}[bits]).astype(float)[::ch]); n = len(a); a = a[-96000:]      # 앞 편은 40초이므로 끝의 2초는 다음 편이다
    q = np.abs(np.fft.rfft(a)); f = np.argmax(q[1:]) + 1; check('다음 편에서 나는 소리도 고른 음성', ok and n > 42 * 48000 and abs(f * 48000 / len(a) - 880) < 5, round(f * 48000 / len(a)), 'Hz', round(n / 48000, 1), '초')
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
for p in PARTS: print('—', p, flush=True); globals()[p]()
print(f'\n통과 {n_ok} · 실패 {bad}'); sys.exit(bool(bad))
