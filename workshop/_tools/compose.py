# -*- coding: utf-8 -*-
"""창작마당 이미지 합성 — 실제 게임 스크린샷(1920x1080 원본)을 잘라 설명 띠·강조 상자를 넣는다.
python compose.py <spec.json> [--only preview|shots] [--root <출력 폴더>]
spec = {
  "item": "<폴더명>", "title": "...", "tagline": "...",
  "preview": {"src": "<png>", "crop": [x0,y0,x1,y1]},            # 정사각형에 가깝게 · 512x512 로 줄임
  "shots": [{"name": "01_xxx", "src": "<png>", "crop": [..] | null,
             "caption": "...", "boxes": [[x0,y0,x1,y1], ...]}]    # 좌표 = 원본 해상도(crop 전)
}
선택 키(없으면 기존 동작 그대로):
  preview.boxes = [[..]]            미리보기에도 강조 상자(원본 좌표)
  preview.overlay = [{src, crop, scale, at:[x,y], glow:[r,g,b,a]}]  미리보기 위에 그림(픽셀아트 NEAREST 확대 · 12-10 와드)
  shot.scale = 1.5                  crop 뒤 확대(작은 영역용) · shot.resample = "nearest"(픽셀아트 맵) | 기본 LANCZOS
  preview.card / shot.card = {...}  원본 이미지 대신 텍스트 카드(게임 화면이 없는 모드용 — render_card 참고)
                                    shot 의 caption 이 없거나 빈 문자열이면 설명 띠 없이 카드만.
  --root                            출력 루트 바꾸기(검증용 — 기본 = workshop 폴더)
출력 = F:\\claude\\tfm2mods\\workshop\\<item>\\preview.png · images\\<name>.png
"""
import json, os, sys
from PIL import Image, ImageDraw, ImageFilter, ImageFont

ROOT = os.path.join('F:' + os.sep, 'claude', 'tfm2mods', 'workshop')
FONT_DIR = os.path.join('C:' + os.sep, 'Windows', 'Fonts')
F_BOLD = os.path.join(FONT_DIR, 'segoeuib.ttf')
F_SEMI = os.path.join(FONT_DIR, 'seguisb.ttf')
F_MONO = os.path.join(FONT_DIR, 'consola.ttf')
ACCENT = (64, 214, 172)        # 게임 UI 청록 계열
BAR_BG = (17, 20, 28)
TEXT = (238, 241, 246)
SUB = (176, 186, 200)
PANEL = (28, 33, 45)           # 카드 안 타일·코드 상자
CODE_BG = (10, 12, 18)
MAX_W = 1600                   # 갤러리 이미지 최대 폭
CARD_SIZE = (1600, 900)        # 텍스트 카드 기본 크기(16:9)


def font(path, size):
    return ImageFont.truetype(path, size)


def fit_text(draw, text, path, max_w, start, min_size=14):
    s = start
    while s > min_size:
        f = font(path, s)
        if draw.textlength(text, font=f) <= max_w:
            return f
        s -= 1
    return font(path, min_size)


def wrap(draw, text, f, max_w):
    words, lines, cur = text.split(), [], ''
    for w in words:
        t = (cur + ' ' + w).strip()
        if draw.textlength(t, font=f) <= max_w or not cur:
            cur = t
        else:
            lines.append(cur); cur = w
    if cur:
        lines.append(cur)
    return lines


def draw_boxes(im, boxes):
    d0 = ImageDraw.Draw(im)
    for b in boxes:                                   # 강조 상자(원본 좌표)
        d0.rounded_rectangle((b[0] - 4, b[1] - 4, b[2] + 4, b[3] + 4), radius=10, outline=ACCENT, width=4)


def _tiles_layout(d, tiles, width, k, gap):
    """타일 한 줄: 각 타일 = value(굵게·청록) + label(작게·회색 · 줄바꿈). 반환 = (높이, 그리기 목록)."""
    n = len(tiles)
    tw = (width - gap * (n - 1)) / n
    vf = font(F_BOLD, max(16, int(60 * k)))
    lf = font(F_SEMI, max(12, int(25 * k)))
    pad = int(26 * k)
    rows = []
    for t in tiles:
        vfi = fit_text(d, t['value'], F_BOLD, tw - 2 * pad - 8, vf.size, 16)
        lab = wrap(d, t.get('label', ''), lf, tw - 2 * pad - 8)
        rows.append((t, vfi, lab))
    th = max(pad * 2 + r[1].size + int(14 * k) + len(r[2]) * int(lf.size * 1.3) for r in rows)
    return th, (tw, rows, lf, pad)


