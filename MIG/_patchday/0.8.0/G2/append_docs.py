import os
R = r'F:\claude\tfm2\.claude\worktrees\counterparty-swap-mechanics-341dd8\mods_report'

IGL03 = r'''

## [2026-12-09] 0.8.0 정식 마이그(G2) — 타이틀 상태 재배치 · 데모 sim 자리 분리 · 공용 replay_patch 를 못 고침
- 증상: 재핀 엔진이 타이틀 계열 10엔트리를 전부 FAIL(TITLE_UPDATE·DROP_SIM·DROP_DRAW_STATE·호출부 4·vtable 2). 원인 = 타이틀 상태 구조가 통째로 재배치(sim 0x2c50→0x30 이 맨 앞으로 · 그리기 상태 0x590→0x4120)돼 지문이 안 맞음.
- 시도→결과: 「SIM_STEP 과 DRAW_UPDATE 를 둘 다 부르는 함수」 조건으로 유일 후보 → 타이틀 상태 변위 사용 횟수가 1:1 로 맞아 확정. 나머지는 그 함수 안 호출 순서로 따라감.
- ★함정: 그리기 상태가 0x440→0x458 로 커지면서 데모 출력 안 sim 위치가 `DRAW_SIZE` 바로 뒤(0x458)가 아니라 **16 정렬 0x460** 이 됐다(BUILD_DEMO `add rcx,0x460`). 예전 코드는 sim 위치 = DRAW_SIZE 라는 암묵 가정을 썼다 → 새 상수 `DEMO_SIM` 으로 분리. 교훈: **크기 상수와 위치 상수를 같은 이름으로 겸용하지 말 것**(크기가 정렬 경계를 넘으면 갈라진다).
- ★함정: KEEP_ARENA_VIEW 원본 명령이 7B(`49 8b 86 disp32`) → 8B(`49 8b 84 24 disp32` · r12 기반이라 SIB). 원본 복사·복귀 주소가 길이에서 계산되므로 바이트열만 바꾸면 된다 — 레지스터가 바뀌어도 스텁은 원본을 그대로 실행.
- ★과정 실패(범위 충돌): 리플레이 가져오기가 `#[path]` 로 쓰는 `tfm2_battle_lab/lab/src/replay_patch.rs` 의 MRD 오프셋(+0x10)을 원본에서 못 고쳤다 — battle_lab 이 같은 날 「0.8.0 베타로 이어서」 고정 중. 빌드는 격리 사본(F:\cache\g2_080_src)에서 했다. **원본 트리 그대로 빌드하면 리플레이 가져오기가 틀린 자리에 씀**(seed 를 0.8.0 의 팀 id 칸에) → 메인이 replay_patch 반영을 정하기 전엔 원본 빌드 금지.
- 검증 상태: 기대 바이트 19개 신 exe 일치 · check PASS 33. 인게임 미검증(1호기 확인 항목 = RE\2026-12-09_0.8.0-재핀판정.md · 03 아래 목록).
- 1호기 확인: ①타이틀 시험 전투 열림(`arena title entry scene=Some(3)` · `arena installed`) ②챔피언 고름 반영 ③미니언 끄기 로그(`arena minion waves disabled`) ④레벨 올리기·쿨 초기화 ⑤카메라·재생 한도(화면 유지) ⑥Replay 모드 목록 표시·재생·일시정지 해제 ⑦가져오기(사본 빌드로만).
'''

