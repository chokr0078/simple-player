"""아이콘 — 재생 세모와 두꺼운 재생바. 회색 테두리는 어두운 배경에서 보이게 하려는 것.   python -X utf8 res/make_icon.py [보기용 png 폴더]"""
import pathlib, sys
from PIL import Image, ImageDraw
HERE = pathlib.Path(__file__).parent
im = Image.new('RGBA', (1024, 1024)); d = ImageDraw.Draw(im)
d.rounded_rectangle([40, 40, 984, 984], 180, fill=(33, 33, 33), outline=(150, 156, 166), width=44)
d.polygon([(372, 200), (372, 630), (745, 415)], fill=(255, 255, 255))
d.rounded_rectangle([170, 730, 854, 846], 30, fill=(90, 90, 90))
d.rounded_rectangle([170, 730, 560, 846], 30, fill=(58, 128, 224))
d.rectangle([530, 702, 580, 874], fill=(255, 255, 255))
S = [16, 20, 24, 32, 40, 48, 64, 128, 256]; small = [im.resize((s, s), Image.LANCZOS) for s in S]
small[-1].save(HERE / 'app.ico', sizes=[(s, s) for s in S], append_images=small[:-1])
if len(sys.argv) > 1:
    o = Image.new('RGB', (560, 276), (240, 240, 240)); x = 10
    for s in (256, 128, 48, 32, 16): i = small[S.index(s)]; o.paste(i, (x, 10), i); x += s + 14
    o.save(pathlib.Path(sys.argv[1]) / 'icon.png')
