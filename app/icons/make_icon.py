"""아이콘을 그린다 — 쪽빛 인장에 「윈」. 다품집 아이콘과 한 벌이다.
    python -X utf8 app/icons/make_icon.py [미리보기 폴더]
"""
import pathlib, sys
from PIL import Image, ImageDraw
HERE = pathlib.Path(__file__).parent
BLUE, PAPER = (38, 84, 148), (250, 246, 236)
N = 1024
im = Image.new('RGBA', (N, N)); d = ImageDraw.Draw(im)
d.rounded_rectangle([40, 40, 984, 984], 170, fill=BLUE)
d.rounded_rectangle([104, 104, 920, 920], 110, outline=PAPER, width=34)
X, Y, S, K = 250, 226, 540, .105
def bar(a, b, c, e): d.rectangle([X + a * S, Y + b * S, X + c * S, Y + e * S], fill=PAPER)
d.ellipse([X + .10 * S, Y - .04 * S, X + .58 * S, Y + .42 * S], outline=PAPER, width=int(K * S))         # ㅇ
bar(-.04, .49, .74, .49 + K); bar(.29, .59, .29 + K, .72)                                              # ㅜ
bar(.86, -.03, .86 + K, .76)                                                                           # ㅣ
bar(.1, .78, .1 + K, 1.04); bar(.1, 1.04 - K, .97, 1.04)                                               # ㄴ
sizes = [16, 20, 24, 32, 40, 48, 64, 128, 256]
small = [im.resize((s, s), Image.LANCZOS) for s in sizes]
small[-1].save(HERE / 'icon.ico', sizes=[(s, s) for s in sizes], append_images=small[:-1])
if len(sys.argv) > 1:
    sheet = Image.new('RGB', (520, 276), (32, 32, 32)); x = 10
    for s in (256, 128, 48, 32, 16): i = small[sizes.index(s)]; sheet.paste(i, (x, 10), i); x += s + 8
    sheet.save(pathlib.Path(sys.argv[1]) / 'icon.png')
