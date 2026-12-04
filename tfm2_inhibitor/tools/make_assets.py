"""억제기·슈퍼미니언 게임 에셋 생성 → tfm2_inhibitor\\s\\{bi,ri,sm}#sheet.png + #anim.fanim (BOM 없는 UTF-8).
근거 = mods_report\\tfm2_inhibitor\\RE\\2026-11-26_외형교체경로-KEYRES.md
  · 키 = asset/tfm2_inhibitor/s/<이름> (모드 폴더 파일 자동 등록) · 그림은 프레임 중앙 기준
  · bi/ri = 바닐라 {blue|red}_tower 시트·fanim 을 그대로 두고 idle/attack 프레임만 억제기로 교체 + dead 추가
  · sm   = 바닐라 minion 시트·fanim(38종) 그대로 + melee_{team}[_morgard]_{idle,run,attack,dead} 만 슈퍼미니언 프레임으로 교체
입력: art\\out\\cand3_{blue,red}.png (억제기 42x44) · art_minion\\out\\super_{team}_{anim}_{i}.png (30x30)
실행: python -I tools\\make_assets.py
"""
import colorsys, io, json, os
from PIL import Image

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
GAME = os.path.join(r"C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2", "bundle_unpacked_full", "aseprite_resources")
OUT = os.path.join(ROOT, "s")
os.makedirs(OUT, exist_ok=True)


def load_fanim(p):
    return json.load(io.open(p, encoding="utf-8"))


def save_fanim(d, p):
    io.open(p, "w", encoding="utf-8", newline="\n").write(json.dumps(d, ensure_ascii=False, separators=(",", ":")))


def rect(x, y, w, h):
    return {"x": float(x), "y": float(y), "w": float(w), "h": float(h)}


def append_frames(sheet, frames):
    """시트 오른쪽에 프레임들을 1px 간격으로 붙이고 (새 시트, rect 목록) 반환"""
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


# ── 억제기 ────────────────────────────────────────────────────────────────
def is_crystal(c):
    r, g, b, a = c
    if a < 128:
        return False
    h, s, v = colorsys.rgb_to_hsv(r / 255, g / 255, b / 255)
    # 결정 = 밝은(v>0.8) 청록·하늘 / 분홍·자홍. v 하한이 낮으면 파란 팀색 띠(35,73,161 · v0.63)까지 반짝인다(11-26 실측)
    return s > 0.2 and v > 0.8 and ((0.45 < h < 0.62) or (0.80 < h < 0.97))


def shade(c, k):
    """k>0 = 흰색 쪽으로, k<0 = 어둡게"""
    r, g, b, a = c
    if k >= 0:
        return (int(r + (255 - r) * k), int(g + (255 - g) * k), int(b + (255 - b) * k), a)
    return (int(r * (1 + k)), int(g * (1 + k)), int(b * (1 + k)), a)


def inhib_frames(src):
    base = Image.open(src).convert("RGBA")
    W, H = base.width, 63  # 바닐라 포탑 프레임 높이(이름 "tower" 의 y −24·HP 바 오프셋 기준) — 아래 정렬
    def canvas(img):
        c = Image.new("RGBA", (W, H), (0, 0, 0, 0))
        c.paste(img, (0, H - img.height))
        return c
    crys = [(x, y) for y in range(base.height) for x in range(base.width) if is_crystal(base.getpixel((x, y)))]
    idle = []
    for k in [0.0, 0.06, 0.12, 0.18, 0.24, 0.18, 0.12, 0.06]:  # 8프레임 결정 반짝임(바닐라 포탑 idle 8프레임)
        f = base.copy()
        for p in crys:
            f.putpixel(p, shade(base.getpixel(p), k))
        idle.append(canvas(f))
    dead = []
    for k in [-0.35, -0.7]:  # 결정이 꺼지고
        f = base.copy()
        for p in crys:
            f.putpixel(p, shade(base.getpixel(p), k))
        dead.append(canvas(f))
    f = base.copy()
    for y in range(f.height):  # 마지막: 받침까지 어둡게
        for x in range(f.width):
            c = f.getpixel((x, y))
            if c[3] >= 128:
                f.putpixel((x, y), shade(c, -0.55))
    dead.append(canvas(f))
    return idle, dead, len(crys)


def build_inhib(team, key):
    sheet = Image.open(os.path.join(GAME, "ingame", f"{team}_tower#sheet.png")).convert("RGBA")
    fa = load_fanim(os.path.join(GAME, "ingame", f"{team}_tower#anim.fanim"))
    idle, dead, ncrys = inhib_frames(os.path.join(ROOT, "art", "out", f"cand3_{team}.png"))
    sheet2, rects = append_frames(sheet, idle + dead)
    ri, rd = rects[:8], rects[8:]
    fa["anims"]["idle"] = {"frames": [{"duration": 0.12000000500679016, "data": r} for r in ri]}
    fa["anims"]["attack"] = {"frames": [{"duration": 0.10000000149011612, "data": ri[i % 8]} for i in range(6)]}
    fa["anims"]["dead"] = {"frames": [{"duration": 0.15000000596046448, "data": r} for r in rd]}
    sheet2.save(os.path.join(OUT, f"{key}#sheet.png"))
    save_fanim(fa, os.path.join(OUT, f"{key}#anim.fanim"))
    return f"{key}: sheet {sheet2.size} crystal px {ncrys} anims {sorted(fa['anims'])}"


# ── 슈퍼미니언 ────────────────────────────────────────────────────────────
PAD_BOTTOM = 13  # 중앙 기준 그리기에서 발 위치를 바닐라 근접 미니언(19x17)과 맞춤: (30+13)/2-13 ≈ 17/2


