"""엔진을 바꿀 때 돌린다. 형식마다 짧은 영상을 만들어 두 엔진으로 틀고, 1초 장면(자막 포함)과 소리를 비교한다.
    python -X utf8 tests/engine_check.py <빈 폴더> <지금 libmpv-2.dll> <새 libmpv-2.dll>
보이지 않는 데스크톱에서 돌린다. ffmpeg·numpy·Pillow 가 있어야 한다. 영상은 한 번만 만든다."""
import concurrent.futures as cf, ctypes as C, json, pathlib, subprocess, sys, time
O = pathlib.Path(sys.argv[1]).resolve(); M = O / 'media'; M.mkdir(parents=True, exist_ok=True)
V = {'h264.mp4': 'libx264 -pix_fmt yuv420p -c:a aac', 'h264-10bit.mkv': 'libx264 -pix_fmt yuv420p10le -c:a flac', 'h264-444.mkv': 'libx264 -pix_fmt yuv444p -c:a libopus', 'h264.ts': 'libx264 -pix_fmt yuv420p -c:a ac3', 'h264.m2ts': 'libx264 -pix_fmt yuv420p -c:a eac3',
     'h264.flv': 'libx264 -pix_fmt yuv420p -c:a libmp3lame', 'h264.mov': 'libx264 -pix_fmt yuv420p -c:a alac', 'hevc.mp4': 'libx265 -pix_fmt yuv420p -c:a aac', 'hevc-10bit.mkv': 'libx265 -pix_fmt yuv420p10le -c:a truehd -strict -2', 'av1.mkv': 'libsvtav1 -pix_fmt yuv420p10le -c:a libopus', 'av1.webm': 'libaom-av1 -cpu-used 8 -pix_fmt yuv420p -c:a libopus',
     'vp9.webm': 'libvpx-vp9 -c:a libopus', 'vp8.webm': 'libvpx -c:a libvorbis', 'vvc.mp4': 'libvvenc -pix_fmt yuv420p10le -c:a aac', 'xvid.avi': 'libxvid -c:a libmp3lame', 'divx.avi': 'mpeg4 -vtag DX50 -c:a ac3', 'divx3.avi': 'msmpeg4 -vtag DIV3 -c:a libmp3lame', 'msmpeg4v2.avi': 'msmpeg4v2 -c:a adpcm_ms',
     'wmv1.wmv': 'wmv1 -c:a wmav1', 'wmv2.wmv': 'wmv2 -c:a wmav2', 'wmv.asf': 'wmv2 -c:a wmav2', 'mpeg1.mpg': 'mpeg1video -c:a mp2', 'mpeg2.vob': 'mpeg2video -c:a ac3', 'mpeg2.ts': 'mpeg2video -c:a mp2', 'mpeg2-dts.mkv': 'mpeg2video -c:a dca -strict -2', 'flv1.flv': 'flv -ar 44100 -c:a libmp3lame', 'h263.3gp': 'h263 -s 352x288 -ac 1 -ar 8000 -c:a libopencore_amrnb', 'theora.ogv': 'libtheora -c:a libvorbis',
     'rv20.rm': 'rv20 -s 352x288 -c:a ac3', 'prores.mov': 'prores_ks -c:a pcm_s16le', 'dnxhr.mov': 'dnxhd -profile:v dnxhr_lb -pix_fmt yuv422p -c:a pcm_s16le', 'dv.avi': 'dvvideo -s 720x576 -pix_fmt yuv420p -ar 48000 -c:a pcm_s16le', 'mjpeg.avi': 'mjpeg -c:a adpcm_ima_wav', 'huffyuv.avi': 'huffyuv -c:a pcm_s16le', 'ffv1.mkv': 'ffv1 -c:a flac', 'utvideo.avi': 'utvideo -c:a pcm_s16le',
     'cinepak.avi': 'cinepak -c:a pcm_s16le', 'msvideo1.avi': 'msvideo1 -pix_fmt rgb555le -c:a pcm_s16le', 'svq1.mov': 'svq1 -pix_fmt yuv410p -c:a pcm_s16le', 'speex.mkv': 'libx264 -pix_fmt yuv420p -ar 16000 -ac 1 -c:a libspeex', 'mlp.mkv': 'libx264 -pix_fmt yuv420p -c:a mlp -strict -2'}
