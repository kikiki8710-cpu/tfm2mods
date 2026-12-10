"""와드 시안 후처리(API 호출 없음): raw\\ward_cand_v1.png(3열×2행 · 마젠타 배경) → 칸별 잘라 원래 픽셀 격자로 축소 → out\\
결과: out\\ward_<A|B|C>_<blue|red>.png(네이티브 RGBA) · out\\preview.png(잔디 위 8배 · 게임 미니언과 크기 비교) · out\\manifest.json
실행: & F:\\claude\\tfm2mods\\tfm2_inhibitor\\art\\py310\\python.exe -X utf8 process_ward_art.py"""
import json, collections, sys
from pathlib import Path
from PIL import Image

ROOT = Path(__file__).resolve().parent
# 인자: [원본 이름] [도안 이름들(열 순서)] — 기본 = 1차 시안 ward_cand_v1 · ABC
SRC = ROOT / 'raw' / (sys.argv[1] if len(sys.argv) > 1 else 'ward_cand_v1.png')
NAMES = sys.argv[2] if len(sys.argv) > 2 else 'ABC'
NC = len(NAMES)
REFD = Path(r'F:\claude\tfm2mods\tfm2_inhibitor\art_minion\refs')
OUT = ROOT / 'out'; OUT.mkdir(exist_ok=True)

def is_bg(p): r, g, b = p[:3]; return (r > 180 and b > 180 and g < 90) or (r > 150 and b > 110 and g < 80 and abs(r - b) < 90)  # 마젠타(압축 번짐 · 가장자리 분홍 포함 — 빨강 팀색은 파랑 성분이 낮아 안 걸림)

im = Image.open(SRC).convert('RGB'); W, H = im.size; px = im.load()
mask = [[not is_bg(px[x, y]) for x in range(W)] for y in range(H)]

def bbox(x0, y0, x1, y1):
    xs = [x for x in range(x0, x1) for y in range(y0, y1, 2) if mask[y][x]]
    ys = [y for y in range(y0, y1) for x in range(x0, x1, 2) if mask[y][x]]
    return min(xs), min(ys), max(xs) + 1, max(ys) + 1

def block_size(x0, y0, x1, y1):
    # 가로 색 구간 길이의 최빈값 근처 = 네이티브 픽셀 한 칸 크기
    runs = collections.Counter()
    for y in range(y0, y1, 3):
        n = 1
        for x in range(x0 + 1, x1):
            a, b = px[x, y], px[x - 1, y]
            if sum(abs(a[i] - b[i]) for i in range(3)) < 60: n += 1
            else:
                if 6 <= n <= 40: runs[n] += 1
                n = 1
    best = max(range(8, 30), key=lambda s: sum(c for r, c in runs.items() if abs(r / s - round(r / s)) < 0.12 and round(r / s) >= 1))
    return best

def merge_palette(sp, limit=40):
    # 압축 번짐 색을 가까운 흔한 색으로 합친다(검정·투명은 그대로)
    q = sp.load(); w, h = sp.size
    cnt = collections.Counter(q[i, j][:3] for j in range(h) for i in range(w) if q[i, j][3])
    keep = []
    for c, _ in cnt.most_common():
        if not any(sum((c[k] - d[k]) ** 2 for k in range(3)) < limit * limit for d in keep): keep.append(c)
    for j in range(h):
        for i in range(w):
            if q[i, j][3]:
                c = q[i, j][:3]; d = min(keep, key=lambda d: sum((c[k] - d[k]) ** 2 for k in range(3))); q[i, j] = d + (255,)

# 한 장 = 격자 하나 → 칸 크기는 모든 도안 공통(A 기준 — 가장 단순한 도안이라 추정이 안정)
ONEROW = len(sys.argv) > 3 and sys.argv[3] == 'onerow'  # 한 줄에 왼쪽 파랑 · 오른쪽 빨강(도안 1개)
if ONEROW:
    boxes = {(row, 0): bbox(row * W // 2, 0, (row + 1) * W // 2, H) for row in range(2)}
else:
    boxes = {(row, col): bbox(col * W // NC, row * H // 2, (col + 1) * W // NC, (row + 1) * H // 2) for row in range(2) for col in range(NC)}
bx = boxes[(0, 0)]
_b = float(sys.argv[4]) if len(sys.argv) > 4 else block_size(*bx)  # 4번째 인자 = 칸 크기 직접 지정(추정이 틀릴 때)
S = (bx[2] - bx[0]) / round((bx[2] - bx[0]) / _b)
cells = []
for row, team in enumerate(('blue', 'red')):
    for col, name in enumerate(NAMES):
        x0, y0, x1, y1 = boxes[(row, col)]
        s = S
        nw, nh = round((x1 - x0) / s), round((y1 - y0) / s)
        sx, sy = (x1 - x0) / nw, (y1 - y0) / nh
        sp = Image.new('RGBA', (nw, nh), (0, 0, 0, 0)); sq = sp.load()
        for j in range(nh):
            for i in range(nw):
                # 칸 가운데 3×3 표본 중 가장 흔한 색
                cs = collections.Counter()
                for dy in (-2, 0, 2):
                    for dx in (-2, 0, 2):
                        p = px[int(x0 + (i + 0.5) * sx) + dx, int(y0 + (j + 0.5) * sy) + dy]
                        if not is_bg(p): cs[tuple(v // 8 * 8 for v in p)] += 1
                if cs and sum(cs.values()) >= 5:
                    c = cs.most_common(1)[0][0]
                    if max(c) < 60: c = (0, 0, 0)  # 외곽선 검정 고정
                    sq[i, j] = c + (255,)
        merge_palette(sp)
        sp.save(OUT / f'ward_{name}_{team}.png')
        qq = sp.load(); ncol = len({qq[i, j] for j in range(nh) for i in range(nw) if qq[i, j][3]})
        cells.append({'file': f'ward_{name}_{team}.png', 'design': name, 'team': team, 'native': [nw, nh], 'block_px': round(s, 2), 'colors': ncol})

# 미리보기: 잔디(70,110,60) 위 8배 — 게임 근접 미니언(파랑/빨강) 옆에 A·B·C
Z = 8; pad = 6
row_imgs = []
for team in ('blue', 'red'):
    items = [Image.open(REFD / f'melee_{team}_idle_native.png').convert('RGBA')] + [Image.open(OUT / f'ward_{d}_{team}.png') for d in NAMES]
    hmax = max(i.size[1] for i in items)
    wsum = sum(i.size[0] for i in items) + pad * (len(items) + 1)
    canvas = Image.new('RGBA', (wsum, hmax + 2 * pad), (70, 110, 60, 255)); x = pad
    for it in items:
        canvas.alpha_composite(it, (x, pad + hmax - it.size[1])); x += it.size[0] + pad  # 바닥 맞춤
    row_imgs.append(canvas)
pw = max(r.size[0] for r in row_imgs); ph = sum(r.size[1] for r in row_imgs)
pv = Image.new('RGBA', (pw, ph), (70, 110, 60, 255)); y = 0
for r in row_imgs: pv.alpha_composite(r, (0, y)); y += r.size[1]
pv.resize((pw * Z, ph * Z), Image.NEAREST).save(OUT / f'preview_{SRC.stem}.png')
(OUT / f'manifest_{SRC.stem}.json').write_text(json.dumps({'source': SRC.name, 'sprites': cells, 'preview': 'preview.png = 잔디 위 8배 · 왼쪽부터 게임 근접 미니언 · A · B · C · 바닥 맞춤'}, ensure_ascii=False, indent=2), encoding='utf-8')
for c in cells: print(c)
