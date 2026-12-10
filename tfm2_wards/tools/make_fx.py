# -*- coding: utf-8 -*-
"""와드 그림(art/out/ward_blue.png·ward_red.png · 23×23) → 게임 이펙트 시트(effects/fx#sheet.png + fx#anim.fanim)
   + 이펙트 등록(setting/ward_view.data_champion) + mod.override_info.
   실행: & F:\\claude\\tfm2mods\\tfm2_inhibitor\\art\\py310\\python.exe -X utf8 tools/make_fx.py
   · 게임은 좌표 이펙트의 프레임 가운데를 그 좌표에 그린다고 본다(소환사 주문 텔레포트 표시 ssp_tp_mark_at 과 같음)
     → 프레임 = 23×50, 그림 바닥 줄이 프레임 가운데(25)에 오게 위에 붙인다 = 와드가 그 칸 가운데에 서 있게.
   · 한 장 정지 그림 · LoopAnimation → 경기 훅이 와드를 박을 때 수명(틱)만큼 한 번 띄운다. 일찍 사라진 와드는 fog.rs 가 인스턴스 max_time 을 0 으로.
   · 등록 = 기본 챔피언 설정에 병합. ⚠병합은 배열을 통째로 바꾼다(MEM tfm2-asset-override-merge) → 소환사 주문 모드(harpooner)와 겹치지 않게
     view_effects 가 원래 없는 crossbowman(0.7.3 번들 추출본 기준 · 0.8.0 에서도 없다고 추정)에 붙인다."""
import io, json, os
from PIL import Image
D = os.path.dirname(os.path.dirname(os.path.abspath(__file__))).replace(chr(92), '/')
MOD = 'tfm2_wards'
FW, FH, FOOT = 23, 50, 25
# 12-10 유저: 부시 안 와드는 부시 안 챔피언처럼 반투명
frames = []
for team in ('blue', 'red'):
    s = Image.open(D + '/art/out/ward_%s.png' % team).convert('RGBA')
    assert s.size == (23, 23), s.size
    f = Image.new('RGBA', (FW, FH)); f.alpha_composite(s, (0, FOOT - s.height)); frames.append((team, f))
    # 반투명 = 알파 50%. 와드마다 수명만큼 한 번만 띄우므로(LoopAnimation) 겹침이 없다
    r, g, b, a = f.split(); frames.append((team + '_bush', Image.merge('RGBA', (r, g, b, a.point(lambda v: int(v * 0.5))))))
sheet = Image.new('RGBA', (FW * len(frames), FH)); anims = {}
def fr(k, dur): return {'duration': dur, 'data': {'x': float(k * FW), 'y': 0.0, 'w': float(FW), 'h': float(FH)}}
for k, (team, f) in enumerate(frames):
    sheet.alpha_composite(f, (k * FW, 0))
    # 반투명 그림은 겹치면 진해진다 — 1초마다 새로 띄울 때 앞 그림과 0.05초 겹치는 동안 불투명하게 보였다(12-10 유저: 부시 와드가 매초 첫 순간 원래 그림).
    #   → 반투명은 1.0초 그림 + 0.05초 빈 프레임: 겹치는 동안 앞 그림은 비어 있다. 불투명은 겹쳐도 같아 그대로 1.05초.
    anims['ward_' + team] = {'frames': [fr(k, 1.0)]}  # 반복 재생(LoopAnimation)이라 길이는 상관없음
os.makedirs(D + '/effects', exist_ok=True)
sheet.save(D + '/effects/fx#sheet.png')
io.open(D + '/effects/fx#anim.fanim', 'w', encoding='utf-8', newline='\n').write(json.dumps({'anims': anims}))
A = 'asset/%s/effects/fx' % MOD
# LoopAnimation = 띄울 때 준 time(틱)만큼 반복해서 떠 있다(time<=0 이면 안 뜸) — RE\2026-12-10_화면-이펙트-재생구조.md
#   (Animation 을 1초마다 다시 띄우던 방식은 화면 시계가 f32 로 1/60 을 더해 60틱이 0.9999997초 → 매번 몇 틱 겹쳐 반투명이 깜빡였다)
view = {'view_effects': [{'type': 'LoopAnimation', 'name': 'ward_%s_at' % t, 'anim': A, 'tag': 'ward_' + t, 'z': 1, 'is_follow': False} for t, _ in frames]}
os.makedirs(D + '/setting', exist_ok=True)
io.open(D + '/setting/ward_view.data_champion', 'w', encoding='utf-8', newline='\n').write(json.dumps(view, ensure_ascii=False, indent=2))
ov = {'asset/base/setting/crossbowman': {'remapping': 'asset/%s/setting/ward_view' % MOD, 'type': 'merge'}}
io.open(D + '/mod.override_info', 'w', encoding='utf-8', newline='\n').write(json.dumps(ov, indent=2))
print('시트', sheet.size, '태그', list(anims))