def build_super():
    G = os.path.join(GAME, "UI_aseprite")
    sheet = Image.open(os.path.join(G, "minion#sheet.png")).convert("RGBA")
    fa = load_fanim(os.path.join(G, "minion#anim.fanim"))
    A = os.path.join(ROOT, "art_minion", "out")
    plan = [("idle", 1, 0.1), ("run", 4, 0.12000000500679016), ("attack", 4, 0.10000000149011612), ("dead", 3, 0.15000000596046448)]
    frames, order = [], []
    for team in ["blue", "red"]:
        for anim, n, _ in plan:
            for i in range(n):
                im = Image.open(os.path.join(A, f"super_{team}_{anim}_{i}.png")).convert("RGBA")
                c = Image.new("RGBA", (im.width, im.height + PAD_BOTTOM), (0, 0, 0, 0))
                c.paste(im, (0, 0))
                frames.append(c)
                order.append((team, anim, i))
    sheet2, rects = append_frames(sheet, frames)
    rmap = {o: r for o, r in zip(order, rects)}
    replaced = []
    for team in ["blue", "red"]:
        for anim, n, dur in plan:
            fr = [{"duration": dur, "data": rmap[(team, anim, i)]} for i in range(n)]
            for name in (f"melee_{team}_{anim}", f"melee_{team}_morgard_{anim}"):
                if name not in fa["anims"]:
                    raise SystemExit("바닐라 minion fanim 에 없는 애니: " + name)
                fa["anims"][name] = {"frames": fr}
                replaced.append(name)
    sheet2.save(os.path.join(OUT, "sm#sheet.png"))
    save_fanim(fa, os.path.join(OUT, "sm#anim.fanim"))
    return f"sm: sheet {sheet2.size} anims {len(fa['anims'])} replaced {len(replaced)}"


# ── 대포 미니언(v0.2.1) ──────────────────────────────────────────────────
# 34x28 프레임(발 = 아래 중앙). 중앙 기준 그리기에서 바퀴 접지점을 바닐라 원거리 미니언(15x19 → 중앙 아래 9.5)에 맞춤:
# (28+9)/2 + 9.5 ≈ 28
PAD_BOTTOM_CANNON = 9


def build_cannon():
    G = os.path.join(GAME, "UI_aseprite")
    sheet = Image.open(os.path.join(G, "minion#sheet.png")).convert("RGBA")
    fa = load_fanim(os.path.join(G, "minion#anim.fanim"))
    A = os.path.join(ROOT, "art_cannon", "out")
    plan = [("idle", 1, 0.1), ("run", 4, 0.12000000500679016), ("attack", 4, 0.10000000149011612), ("dead", 3, 0.15000000596046448)]
    frames, order = [], []
    for team in ["blue", "red"]:
        for anim, n, _ in plan:
            for i in range(n):
                im = Image.open(os.path.join(A, f"cannon_{team}_{anim}_{i}.png")).convert("RGBA")
                c = Image.new("RGBA", (im.width, im.height + PAD_BOTTOM_CANNON), (0, 0, 0, 0))
                c.paste(im, (0, 0))
                frames.append(c)
                order.append((team, anim, i))
                # 모르가드판(12-04 · 36x30 · 기준점 (18,29) · 분홍 외곽선) — 접지점을 일반판과 맞춤: (30+11)/2 + 9.5 ≈ 30
                im = Image.open(os.path.join(A, f"cannon_{team}_morgard_{anim}_{i}.png")).convert("RGBA")
                c = Image.new("RGBA", (im.width, im.height + PAD_BOTTOM_CANNON + 2), (0, 0, 0, 0))
                c.paste(im, (0, 0))
                frames.append(c)
                order.append((team, "morgard_" + anim, i))
        for i in range(3):  # 포탄 9x9 — 바닐라 {team}_projectile 과 같은 크기(투사체가 이 시트를 쓸 때만 보인다)
            frames.append(Image.open(os.path.join(A, f"cannon_{team}_projectile_{i}.png")).convert("RGBA"))
            order.append((team, "projectile", i))
    sheet2, rects = append_frames(sheet, frames)
    rmap = {o: r for o, r in zip(order, rects)}
    replaced = []
    for team in ["blue", "red"]:
        for anim, n, dur in plan:
            for name, key in ((f"range_{team}_{anim}", anim), (f"range_{team}_morgard_{anim}", "morgard_" + anim)):
                if name not in fa["anims"]:
                    raise SystemExit("바닐라 minion fanim 에 없는 애니: " + name)
                fa["anims"][name] = {"frames": [{"duration": dur, "data": rmap[(team, key, i)]} for i in range(n)]}
                replaced.append(name)
        name = f"{team}_projectile"
        old = fa["anims"][name]["frames"]
        fa["anims"][name] = {"frames": [{"duration": f["duration"], "data": rmap[(team, "projectile", i % 3)]} for i, f in enumerate(old)]}
        replaced.append(name)
    sheet2.save(os.path.join(OUT, "cm#sheet.png"))
    save_fanim(fa, os.path.join(OUT, "cm#anim.fanim"))
    return f"cm: sheet {sheet2.size} anims {len(fa['anims'])} replaced {len(replaced)}"


if __name__ == "__main__":
    print(build_inhib("blue", "bi"))
    print(build_inhib("red", "ri"))
    print(build_super())
    print(build_cannon())
    for f in sorted(os.listdir(OUT)):
        p = os.path.join(OUT, f)
        b = open(p, "rb").read(3)
        print(f, os.path.getsize(p), "BOM!" if b == b"\xef\xbb\xbf" else "")
