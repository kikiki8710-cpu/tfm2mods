"""0.7.3 상세전술 사람 결정 (promote_073.py 가 읽는다 · 2026-11-18)

0.7.2 회차의 TACTIC_FIX(설명 보강)·NEW_TACTICS(새 전술 4)는 0.7.2 targets 에 이미 들어가 초안이 승계한다 — 여기 다시 적지 않는다.
창 판정 = re/G1~G3.json. 삭제·의미 변경·신규는 유저 승인 뒤에만 여기에 적는다.
"""

DECISIONS = {}

# 창 필드 보정 — gen_sites 검증에서 메인이 찾은 것(판정 JSON 원문은 고치지 않는다). 창 이름 → {필드: 값}
FIELD_FIX = {}

# 노브 정의 보정(전술 id → 필드)
KNOB_FIX = {}

# 전술 정의 보정(extras · 유저 승인분)
TACTIC_FIX = {}

# 새 전술(유저 승인분)
NEW_TACTICS = []

# 새 extra 창
NEW_SITES = []

# 노브 새 창 [(knob id, site dict, subject dict)]
NEW_KNOB_SITES = []
