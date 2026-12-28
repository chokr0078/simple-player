"""영어 화면 검사 — 창·메뉴·알림에 한글이 남았는지 보고 그림을 남긴다. 끝에서 메뉴로 언어를 골라 본다. 재생바의 글은 그림으로 확인한다.
    python -X utf8 tests/english_check.py <빈 폴더> [영상 파일]
창 메시지만 보내므로 쓰던 마우스와 키보드를 건드리지 않는다. 다른 창 검사와 함께 돌리지 않는다.
"""
import ctypes, os, pathlib, subprocess, sys, time, winreg
from ctypes import wintypes as W
from PIL import Image
R = pathlib.Path(__file__).resolve().parent.parent; EXE = R / 'dist/심플재생기/SimplePlayer.exe'
OUT = pathlib.Path(sys.argv[1]).resolve(); DATA = OUT / 'data'; DATA.mkdir(parents=True); REG = r'Software\SimplePlayerEnglishTest'
u, g = ctypes.WinDLL('user32'), ctypes.WinDLL('gdi32'); u.SetProcessDpiAwarenessContext(ctypes.c_void_p(-4)); Z, L, V = ctypes.c_size_t, ctypes.c_ssize_t, ctypes.c_void_p
for f, r, a in [(u.FindWindowExW, W.HWND, [W.HWND, W.HWND, W.LPCWSTR, W.LPCWSTR]), (u.SendMessageW, L, [W.HWND, W.UINT, Z, V]), (u.PostMessageW, W.BOOL, [W.HWND, W.UINT, Z, L]), (u.GetWindowRect, W.BOOL, [W.HWND, V]), (u.GetClientRect, W.BOOL, [W.HWND, V]), (u.PrintWindow, W.BOOL, [W.HWND, W.HDC, W.UINT]),
                (u.GetDC, W.HDC, [W.HWND]), (u.ReleaseDC, W.INT, [W.HWND, W.HDC]), (u.GetMenuItemCount, W.INT, [W.HMENU]), (u.GetMenuStringW, W.INT, [W.HMENU, W.UINT, W.LPWSTR, W.INT, W.UINT]), (g.CreateCompatibleDC, W.HDC, [W.HDC]), (g.CreateCompatibleBitmap, W.HBITMAP, [W.HDC, W.INT, W.INT]),
                (g.SelectObject, W.HGDIOBJ, [W.HDC, W.HGDIOBJ]), (g.GetDIBits, W.INT, [W.HDC, W.HBITMAP, W.UINT, W.UINT, V, V, W.UINT])]: f.restype, f.argtypes = r, a
good = bad = 0
def check(n, ok, *more):
    global good, bad; good += bool(ok); bad += not ok; print('통과' if ok else '실패', n, *more, flush=True)
def hangul(s): return any('가' <= c <= '힣' for c in s)
def until(f, sec=6):
    end = time.time() + sec
    while time.time() < end:
        if v := f(): return v
        time.sleep(.04)
def text(h): b = ctypes.create_unicode_buffer(2000); u.SendMessageW(h, 13, 2000, b); return b.value
def shot(h, n):
    r = W.RECT(); u.GetWindowRect(h, ctypes.byref(r)); w, t = r.right - r.left, r.bottom - r.top; dc = u.GetDC(None); m = g.CreateCompatibleDC(dc); b = g.CreateCompatibleBitmap(dc, w, t); g.SelectObject(m, b); u.PrintWindow(h, m, 2)
    head = (ctypes.c_int32 * 10)(40, w, -t, 1 | 32 << 16); o = ctypes.create_string_buffer(w * t * 4); g.GetDIBits(m, b, 0, t, o, head, 0); Image.frombuffer('RGB', (w, t), o, 'raw', 'BGRX', 0, 1).save(OUT / f'{n}.png')
class Win:
    def __init__(self, *a, **env):
        si = subprocess.STARTUPINFO(); si.dwFlags = 1; si.wShowWindow = 4
        self.p = subprocess.Popen([str(EXE), *map(str, a)], env=dict(os.environ, **{'APPKIT_LANG': 'en', 'SIMPLEPLAYER_DATA': str(DATA), 'SIMPLEPLAYER_REG': REG, **env}), startupinfo=si); self.h = until(lambda: self.wins('SimplePlayer'))[0]; time.sleep(.8)
    def wins(self, cls):
        o, h = [], None
        while h := u.FindWindowExW(None, h, cls, None):
            p = W.DWORD(); u.GetWindowThreadProcessId(W.HWND(h), ctypes.byref(p))
            if u.IsWindowVisible(W.HWND(h)) and p.value == self.p.pid: o.append(h)
        return o
    def key(self, v): u.PostMessageW(self.h, 0x100, v, 0); time.sleep(.35)
    def menu(self, n):
        for _ in range(8):
            u.PostMessageW(self.h, 0x205, 0, 100 << 16 | 100); m = until(lambda: self.wins('#32768'), 2)
            if not m: continue
            time.sleep(.4); hm = u.SendMessageW(m[0], 0x1E1, 0, None); s = []
            for i in range(u.GetMenuItemCount(hm)): b = ctypes.create_unicode_buffer(300); u.GetMenuStringW(hm, i, b, 300, 0x400); s.append(b.value.replace('\t', ' / '))
            shot(m[0], n); check(n, any(s) and not hangul(''.join(x for x in s if x != '한국어')), ' | '.join(s)); u.PostMessageW(m[0], 0x100, 0x1B, 0); u.PostMessageW(self.h, 0x1F, 0, 0); time.sleep(.4); return
        check(n, False, '메뉴가 뜨지 않음')
    def pick(self):
        """메뉴의 끝에서 둘째 줄이 언어다."""
        for _ in range(8):
            u.PostMessageW(self.h, 0x205, 0, 100 << 16 | 100); m = until(lambda: self.wins('#32768'), 2)
            if not m: continue
            time.sleep(.3); hm = u.SendMessageW(m[0], 0x1E1, 0, None); b = ctypes.create_unicode_buffer(300); u.GetMenuStringW(hm, u.GetMenuItemCount(hm) - 2, b, 300, 0x400)
            for v in (0x26, 0x26, 0x0D): u.PostMessageW(m[0], 0x100, v, 0); time.sleep(.15)
            time.sleep(.6); return b.value
    def close(self): u.PostMessageW(self.h, 0x10, 0, 0); return self.p.wait(6)

