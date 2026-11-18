# 패치날 요약 — 0.7.3

> 생성 2026-11-18 12:20:59 · `MIG\patchday\run_patchday.py` · 전체 소요 371s · 출력 = `F:\claude\tfm2mods\MIG\_patchday\0.7.3`

## 0. 버전

| | 기준(구) | 신 |
|---|---|---|
| 라벨 | 0.7.2 | **0.7.3** |
| sha256 | `4B324F3127953A67EE1972F0D8CEB0673BB4FACCAAB530F0538DA64DD70319FB` | `629609B59BA96A918FBAD40BA7BC5694A31A28F8E9FCCF3EC3E7156DF4CFD846` |
| 크기 | 94603776 B | 94547968 B |
| exe | `F:\claude\tfm2\tfm2_0.7.2\TeamfightManager2.exe` | `F:\claude\tfm2\tfm2_0.7.3\TeamfightManager2.exe` |
| base_version.txt | — | `0.7.3` (C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2\mod-sdk-stable\base_version.txt) |

## 1. 단계 결과

| # | 단계 | 결과 | 종료코드 | 소요 | 메모 | 로그 |
|---|---|---|---|---|---|---|
| 0 | detect | 정상 | 0 | 0.3s | 0.7.2 → 0.7.3 · sha 629609B59BA96A91 · 94547968 B | [log](logs/00_detect.log) |
| 1 | backup | 정상 | 0 | 3.3s | TeamfightManager2.exe: 복사 완료 94547968 B · sha 629609B59BA96A91 / bundle.game_data: 복사 완료 1156772372 B · sha 3C5EE40806118706 | [log](logs/01_backup.log) |
| 2 | fnindex | 정상 | 0 | 46.0s | 기준 _fnidx_072.pkl: 검증 통과 — 메타 경로 sha 일치 · 경계 167313/167313 일치 · skel 표본 48 일치 / 생성 후 검증: 메타 경로 sha 일치 · 경계 166983/166983 일치 · skel 표본 48 일치 | [log](logs/02_fnindex.log) |
| 3 | callgraph | 정상 | 0 | 31.7s | 기준 _cg_072.pkl: 검증 통과 — callee 147611개 · 표본 40 일치 / 생성 후 검증: callee 147467개 · 표본 40 일치 | [log](logs/03_callgraph.log) |
| 4 | aidiff | 정상·검토 필요 | 0 | 159.3s | EDITED 1 · MERGED 0 · 사라짐 0 · 새로 생김 0 | [log](logs/04_aidiff.log) |
| 5 | check | 정상·검토 필요 | 1 | 0.2s | STALE·INVALID 491 (모드 12개 중 9개) | [log](logs/05_check.log) |
| 6 | repin | 정상·검토 필요 | 0 | 78.6s | 대상 491 · 엔진 해결 482 · 실패 9 · 사람 판정 필요 24(apply 대상 16 + 생성물 모드 8) · 동형 클론 주의 10 | [log](logs/06_repin.log) |
| 7 | offsets | 정상·검토 필요 | 1 | 1.1s | 변화 4개 모드 · 6개 함수 (기준 = repin_map.aligned.json) | [log](logs/07_offsets.log) |
| 8 | detail_tactics | 정상·검토 필요 | 1 | 50.3s | 검토 필요 항목 있음(정상) · 전술 AUTO 88 · REVIEW 16 · 창 227(자동 190) · 기본값 변경 전술 0 | [log](logs/08_detail_tactics.log) |
| 9 | addrbook | 건너뜀 |  | 0.0s | --skip |  |
| 10 | summary | 정상 | 0 | 0s | SUMMARY.md |  |

## 2. AI 판단계층 (aidiff)

- ★**EDITED 1개** · MERGED 0 · SHIFTED 35 · IDENTICAL 895 · 사라짐 0 · 새로 생김 0 → 전문 [aidiff.md](aidiff.md)
  - `game-ai\src\action_score.rs` `0x11525a0`→`0x11d8730`

## 3. 매니페스트 STALE (mig_verify check)

| 모드 | PASS | STALE·INVALID | (INVALID) |
|---|---|---|---|
| tfm2_level_cap | 0 | **2** |  |
| tfm2_champion_exclude | 0 | **1** |  |
| banpick_view_plus | 8 | **20** |  |
| tfm2_comptest_unlock | 3 | **69** |  |
| tfm2_elemental_serpen | 1 | **17** |  |
| tfm2_champ_pos_lock | 0 | **4** |  |
| training_view_plus | 0 | 0 |  |
| facility_view_plus | 0 | 0 |  |
| custom_tier_assignment | 0 | 0 |  |
| tfm2_detail_tactics | 0 | **357** |  |
| tfm2_transfer_fix | 0 | **10** |  |
| ui_kit | 0 | **11** |  |