T = '자막 확인 가나다'; PARTS = 6
stamp = lambda s: f'00:00:0{s}'
SUBS = {'smi-cp949.smi': ('cp949', f'<SAMI><HEAD><STYLE TYPE="text/css"><!-- .KRCC {{Name:Korean; lang:ko-KR; SAMIType:CC;}} --></STYLE></HEAD><BODY><SYNC Start=200><P Class=KRCC>{T}<SYNC Start=2900><P Class=KRCC>&nbsp;</BODY></SAMI>'), 'smi-utf8.smi': ('utf-8-sig', None),
        'srt-cp949.srt': ('cp949', f'1\n{stamp(0)},200 --> {stamp(2)},900\n{T}\n' * 3), 'srt-utf8.srt': ('utf8', None), 'vtt.vtt': ('utf8', f'WEBVTT\n\n{stamp(0)}.200 --> {stamp(2)}.900\n{T}\n'),
        'ass.ass': ('utf8', f'[Script Info]\nPlayResX: 640\nPlayResY: 360\n[V4+ Styles]\nFormat: Name, Fontname, Fontsize, PrimaryColour, Alignment\nStyle: Default,Malgun Gothic,36,&H0000FFFF,8\n[Events]\nFormat: Layer, Start, End, Style, Text\nDialogue: 0,0:00:00.20,0:00:02.90,Default,{{\\pos(320,60)\\frz10}}{T}\n'), 'ssa.ssa': ('utf8', None)}
def ff(*a): return subprocess.run(['ffmpeg', '-v', 'error', '-y', *a], capture_output=True, text=True, encoding='utf8')
def make(kv):
    f = M / kv[0]
    if f.exists(): return
    c = kv[1].split(); r = ff('-f', 'lavfi', '-i', 'testsrc2=640x360:r=25:d=3', '-f', 'lavfi', '-i', 'sine=440:r=48000:d=3', '-ac', '2', '-c:v', *c, *(['-b:v', '2M'] if c[0] not in ('ffv1', 'huffyuv', 'utvideo', 'cinepak', 'msvideo1', 'dvvideo', 'dnxhd', 'prores_ks') else []), '-g', '25', '-threads', '2', str(f))
    if r.returncode: f.unlink(missing_ok=True); print('만들지 못한 영상', kv[0], r.stderr.strip()[-160:])
def media():
    with cf.ThreadPoolExecutor(5) as e: list(e.map(make, V.items()))
    last = ''
    for n, (enc, s) in SUBS.items():
        last = s or last; p = M / n; v = p.with_suffix('.mp4')
        p.write_bytes((last.replace('[V4+ Styles]', '[V4 Styles]').replace(',8\n', ',6\n') if n.endswith('.ssa') else last).encode(enc))
        if not v.exists(): v.write_bytes((M / 'h264.mp4').read_bytes())
    for n, src, c in [('안의 ass.mkv', 'ass.ass', 'ass'), ('안의 mov_text.mp4', 'srt-utf8.srt', 'mov_text')]:
        if not (M / n).exists(): ff('-i', str(M / 'h264.mp4'), '-i', str(M / src), '-c', 'copy', '-c:s', c, '-disposition:s:0', 'default', str(M / n))

