# 패치날 요약 — 0.7.4

> 생성 2026-11-25 13:44:21 · `MIG\patchday\run_patchday.py` · 전체 소요 1404s · 출력 = `F:\claude\tfm2mods\MIG\_patchday\0.7.4`

## 0. 버전

| | 기준(구) | 신 |
|---|---|---|
| 라벨 | 0.7.3 | **0.7.4** |
| sha256 | `629609B59BA96A918FBAD40BA7BC5694A31A28F8E9FCCF3EC3E7156DF4CFD846` | `C74955E11F4845F93DCB73F90C5CDD442615AC72F40ED642A1FDEB5F41DEF01E` |
| 크기 | 94547968 B | 94511104 B |
| exe | `F:\claude\tfm2\tfm2_0.7.3\TeamfightManager2.exe` | `F:\claude\tfm2\tfm2_0.7.4\TeamfightManager2.exe` |
| base_version.txt | — | `0.7.4` (C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2\mod-sdk-stable\base_version.txt) |

## 1. 단계 결과

| # | 단계 | 결과 | 종료코드 | 소요 | 메모 | 로그 |
|---|---|---|---|---|---|---|
| 0 | detect | 정상 | 0 | 0.3s | 0.7.3 → 0.7.4 · sha C74955E11F4845F9 · 94511104 B | [log](logs/00_detect.log) |
| 1 | backup | 정상 | 0 | 4.4s | TeamfightManager2.exe: 복사 완료 94511104 B · sha C74955E11F4845F9 / bundle.game_data: 복사 완료 1156780327 B · sha 36017BBFD3C80B2D | [log](logs/01_backup.log) |
| 2 | fnindex | 정상 | 0 | 77.3s | 기준 _fnidx_073.pkl: 검증 통과 — 메타 경로 sha 일치 · 경계 166983/166983 일치 · skel 표본 48 일치 / 생성 후 검증: 메타 경로 sha 일치 · 경계 166867/166867 일치 · skel 표본 48 일치 | [log](logs/02_fnindex.log) |
| 3 | callgraph | 정상 | 0 | 108.1s | 기준 _cg_073.pkl: 검증 통과 — callee 147467개 · 표본 40 일치 / 생성 후 검증: callee 147410개 · 표본 40 일치 | [log](logs/03_callgraph.log) |
| 4 | aidiff | 정상 | 0 | 654.8s | EDITED 0 · MERGED 0 · 사라짐 0 · 새로 생김 0 | [log](logs/04_aidiff.log) |
| 5 | check | 정상·검토 필요 | 1 | 0.3s | STALE·INVALID 490 (모드 12개 중 9개) | [log](logs/05_check.log) |
| 6 | repin | 정상·검토 필요 | 0 | 314.8s | 대상 490 · 엔진 해결 484 · 실패 6 · 사람 판정 필요 24(apply 대상 12 + 생성물 모드 12) · 동형 클론 주의 10 | [log](logs/06_repin.log) |
| 7 | offsets | 정상·검토 필요 | 1 | 1.7s | 변화 2개 모드 · 3개 함수 (기준 = repin_map.aligned.json) | [log](logs/07_offsets.log) |
| 8 | detail_tactics | 정상·검토 필요 | 1 | 241.3s | 검토 필요 항목 있음(정상) · 전술 AUTO 100 · REVIEW 4 · 창 227(자동 215) · 기본값 변경 전술 0 | [log](logs/08_detail_tactics.log) |
| 9 | addrbook | 건너뜀 |  | 0.0s | --skip |  |
| 10 | summary | 정상 | 0 | 0s | SUMMARY.md |  |

## 2. AI 판단계층 (aidiff)

- ★**EDITED 0개** · MERGED 0 · SHIFTED 0 · IDENTICAL 931 · 사라짐 0 · 새로 생김 0 → 전문 [aidiff.md](aidiff.md)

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
| tfm2_detail_tactics | 0 | **356** |  |
| tfm2_transfer_fix | 0 | **10** |  |
| ui_kit | 0 | **11** |  |

합계 STALE·INVALID = **490** · 전문 [log](logs/05_check.log)

## 4. 재핀 계획 (repin plan + sitealign) — ★apply 안 함

- 대상 490 · 엔진 해결 484 · 실패 6 · 사람 판정 필요 24 (실패 + sitealign AGREE 아님 + 함수시작 WEAK) · 동형 클론 주의 10 · 파일 [repin_map.aligned.json](repin_map.aligned.json)
  - ★**repin apply 대상 사람 판정 = 12건** (아래 표 전부) · 생성물 모드 12건(tfm2_detail_tactics)은 **repin 판정 불필요** — sites.rs 가 생성물이라 6절 상세전술(③ track_update)·④ migrate_targets 가 따로 추적한다(참고용으로만 repin_review.md 뒤쪽에 둔다)