합계 STALE·INVALID = **491** · 전문 [log](logs/05_check.log)

## 4. 재핀 계획 (repin plan + sitealign) — ★apply 안 함

- 대상 491 · 엔진 해결 482 · 실패 9 · 사람 판정 필요 24 (실패 + sitealign AGREE 아님 + 함수시작 WEAK) · 동형 클론 주의 10 · 파일 [repin_map.aligned.json](repin_map.aligned.json)
  - ★**repin apply 대상 사람 판정 = 16건** (아래 표 전부) · 생성물 모드 8건(tfm2_detail_tactics)은 **repin 판정 불필요** — sites.rs 가 생성물이라 6절 상세전술(③ track_update)·④ migrate_targets 가 따로 추적한다(참고용으로만 repin_review.md 뒤쪽에 둔다)
- 엔진 판별 종류: BYTES_UNIQUE=405, MID_OWNER_UNIQUE=30, MID_OWNER_HEAD_UNIQUE=15, FN_UNIQUE=13, FAIL=9, MID_OWNER_CG_MULTI=5, MID_OWNER_CG_NONE=5, FN_HEAD_UNIQUE=5, MID_OWNER_CG_MULTI_caller=4
- sitealign(함수 중간 사이트): AGREE=401, DISAGREE_EXACT=5, DISAGREE_LOOSE=1, DISAGREE_WLOOSE=2, DISAGREE_WLOOSE_GAP=3, DISAGREE_WMNEM=1, FAIL_OWNER=1, NO_ALIGN=1
- 함수시작 교차검증(콜러 수·callee 사영·size 비 2/3, [repin_fncheck.json](repin_fncheck.json)): CLONE=10, STRONG=45, WEAK=1
- ⚠「사람 판정 필요」 밖(AGREE·STRONG)도 **후보**다 — apply 전 MIG\README 0.6.0 절 규칙으로 최종 확정.

| 모드 | 대상 | 해결 | 실패 | 정렬 AGREE | 함수 WEAK | 클론 | 사람 판정 |
|---|---|---|---|---|---|---|---|
| tfm2_level_cap | 2 | 2 | 0 | 2 | 0 | 0 | 0 |
| tfm2_champion_exclude | 1 | 1 | 0 | 0 | 0 | 0 | 0 |
| banpick_view_plus | 20 | 20 | 0 | 6 | 1 | 1 | **1** |
| tfm2_comptest_unlock | 69 | 66 | 3 | 36 | 0 | 3 | **7** |
| tfm2_elemental_serpen | 17 | 15 | 2 | 2 | 0 | 1 | **4** |
| tfm2_champ_pos_lock | 4 | 4 | 0 | 0 | 0 | 0 | 0 |
| training_view_plus | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| facility_view_plus | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| custom_tier_assignment | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| tfm2_detail_tactics (생성물 — ③④, apply 안 함) | 357 | 357 | 0 | 349 | 0 | 0 | 8(참고) |
| tfm2_transfer_fix | 10 | 8 | 2 | 6 | 0 | 0 | **2** |
| ui_kit | 11 | 9 | 2 | 0 | 0 | 5 | **2** |

<details><summary>동형 클론 주의 10건 (같은 skel 의 함수가 신 exe 에 여럿 — 콜러 문맥으로 확인)</summary>

| 모드 | 이름 | 구 | 후보 | 비고 |
|---|---|---|---|---|
| banpick_view_plus | RVA_ANIM_GET | `0x261e90` | 0x262360 | MID_OWNER_CG_MULTI · 같은 skel 28개 |
| tfm2_comptest_unlock | LOADER_RVA | `0x3a92f0` | 0x3b4300 | MID_OWNER_CG_MULTI · 같은 skel 28개 |
| tfm2_comptest_unlock | CTX_DROP_RVA | `0x23b1bb0` | 0x204a520 | MID_OWNER_CG_MULTI · 같은 skel 6개 |
| tfm2_comptest_unlock | CLONE_CHAMP_RVA | `0x219b7e0` | 0x21c9a10 | MID_OWNER_CG_MULTI_caller · 같은 skel 5개 |
| tfm2_elemental_serpen | UILOADER_RVA | `0x3a92f0` | 0x3b4300 | MID_OWNER_CG_MULTI · 같은 skel 28개 |
| ui_kit | RVA_DROP_MAP | `0x351c10` | 0x352690 | MID_OWNER_CG_MULTI · 같은 skel 2개 |
| ui_kit | RVA_INSERT | `0xd12ac0` | 0xc2dda0 | MID_OWNER_CG_MULTI_caller · 같은 skel 5개 |
| ui_kit | RVA_CLONE | `0x21b2ce0` | 0x21e3730 | MID_OWNER_CG_MULTI_caller · 같은 skel 2개 |
| ui_kit | RVA_SEND | `0x225b090` | 0x22742a0 | BYTES_UNIQUE · 같은 skel 3개 |
| ui_kit | RVA_RESPONSE | `0x20a1910` | 0x2c52500 | BYTES_UNIQUE · 같은 skel 2개 |