class Ev(C.Structure): _fields_ = [('id', C.c_int), ('err', C.c_int), ('u', C.c_uint64), ('data', C.POINTER(C.c_int))]
def play(dll, out, hw, part):
    out.mkdir(exist_ok=True); m = C.CDLL(dll); m.mpv_create.restype = m.mpv_get_property_string.restype = C.c_void_p; m.mpv_wait_event.restype = C.POINTER(Ev); m.mpv_wait_event.argtypes = [C.c_void_p, C.c_double]; res = {}
    for f in ('mpv_set_option_string', 'mpv_get_property_string', 'mpv_command', 'mpv_initialize', 'mpv_terminate_destroy', 'mpv_free'): getattr(m, f).argtypes = [C.c_void_p] + [C.c_char_p] * {'mpv_set_option_string': 2, 'mpv_get_property_string': 1}.get(f, 0) + ([C.POINTER(C.c_char_p)] if f == 'mpv_command' else [])
    for f in sorted(p for p in M.iterdir() if p.suffix not in ('.smi', '.srt', '.vtt', '.ass', '.ssa'))[part::PARTS]:
        h = m.mpv_create()
        for k, v in dict(config='no', osc='no', ytdl='no', **{'load-scripts': 'no', 'osd-level': '0', 'keep-open': 'yes', 'gpu-context': 'd3d11', 'sub-auto': 'exact', 'sub-font': 'Malgun Gothic', 'keep-open-pause': 'no'}, hwdec=hw, vo='gpu', ao='null', pause='yes').items(): m.mpv_set_option_string(h, k.encode(), v.encode())
        assert m.mpv_initialize(h) >= 0
        run = lambda *a: m.mpv_command(h, (C.c_char_p * (len(a) + 1))(*[x.encode() for x in a], None))
        def get(k):
            p = m.mpv_get_property_string(h, k.encode()); s = C.string_at(p).decode('utf8', 'replace') if p else ''; m.mpv_free(p); return s
        def until(i, sec=8):
            t = time.perf_counter()
            while time.perf_counter() - t < sec:
                e = m.mpv_wait_event(h, .1)[0]
                if e.id == i: return True
                if e.id == 7: return False
        t = time.perf_counter(); run('loadfile', str(f)); r = {'열림': bool(until(21))}; r['첫 화면'] = round(time.perf_counter() - t, 3)
        if r['열림']:
            r['영상'], r['소리'] = get('video-format'), get('audio-codec-name') if get('audio-params/samplerate') else ''; run('seek', '1', 'absolute+exact'); until(21); r['자막'] = get('sub-text').strip(); r['하드웨어'] = get('hwdec-current')
            run('screenshot-to-file', str(out / (f.name + '.png')), 'subtitles'); run('set', 'pause', 'no'); time.sleep(.5); r['흐름'] = float(get('time-pos') or 0) > 1.2; r['놓친 장면'] = get('decoder-frame-drop-count')
        r['걸린 시간'] = round(time.perf_counter() - t, 1); res[f.name] = r; m.mpv_terminate_destroy(h)
    (out / f'r{part}.json').write_text(json.dumps(res, ensure_ascii=False), 'utf8')

if sys.argv[2] == '--play': play(sys.argv[3], pathlib.Path(sys.argv[4]), sys.argv[5], int(sys.argv[6])); sys.exit()
import numpy as np
from PIL import Image
media(); bad = 0
def one(j): i, hw, part = j; return subprocess.run([sys.executable, '-X', 'utf8', __file__, str(O), '--play', str(pathlib.Path(sys.argv[2 + i]).resolve()), str(O / f'{"지금 새".split()[i]}-{hw}'), hw, str(part)]).returncode
with cf.ThreadPoolExecutor(8) as e: print('끝난 코드', list(e.map(one, [(i, hw, p) for p in range(PARTS) for hw in ('auto-safe', 'no') for i in (0, 1)])))
for hw in ('auto-safe', 'no'):
    A, B = O / f'지금-{hw}', O / f'새-{hw}'; a, b = ({k: v for p in range(PARTS) for k, v in json.loads((d / f'r{p}.json').read_text('utf8')).items()} for d in (A, B)); print('=====', hw)
    for n in a:
        x, y = a[n], b[n]; same = [k for k in ('열림', '영상', '소리', '자막', '하드웨어', '흐름') if x.get(k) != y.get(k)]; diff = None
        if (A / (n + '.png')).exists() and (B / (n + '.png')).exists():
            p, q = (np.asarray(Image.open(d / (n + '.png')).convert('RGB')).astype(int) for d in (A, B)); diff = round(float(abs(p - q).mean()), 2) if p.shape == q.shape else '크기 다름'
        ok = not same and (diff is None or diff != '크기 다름' and diff < 1.5) and x['열림']; bad += not ok
        print('같음' if ok else '다름', n, y.get('영상'), y.get('소리'), y.get('하드웨어'), y.get('자막', ''), '장면 차이', diff, '' if ok else {k: (x.get(k), y.get(k)) for k in same})
print('다른 것', bad); sys.exit(bool(bad))
