"""큰 와드 도안을 미니언 크기로 줄이기(API 없음) — 2×2 칸마다 가장 흔한 색(투명이 2칸 이상이면 투명 · 검정 외곽선은 1칸만 있어도 살림)
인자: 도안 이름. 결과 = out\\ward_<이름>_<팀>_half.png · out\\preview_<이름>_half.png(8배 · 미니언 · 원본 · 축소판)"""
import sys, collections
from pathlib import Path
from PIL import Image

ROOT = Path(__file__).resolve().parent; OUT = ROOT / 'out'
REFD = Path(r'F:\claude\tfm2mods\tfm2_inhibitor\art_minion\refs')
N = sys.argv[1] if len(sys.argv) > 1 else 'W'

def half(im):
    w, h = im.size; p = im.load(); W2, H2 = (w + 1) // 2, (h + 1) // 2
    o = Image.new('RGBA', (W2, H2), (0, 0, 0, 0)); q = o.load()
    for y in range(H2):
        for x in range(W2):
            cs = [p[x * 2 + dx, y * 2 + dy] for dy in (0, 1) for dx in (0, 1) if x * 2 + dx < w and y * 2 + dy < h]
            solid = [c for c in cs if c[3]]
            if len(solid) < 2: continue
            cnt = collections.Counter(solid)
            blk = [c for c in solid if max(c[:3]) < 40]
            # 외곽선: 블록이 가장자리(투명과 맞닿음)면 검정 우선
            q[x, y] = blk[0] if blk and len(solid) < 4 else cnt.most_common(1)[0][0]
    return o.crop(o.getbbox())

for team in ('blue', 'red'):
    s = Image.open(OUT / f'ward_{N}_{team}.png').convert('RGBA'); d = half(s)
    d.save(OUT / f'ward_{N}_{team}_half.png'); print(team, s.size, '->', d.size)

Z, pad = 8, 6; rows = []
for team in ('blue', 'red'):
    items = [Image.open(REFD / f'melee_{team}_idle_native.png').convert('RGBA'), Image.open(OUT / f'ward_{N}_{team}_half.png'), Image.open(OUT / f'ward_{N}_{team}.png')]
    hm = max(i.size[1] for i in items); ws = sum(i.size[0] for i in items) + pad * (len(items) + 1)
    c = Image.new('RGBA', (ws, hm + 2 * pad), (70, 110, 60, 255)); x = pad
    for it in items: c.alpha_composite(it, (x, pad + hm - it.size[1])); x += it.size[0] + pad
    rows.append(c)
pw = max(r.size[0] for r in rows); ph = sum(r.size[1] for r in rows)
pv = Image.new('RGBA', (pw, ph), (70, 110, 60, 255)); y = 0
for r in rows: pv.alpha_composite(r, (0, y)); y += r.size[1]
pv.resize((pw * Z, ph * Z), Image.NEAREST).save(OUT / f'preview_{N}_half.png')
