"""대포 미니언 그림(s\\cm#sheet.png + s\\cm#anim.fanim)을 원거리 미니언 크기로 줄여 다시 만든다 (v0.1.1 · 2026-12-07).
계기 = 디스코드 seaway 「cannon minions smaller, like ranged minions」.

입력
  · 바닐라 minion 시트·fanim (게임 bundle_unpacked_full\\aseprite_resources\\UI_aseprite)
  · 대포 원본 프레임 = tfm2_inhibitor\\art_cannon\\out\\cannon_{team}[_morgard]_{anim}_{i}.png
      일반 34x28(기준점 = 아래 가운데) · 모르가드 36x30(일반 몸통 + 장밋빛 강조 + 분홍 #FFB2C7 1px 테두리) · 포탄 9x9
    (억제기 v0.2.4 tools\\make_assets.py build_cannon() 과 같은 입력. 그쪽은 34x28 그대로 썼다.)

축소 방법 (픽셀아트용 · 결정적)
  1. 모르가드는 분홍 테두리를 떼고 몸통만 줄인 뒤 마지막에 1px 테두리를 다시 두른다(원래 변환 규칙과 같음).
  2. 캔버스 전체를 같은 배율로 줄인다(프레임 사이 위치 이동 — 반동·쓰러짐 — 을 그대로 유지).
     모양(알파) = 원래 알파의 박스 평균 ≥ 문턱 · 색 = 검은 윤곽을 뺀 픽셀들의 박스 평균 → 그 프레임 팔레트의 가장 가까운 색.
  3. 모양의 가장자리(투명 이웃이 있는 칸)는 원래 윤곽색으로 다시 칠한다 → 바닐라처럼 1px 검은 윤곽.
  4. 접지: 바닐라 원거리 미니언(15x19)은 프레임 가운데 그리기에서 발이 가운데 아래 9.5px.
     일반 = 높이 19 캔버스 바닥에 붙임(19/2 = 9.5) · 모르가드 = 테두리 1px 더 → 높이 21 바닥에 붙임.

실행: python -I tools\\make_cannon_assets.py [--scale 0.62] [--preview <png>]
"""
import argparse, io, json, os
from PIL import Image

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
GAME_UI = os.path.join(r"C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2",
                       "bundle_unpacked_full", "aseprite_resources", "UI_aseprite")
ART = os.path.join(os.path.dirname(ROOT), "tfm2_inhibitor", "art_cannon", "out")
OUT = os.path.join(ROOT, "s")
GLOW = (255, 178, 199)  # 모르가드 분홍 테두리 #FFB2C7
PLAN = [("idle", 1, 0.1), ("run", 4, 0.12000000500679016), ("attack", 4, 0.10000000149011612), ("dead", 3, 0.15000000596046448)]
GROUND_H = {"normal": 19, "morgard": 21}
ALPHA_CUT = 0.45


def load_fanim(p):
    return json.load(io.open(p, encoding="utf-8"))


def save_fanim(d, p):
    io.open(p, "w", encoding="utf-8", newline="\n").write(json.dumps(d, ensure_ascii=False, separators=(",", ":")))


def rect(x, y, w, h):
    return {"x": float(x), "y": float(y), "w": float(w), "h": float(h)}


def append_frames(sheet, frames):
    """시트 오른쪽에 프레임들을 1px 간격으로 붙이고 (새 시트, rect 목록) 반환 (억제기 make_assets.py 와 같음)"""
    x0 = sheet.width + 1
    W = x0 + sum(f.width + 1 for f in frames)
    H = max([sheet.height] + [f.height for f in frames])
    out = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    out.paste(sheet, (0, 0))
    rects, x = [], x0
    for f in frames:
        out.paste(f, (x, 0))
        rects.append(rect(x, 0, f.width, f.height))
        x += f.width + 1
    return out, rects


def pixels(im):
    return list(im.getdata())


def outline_color(im):
    """가장자리(투명 4이웃이 있는 불투명 칸)에서 가장 흔한 색 = 윤곽색"""
    w, h = im.size
    px = im.load()
    count = {}
    for y in range(h):
        for x in range(w):
            if px[x, y][3] < 128:
                continue
            if any(not (0 <= x + dx < w and 0 <= y + dy < h) or px[x + dx, y + dy][3] < 128
                   for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1))):
                c = px[x, y][:3]
                count[c] = count.get(c, 0) + 1
    return max(count, key=count.get)