- 엔진 판별 종류: BYTES_UNIQUE=403, MID_OWNER_UNIQUE=30, FN_UNIQUE=17, MID_OWNER_HEAD_UNIQUE=12, FN_HEAD_UNIQUE=7, FAIL=6, MID_OWNER_CG_NONE=6, MID_OWNER_CG_MULTI_caller=5, MID_OWNER_CG_MULTI=4
- sitealign(함수 중간 사이트): AGREE=395, DISAGREE_EXACT=6, DISAGREE_MNEM=2, DISAGREE_WLOOSE=3, DISAGREE_WLOOSE_GAP=4, DISAGREE_WMNEM=1, FAIL_ALIGNED_MNEM=1, FAIL_NO_ALIGN=1, FAIL_OWNER=1
- 함수시작 교차검증(콜러 수·callee 사영·size 비 2/3, [repin_fncheck.json](repin_fncheck.json)): CLONE=10, STRONG=49, WEAK=1
- ⚠「사람 판정 필요」 밖(AGREE·STRONG)도 **후보**다 — apply 전 MIG\README 0.6.0 절 규칙으로 최종 확정.

| 모드 | 대상 | 해결 | 실패 | 정렬 AGREE | 함수 WEAK | 클론 | 사람 판정 |
|---|---|---|---|---|---|---|---|
| tfm2_level_cap | 2 | 1 | 1 | 1 | 0 | 0 | **1** |
| tfm2_champion_exclude | 1 | 1 | 0 | 0 | 0 | 0 | 0 |
| banpick_view_plus | 20 | 20 | 0 | 6 | 0 | 1 | 0 |
| tfm2_comptest_unlock | 69 | 66 | 3 | 36 | 0 | 3 | **6** |
| tfm2_elemental_serpen | 17 | 17 | 0 | 2 | 1 | 1 | **3** |
| tfm2_champ_pos_lock | 4 | 4 | 0 | 0 | 0 | 0 | 0 |
| training_view_plus | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| facility_view_plus | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| custom_tier_assignment | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| tfm2_detail_tactics (생성물 — ③④, apply 안 함) | 356 | 356 | 0 | 344 | 0 | 0 | 12(참고) |
| tfm2_transfer_fix | 10 | 9 | 1 | 6 | 0 | 0 | **1** |
| ui_kit | 11 | 10 | 1 | 0 | 0 | 5 | **1** |

<details><summary>동형 클론 주의 10건 (같은 skel 의 함수가 신 exe 에 여럿 — 콜러 문맥으로 확인)</summary>

| 모드 | 이름 | 구 | 후보 | 비고 |
|---|---|---|---|---|
| banpick_view_plus | RVA_ANIM_GET | `0x262360` | 0x2622f0 | MID_OWNER_CG_MULTI · 같은 skel 28개 |
| tfm2_comptest_unlock | LOADER_RVA | `0x3b4300` | 0x3b4100 | MID_OWNER_CG_MULTI · 같은 skel 28개 |
| tfm2_comptest_unlock | CTX_DROP_RVA | `0x204a520` | 0x20452e0 | MID_OWNER_CG_MULTI_caller · 같은 skel 5개 |
| tfm2_comptest_unlock | CLONE_CHAMP_RVA | `0x21c9a10` | 0x21cd830 | MID_OWNER_CG_MULTI_caller · 같은 skel 5개 |
| tfm2_elemental_serpen | UILOADER_RVA | `0x3b4300` | 0x3b4100 | MID_OWNER_CG_MULTI · 같은 skel 28개 |
| ui_kit | RVA_DROP_MAP | `0x352690` | 0x352620 | MID_OWNER_CG_MULTI · 같은 skel 2개 |
| ui_kit | RVA_INSERT | `0xc2dda0` | 0xbafe90 | MID_OWNER_CG_MULTI_caller · 같은 skel 5개 |
| ui_kit | RVA_CLONE | `0x21e3730` | 0x21e78a0 | MID_OWNER_CG_MULTI_caller · 같은 skel 2개 |
| ui_kit | RVA_SEND | `0x22742a0` | 0x2277890 | BYTES_UNIQUE · 같은 skel 3개 |
| ui_kit | RVA_RESPONSE | `0x2c52500` | 0x2728a40 | BYTES_UNIQUE · 같은 skel 2개 |

</details>
- 전 목록 = [repin_review.md](repin_review.md)

<details open><summary>★repin apply 대상 사람 판정 12건</summary>

