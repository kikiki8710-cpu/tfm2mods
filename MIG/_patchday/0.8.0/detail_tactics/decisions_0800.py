"""0.8.0 정식 상세전술 사람 결정 — promote_0800.py 가 읽는다. 이식 범위 유지 판단·판정 승인만 적는다.

범위 = 0.8.0b v0.3.1(전술 106) 을 정식 0.8.0 으로 옮기는 것만. 새 후보(new_candidates)·표 밖 사본·0.8.0b 에서 뺀 경로는 넣지 않는다.
근거 = re/G1~G6.md·json (창 판정 원문은 mods_report/tfm2_detail_tactics/RE/2026-12-09_0.8.0-창판정_G*.md).
"""
DECISIONS = {
    # G1 #97: 구 add r12 창 → 신 W1@0x11ecbfb(판정 fix) · W2(add_windows) · W3(MOVED) 로 재설계 — CHANGED 창은 fix 그대로 쓴다.
    'extra_n010@0xfa5301': 'keep',
    # G1 #94: game_finish.rs 가 신 exe 에서 통째로 사라짐(Location 0건 · 600² 상수 2→1곳, 남은 곳은 defense_nexus 의 다른 판단).
    'enemy_base_allies_radius': 'unsupported:0.8.0 에서 게임이 이 판단(적 본진 근처 아군 600 반경 집계)을 없앴습니다',
}
NEW_SITES = []
FIELD_FIX = {}
KNOB_FIX = {}
NEW_KNOB_SITES = []
TACTIC_FIX = {}
NEW_TACTICS = []
# 판정 drop_windows 승인 — 사본이 남은 창 하나로 합쳐졌거나(함수 통합) 인라인 사본이 사라진 경우뿐(효과 범위 유지).
#  - structure_skill_bonus: 구 두 갈래가 0x126c1b1 한 곳으로 합쳐짐(re/G1.md #59)
#  - battle_skill_safety_margin: 호출자 3→2, 창이 함수 안이라 남은 창이 덮음(re/G2.md)
#  - chase_speed_ratio: lite_battle 통합 본체 0x1277620 로 합쳐짐(re/G5.md)
#  - boss_respawn_wait_seconds: 12279d0 한 곳으로 모임(re/G5.md)
#  - movement_skill_period_margin: 구 처리기 인라인 8곳 소멸 → 1173000 사본 2곳(add_windows)으로 대체(re/G5.md #69)
#  - boss_poke_damage_factor: 제네릭 1106430 하나로 통합(re/G6.md)
DROP_WINDOWS_OK = {'structure_skill_bonus', 'battle_skill_safety_margin', 'chase_speed_ratio',
                   'boss_respawn_wait_seconds', 'movement_skill_period_margin', 'boss_poke_damage_factor'}
# 판정 add_windows 승인 — 이식에 필요한 사본(인라인으로 갈라진 같은 판단)만.
#  - ambush_engage_radius: 적 순회가 5번 풀려 인라인 — 첫 창만 잡으면 나머지 4명은 원래 반경(re/G3.md)
#  - movement_skill_period_margin: 위 drop 의 대체 2곳(re/G5.md)
#  - champion_ultimate_waste_penalty: 재설계 W2(디버그 on 경로 r8 재적재 직후 · re/G1.md #97)
# ⚠ #69 Around 경로(ret 0x10045ca)는 0.8.0b 에서 유저 결정으로 뺀 경로의 후신 — 그대로 뺀다.
ADD_WINDOWS_OK = {'ambush_engage_radius', 'movement_skill_period_margin', 'champion_ultimate_waste_penalty'}