def edge(mask, w, h, x, y):
    return any(not (0 <= x + dx < w and 0 <= y + dy < h) or not mask[(y + dy) * w + x + dx]
               for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)))


def shrink(im, scale, ink=None):
    """픽셀아트 축소: 알파 모양 + 윤곽 뺀 색 평균 → 팔레트 최근접 → 가장자리 윤곽 다시 칠함"""
    im = im.convert("RGBA")
    ink = ink or outline_color(im)
    w, h = max(1, round(im.width * scale)), max(1, round(im.height * scale))
    src = pixels(im)
    pal = sorted({p[:3] for p in src if p[3] >= 128 and p[:3] != ink})
    alpha = Image.new("L", im.size)
    alpha.putdata([255 if p[3] >= 128 else 0 for p in src])
    body = Image.new("RGBA", im.size)  # 윤곽을 뺀 프리멀티 색
    body.putdata([(p[0], p[1], p[2], 255) if p[3] >= 128 and p[:3] != ink else (0, 0, 0, 0) for p in src])
    a_s = pixels(alpha.resize((w, h), Image.BOX))
    b_s = pixels(body.resize((w, h), Image.BOX))
    mask = [a / 255 >= ALPHA_CUT for a in a_s]
    out = []
    for i, ok in enumerate(mask):
        if not ok:
            out.append((0, 0, 0, 0))
            continue
        r, g, b, a = b_s[i]
        if a < 60 or not pal:  # 거의 윤곽뿐인 칸(포신 입구·눈 틈 등)
            out.append((*ink, 255))
            continue
        c = (r * 255 // a, g * 255 // a, b * 255 // a)
        n = min(pal, key=lambda p: (p[0] - c[0]) ** 2 * 3 + (p[1] - c[1]) ** 2 * 4 + (p[2] - c[2]) ** 2 * 2)
        out.append((*n, 255))
    for y in range(h):
        for x in range(w):
            if mask[y * w + x] and edge(mask, w, h, x, y):
                out[y * w + x] = (*ink, 255)
    res = Image.new("RGBA", (w, h))
    res.putdata(out)
    return res


def shrink_morgard(im, scale):
    """분홍 테두리를 떼고 몸통만 줄인 뒤 1px 분홍 테두리를 다시 두른다"""
    im = im.convert("RGBA")
    body = Image.new("RGBA", im.size)
    body.putdata([(0, 0, 0, 0) if p[3] >= 128 and p[:3] == GLOW else p for p in pixels(im)])
    small = shrink(body, scale)
    w, h = small.size
    W, H = w + 2, h + 2
    out = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    out.paste(small, (1, 1))
    px = out.load()
    filled = {(x, y) for y in range(H) for x in range(W) if px[x, y][3] >= 128}
    for (x, y) in list(filled):
        for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            q = (x + dx, y + dy)
            if 0 <= q[0] < W and 0 <= q[1] < H and q not in filled and px[q][3] < 128:
                px[q] = (*GLOW, 255)
    return out


def ground(im, kind):
    """가운데 그리기에서 바닥이 가운데 아래 GROUND_H/2 에 오도록 세로 캔버스를 맞춘다(아래 = 땅)"""
    H = max(GROUND_H[kind], im.height)
    if im.height > GROUND_H[kind]:  # 넘치면 아래를 기준으로 위만 늘림 — 바닥 위치는 H/2 가 아니라 아래 여백으로 맞춤
        pad = 2 * im.height - GROUND_H[kind] - im.height
        H = im.height + pad
    c = Image.new("RGBA", (im.width, H), (0, 0, 0, 0))
    c.paste(im, (0, H - im.height if im.height <= GROUND_H[kind] else 0))
    return c


def frame(team, anim, i, morgard, scale):
    name = f"cannon_{team}_{'morgard_' if morgard else ''}{anim}_{i}.png"
    im = Image.open(os.path.join(ART, name)).convert("RGBA")
    if morgard:
        # 원본 모르가드 캔버스는 36x30(테두리가 바닥 1px 아래까지) — 몸통 축소 후 테두리를 두르면 바닥도 1px 아래
        return ground(shrink_morgard(im, scale), "morgard")
    return ground(shrink(im, scale), "normal")


def build(scale):
    sheet = Image.open(os.path.join(GAME_UI, "minion#sheet.png")).convert("RGBA")
    fa = load_fanim(os.path.join(GAME_UI, "minion#anim.fanim"))
    frames, order = [], []
    for team in ["blue", "red"]:
        for anim, n, _ in PLAN:
            for i in range(n):
                frames.append(frame(team, anim, i, False, scale)); order.append((team, anim, i))
                frames.append(frame(team, anim, i, True, scale)); order.append((team, "morgard_" + anim, i))
        for i in range(3):  # 포탄 9x9 = 바닐라 {team}_projectile 과 같은 크기 → 그대로
            frames.append(Image.open(os.path.join(ART, f"cannon_{team}_projectile_{i}.png")).convert("RGBA"))
            order.append((team, "projectile", i))
    sheet2, rects = append_frames(sheet, frames)
    rmap = {o: r for o, r in zip(order, rects)}
    for team in ["blue", "red"]:
        for anim, n, dur in PLAN:
            for name, key in ((f"range_{team}_{anim}", anim), (f"range_{team}_morgard_{anim}", "morgard_" + anim)):
                if name not in fa["anims"]:
                    raise SystemExit("바닐라 minion fanim 에 없는 애니: " + name)
                fa["anims"][name] = {"frames": [{"duration": dur, "data": rmap[(team, key, i)]} for i in range(n)]}
        name = f"{team}_projectile"
        old = fa["anims"][name]["frames"]
        fa["anims"][name] = {"frames": [{"duration": f["duration"], "data": rmap[(team, "projectile", i % 3)]} for i, f in enumerate(old)]}
    return sheet2, fa, dict(zip(order, frames))


def preview(path, fmap, scale):
    """바닐라 근접·원거리 옆에 새 대포를 놓은 잔디색 6배 미리보기 (가운데 그리기·같은 땅 높이로)"""
    sheet = Image.open(os.path.join(GAME_UI, "minion#sheet.png")).convert("RGBA")
    fa = load_fanim(os.path.join(GAME_UI, "minion#anim.fanim"))
    def van(name, i=0):
        d = fa["anims"][name]["frames"][i]["data"]
        return sheet.crop((int(d["x"]), int(d["y"]), int(d["x"] + d["w"]), int(d["y"] + d["h"])))
    Z, CELL, BASE = 6, 40, 30  # 칸 40x40 · 프레임 가운데를 (20, BASE-9.5 근처)에
    rows = []
    for team in ["blue", "red"]:
        for anim, n, _ in PLAN:
            items = [van(f"melee_{team}_{anim}"), van(f"range_{team}_{anim}")]
            items += [fmap[(team, anim, i)] for i in range(n)] + [fmap[(team, "morgard_" + anim, i)] for i in range(n)]
            row = Image.new("RGBA", (CELL * 10, CELL), (70, 110, 60, 255))
            for k, it in enumerate(items):
                cx, cy = CELL * k + CELL // 2, CELL // 2
                row.alpha_composite(it, (cx - it.width // 2, cy - it.height // 2))
            rows.append(row)
    img = Image.new("RGBA", (CELL * 10, CELL * len(rows)))
    for j, r in enumerate(rows):
        img.paste(r, (0, CELL * j))
    img = img.resize((img.width * Z, img.height * Z), Image.NEAREST)
    img.save(path)


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--scale", type=float, default=0.62)
    ap.add_argument("--preview", default="")
    ap.add_argument("--write", action="store_true", help="s\\cm#sheet.png·cm#anim.fanim 을 덮어쓴다")
    a = ap.parse_args()
    sheet2, fa, fmap = build(a.scale)
    if a.preview:
        preview(a.preview, fmap, a.scale)
        print("preview", a.preview)
    print("idle sizes", fmap[("blue", "idle", 0)].size, fmap[("blue", "morgard_idle", 0)].size,
          "bbox", fmap[("blue", "idle", 0)].getbbox())
    if a.write:
        sheet2.save(os.path.join(OUT, "cm#sheet.png"))
        save_fanim(fa, os.path.join(OUT, "cm#anim.fanim"))
        for f in ("cm#sheet.png", "cm#anim.fanim"):
            p = os.path.join(OUT, f)
            print(f, os.path.getsize(p), "BOM!" if open(p, "rb").read(3) == b"\xef\xbb\xbf" else "ok")