| 모드 | 이름 | 구 | repin | aligned | 판정 |
|---|---|---|---|---|---|
| tfm2_level_cap | RVA_UI_CMP | `0xbe488b` | 실패 |  | FAIL_NO_ALIGN |
| tfm2_comptest_unlock | A15E20_RVA | `0x855000` | 0x854cc0 |  | FAIL_OWNER |
| tfm2_comptest_unlock | INLINE@src/tfm2_comptest_unlock.rs:147 | `0x2cae5a2` | 0x27862b2 | 0x2786405 | DISAGREE_WLOOSE_GAP |
| tfm2_comptest_unlock | INLINE@src/tfm2_comptest_unlock.rs:137 | `0x2cb22b8` | 0x2789fc8 | 0x278a1a3 | DISAGREE_WLOOSE_GAP |
| tfm2_comptest_unlock | CT_REGION_HI | `0x2cca879` | 실패 |  | FAIL |
| tfm2_comptest_unlock | CT_CLIENT_LO | `0x2c2d866` | 실패 | 0x2703b84 | FAIL_ALIGNED_MNEM |
| tfm2_comptest_unlock | RUNNER_VT_RVA | `0x4291b70` | 실패 |  | FAIL |
| tfm2_elemental_serpen | LAUNCHER_RET_A | `0xb228c6` | 0x995dd6 | 0x995be0 | DISAGREE_WLOOSE_GAP |
| tfm2_elemental_serpen | LAUNCHER_RET_B | `0xb27ed2` | 0x99b3e2 | 0x99a3e8 | DISAGREE_WMNEM |
| tfm2_elemental_serpen | MOBATICK_RVA | `0x1edc4a0` | 0x1c3b130 |  | FN_WEAK(FN_HEAD_UNIQUE · 콜러 [0, 0] · 사영 0.52 · size 0.514) |
| tfm2_transfer_fix | RIP_SITES | `0x41b6030` | 실패 |  | FAIL |
| ui_kit | RVA_DROP | `0x2beed00` | 실패 |  | FAIL |

</details>

<details><summary>(참고) 생성물 모드 12건 — repin 판정 불필요(③④ 도구가 따로 판정) · 앞 30</summary>

| 모드 | 이름 | 구 | repin | aligned | 판정 |
|---|---|---|---|---|---|
| tfm2_detail_tactics | CALLER_RETURN_0xe4e368 | `0xe4e368` | 0xe49f98 | 0xe49f75 | DISAGREE_WLOOSE |
| tfm2_detail_tactics | CALLER_RETURN_0xe4eb99 | `0xe4eb99` | 0xe4a7c9 | 0xe4a7eb | DISAGREE_WLOOSE |
| tfm2_detail_tactics | CALLER_RETURN_0xe4f0ce | `0xe4f0ce` | 0xe4acfe | 0xe4ad20 | DISAGREE_WLOOSE |
| tfm2_detail_tactics | extra_e003@0xe77856 | `0xe77856` | 0xe73486 | 0xe73714 | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_e003@0xe77930 | `0xe77930` | 0xe73560 | 0xe737ee | DISAGREE_EXACT |
| tfm2_detail_tactics | CALLER_RETURN_0xeb93c5 | `0xeb93c5` | 0xeb4fe5 | 0xeb4fa9 | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_c057@0xebf138 | `0xebf138` | 0xebad28 | 0xebac04 | DISAGREE_EXACT |
| tfm2_detail_tactics | RELOCATED_BRANCH_0xebf619 | `0xebf619` | 0xebb209 | 0xebb011 | DISAGREE_WLOOSE_GAP |
| tfm2_detail_tactics | base_defense_min_enemies_6@0xfd48ec | `0xfd48ec` | 0xfd028c | 0xfd02ac | DISAGREE_MNEM |
| tfm2_detail_tactics | base_defense_min_enemies_6@0xfd49ac | `0xfd49ac` | 0xfd034c | 0xfd02ac | DISAGREE_EXACT |
| tfm2_detail_tactics | base_defense_min_enemies_6@0xfd4a7c | `0xfd4a7c` | 0xfd041c | 0xfd043c | DISAGREE_EXACT |
| tfm2_detail_tactics | RELOCATED_BRANCH_0xfd4a90 | `0xfd4a90` | 0xfd0430 | 0xfd0454 | DISAGREE_MNEM |

</details>

## 5. 구조체 오프셋 (재핀 후보값 기준 지문 대조)

- tfm2_level_cap — 기준선 지문 없음
- tfm2_champion_exclude — 일치
- banpick_view_plus — 일치
- ★**tfm2_comptest_unlock — 변화 1개 함수**
  - `ARRIVE_RVA` 0x20ac580→0x20a6670 Δ-0x20 ×9 
- ★**tfm2_elemental_serpen — 변화 2개 함수**
  - `RENDER_STEP_RVA` 0xbeb2d0→0xd24e80 - 사라짐 0x148,0x158 / 생김 -
  - `MOBATICK_RVA` 0x1edc4a0→0x1c3b130 - 사라짐 0x19,0x1c,0x1e,0x80,0x98,0xc8,0xd8,0xfc,0x100,0x108,0x110,0x132 / 생김 - ⚠재핀 후보가 WEAK — 이 행은 엉뚱한 함수를 본 것일 수 있다(재핀 판정 후 다시)
