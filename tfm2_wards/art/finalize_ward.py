"""최종 와드 그림 확정(12-10 유저: 날개 보석형 · 크기 = 23×23 원본) — 남은 마젠타 번짐 점 제거 → out\\ward_blue.png · ward_red.png · preview_final.png(8배 · 미니언 옆)"""
from pathlib import Path
from PIL import Image

ROOT = Path(__file__).resolve().parent; OUT = ROOT / 'out'
REFD = Path(r'F:\claude\tfm2mods\tfm2_inhibitor\art_minion\refs')
def pinkish(c): r, g, b, a = c; return a and r > 100 and b > 80 and g < 90 and b > g + 40  # 보라·분홍 번짐(파랑 팀색은 r 낮아 안 걸림)

for team in ('blue', 'red'):
    im = Image.open(OUT / f'ward_W_{team}.png').convert('RGBA'); p = im.load(); w, h = im.size; n = 0
    for y in range(h):
        for x in range(w):
            if pinkish(p[x, y]): p[x, y] = (0, 0, 0, 0); n += 1
    im = im.crop(im.getbbox()); im.save(OUT / f'ward_{team}.png')
    print(team, im.size, 'removed', n, 'colors', len({c for c in im.getdata() if c[3]}))

Z, pad = 8, 6
items = [Image.open(REFD / 'melee_blue_idle_native.png').convert('RGBA'), Image.open(OUT / 'ward_blue.png'),
         Image.open(OUT / 'ward_red.png'), Image.open(REFD / 'melee_red_idle_native.png').convert('RGBA')]
hm = max(i.size[1] for i in items); ws = sum(i.size[0] for i in items) + pad * (len(items) + 1)
c = Image.new('RGBA', (ws, hm + 2 * pad), (70, 110, 60, 255)); x = pad
for it in items: c.alpha_composite(it, (x, pad + hm - it.size[1])); x += it.size[0] + pad
c.resize((ws * Z, (hm + 2 * pad) * Z), Image.NEAREST).save(OUT / 'preview_final.png')