</details>
- 전 목록 = [repin_review.md](repin_review.md)

<details open><summary>★repin apply 대상 사람 판정 16건</summary>

| 모드 | 이름 | 구 | repin | aligned | 판정 |
|---|---|---|---|---|---|
| banpick_view_plus | RVA_IMG_COLOR | `0x2ac7830` | 0x2a6b3c0 |  | FN_WEAK(BYTES_UNIQUE · 콜러 [10, 0] · 사영 None · size 0.75) |
| tfm2_comptest_unlock | A15E20_RVA | `0x854150` | 0x855000 |  | FAIL_OWNER |
| tfm2_comptest_unlock | HPUSH_RVA | `0x1aeee70` | 실패 |  | FAIL |
| tfm2_comptest_unlock | INLINE@src/tfm2_comptest_unlock.rs:147 | `0x20f98d0` | 0x2cae840 | 0x2cae5a2 | DISAGREE_WLOOSE_GAP |
| tfm2_comptest_unlock | INLINE@src/tfm2_comptest_unlock.rs:137 | `0x20fd5a8` | 0x2cb2518 | 0x2cb22b8 | DISAGREE_WLOOSE_GAP |
| tfm2_comptest_unlock | CT_REGION_HI | `0x21159f2` | 실패 |  | FAIL |
| tfm2_comptest_unlock | CT_CLIENT_LO | `0x2090f9f` | 0x2c2d85f | 0x2c2d866 | DISAGREE_LOOSE |
| tfm2_comptest_unlock | RUNNER_VT_RVA | `0x428cd90` | 실패 |  | FAIL |
| tfm2_elemental_serpen | LAUNCHER_RET_A | `0xadeb1b` | 0xb22c0b | 0xb228c6 | DISAGREE_WLOOSE |
| tfm2_elemental_serpen | LAUNCHER_RET_B | `0xae4140` | 0xb28230 | 0xb27ed2 | DISAGREE_WMNEM |
| tfm2_elemental_serpen | SERPEN_RVA | `0x157c9a0` | 실패 |  | FAIL |
| tfm2_elemental_serpen | MOBATICK_RVA | `0x18a2df0` | 실패 |  | FAIL |
| tfm2_transfer_fix | RIP_SITES | `0x417f630` | 실패 |  | FAIL |
| tfm2_transfer_fix | RIP_SITES | `0x41cdf00` | 실패 |  | FAIL |
| ui_kit | RVA_DROP | `0x202e0d0` | 실패 |  | FAIL |
| ui_kit | RVA_UPDATE | `0x300cda0` | 실패 |  | FAIL |

</details>

<details><summary>(참고) 생성물 모드 8건 — repin 판정 불필요(③④ 도구가 따로 판정) · 앞 30</summary>

| 모드 | 이름 | 구 | repin | aligned | 판정 |
|---|---|---|---|---|---|
| tfm2_detail_tactics | CALLER_RETURN_0xe48a3d | `0xe48a3d` | 0xe5572d | 0xe5576d | DISAGREE_WLOOSE_GAP |
| tfm2_detail_tactics | CALLER_RETURN_0xe5d264 | `0xe5d264` | 0xe69f94 | 0xe6a021 | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_e003@0xe6ad14 | `0xe6ad14` | 0xe77ae4 | 0xe77a0a | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_e003@0xe6adee | `0xe6adee` | 0xe77bbe | 0xe77ae4 | DISAGREE_EXACT |
| tfm2_detail_tactics | RELOCATED_BRANCH_0xf6da3f | `0xf6da3f` | 0xf7abbf | 0xf7abcb | DISAGREE_EXACT |
| tfm2_detail_tactics | CALLER_RETURN_0xf6f59b | `0xf6f59b` | 0xf7c71b | 0xf7c734 | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_c022@0x1045e4b | `0x1045e4b` | 0x105320b |  | NO_ALIGN |
| tfm2_detail_tactics | CALLER_RETURN_0x1121541 | `0x1121541` | 0x11a7e71 | 0x11a7e97 | DISAGREE_WLOOSE |