BL03 = r'''

## [2026-12-09] 0.8.0 정식 마이그(G2) — 베타 고정 작업과 충돌 · 격리 사본에서만 마이그 · 추정 오프셋 다수
- 상황: 같은 날 15:07 커밋 3ef474b 가 DEFAULT_EXE 를 0.8.0b 실행 폴더에 고정(유저 「원래 0.8.0 베타로 이어서」)했고 12-09 probe/spells 텔레포트 이식이 그 위에서 진행 중. 원본을 0.8.0 으로 바꾸면 그 작업이 깨진다.
- 결정: 원본·원본 매니페스트는 그대로, **F:\cache\g2_080_src 사본**(lab·app·assets·sdk·매니페스트)에서 repin·수정·빌드(G2 `iso.py` 가 repin/mig_verify 의 ROOT·MIG_MANIFEST_DIR 를 사본으로 돌림). 원본 반영은 메인 판단.
- 실패 1: 사본에 `assets\` 를 안 옮겨 app 빌드가 include_bytes! 로 실패 → robocopy 추가. 교훈: 사본 빌드는 `#[path]`·include_bytes! 의 상대 경로 대상까지 함께 옮길 것.
- 실패 2(도구 함정): 미판정 엔트리(probe:266)를 그대로 두고 `mig_verify rebase` 를 돌리자 **신 exe 의 옛 주소 바이트(엉뚱한 함수 중간)를 채록해 check 가 거짓 PASS**. → 그 엔트리 bytes 를 0.8.0b 값으로 되돌려 STALE 1 로 정직하게 표시. 교훈: **rebase 는 미판정 엔트리가 없을 때만**, 있으면 rebase 뒤 그 엔트리를 되돌릴 것.
- 엔진 오답 1: FRAME_DROP 엔진값 0xd51690 은 동형 299B 중 콜리 하나가 다른 쪽. 콜리 3개 매핑으로 0x34fe940 채택.
- 남은 위험: DB·ClientData 일부 오프셋이 「연속 배치 가정」 추정이고, 12-09 probe 칸 5개 함수가 EDITED 라 인자 계약 미검증. 계산기 결과를 0.8.0 게임 리플레이와 대조(오라클)하기 전엔 「동작함」이라 말하지 말 것.
'''

BL02 = r'''

### 0.8.0 정식 검증 항목 (2026-12-09 G2 · 사본 빌드 기준)
| 항목 | 방법 | 상태 |
|---|---|---|
| 게이트(크기·스탬프·SizeOfImage) | 정식 exe 로 계산기 실행 시 거부 안 함 | 미검증 |
| DB 해독(DB_LIVE·PRE·PATCH·REPLAYS 추정치) | 세이브 열기 → 리플레이 목록·챔피언 이름이 나오는지 | 미검증 |
| 재시뮬(ClientData CI/GS/ITEM 추정치) | 리플레이 1건 재시뮬 → 게임 결과(승자·틱·킬)와 일치 | 미검증 |
| MRD +0x10 · replay_patch | export → ingame_lab 가져오기 해시 일치 | 미검증 |
| probe 12-09 칸(EDITED 함수) | LAB_BP 로 켜고 신호 수·값 범위가 0.8.0b 와 비슷한지 | 미검증 |
'''

for rel, txt in (('tfm2_ingame_lab\\03_시행착오.md', IGL03), ('tfm2_battle_lab\\03_시행착오.md', BL03), ('tfm2_battle_lab\\02_구현정보.md', BL02)):
    p = os.path.join(R, rel)
    raw = open(p, 'rb').read()
    crlf = b'\r\n' in raw
    t = txt.replace('\n', '\r\n') if crlf else txt
    if not raw.endswith(b'\n'):
        t = ('\r\n' if crlf else '\n') + t
    open(p, 'ab').write(t.encode('utf-8'))
    print(rel, 'appended', 'crlf' if crlf else 'lf')

# 제어문자 스캔
for rel in ('tfm2_ingame_lab\\03_시행착오.md', 'tfm2_battle_lab\\03_시행착오.md', 'tfm2_battle_lab\\02_구현정보.md',
            'tfm2_ingame_lab\\RE\\2026-12-09_0.8.0-재핀판정.md', 'tfm2_battle_lab\\RE\\2026-12-09_0.8.0-재핀판정.md'):
    s = open(os.path.join(R, rel), encoding='utf-8').read()
    bad = [hex(ord(c)) for c in s if ord(c) < 32 and c not in '\r\n\t']
    print(rel, 'ctrl', len(bad), bad[:5])
