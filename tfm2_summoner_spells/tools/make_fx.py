# -*- coding: utf-8 -*-
"""앱용 도트 시트(tfm2_battle_lab/assets/spellfx/*.png + manifest.json) → 게임 이펙트 시트(effects/fx#sheet.png + fx#anim.fanim)
   + 이펙트 등록(setting/ssp_view.data_champion) + mod.override_info.
   python -X utf8 tools/make_fx.py
   · 게임은 이펙트 프레임 가운데를 몸 가운데(발 14px 위)에 그린다고 본다(앱 drawAnim 과 같음) → manifest 의 dy 만큼 위/아래 여백을 넣어 맞춘다.
   · 버프 이펙트(반복) = 엔진이 붙이는 버프 이름과 같은 이름(summoner_ignite 등) · 한 번 이펙트(pop_*) = 경기 훅이 play_view_effect 로 띄운다.
   · 정화(12-02 2차)도 탈진과 같은 방식: ssp_cleanse_in(방울이 부풀어 오름) → ssp_cleanse_vis(방울 반복 · 정화 시간 동안).
   · 탈진(12-02): 시작 애니 ssp_exhaust_in(한 번 · 넓은 고리 → 기둥) 뒤에 반복 그림을 수치 없는 표시용 버프 ssp_exhaust_vis 로 붙인다(경기 훅이 시작 애니 길이만큼 늦게)
     — 수치 버프 summoner_exhaust 에 바로 붙이면 시작 애니와 겹쳐 그려져서.
   · 등록 방식 = 「Summoner Spells」 모드와 같은 기본 챔피언 설정 병합(그 모드는 harpooner · 우리는 겹치지 않게 다른 챔피언)."""
import io, json, os
from PIL import Image
D = os.path.dirname(os.path.dirname(os.path.abspath(__file__))).replace(chr(92), '/')
SRC = D + '/../tfm2_battle_lab/assets/spellfx/'
MOD = 'tfm2_summoner_spells'
man = json.load(open(SRC + 'manifest.json', encoding='utf-8'))

# (태그, 원본 이름, 반복)  — 반복 = 버프가 붙어 있는 동안 계속
TAGS = [('pop_flash', 'flash', False), ('pop_heal', 'heal', False), ('pop_cleanse_in', 'cleanse_in', False), ('pop_barrier', 'barrier', False), ('pop_exhaust_in', 'exhaust_in', False),
        ('buff_barrier', 'barrier', True), ('buff_cleanse', 'cleanse', True), ('buff_ignite', 'ignite', True), ('buff_exhaust', 'exhaust', True), ('buff_ghost', 'ghost', True),
        # 12-09 텔레포트(계산기 그림 teleport·teleport_mark·teleport_land): 채널 = 시전자에 반복(표시용 버프 ssp_teleport_vis) · 목적지 = 아군/미니언에 반복(ssp_tp_mark_vis) 또는 좌표에 한 번씩(ssp_tp_mark_at) · 도착 = 떠난 자리·도착 자리 섬광(ssp_tp_land_at)
        ('pop_tp_land', 'teleport_land', False), ('pop_tp_mark', 'teleport_mark', False), ('buff_teleport', 'teleport', True), ('buff_tp_mark', 'teleport_mark', True)]
cells = []  # (태그, 프레임 이미지 목록, 프레임 시간)
for tag, nm, loop in TAGS:
    m = man[nm]; im = Image.open(SRC + m['file']).convert('RGBA')
    # ⚠게임은 이펙트를 일반 방식으로 그린다(앱은 빛 계열을 더하기로 그림) → 빛 계열은 밝기를 투명도로(어두운 부분 = 투명).
    #   12-02 1호기: 방어막 돔 안쪽 어두운 금색이 챔피언을 가렸다.
    if m.get('blend') == 'lighter':
        px = im.load()
        for yy in range(im.height):
            for xx in range(im.width):
                r, g, b, a = px[xx, yy]
                if a == 0: continue
                lum = max(r, g, b)
                na = 0 if lum < 70 else min(255, int((lum - 70) * 255 / 120))
                px[xx, yy] = (r, g, b, min(a, na))
    fw, fh, dy = m['fw'], m['fh'], m['dy']
    pad = abs(dy) * 2
    frames = []
    for k in range(m['n']):
        f = im.crop((k * fw, 0, (k + 1) * fw, fh))
        g = Image.new('RGBA', (fw, fh + pad))
        g.alpha_composite(f, (0, pad if dy > 0 else 0))  # dy>0 = 아래로 → 위에 여백 · dy<0 = 위로 → 아래에 여백
        frames.append(g)
    cells.append((tag, frames, round(1 / m['fps'], 4)))
