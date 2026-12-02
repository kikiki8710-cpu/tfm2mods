"""0.8.0b 상세전술 사람 결정 — promote_080.py 가 읽는다. 유저 승인분·이식 범위 유지 판단만 적는다.

유저 지시(12-03): 「그럼 전술 이식 먼저 해」 — 기존 전술을 0.8.0b 로 옮기는 범위만. 새 전술·빠진 사본 잇기·범위 확장은 넣지 않는다.
"""
DECISIONS = {
    # G6: 구 ea6332(빈 아군 목록 갈래의 +200)는 0.8.0b 1121b30 에서 경제 배율 뒤 한 자리(0x1121f59)로 합쳐졌다 —
    # 남은 창(extra_c007@0xea6430 → 0x1121f59)이 두 갈래를 다 지나므로 이 창은 삭제해도 효과 범위가 같다(re/G6.md #38).
    'extra_c007@0xea6332': 'drop',
}
NEW_SITES = []
FIELD_FIX = {}
KNOB_FIX = {}
NEW_KNOB_SITES = []
TACTIC_FIX = {
    # 추적기 「게임이 기본값 60→0 으로 바꿈」은 정렬 오류(104ba30 의 adc rcx,0 에 맞춤) — 0.8.0b 14자리 모두 add …,0x3c(re/G5.md 발견 1).
    # 초안이 default 0 을 들고 와 기본값 등가 검사 12창 불일치(값 0x3c 차)로 드러났다 → 0.7.4 값 60 으로 되돌림.
    'movement_skill_period_margin': {'default': 60},
}
NEW_TACTICS = []
# add_windows(판정 JSON) 중 승격할 것 — 이식에 필요한 사본(인라인으로 갈라진 같은 판단)만. 전술 id 목록.
#  - basic_trade_hp_divisor: 구 창 하나가 117bec0(옛 식)·117af50(새 식 · 1타 갈래)로 갈림 — 0.7.4 와 같은 범위를 덮으려면 둘 다(re/G1.md)
#  - shared_battle_role_markers: f16e60 의 2차 순회 — 1차 창만 잡으면 2차에서 원래 문턱이 같은 장면을 다시 붙인다(re/G2.md #47)
#  - movement_skill_period_margin: f5d920 이 처리기 본체 3개에 인라인 — 0.7.4 Caller 사례(ret fe6476·fed7f3·fef9a2)의 후신(re/G5.md #69)
ADD_WINDOWS_OK = {'basic_trade_hp_divisor', 'shared_battle_role_markers', 'movement_skill_period_margin'}
