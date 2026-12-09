# REPORT 03(0.8.0 정식 절) · 02(검증 항목) 덧붙이기 — 2026-12-09 · 이미 있으면 건너뜀
import os
REP = os.path.join('F:' + chr(92), 'claude', 'tfm2', '.claude', 'worktrees', 'counterparty-swap-mechanics-341dd8', 'mods_report')
MARK = '0.8.0 정식'

ADD = {
('tfm2_comptest_unlock', '03_시행착오.md'): """
## 0.8.0 정식 마이그 (2026-12-09 · G1 · RE = `RE\\2026-12-09_0.8.0-재핀판정.md` · 인게임 미검증)
- **정렬값도 틀릴 수 있다 — DRIVE_RESUME.** 신 DRIVE 는 스틸 2명령 바로 뒤에 `mov [rbp+0x17fa0],-1`(11B)이 새로 생겼다. 정렬기는 구 다음 명령(`[rbp+0x458]`)의 짝(`[rbp+0x478]`, 0xc2a0a8)을 RESUME 로 냈는데, 거기로 복귀하면 새 초기화가 빠진다. 규칙은 「RESUME = 스틸 직후(DRIVE+스틸 길이)」 하나뿐이다 → 0xc2a09d. 매 회차 진입부 디스어셈을 눈으로 볼 것.
- **즉값 크기 변화는 변위 대조(`pd.py`)로 안 보인다 — CMD_STRIDE.** 커맨드 Vec 원소가 0x1e90→0x1ea0 으로 커졌는데 disp 가 아니라 `imul`/`mov r8d` 즉값이라 posdiff 는 0 을 냈다. 틀리면 병렬 시드 소금·match_register 가 원소 경계를 어긋나 읽는다(조용한 고장). 훅 함수 쌍엔 `imd.py`(즉값 대조)도 같이 돌리고, 전역 `imul r,r,<stride>` 건수(434→0 / 0→447)로 확정했다.
- **서버 INLINE 2곳(:147·:137)과 :110 은 이번에도 엔진 오답.** 셋 다 정렬값 + 문맥 시그 전역 1히트로 확정. no_stamina_cost 는 반대로 엔진이 맞았고 시그가 바뀐 이유는 스태미나 필드 이동(+0x768→+0x618)이었다 — 「구 시그 0히트 = 엔진 오답」으로 읽지 말 것.
- **0.8.0b 에서 갈라졌던 LOADER 사본이 다시 하나로 합쳐졌다(0x3c8840).** 사본 분기는 버전마다 생기고 없어진다 — 「모드마다 다른 값」 결론을 다음 회차로 넘기지 말고 매번 LEA→call 로 다시 판정.
- DRIVE 프레임 0x181d8→0x18298(+0xc0). shim p4 는 frame−8 규칙 유지(0x18290). 구 0x181d0 은 신에서 xmm7 저장칸이라 그대로 두면 엉뚱한 값이 드라이버 인자로 간다.
""",
('tfm2_elemental_serpen', '03_시행착오.md'): """
## 0.8.0 정식 (2026-12-09 · G1 · RE = `RE\\2026-12-09_0.8.0-재핀판정.md` · 인게임 미검증)
- **RET_C 는 엔진값·정렬값 둘 다 오답이었다.** 공용 헬퍼(0x260d6d0→0x2761cc0)가 5.6KB→22KB 로 커져 오프셋 가정이 전부 깨졌다. 헬퍼 안 LAUNCHER E8 콜이 구·신 각 1개뿐이라는 사실(+셋업 `lea rcx; movzx edx; mov r8; xor r9d` 동형)로 확정 → 0x27662a6. RET 계열은 「함수 안 LAUNCHER 콜 전수 대응」이 정공법이고 정렬값은 참고만.
- **RET_D 엔진 오답(같은 오프셋 가정).** RPLY3 가 19.5KB→29KB 로 커졌는데 엔진은 같은 오프셋을 냈다. 역시 RPLY3 안 LAUNCHER 콜 1=1 로 확정.
- **MOBATICK 엔진 FAIL → 문자열 앵커 + vtable 이웃 슬롯으로 확정.** 「game_core::simulation::game」 LEA 를 가진 함수는 구·신 각 1개. 형제 tick 후보(콜리 투표 2·3위)는 다른 vtable 에 있어 이웃 7슬롯 대조로 갈린다. G4 와 독립 판정(같은 값이면 교차 확인).
- **SPAWN_HOOKS[0] 는 패닉 Location 줄·열로 갈랐다.** `[rcx+0x28]` 단독 진입 형이 둘(0xe7a7a0·0xe7b620)인데 data.rs 줄이 +155 로 일정하게 밀리고 열(55/40)이 그대로인 쪽이 정답.
- World 고대역 +0x18 · Player +0xc0 · game_view tick +0x18 — 프롤로그 검증을 통과하는 자리라 RVA 만 고치면 조용히 죽는다(0.8.0b 교훈 재확인).
""",
('tfm2_comptest_unlock', '02_구현정보.md'): """
### 검증 항목 (0.8.0 정식 · 2026-12-09 · ⬜ = 1호기 미확인)
| 항목 | 방법 | 상태 |
|---|---|---|
| DRIVE 프레임 +0xc0 · 새 RESUME(+0x13) | `[par] drive mid-hook 0xc2a08a (19B)` · 병렬 5경기 전량 완주·기록 · 크래시 0 | ⬜ |
| ★CMD_STRIDE 0x1ea0 | 병렬 5경기 점수·결과가 전부 서로 다름(시드 소금이 원소마다 들어감) | ⬜ |
| G_* World +0x18 | 경기 중 현황판 킬스코어가 오름 · 결과와 일치 | ⬜ |
| 서버 패치 3곳·dr_inline_d | 6회 이상 연속 · 스태미나 불변 · 5v5 버튼 일일 제한 없음 | ⬜ |
| 다시보기 재현(PLAYER_STRIDE 0x1a8 불변) | `[rply3] → 저장 시점 선수 N명으로 교체` · 결과 원 경기와 같음 | ⬜ |
""",
('tfm2_elemental_serpen', '02_구현정보.md'): """
### 검증 항목 (0.8.0 정식 · 2026-12-09 · ⬜ = 1호기 미확인)
| 항목 | 방법 | 상태 |
|---|---|---|
| MOBATICK 0x1c0da30 | `◆킬적립★` · 장로 `☠처형` 실제 발화(설치 로그만으론 부족) | ⬜ |
| RET 4곳(C·D 재판정) | `RET 검증 4/4 OK` · 다시보기·중계에서 `★★재생경기 선택 포착` | ⬜ |
| SPAWN_HOOKS 2개 | 웨이브 속성 색(회색 아님) · 스폰 로그 | ⬜ |
| World +0x18 · Player +0xc0 | 처치 팀 귀속·스택 툴팁 · 킬 점수 대시보드 | ⬜ |
| VIEW_TICK_REL 0x2e8 | 다시보기 장로 타이머가 재생 속도와 같이 감소 | ⬜ |
""",
}
for (mod, fn), text in ADD.items():
    p = os.path.join(REP, mod, fn)
    cur = open(p, encoding='utf-8').read()
    head = text.strip().splitlines()[0]
    if head in cur:
        print('skip', p); continue
    bad = [c for c in text if ord(c) < 32 and c not in '\n\t']
    assert not bad, (p, bad)
    with open(p, 'a', encoding='utf-8', newline='\n') as f:
        f.write(('' if cur.endswith('\n') else '\n') + text)
    print('appended', p)