def render_card(c, size=None):
    """텍스트 카드(갤러리용). c = {"kicker": 작은 청록 머리글, "heading": 제목, "sub": 부제,
    "tiles": [{"value": "2.59×", "label": "..."}], "bullets": ["..."], "code": ["줄", ...], "note": "작은 각주"}
    — 전부 선택. tiles/bullets/code/note 는 spec 에 적은 순서로 쌓는다.
    글이 넘치면 글자 크기를 줄여 맞추고, 내용 덩어리는 세로 가운데."""
    W, H = tuple(c.get('size') or size or CARD_SIZE)
    M = int(W * 0.06)                                 # 좌우 여백
    CW = W - 2 * M
    for step in range(30):
        k = (W / 1600) * (1 - step * 0.03)
        probe = ImageDraw.Draw(Image.new('RGB', (W, H)))
        hf = font(F_BOLD, int(58 * k)); kf = font(F_BOLD, int(24 * k)); sf = font(F_SEMI, int(30 * k))
        bf = font(F_SEMI, int(33 * k)); cf = font(F_MONO, int(32 * k)); nf = font(F_SEMI, int(24 * k))
        blocks, y = [], 0
        if c.get('kicker'):
            blocks.append(('kicker', y, c['kicker'], kf)); y += kf.size + int(14 * k)
        blocks.append(('bar', y)); y += int(8 * k) + int(18 * k)
        if c.get('heading'):
            for line in wrap(probe, c['heading'], hf, CW):
                blocks.append(('text', y, line, hf, TEXT, 0)); y += int(hf.size * 1.22)
        if c.get('sub'):
            y += int(4 * k)
            for line in wrap(probe, c['sub'], sf, CW):
                blocks.append(('text', y, line, sf, SUB, 0)); y += int(sf.size * 1.35)
        for key in [kk for kk in c if kk in ('tiles', 'bullets', 'code', 'note')]:   # spec 에 적은 순서대로
            if key == 'tiles' and c['tiles']:
                y += int(34 * k)
                th, lay = _tiles_layout(probe, c['tiles'], CW, k, int(28 * k))
                blocks.append(('tiles', y, th, lay)); y += th
            elif key == 'bullets' and c['bullets']:
                y += int(34 * k)
                ind = int(40 * k)
                for b in c['bullets']:
                    lines = wrap(probe, b, bf, CW - ind)
                    blocks.append(('dot', y + int(bf.size * 0.62), int(11 * k)))
                    for line in lines:
                        blocks.append(('text', y, line, bf, TEXT, ind)); y += int(bf.size * 1.32)
                    y += int(16 * k)
            elif key == 'code' and c['code']:
                y += int(30 * k)
                pad = int(24 * k)
                ch = pad * 2 + len(c['code']) * int(cf.size * 1.35)
                blocks.append(('code', y, ch, c['code'], cf, pad)); y += ch
            elif key == 'note' and c['note']:
                y += int(26 * k)
                for line in wrap(probe, c['note'], nf, CW):
                    blocks.append(('text', y, line, nf, SUB, 0)); y += int(nf.size * 1.35)
        if y <= H - 2 * int(H * 0.08):
            break
    im = Image.new('RGB', (W, H), BAR_BG)
    d = ImageDraw.Draw(im)
    oy = max(int(H * 0.07), (H - y) // 2)
    for b in blocks:
        kind = b[0]
        if kind == 'kicker':
            d.text((M, oy + b[1]), b[2], font=b[3], fill=ACCENT)
        elif kind == 'bar':
            d.rectangle((M, oy + b[1], M + int(72 * k), oy + b[1] + int(8 * k)), fill=ACCENT)
        elif kind == 'text':
            d.text((M + b[5], oy + b[1]), b[2], font=b[3], fill=b[4])
        elif kind == 'dot':
            s = b[2]
            d.rectangle((M + 2, oy + b[1] - s // 2 + 2, M + 2 + s, oy + b[1] + s // 2 + 2), fill=ACCENT)
        elif kind == 'tiles':
            th, (tw, rows, lf, pad) = b[2], b[3]
            x = M
            for t, vf, lab in rows:
                y0 = oy + b[1]
                d.rounded_rectangle((x, y0, x + tw, y0 + th), radius=int(14 * k), fill=PANEL)
                d.rectangle((x, y0 + int(14 * k), x + int(6 * k), y0 + th - int(14 * k)), fill=ACCENT)
                d.text((x + pad + 8, y0 + pad), t['value'], font=vf, fill=ACCENT if t.get('accent', True) else TEXT)
                ly = y0 + pad + vf.size + int(14 * k)
                for line in lab:
                    d.text((x + pad + 8, ly), line, font=lf, fill=SUB); ly += int(lf.size * 1.3)
                x += tw + int(28 * k)
        elif kind == 'code':
            y0, ch, lines, cf, pad = oy + b[1], b[2], b[3], b[4], b[5]
            d.rounded_rectangle((M, y0, M + CW, y0 + ch), radius=int(12 * k), fill=CODE_BG, outline=PANEL, width=2)
            ly = y0 + pad
            for line in lines:
                d.text((M + pad + 6, ly), line, font=cf, fill=TEXT); ly += int(cf.size * 1.35)
    return im


def render_preview_card(c):
    """미리보기용 512x512 카드 바탕: 위쪽(제목 띠 위)에 tiles 를 세로로 쌓는다. 제목·설명은 make_preview 가 그린다."""
    im = Image.new('RGB', (512, 512), BAR_BG)
    d = ImageDraw.Draw(im)
    tiles = c.get('tiles', [])
    top, bottom, gap, x0, x1 = 36, 364, 16, 24, 488
    n = max(1, len(tiles))
    th = (bottom - top - gap * (n - 1)) / n
    y = top
    for t in tiles:
        d.rounded_rectangle((x0, y, x1, y + th), radius=12, fill=PANEL)
        d.rectangle((x0, y + 12, x0 + 5, y + th - 12), fill=ACCENT)
        lf = font(F_SEMI, 19)
        lab = wrap(d, t.get('label', ''), lf, x1 - x0 - 48)[:2]
        vf = fit_text(d, t['value'], F_BOLD, x1 - x0 - 48, 54, 20)
        block = vf.size + 10 + len(lab) * 24
        ty = y + (th - block) / 2 - 4
        d.text((x0 + 26, ty), t['value'], font=vf, fill=ACCENT if t.get('accent', True) else TEXT)
        ty += vf.size + 10
        for line in lab:
            d.text((x0 + 26, ty), line, font=lf, fill=SUB); ty += 24
        y += th + gap
    return im


def make_preview(spec):
    p = spec['preview']
    if p.get('card'):
        im = render_preview_card(p['card'])
    else:
        im = Image.open(p['src']).convert('RGB')
        if p.get('boxes'):
            draw_boxes(im, p['boxes'])
        if p.get('crop'):
            im = im.crop(tuple(p['crop']))
        w, h = im.size
        side = min(w, h)                       # 가운데 정사각형
        im = im.crop(((w - side) // 2, (h - side) // 2, (w - side) // 2 + side, (h - side) // 2 + side))
        im = im.resize((512, 512), Image.LANCZOS)
        # 아래쪽 어둡게(그라데이션) + 제목·한 줄 설명
        grad = Image.new('L', (1, 512))
        for y in range(512):
            grad.putpixel((0, y), 0 if y < 250 else min(235, int((y - 250) * 0.95)))
        shade = Image.new('RGB', (512, 512), BAR_BG)
        im = Image.composite(shade, im, grad.resize((512, 512)))
    for o in p.get('overlay', []):             # 12-10: 그림 얹기(카드에도) — {"src","crop","scale","at":[x,y],"glow":[r,g,b,a]}
        sp = Image.open(o['src']).convert('RGBA')
        if o.get('crop'):
            sp = sp.crop(tuple(o['crop']))
        k = o.get('scale', 1)
        sp = sp.resize((sp.width * k, sp.height * k), Image.NEAREST)
        x, y = o['at']
        base = im.convert('RGBA')
        if o.get('glow'):
            g = Image.new('RGBA', base.size, (0, 0, 0, 0))
            r = int(max(sp.size) * 0.6); cx, cy = x + sp.width // 2, y + sp.height // 2
            ImageDraw.Draw(g).ellipse((cx - r, cy - r, cx + r, cy + r), fill=tuple(o['glow']))
            base = Image.alpha_composite(base, g.filter(ImageFilter.GaussianBlur(r // 3)))
        base.alpha_composite(sp, (x, y))
        im = base.convert('RGB')
    d = ImageDraw.Draw(im)
    d.rectangle((24, 392, 72, 397), fill=ACCENT)
    tf = fit_text(d, spec['title'], F_BOLD, 464, 40, 22)
    d.text((24, 402), spec['title'], font=tf, fill=TEXT)
    sf = font(F_SEMI, 17)
    y = 402 + tf.size + 10
    for line in wrap(d, spec.get('tagline', ''), sf, 464)[:2]:
        d.text((24, y), line, font=sf, fill=SUB); y += 23
    out = os.path.join(ROOT, spec['item'], 'preview.png')
    os.makedirs(os.path.dirname(out), exist_ok=True)
    im.save(out, optimize=True)
    if os.path.getsize(out) > 1_000_000:             # 업로더·스팀 한도 1MB
        im.convert('RGB').save(out[:-4] + '.jpg', quality=90)
        os.remove(out); out = out[:-4] + '.jpg'
    return out, os.path.getsize(out)


def make_shot(spec, s):
    if s.get('card'):
        src = render_card(s['card'])
    else:
        src = Image.open(s['src']).convert('RGB')
        draw_boxes(src, s.get('boxes', []))
        if s.get('crop'):
            x0, y0, x1, y1 = s['crop']
            src = src.crop((x0, y0, x1, y1))
        if s.get('scale'):                            # 작은 영역 확대(선택)
            rs = Image.NEAREST if s.get('resample') == 'nearest' else Image.LANCZOS
            src = src.resize((round(src.width * s['scale']), round(src.height * s['scale'])), rs)
    if src.width > MAX_W:
        src = src.resize((MAX_W, round(src.height * MAX_W / src.width)), Image.LANCZOS)
    W = src.width
    if not s.get('caption'):                          # 설명 띠 없음(카드 단독)
        out = os.path.join(ROOT, spec['item'], 'images', s['name'] + '.png')
        os.makedirs(os.path.dirname(out), exist_ok=True)
        src.save(out, optimize=True)
        return out, src.size, os.path.getsize(out)
    probe = ImageDraw.Draw(src)
    cf = font(F_SEMI, 30 if W >= 1000 else 24)
    lines = wrap(probe, s['caption'], cf, W - 64)
    bar_h = 28 + len(lines) * (cf.size + 10) + 18
    out_im = Image.new('RGB', (W, bar_h + src.height), BAR_BG)
    out_im.paste(src, (0, bar_h))
    d = ImageDraw.Draw(out_im)
    d.rectangle((0, bar_h - 4, W, bar_h), fill=ACCENT)
    y = 24
    for line in lines:
        d.text((32, y), line, font=cf, fill=TEXT); y += cf.size + 10
    out = os.path.join(ROOT, spec['item'], 'images', s['name'] + '.png')
    os.makedirs(os.path.dirname(out), exist_ok=True)
    out_im.save(out, optimize=True)
    return out, out_im.size, os.path.getsize(out)


def main():
    global ROOT
    spec = json.load(open(sys.argv[1], encoding='utf-8'))
    only = sys.argv[sys.argv.index('--only') + 1] if '--only' in sys.argv else None
    if '--root' in sys.argv:
        ROOT = sys.argv[sys.argv.index('--root') + 1]
    if only in (None, 'preview') and spec.get('preview'):
        print('preview', *make_preview(spec))
    if only in (None, 'shots'):
        for s in spec.get('shots', []):
            print('shot', *make_shot(spec, s))


if __name__ == '__main__':
    main()
