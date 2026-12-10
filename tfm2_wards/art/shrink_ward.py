"""와드 키를 미니언 정도로 줄이기(API 없음) — 위아래가 똑같은 줄(기둥 반복 구간)만 하나씩 지워 머리(눈 수정)·받침 모양은 그대로 둔다.
인자: 목표 키(원래 픽셀) · 도안 이름들. 결과 = out\\ward_<이름>_<팀>_m.png · out\\preview_minion_size.png(8배 · 미니언과 바닥 맞춤)
실행: & F:\\claude\\tfm2mods\\tfm2_inhibitor\\art\\py310\\python.exe -X utf8 shrink_ward.py 15 12"""
import sys
from pathlib import Path
from PIL import Image

ROOT = Path(__file__).resolve().parent; OUT = ROOT / 'out'
REFD = Path(r'F:\claude\tfm2mods\tfm2_inhibitor\art_minion\refs')
TARGET = int(sys.argv[1]) if len(sys.argv) > 1 else 15
NAMES = sys.argv[2] if len(sys.argv) > 2 else '12'

def rows(im): w, h = im.size; p = im.load(); return [tuple(p[x, y] for x in range(w)) for y in range(h)]
def shrink(im):
    r = rows(im); w = im.size[0]
    # 지울 후보 = 바로 아래 줄과 같은 줄. 가운데(기둥)부터 지운다 — 머리·발 쪽 줄은 마지막에
    while len(r) > TARGET:
        dup = [i for i in range(len(r) - 1) if r[i] == r[i + 1]]
        if not dup: break
        mid = len(r) / 2; i = min(dup, key=lambda i: abs(i - mid)); del r[i]
    out = Image.new('RGBA', (w, len(r))); q = out.load()
    for y, row in enumerate(r):
        for x, c in enumerate(row): q[x, y] = c
    return out

res = []
for team in ('blue', 'red'):
    for n in NAMES:
        src = Image.open(OUT / f'ward_{n}_{team}.png').convert('RGBA'); dst = shrink(src)
        dst.save(OUT / f'ward_{n}_{team}_m.png'); res.append((n, team, src.size, dst.size))
for x in res: print('%s %s %s -> %s' % x)

Z, pad = 8, 6
row_imgs = []
for team in ('blue', 'red'):
    items = [Image.open(REFD / f'melee_{team}_idle_native.png').convert('RGBA')] + [Image.open(OUT / f'ward_{n}_{team}_m.png') for n in NAMES]
    hmax = max(i.size[1] for i in items); wsum = sum(i.size[0] for i in items) + pad * (len(items) + 1)
    c = Image.new('RGBA', (wsum, hmax + 2 * pad), (70, 110, 60, 255)); x = pad
    for it in items: c.alpha_composite(it, (x, pad + hmax - it.size[1])); x += it.size[0] + pad
    row_imgs.append(c)
pw = max(r.size[0] for r in row_imgs); ph = sum(r.size[1] for r in row_imgs)
pv = Image.new('RGBA', (pw, ph), (70, 110, 60, 255)); y = 0
for r in row_imgs: pv.alpha_composite(r, (0, y)); y += r.size[1]
pv.resize((pw * Z, ph * Z), Image.NEAREST).save(OUT / 'preview_minion_size.png')