# 12-02: 한 줄로 늘어놓으면 5164px 이 되어 1호기 게임 화면이 하얗게 멈춤(텍스처 가로 한도 4096 초과 — 추정) → 가로 MAXW 에서 줄바꿈
MAXW = 2048
pos = []; x = y = rowh = 0
for tag, fr, dur in cells:
    for f in fr:
        if x + f.width > MAXW: x = 0; y += rowh; rowh = 0
        pos.append((x, y)); x += f.width; rowh = max(rowh, f.height)
W = MAXW; H = y + rowh
sheet = Image.new('RGBA', (W, H)); anims = {}; k = 0
for tag, fr, dur in cells:
    out = []
    for f in fr:
        px_, py_ = pos[k]; k += 1
        sheet.alpha_composite(f, (px_, py_)); out.append({'duration': dur, 'data': {'x': float(px_), 'y': float(py_), 'w': float(f.width), 'h': float(f.height)}})
    anims[tag] = {'frames': out}
assert W <= 4096 and H <= 4096, (W, H)
os.makedirs(D + '/effects', exist_ok=True)
sheet.save(D + '/effects/fx#sheet.png')
io.open(D + '/effects/fx#anim.fanim', 'w', encoding='utf-8', newline='\n').write(json.dumps({'anims': anims}))
A = 'asset/%s/effects/fx' % MOD
view = {
    'view_effects': [{'type': 'Animation', 'name': 'ssp_' + t[4:], 'anim': A, 'tag': t, 'z': 1, 'is_follow': t != 'pop_flash'} for t, _, loop in TAGS if not loop]
                    + [{'type': 'Animation', 'name': n, 'anim': A, 'tag': t, 'z': 1, 'is_follow': False} for n, t in [('ssp_flash_at', 'pop_flash'), ('ssp_tp_land_at', 'pop_tp_land'), ('ssp_tp_mark_at', 'pop_tp_mark')]],
    'view_buffs': [{'type': 'Animated', 'name': n, 'anim': A, 'tag': t, 'z': 1, 'repeat': True} for t, n in
                   [('buff_ignite', 'summoner_ignite'), ('buff_exhaust', 'ssp_exhaust_vis'), ('buff_cleanse', 'ssp_cleanse_vis'), ('buff_ghost', 'summoner_ghost'), ('buff_barrier', 'summoner_barrier'),
                    ('buff_teleport', 'ssp_teleport_vis'), ('buff_tp_mark', 'ssp_tp_mark_vis')]],
}
os.makedirs(D + '/setting', exist_ok=True)
io.open(D + '/setting/ssp_view.data_champion', 'w', encoding='utf-8', newline='\n').write(json.dumps(view, ensure_ascii=False, indent=2))
# 병합 대상 = 기본 harpooner 설정(「Summoner Spells」 와 같음 · 12-02 1호기: swordman 은 「0/1 asset override applied」 = 그 경로 없음 — 추정)
ov = {'asset/base/setting/harpooner': {'remapping': 'asset/%s/setting/ssp_view' % MOD, 'type': 'merge'}}
io.open(D + '/mod.override_info', 'w', encoding='utf-8', newline='\n').write(json.dumps(ov, indent=2))
print('시트', sheet.size, '태그', list(anims), '→ effects/fx#sheet.png · setting/ssp_view.data_champion · mod.override_info')
