# -*- coding: utf-8 -*-
"""디스코드 #mod-showcase 포스트용 그림 4장 (2026-11-27).
cover_1_all12.png = 12개 preview.png 를 4x3 으로 모은 것(preview 에 이름이 이미 있어 이름표 없음)
나머지 3장 = 눈에 띄는 기능 스크린샷을 그대로 복사(1MB 넘으면 줄임)."""
import os, shutil
from PIL import Image, ImageDraw, ImageFont

W = r'F:\claude\tfm2mods\workshop'
OUT = os.path.join(W, 'discord')
ITEMS = [
    ('tfm2_level_cap', 'Level Cap 18'), ('tfm2_elemental_serpen', 'Elemental Serpen'),
    ('tfm2_inhibitor', 'Inhibitors'), ('tfm2_champ_pos_lock', 'Position Lock'),
    ('tfm2_detail_tactics', 'Detail Tactics'), ('tfm2_transfer_fix', 'Transfer Fix'),
    ('tfm2_champion_exclude', 'Champion Additions'), ('tfm2_comptest_unlock', 'Comp Test Unlocked'),
    ('banpick_view_plus', 'Ban/Pick View Plus'), ('daram2_view_plus', 'View Plus'),
    ('tfm2_mod_order', 'Mod List Reorder'), ('tfm2_vr', 'TFM2 VR'),
]
T, LBL, GAP = 300, 0, 6
cols, rows = 4, 3
img = Image.new('RGB', (cols * T + (cols + 1) * GAP, rows * (T + LBL) + (rows + 1) * GAP), (24, 26, 32))
font = ImageFont.truetype(r'C:\Windows\Fonts\segoeuib.ttf', 22)
d = ImageDraw.Draw(img)
for i, (iid, name) in enumerate(ITEMS):
    x = GAP + (i % cols) * (T + GAP)
    y = GAP + (i // cols) * (T + LBL + GAP)
    p = Image.open(os.path.join(W, iid, 'preview.png')).convert('RGB').resize((T, T), Image.LANCZOS)
    img.paste(p, (x, y))
img.save(os.path.join(OUT, 'cover_1_all12.png'), optimize=True)

PICKS = [
    ('cover_2_inhibitor.png', r'tfm2_inhibitor\images\02_super_minions_push.png'),
    ('cover_3_banpick.png', r'banpick_view_plus\images\01_banpick.png'),
    ('cover_4_vr.png', r'tfm2_vr\images\01_match_on_table.png'),
]
for dst, src in PICKS:
    shutil.copyfile(os.path.join(W, src), os.path.join(OUT, dst))
for f in sorted(os.listdir(OUT)):
    if f.endswith('.png'):
        p = os.path.join(OUT, f)
        print(f, Image.open(p).size, os.path.getsize(p) // 1024, 'KB')