- tfm2_champ_pos_lock — 일치
- training_view_plus — 기준선 지문 없음
- facility_view_plus — 기준선 지문 없음
- custom_tier_assignment — 기준선 지문 없음
- tfm2_detail_tactics — 기준선 지문 없음
- tfm2_transfer_fix — 일치
- ui_kit — 일치

> apply 뒤 정식 `offsets.py check` → `sources` 는 따로 돈다(이 표는 apply 전 예보). [json](offsets_shifts.json)

## 6. ★상세전술 (tfm2_detail_tactics — 전술 100 · 패치창 218)

- 전술 104개 → **자동확정(AUTO) 100 · 검토 필요(REVIEW) 4** · 창 227 (자동 215)

| 전술의 가장 나쁜 창 판정 | 뜻 | 전술 수 | 창 수 |
|---|---|---|---|
| `SAME` | 이동만(자동확정) | 100 | 215 |
| `REG_RENAME` | 레지스터·스택 재배치 | **2** | 8 |
| `VALUE_CHANGED` | 게임 기본값 변경 | 0 | 0 |
| `COPIES` | 사본 분기 | 0 | 0 |
| `LOGIC_CHANGED` | 로직 변경 | **2** | 4 |
| `SITE_MISSING` | 창 소실 | 0 | 0 |
| `OWNER_MISSING` | 함수 소실 | 0 | 0 |

- 전문: [track.md](detail_tactics/track.md) · [review_queue.json](detail_tactics/review_queue.json) · 초안 `detail_tactics\draft_targets\`

### ★게임이 기본값을 바꾼 전술 (0)

- 없음

### 검토 필요 전술 (4 · 나쁜 판정 순 앞 30)

- [27] **기지 방어 출동 기준 적 수** (`base_defense_min_enemies`, 기지 방어) — `LOGIC_CHANGED` 로직 변경 · base_defense_min_enemies_6@0xfd48ec: LOGIC_CHANGED: 창 1번째 명령 꼴 변화 `jae 0xfd4a82` → `mov rsi, qword ptr [rbp + 0x78]`
- [81] **라인 수적우세 확정 신중도** (`lane_superiority_profile`, 숨김) — `LOGIC_CHANGED` 로직 변경 · extra_c057@0xebf138: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- [38] **오브젝트 전력 보완값** (`objective_power_allowance`, 숨김) — `REG_RENAME` 레지스터·스택 재배치 · extra_c007@0xeaa702: REG_RENAME: Caller 콜사이트 0xeb93c5 → 0xeb4fa9 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 2168, 2232, 128) → (
- [83] **실종 알림 신중도** (`mia_notice_caution_profile`, 라인·이동) — `REG_RENAME` 레지스터·스택 재배치 · extra_c060@0xecae00: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 
- 검토 대기열 파일: [review_queue.json](detail_tactics/review_queue.json)

## 7. 주소록 (addrbook — KB 에 적힌 함수·지점)

- (주소록 산출물 없음 — 단계 상태: 건너뜀 --skip)

## 8. 핫픽스 노출 표 (게임을 켜기 전에 볼 것)

- (`F:\claude\tfm2mods\MIG\patchday\hotfix_exposure_0.7.3.json` 없음)

## 9. 다음에 사람이 할 일 (순서대로 — 정확한 명령 = MIG\patchday\README.md)

1. **게임은 아직 켜지 말 것** — 8절 노출 표에서 낡은 주소로 패치하는 모드가 있는지 확인
2. 6절 상세전술: `detail_tactics\track.md`·review_queue → 사람 판정 → draft_targets 승격 → `gen_sites.py --ver 0.7.4` → `build_local.ps1 -RunTests` → 인게임 검증
3. tfm2_tactics_verify: `tools\migrate_targets.py` (sites.rs 생성물 — repin apply 대상 아님)
4. 4절 apply 대상 잔여 판정 12건(+동형 클론) → `MIG\_mkfinal074.py` 로 final 맵 → `repin.py apply <MOD…> --write`(생성물 모드 tfm2_detail_tactics·tfm2_tactics_verify 제외) → `rebase` → `coverage` → `offsets.py check`·`sources` → `bump_deps.py` → `env.py` → `run.py` 0
5. 2절 EDITED 함수 = 재현코드(ai_adjust·judge 계층)에 닿는지 확인
6. 7절 `addrmap.md` 구→신 표로 KB 갱신(record-keeper 경유)
7. REPORT `_0.7.4_마이그.md`·모드별 03_시행착오·DONE.md 기록