</details>

## 5. 구조체 오프셋 (재핀 후보값 기준 지문 대조)

- tfm2_level_cap — 기준선 지문 없음
- tfm2_champion_exclude — 일치
- ★**banpick_view_plus — 변화 1개 함수**
  - `RVA_IMG_COLOR` 0x2ac7830→0x2a6b3c0 Δ+0x68 ×7 ⚠재핀 후보가 WEAK — 이 행은 엉뚱한 함수를 본 것일 수 있다(재핀 판정 후 다시)
- ★**tfm2_comptest_unlock — 변화 2개 함수**
  - `HPUSH_RVA` 0x1aeee70→ - 재핀 실패 — 지문 대조 불가
  - `CT_REGION_LO` 0x20e7560→0x2c9c4d0 Δ-0x38 ×3 
- ★**tfm2_elemental_serpen — 변화 2개 함수**
  - `SERPEN_RVA` 0x157c9a0→ - 재핀 실패 — 지문 대조 불가
  - `MOBATICK_RVA` 0x18a2df0→ - 재핀 실패 — 지문 대조 불가
- tfm2_champ_pos_lock — 일치
- training_view_plus — 기준선 지문 없음
- facility_view_plus — 기준선 지문 없음
- custom_tier_assignment — 기준선 지문 없음
- tfm2_detail_tactics — 기준선 지문 없음
- tfm2_transfer_fix — 일치
- ★**ui_kit — 변화 1개 함수**
  - `RVA_UPDATE` 0x300cda0→ - 재핀 실패 — 지문 대조 불가

> apply 뒤 정식 `offsets.py check` → `sources` 는 따로 돈다(이 표는 apply 전 예보). [json](offsets_shifts.json)

## 6. ★상세전술 (tfm2_detail_tactics — 전술 100 · 패치창 218)

- 전술 104개 → **자동확정(AUTO) 88 · 검토 필요(REVIEW) 16** · 창 227 (자동 190)

| 전술의 가장 나쁜 창 판정 | 뜻 | 전술 수 | 창 수 |
|---|---|---|---|
| `SAME` | 이동만(자동확정) | 88 | 190 |
| `REG_RENAME` | 레지스터·스택 재배치 | **13** | 33 |
| `VALUE_CHANGED` | 게임 기본값 변경 | 0 | 0 |
| `COPIES` | 사본 분기 | 0 | 1 |
| `LOGIC_CHANGED` | 로직 변경 | **3** | 3 |
| `SITE_MISSING` | 창 소실 | 0 | 0 |
| `OWNER_MISSING` | 함수 소실 | 0 | 0 |