if len(sys.argv) > 2: film = pathlib.Path(sys.argv[2])
else: film = OUT / 'Sample video.mp4'; subprocess.run(['ffmpeg', '-loglevel', 'error', '-f', 'lavfi', '-i', 'testsrc2=s=640x360:r=25:d=20', '-c:v', 'libx264', '-pix_fmt', 'yuv420p', str(film)], check=True)
a = Win(SIMPLEPLAYER_SIZE='1200x746'); check('빈 창의 제목', text(a.h) == 'Simple Player', text(a.h)); shot(a.h, '1 빈 창'); a.menu('2 메뉴'); a.close()
a = Win(SIMPLEPLAYER_SIZE='300x200'); shot(a.h, '3 가장 작은 창'); a.close()
a = Win(film, SIMPLEPLAYER_SIZE='1200x746'); time.sleep(1); check('영상 제목', text(a.h) == film.name, text(a.h)); shot(a.h, '4 재생'); a.key(0x20); shot(a.h, '5 멈춤'); a.key(0x20); a.key(0x28); shot(a.h, '6 소리'); a.key(0x0D); a.menu('7 전체 화면 메뉴'); a.key(0x1B); a.close()
b = OUT / 'Broken.mp4'; b.write_bytes(os.urandom(200000)); a = Win(b, SIMPLEPLAYER_SIZE='800x500'); time.sleep(1); shot(a.h, '8 열 수 없음'); a.close()
# 시험용 키에만 등록해 탐색기와 윈도 설정에 나올 이름을 본다. 윈도의 진짜 등록은 건드리지 않는다.
def tree(p, wipe=False):
    o = []
    try: h = winreg.OpenKey(winreg.HKEY_CURRENT_USER, p, 0, winreg.KEY_ALL_ACCESS)
    except OSError: return o
    with h:
        subs, vals, _ = winreg.QueryInfoKey(h); o += [str(winreg.EnumValue(h, i)[1]) for i in range(vals)]
        for s in [winreg.EnumKey(h, i) for i in range(subs)]: o += tree(p + '\\' + s, wipe)
    if wipe: winreg.DeleteKey(winreg.HKEY_CURRENT_USER, p)
    return o
env = dict(os.environ, APPKIT_LANG='en', SIMPLEPLAYER_REG=REG); rc = subprocess.run([str(EXE), '--register'], env=env).returncode; v = tree(REG); names = [x for x in v if str(EXE) not in x and x and 'SimplePlayer' not in x]
check('등록한 이름', rc == 0 and 'Simple Player' in names and 'Video' in names and not hangul(''.join(names)), names)
a = Win(); a.menu('9 등록한 뒤의 메뉴'); a.close(); subprocess.run([str(EXE), '--unregister'], env=env)
# 언어 고르기 — 윈도 언어를 한국어로 두고 메뉴에서 영어를 고른다.
ko = dict(APPKIT_LANG='ko'); D = DATA / '설정.txt'; seen = lambda: D.read_text('utf-8') if D.exists() else ''; subprocess.run([str(EXE), '--register'], env=dict(env, **ko)); check('고르기 전에는 윈도 언어', '심플재생기' in tree(REG) and '언어=' not in seen(), seen())
a = Win(film, SIMPLEPLAYER_SIZE='1200x746', **ko); a.key(0x20); shot(a.h, '10 한국어'); n = a.pick(); check('한국어 메뉴의 언어 이름', n == 'English', n); shot(a.h, '11 영어를 고른 뒤'); check('고른 것을 적음', '언어=en' in seen() and '소리=' in seen(), seen()); v = tree(REG); check('등록한 이름도 영어로', 'Simple Player' in v and 'Video' in v and '심플재생기' not in v, v); a.close()
a = Win(SIMPLEPLAYER_SIZE='1200x746', **ko); check('다시 켜도 영어', text(a.h) == 'Simple Player', text(a.h)); a.key(0x28); time.sleep(1.4); check('다른 설정을 적어도 언어는 남음', '언어=en' in seen(), seen()); n = a.pick(); check('영어 메뉴의 언어 이름', n == '한국어', n); check('바로 한국어로', text(a.h) == '심플재생기' and '언어=ko' in seen() and '심플재생기' in tree(REG), text(a.h), seen()); shot(a.h, '12 한국어로 돌아옴'); a.close()
a = Win(); check('고른 것이 윈도 언어보다 먼저', text(a.h) == '심플재생기', text(a.h)); a.close(); subprocess.run([str(EXE), '--unregister'], env=env); check('해제하면 남는 이름이 없음', not [x for x in tree(REG) if x], tree(REG)); assert REG.endswith('EnglishTest'); tree(REG, True)
print(f'\n통과 {good} · 실패 {bad}'); sys.exit(bool(bad))
