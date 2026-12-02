# G3 0.8.0b — 02 검증표에 0.8.0b 확인 항목 추가(워크트리 mods_report)
import os
W = r'F:\claude\tfm2\.claude\worktrees\counterparty-swap-mechanics-341dd8\mods_report'
ADD = {
'tfm2_champ_pos_lock': '''
## 0.8.0b 마이그 (2026-12-02 · 묶음 G3) — 인게임 미검증
- 재핀 4: POS_MASK 0x1a5aff0(★분석 문서의 0x1a4ed80 아님 · 진입 13B) · SELECT_SWAP 0x2833b50 · PICK_CLICK 0x23be330 · SWAP_CONFIRM 0x23bebf0. cdb 로컬: ban_count 0x730 · two_phase 0x743 · banpick_style 0x74a · avail len 0xefe8 / cap 0xefd8. 근거 = `RE\\2026-12-02_0.8.0b-재핀판정.md`.
- v0.7.9(AI 밴 게이트) 상태 그대로 마이그 · SDK ai.rs/ai_ctx.rs 0.8.0 동일(시그니처 불변).

| # | 0.8.0b 확인 항목 | 기대 | 결과 |
|---|---|---|---|
| 1 | `hookA(pos_mask) 설치 OK @…` (13B 트램폴린) | 설치 OK · 크래시 없음 | ⬜ |
| 2 | 배경 경기 `aipos` 맞춤 5/5 비율 | 0.7.4 수준(전부 5/5) — 떨어지면 position_rules(0x213d0d0) 직접 경로 영향 | ⬜ |
| 3 | `룰 raw: style= ban_opt= two_phase= avail=` | 설정 화면 값과 일치(클래식 0/피어리스 1/하드 2) | ⬜ |
| 4 | 자동 스왑·스왑 확정 차단·픽 클릭 차단 | 0.7.4 와 같음 | ⬜ |
| 5 | v0.7.9 AI 밴 게이트(cfg ai_ban_gate=1) | 상대가 못 고르는 후보 밴 안 함(02 v0.7.9 절 검증표) | ⬜ |
''',
'tfm2_level_cap': '''
## 0.8.0b 마이그 (2026-12-02 · 묶음 G3) — 인게임 미검증
- RVA_LEN_LOAD 0x1b690fa(베이스 r14 · ORIG/스텁 인코딩 r14 판) · RVA_UI_CMP 0x98396b(rax 그대로). 근거 = `RE\\2026-12-02_0.8.0b-재핀판정.md`.

| # | 0.8.0b 확인 항목 | 기대 | 결과 |
|---|---|---|---|
| 1 | 두 사이트 `hooked @…` (byte mismatch 없음) | 2/2 | ⬜ |
| 2 | 레벨 13+ 레벨업·경험치 막대 | 정상 · PATCH_COUNT 증가 | ⬜ |
''',
'banpick_view_plus': '''
## 0.8.0b 마이그 (2026-12-02 · 묶음 G3) — 인게임 미검증
- 재핀 28(IMG_COLOR 0x2ecd4e0 정정) · layout.ui `#broadcast_skip` 추가 · ui_kit draft_scene UPDATE 0x2926c60 · client_db 씬 태그 7. 근거 = `RE\\2026-12-02_0.8.0b-재핀판정.md`·`…-ui_kit.md`.

| # | 0.8.0b 확인 항목 | 기대 | 결과 |
|---|---|---|---|
| 1 | showcase_log 훅 A/B/C 설치 · `geom slots` SKIP 없음 | OK | ⬜ |
| 2 | 밴/픽 카드 일러·컷·지그재그·색(IMG_COLOR) | 0.7.4 와 같음 | ⬜ |
| 3 | 스왑 단계 인식(draft_scene) | phase 7 인식 | ⬜ |
| 4 | 헤더 broadcast_skip 버튼(방송/관전 모드) | 위임 버튼과 안 겹침 · 원본처럼 동작 | ⬜ |
''',
}
for mod, text in ADD.items():
    p = os.path.join(W, mod, '02_구현정보.md')
    b = open(p, 'rb').read()
    nl = '\r\n' if b.count(b'\r\n') > b.count(b'\n') // 2 else '\n'
    t = text.replace('\n', nl)
    if not b.endswith(nl.encode()): t = nl + t
    open(p, 'ab').write(t.encode('utf-8'))
    print(mod, 'appended', len(t))