- 전문: [track.md](detail_tactics/track.md) · [review_queue.json](detail_tactics/review_queue.json) · 초안 `detail_tactics\draft_targets\`

### ★게임이 기본값을 바꾼 전술 (0)

- 없음

### 검토 필요 전술 (16 · 나쁜 판정 순 앞 30)

- [3] **라인 후퇴 점수 문턱** (`lane_retreat_final`, 라인·이동) — `LOGIC_CHANGED` 로직 변경 · lane_retreat_final_50@0x10b949f: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- [8] **갱 시작 체력(%)** (`jg_gank_hp_start`, 정글) — `LOGIC_CHANGED` 로직 변경 · jg_gank_hp_start_50@0xf6d785: LOGIC_CHANGED: 창 안 분기 대상 0xf6d7d2 → 신 0xf7abcb ≠ 기대 0xf7a956 (owner 내부)
- [66] **튼튼한 아군보다 앞섬 억제(%)** (`front_ally_risk_scale`, 위치·기술) — `LOGIC_CHANGED` 로직 변경 · extra_c039@0x11282c4: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- [9] **갱 최소 체력(%)** (`jg_gank_hp_floor`, 정글) — `REG_RENAME` 레지스터·스택 재배치 · jg_gank_hp_floor_40@0xf6d62a: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi'
- [14] **정글링 중단 체력(%)** (`jungle_stop_hp`, 정글) — `REG_RENAME` 레지스터·스택 재배치 · jungle_stop_hp_41@0xf866f9: REG_RENAME: Caller 콜사이트 0xf6d5fa → 0xf7a77a 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 488, 552, 128
- [36] **정글 갱 이동 기한** (`gank_travel_deadline`, 숨김) — `REG_RENAME` 레지스터·스택 재배치 · extra_c005@0xf6e3be: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 
- [38] **오브젝트 전력 보완값** (`objective_power_allowance`, 숨김) — `REG_RENAME` 레지스터·스택 재배치 · extra_c007@0xe9d932: REG_RENAME: Caller 콜사이트 0xea1048 → 0xeade18 변화 — caller 콜사이트 ±24 명령 다름
- [41] **타워 탱킹 필요 체력(타)** (`tower_tank_hits`, 푸시·타워) — `REG_RENAME` 레지스터·스택 재배치 · extra_c011@0x102c3bd: REG_RENAME: Caller 콜사이트 0x1121541 → 0x11a7e97 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 3048, 3112, 128) 
- [51] **푸시 개시 기본 점수** (`push_start_base`, 숨김) — `REG_RENAME` 레지스터·스택 재배치 · extra_c022@0x1045e4b: REG_RENAME: owner 프레임 변화 pushes ['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx']→['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp',
- [53] **정글 갱 재평가 간격** (`gank_reevaluate_seconds`, 갱·로밍) — `REG_RENAME` 레지스터·스택 재배치 · extra_c025@0xf6d529: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 
- [54] **갱 후보 인원 여유** (`gank_candidate_margin`, 숨김) — `REG_RENAME` 레지스터·스택 재배치 · extra_c026@0xf6e281: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 
- [56] **오브젝트 전 라인 압박 문턱** (`objective_lane_pressure_profile`, 숨김) — `REG_RENAME` 레지스터·스택 재배치 · extra_c028@0xed020d: REG_RENAME: Caller 콜사이트 0xea8285 → 0xeb5055 변화 — caller 콜사이트 ±24 명령 다름
- [60] **에픽 최종 아군 인원 문턱** (`epic_final_allies_min`, 숨김) — `REG_RENAME` 레지스터·스택 재배치 · extra_c032@0xfd2434: REG_RENAME: 주체 team_chk 0x88 → 0x58 재지정 제안 (단0 지역 슬롯 슬롯 5표 +0x88→+0x58)
- [65] **고립 위치 위험 가산(%)** (`position_isolation_risk_percent`, 위치·기술) — `REG_RENAME` 레지스터·스택 재배치 · extra_c038@0x11268e4: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi',
- [79] **라인 방어 지원 인원 여유** (`lane_defense_support_margin`, 숨김) — `REG_RENAME` 레지스터·스택 재배치 · extra_c055@0x1186bf3: REG_RENAME: Caller 콜사이트 0xf381ac → 0xf4532c 변화 — caller 콜사이트 ±24 명령 다름
- [91] **같은라인 동료 근접반경** (`same_lane_partner_radius`, 라인·이동) — `REG_RENAME` 레지스터·스택 재배치 · extra_n004@0xeed914: REG_RENAME: Caller 콜사이트 0xe5d264 → 0xe6a021 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 4600, 4664, 128) → (
- 검토 대기열 파일: [review_queue.json](detail_tactics/review_queue.json)

## 7. 주소록 (addrbook — KB 에 적힌 함수·지점)

- (주소록 산출물 없음 — 단계 상태: 건너뜀 --skip)

## 8. 핫픽스 노출 표 (게임을 켜기 전에 볼 것)

- (`F:\claude\tfm2mods\MIG\patchday\hotfix_exposure_0.7.2.json` 없음)

## 9. 다음에 사람이 할 일 (순서대로 — 정확한 명령 = MIG\patchday\README.md)

1. **게임은 아직 켜지 말 것** — 8절 노출 표에서 낡은 주소로 패치하는 모드가 있는지 확인
2. 6절 상세전술: `detail_tactics\track.md`·review_queue → 사람 판정 → draft_targets 승격 → `gen_sites.py --ver 0.7.3` → `build_local.ps1 -RunTests` → 인게임 검증
3. tfm2_tactics_verify: `tools\migrate_targets.py` (sites.rs 생성물 — repin apply 대상 아님)
4. 4절 apply 대상 잔여 판정 16건(+동형 클론) → `MIG\_mkfinal073.py` 로 final 맵 → `repin.py apply <MOD…> --write`(생성물 모드 tfm2_detail_tactics·tfm2_tactics_verify 제외) → `rebase` → `coverage` → `offsets.py check`·`sources` → `bump_deps.py` → `env.py` → `run.py` 0
5. 2절 EDITED 함수 = 재현코드(ai_adjust·judge 계층)에 닿는지 확인
6. 7절 `addrmap.md` 구→신 표로 KB 갱신(record-keeper 경유)
7. REPORT `_0.7.3_마이그.md`·모드별 03_시행착오·DONE.md 기록
