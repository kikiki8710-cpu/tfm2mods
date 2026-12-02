# 패치날 요약 — 0.8.0b

> 생성 2026-12-02 23:10:54 · `MIG\patchday\run_patchday.py` · 전체 소요 226s · 출력 = `F:\claude\tfm2mods\MIG\_patchday\0.8.0b`

## 0. 버전

| | 기준(구) | 신 |
|---|---|---|
| 라벨 | 0.7.4 | **0.8.0b** |
| sha256 | `C74955E11F4845F93DCB73F90C5CDD442615AC72F40ED642A1FDEB5F41DEF01E` | `2EAC6113C30D17C0DA875035F2C0F3F7DC2167C06F3869DF857377E529EC5DA3` |
| 크기 | 94511104 B | 101949952 B |
| exe | `F:\claude\tfm2\tfm2_0.7.4\TeamfightManager2.exe` | `F:\claude\tfm2\tfm2_0.8.0b\TeamfightManager2.exe` |
| base_version.txt | — | `0.8.0` (F:\claude\tfm2\tfm2_0.8.0b\mod-sdk-stable\base_version.txt) |

## 1. 단계 결과

| # | 단계 | 결과 | 종료코드 | 소요 | 메모 | 로그 |
|---|---|---|---|---|---|---|
| 0 | detect | 정상 | 0 | 0.4s | 0.7.4 → 0.8.0b · sha 2EAC6113C30D17C0 · 101949952 B | [log](logs/00_detect.log) |
| 1 | backup | 정상 | 0 | 2.5s | TeamfightManager2.exe: 이미 있음·sha 일치 → 건너뜀 (2EAC6113C30D17C0) / bundle.game_data: 이미 있음·sha 일치 → 건너뜀 (A6801888BA8AF553) | [log](logs/01_backup.log) |
| 2 | fnindex | 캐시 재사용(검증 통과) | 0 | 3.7s | 기준 _fnidx_074.pkl: 검증 통과 — 메타 경로 sha 일치 · 경계 166867/166867 일치 · skel 표본 48 일치 / 신 _fnidx_080b.pkl 이미 있음 → 검증 통과(메타 경로 sha 일치 · 경계 181221/181221 일치 · skel 표본 48 일치) · 건너뜀 | [log](logs/02_fnindex.log) |
| 3 | callgraph | 캐시 재사용(검증 통과) | 0 | 3.7s | 기준 _cg_074.pkl: 검증 통과 — callee 147410개 · 표본 40 일치 / 신 _cg_080b.pkl 이미 있음 → 검증 통과(callee 160541개 · 표본 40 일치) · 건너뜀 | [log](logs/03_callgraph.log) |
| 4 | aidiff | 정상·검토 필요 | 0 | 1.5s | EDITED 92 · MERGED 0 · 사라짐 17 · 새로 생김 110 | [log](logs/04_aidiff.log) |
| 5 | check | 정상·검토 필요 | 1 | 0.3s | STALE·INVALID 610 (모드 17개 중 14개) | [log](logs/05_check.log) |
| 6 | repin | 정상·검토 필요 | 0 | 211.3s | 대상 610 · 엔진 해결 506 · 실패 104 · 사람 판정 필요 263(apply 대상 83 + 생성물 모드 180) · 동형 클론 주의 18 | [log](logs/06_repin.log) |
| 7 | offsets | 정상·검토 필요 | 1 | 2.1s | 변화 7개 모드 · 48개 함수 (기준 = repin_map.aligned.json) | [log](logs/07_offsets.log) |
| 8 | detail_tactics | 건너뜀 |  | 0.0s | --skip |  |
| 9 | addrbook | 건너뜀 |  | 0.0s | --skip |  |
| 10 | summary | 정상 | 0 | 0s | SUMMARY.md |  |

## 2. AI 판단계층 (aidiff)

- ★**EDITED 92개** · MERGED 0 · SHIFTED 475 · IDENTICAL 347 · 사라짐 17 · 새로 생김 110 → 전문 [aidiff.md](aidiff.md)
  - `game-ai\src\action_score.rs` `0x11d86e0`→`0xf81400`
  - `game-ai\src\action_score.rs` `0x11cef10`→`0xf76cb0`
  - `game-ai\src\action_score.rs` `0x11cda80`→`0xf73280`
  - `game-ai\src\ai_utils.rs` `0x103bbf0`→`0x1181dd0`
  - `game-ai\src\buff_value.rs` `0x11c9230`→`0xf6e960`
  - `game-ai\src\fight_check.rs` `0xf1ae40`→`0x12b0e30`
  - `game-ai\src\fight_check.rs` `0xf17000`→`0x12acbb0`
  - `game-ai\src\fight_check.rs` `0xf152b0`→`0x12aaa00`
  - `game-ai\src\fight_check.rs` `0xf0c0f0`→`0x12a0cb0`
  - `game-ai\src\fight_check.rs` `0xfa34e0`→`0x12a1310`
  - `game-ai\src\finish_race.rs` `0xeeebc0`→`0x1108e40`
  - `game-ai\src\finish_race.rs` `0x101f350`→`0x115c240`
  - `game-ai\src\finish_race.rs` `0x1026d50`→`0x11678a0`
  - `game-ai\src\finish_race.rs` `0x1026290`→`0x1166d30`
  - `game-ai\src\finish_race.rs` `0x10246f0`→`0x1163a90`
  - `game-ai\src\hit_window.rs` `0x1059130`→`0x10a9100`
  - `game-ai\src\item_purchase.rs` `0x10c19c0`→`0x103a520`
  - `game-ai\src\kit_ledger.rs` `0x10afac0`→`0x1287520`
  - `game-ai\src\kit_ledger.rs` `0x10aff20`→`0x1287980`
  - `game-ai\src\kit_ledger.rs` `0x10b0480`→`0x1287ee0`
  - `game-ai\src\observe.rs` `0x10d6370`→`0x10b6df0`
  - `game-ai\src\path_field.rs` `0xf6cf40`→`0x1091890`
  - `game-ai\src\path_field.rs` `0xf6c630`→`0x1093f00`
  - `game-ai\src\path_finder.rs` `0x1183c30`→`0x1245430`
  - `game-ai\src\path_finder.rs` `0xf65940`→`0x1089000`
  - `game-ai\src\path_finder.rs` `0xf5f320`→`0x1071f40`
  - `game-ai\src\path_finder.rs` `0xf60ae0`→`0x107f1b0`
  - `game-ai\src\plan\big_plan\battle.rs` `0x1074780`→`0xf42100`
  - `game-ai\src\plan\big_plan\battle.rs` `0x107fb60`→`0xf4be00`
  - `game-ai\src\plan\big_plan\defense_nexus.rs` `0xfd3a30`→`0x1017970`
  - `game-ai\src\plan\big_plan\fight_model.rs` `0xeeedb0`→`0x1109030`
  - `game-ai\src\plan\big_plan\fight_model.rs` `0x1174400`→`0x12360a0`
  - `game-ai\src\plan\big_plan\fight_model.rs` `0x114ec10`→`0x1205e40`
  - `game-ai\src\plan\big_plan\fight_model.rs` `0x1160ed0`→`0x12184d0`
  - `game-ai\src\plan\big_plan\fight_model.rs` `0x1158650`→`0x120f4a0`
  - `game-ai\src\plan\big_plan\fight_model.rs` `0x10945c0`→`0x126c360`
  - `game-ai\src\plan\big_plan\fight_model.rs` `0x11696c0`→`0x12206a0`
  - `game-ai\src\plan\big_plan\fight_model.rs` `0xef1b30`→`0x110c240`
  - `game-ai\src\plan\big_plan\fight_model.rs` `0xef1c90`→`0x110c3a0`
  - `game-ai\src\plan\big_plan\line_gank\ganker.rs` `0xf7e7d0`→`0x1247a00`
  - … 외 52개

## 3. 매니페스트 STALE (mig_verify check)

| 모드 | PASS | STALE·INVALID | (INVALID) |
|---|---|---|---|
| tfm2_level_cap | 0 | **2** |  |
| tfm2_champion_exclude | 0 | **1** |  |
| banpick_view_plus | 0 | **28** |  |
| tfm2_comptest_unlock | 0 | **72** |  |
| tfm2_elemental_serpen | 0 | **18** |  |
| tfm2_champ_pos_lock | 0 | **4** |  |
| training_view_plus | 0 | 0 |  |
| facility_view_plus | 0 | 0 |  |
| custom_tier_assignment | 0 | 0 |  |
| tfm2_detail_tactics | 0 | **354** |  |
| tfm2_transfer_fix | 0 | **10** |  |
| ui_kit | 1 | **10** |  |
| tfm2_battle_lab | 0 | **49** |  |
| tfm2_ingame_lab | 0 | **33** |  |
| tfm2_inhibitor | 0 | **11** |  |
| tfm2_custom_playoffs | 1 | **10** |  |
| tfm2_summoner_spells | 0 | **8** |  |

합계 STALE·INVALID = **610** · 전문 [log](logs/05_check.log)

## 4. 재핀 계획 (repin plan + sitealign) — ★apply 안 함

- 대상 610 · 엔진 해결 506 · 실패 104 · 사람 판정 필요 263 (실패 + sitealign AGREE 아님 + 함수시작 WEAK) · 동형 클론 주의 18 · 파일 [repin_map.aligned.json](repin_map.aligned.json)
  - ★**repin apply 대상 사람 판정 = 83건** (아래 표 전부) · 생성물 모드 180건(tfm2_detail_tactics)은 **repin 판정 불필요** — sites.rs 가 생성물이라 6절 상세전술(③ track_update)·④ migrate_targets 가 따로 추적한다(참고용으로만 repin_review.md 뒤쪽에 둔다)
- 엔진 판별 종류: BYTES_UNIQUE=238, MID_OWNER_CG_NONE=124, FAIL=104, MID_OWNER_HEAD_UNIQUE=55, FN_UNIQUE=29, MID_OWNER_UNIQUE=23, FN_HEAD_UNIQUE=13, MID_OWNER_CG_MULTI=11, MID_OWNER_CG_NONE_caller=9, MID_OWNER_CG_MULTI_caller=4
- sitealign(함수 중간 사이트): AGREE=219, DISAGREE_EXACT=61, DISAGREE_LOOSE_GAP=4, DISAGREE_MNEM=13, DISAGREE_SHIFTED=1, DISAGREE_WLOOSE=5, DISAGREE_WLOOSE_GAP=5, DISAGREE_WMNEM=18, FAIL_ALIGNED_EXACT=15, FAIL_ALIGNED_LOOSE_GAP=4, FAIL_ALIGNED_MNEM=5, FAIL_ALIGNED_WLOOSE=2, FAIL_ALIGNED_WLOOSE_GAP=2, FAIL_ALIGNED_WMNEM=7, FAIL_NO_ALIGN=2, FAIL_OWNER=37, NO_ALIGN=32
- 함수시작 교차검증(콜러 수·callee 사영·size 비 2/3, [repin_fncheck.json](repin_fncheck.json)): CLONE=18, STRONG=97, WEAK=9
- ⚠「사람 판정 필요」 밖(AGREE·STRONG)도 **후보**다 — apply 전 MIG\README 0.6.0 절 규칙으로 최종 확정.

| 모드 | 대상 | 해결 | 실패 | 정렬 AGREE | 함수 WEAK | 클론 | 사람 판정 |
|---|---|---|---|---|---|---|---|
| tfm2_level_cap | 2 | 2 | 0 | 1 | 0 | 0 | **1** |
| tfm2_champion_exclude | 1 | 1 | 0 | 0 | 0 | 1 | 0 |
| banpick_view_plus | 28 | 28 | 0 | 6 | 1 | 2 | **1** |
| tfm2_comptest_unlock | 72 | 59 | 13 | 26 | 0 | 3 | **20** |
| tfm2_elemental_serpen | 18 | 11 | 7 | 0 | 0 | 2 | **8** |
| tfm2_champ_pos_lock | 4 | 4 | 0 | 0 | 1 | 0 | **1** |
| training_view_plus | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| facility_view_plus | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| custom_tier_assignment | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| tfm2_detail_tactics (생성물 — ③④, apply 안 함) | 354 | 308 | 46 | 174 | 0 | 0 | 180(참고) |
| tfm2_transfer_fix | 10 | 7 | 3 | 0 | 0 | 0 | **9** |
| ui_kit | 10 | 7 | 3 | 0 | 1 | 4 | **4** |
| tfm2_battle_lab | 49 | 35 | 14 | 0 | 3 | 4 | **17** |
| tfm2_ingame_lab | 33 | 24 | 9 | 12 | 1 | 2 | **11** |
| tfm2_inhibitor | 11 | 7 | 4 | 0 | 1 | 0 | **5** |
| tfm2_custom_playoffs | 10 | 8 | 2 | 0 | 0 | 0 | **2** |
| tfm2_summoner_spells | 8 | 5 | 3 | 0 | 1 | 0 | **4** |

<details><summary>동형 클론 주의 18건 (같은 skel 의 함수가 신 exe 에 여럿 — 콜러 문맥으로 확인)</summary>

| 모드 | 이름 | 구 | 후보 | 비고 |
|---|---|---|---|---|
| tfm2_champion_exclude | HOOK_RVA | `0x1f6dc00` | 0x21f0e40 | MID_OWNER_CG_MULTI · 같은 skel 2개 |
| banpick_view_plus | RVA_ASSET_GET | `0x158fa0` | 0x159820 | MID_OWNER_CG_MULTI · 같은 skel 44개 |
| banpick_view_plus | RVA_ANIM_GET | `0x2622f0` | 0x264830 | MID_OWNER_CG_MULTI · 같은 skel 44개 |
| tfm2_comptest_unlock | LOADER_RVA | `0x3b4100` | 0x3bfc60 | MID_OWNER_CG_MULTI · 같은 skel 44개 |
| tfm2_comptest_unlock | CTX_DROP_RVA | `0x20452e0` | 0x27526d0 | MID_OWNER_CG_MULTI · 같은 skel 5개 |
| tfm2_comptest_unlock | CLONE_CHAMP_RVA | `0x21cd830` | 0x24a5ba0 | MID_OWNER_CG_MULTI · 같은 skel 5개 |
| tfm2_elemental_serpen | UILOADER_RVA | `0x3b4100` | 0x3bfc60 | MID_OWNER_CG_MULTI · 같은 skel 44개 |
| tfm2_elemental_serpen | ARG_STR_RVA | `0x1d9e400` | 0x1cf7cd0 | MID_OWNER_CG_MULTI · 같은 skel 3개 |
| ui_kit | RVA_DROP_MAP | `0x352620` | 0x35ecc0 | MID_OWNER_CG_MULTI · 같은 skel 2개 |
| ui_kit | RVA_DROP_PLAN | `0x364880` | 0x3727c0 | MID_OWNER_CG_NONE · 같은 skel 2개 |
| ui_kit | RVA_INSERT | `0xbafe90` | 0x8864f0 | MID_OWNER_CG_MULTI_caller · 같은 skel 6개 |
| ui_kit | RVA_SEND | `0x2277890` | 0x3057370 | BYTES_UNIQUE · 같은 skel 2개 |
| tfm2_battle_lab | PARSE_DC | `0x3ce990` | 0x3e78a0 | MID_OWNER_CG_MULTI · 같은 skel 2개 |
| tfm2_battle_lab | FRAME_DROP | `0x2045060` | 0x24e9db0 | MID_OWNER_CG_MULTI · 같은 skel 6개 |
| tfm2_battle_lab | INLINE@lab/src/main.rs:275 | `0x35119f0` | 0x3a71f10 | BYTES_UNIQUE · 같은 skel 4개 |
| tfm2_battle_lab | GROW_DC | `0x3fb4a20` | 0x44c87f0 | MID_OWNER_CG_MULTI_caller · 같은 skel 14개 |
| tfm2_ingame_lab | DROP_SIM | `0xa2e1b0` | 0xedc470 | MID_OWNER_CG_MULTI_caller · 같은 skel 5개 |
| tfm2_ingame_lab | GROW_PAUSE_STACK | `0x3f53360` | 0x4493f30 | BYTES_UNIQUE · 같은 skel 70개 |

</details>
- 전 목록 = [repin_review.md](repin_review.md)

<details open><summary>★repin apply 대상 사람 판정 83건</summary>

| 모드 | 이름 | 구 | repin | aligned | 판정 |
|---|---|---|---|---|---|
| tfm2_level_cap | RVA_LEN_LOAD | `0x19e6df4` | 0x3556f84 | 0x3557713 | DISAGREE_WMNEM |
| banpick_view_plus | RVA_IMG_COLOR | `0x2a67970` | 0x157b490 |  | FN_WEAK(BYTES_UNIQUE · 콜러 [10, 4] · 사영 None · size 1.093) |
| tfm2_comptest_unlock | RPLY_RVA | `0xe7269` | 실패 | 0xe7329 | FAIL_ALIGNED_EXACT |
| tfm2_comptest_unlock | RPLY_RESUME_RVA | `0xe7274` | 실패 | 0xe7334 | FAIL_ALIGNED_EXACT |
| tfm2_comptest_unlock | A15E20_RVA | `0x854cc0` | 실패 |  | FAIL_OWNER |
| tfm2_comptest_unlock | DRIVE_RVA | `0x9f2eda` | 실패 | 0xeab7ea | FAIL_ALIGNED_WLOOSE_GAP |
| tfm2_comptest_unlock | DRIVE_RESUME_RVA | `0x9f2eed` | 실패 | 0xeab7fd | FAIL_ALIGNED_WLOOSE |
| tfm2_comptest_unlock | SRV_RVA | `0x1dba2c5` | 실패 |  | FAIL_OWNER |
| tfm2_comptest_unlock | INLINE@src/tfm2_comptest_unlock.rs:192 | `0x18f1a0e` | 0x12ab5aa |  | FAIL_OWNER |
| tfm2_comptest_unlock | LIVEB_RVA | `0x2287ae0` | 실패 |  | FAIL |
| tfm2_comptest_unlock | INLINE@src/tfm2_comptest_unlock.rs:110 | `0x218aca7` | 실패 |  | FAIL_OWNER |
| tfm2_comptest_unlock | INLINE@src/tfm2_comptest_unlock.rs:221 | `0x218ace7` | 0x290fd55 |  | FAIL_OWNER |
| tfm2_comptest_unlock | INLINE@src/tfm2_comptest_unlock.rs:123 | `0x218b081` | 0x2910065 |  | FAIL_OWNER |
| tfm2_comptest_unlock | INLINE@src/tfm2_comptest_unlock.rs:212 | `0x218b083` | 0x2910067 |  | FAIL_OWNER |
| tfm2_comptest_unlock | CT_CLIENT_HI | `0x21957e0` | 실패 |  | FAIL_OWNER |
| tfm2_comptest_unlock | INLINE@src/tfm2_comptest_unlock.rs:147 | `0x2786405` | 0x2c60195 | 0x2c6217d | DISAGREE_WMNEM |
| tfm2_comptest_unlock | INLINE@src/tfm2_comptest_unlock.rs:137 | `0x278a1a3` | 0x2c63f33 | 0x2c659cf | DISAGREE_WMNEM |
| tfm2_comptest_unlock | PATCHES | `0x278e488` | 0x2c68218 | 0x2c6aee7 | DISAGREE_WLOOSE |
| tfm2_comptest_unlock | CT_REGION_HI | `0x27a277c` | 실패 |  | FAIL |
| tfm2_comptest_unlock | ITEMCONV_RVA | `0x27e35c0` | 실패 |  | FAIL |
| tfm2_comptest_unlock | CT_CLIENT_LO | `0x2703b84` | 실패 | 0x253eb82 | FAIL_ALIGNED_EXACT |
| tfm2_comptest_unlock | RUNNER_VT_RVA | `0x42895f0` | 실패 |  | FAIL |
| tfm2_elemental_serpen | LAUNCHER_RET_A | `0x995be0` | 실패 | 0xe4b930 | FAIL_ALIGNED_WLOOSE_GAP |
| tfm2_elemental_serpen | LAUNCHER_RET_B | `0x99a3e8` | 실패 | 0xe50506 | FAIL_ALIGNED_WMNEM |
| tfm2_elemental_serpen | SPAWN_HOOKS | `0xb85330` | 실패 |  | FAIL |
| tfm2_elemental_serpen | SERPEN_RVA | `0x1be5aa0` | 실패 |  | FAIL |
| tfm2_elemental_serpen | DMGA_RVA | `0x1be1110` | 실패 |  | FAIL |
| tfm2_elemental_serpen | MOBATICK_RVA | `0x1c1ca30` | 실패 |  | FAIL |
| tfm2_elemental_serpen | LAUNCHER_RET_D | `0x209b82a` | 0x281a43a |  | NO_ALIGN |
| tfm2_elemental_serpen | LAUNCHER_RET_C | `0x2d70c9f` | 실패 |  | FAIL_OWNER |
| tfm2_champ_pos_lock | RVA_POS_MASK | `0x18f3e20` | 0x1a5aff0 |  | FN_WEAK(MID_OWNER_CG_NONE · 콜러 [1, 1] · 사영 0.25 · size 0.295) |
| tfm2_transfer_fix | RIP_SITES | `0x1d4ef1e` | 0x1e3218e | 0x1e321ba | DISAGREE_MNEM |
| tfm2_transfer_fix | RIP_SITES | `0x1d4ef46` | 0x1e321b6 | 0x1e321e9 | DISAGREE_LOOSE_GAP |
| tfm2_transfer_fix | RIP_SITES | `0x1d4efad` | 0x1e3221d | 0x1e3224f | DISAGREE_LOOSE_GAP |
| tfm2_transfer_fix | RVA_S_MAX | `0x1d4efb5` | 0x1e32225 | 0x1e32257 | DISAGREE_EXACT |
| tfm2_transfer_fix | RIP_SITES | `0x1d4efb9` | 0x1e32229 | 0x1e3225b | DISAGREE_LOOSE_GAP |
| tfm2_transfer_fix | INLINE@src/lib.rs:62 | `0x1d4f10c` | 0x1e3237c |  | NO_ALIGN |
| tfm2_transfer_fix | RIP_SITES | `0x41845f0` | 실패 |  | FAIL |
| tfm2_transfer_fix | RIP_SITES | `0x41b7f60` | 실패 |  | FAIL |
| tfm2_transfer_fix | INLINE@src/lib.rs:62 | `0x422af00` | 실패 |  | FAIL |
| ui_kit | RVA_DROP | `0x26ac240` | 실패 |  | FAIL |
| ui_kit | RVA_BUILD | `0x27d07f0` | 0x2cae940 |  | FN_WEAK(FN_HEAD_UNIQUE · 콜러 [2, 3] · 사영 0.6 · size 0.682) |
| ui_kit | RVA_UPDATE | `0x219a6f0` | 실패 |  | FAIL |
| ui_kit | RVA_RESPONSE | `0x2728a40` | 실패 |  | FAIL |
| tfm2_battle_lab | INLINE@lab/src/probe.rs:260 | `0xf26450` | 0x1601110 |  | FN_WEAK(BYTES_UNIQUE · 콜러 [3, 1] · 사영 0.14 · size 0.242) |
| tfm2_battle_lab | INLINE@lab/src/ai.rs:47 | `0x10ea500` | 실패 |  | FAIL |
| tfm2_battle_lab | DB_DECODE | `0x1380490` | 실패 |  | FAIL |
| tfm2_battle_lab | ADD_PART | `0x19a5ed0` | 실패 |  | FAIL |
| tfm2_battle_lab | INLINE@lab/src/lab.rs:259 | `0x19e6980` | 0x3556b10 |  | FN_WEAK(MID_OWNER_CG_NONE · 콜러 [3, 43] · 사영 0.67 · size 9.554) |
| tfm2_battle_lab | INLINE@lab/src/probe.rs:199 | `0x1bd3560` | 실패 |  | FAIL |
| tfm2_battle_lab | INLINE@lab/src/probe.rs:199 | `0x1be1e80` | 실패 |  | FAIL |
| tfm2_battle_lab | INLINE@lab/src/probe.rs:199 | `0x1be33f0` | 실패 |  | FAIL |
| tfm2_battle_lab | CONV_DC | `0x1dd65d0` | 실패 |  | FAIL |
| tfm2_battle_lab | FILL_DC | `0x1dd7720` | 0x1d6dce0 |  | FN_WEAK(BYTES_UNIQUE · 콜러 [3, 1] · 사영 0.0 · size 1.056) |
| tfm2_battle_lab | PART_ASSEMBLE | `0x2c26bf0` | 실패 |  | FAIL |
| tfm2_battle_lab | INLINE@lab/src/lab.rs:375 | `0x3fdca8d` | 실패 |  | FAIL |
| tfm2_battle_lab | VT_AI | `0x4138fa8` | 실패 |  | FAIL |
| tfm2_battle_lab | INLINE@lab/src/lab.rs:473 | `0x41cd8b8` | 실패 |  | FAIL |
| tfm2_battle_lab | VT_DC | `0x42440d0` | 실패 |  | FAIL |
| tfm2_battle_lab | SIMVT | `0x4385b90` | 실패 |  | FAIL |
| tfm2_battle_lab | ORACLE_SENTINEL | `0x5716008` | 실패 |  | FAIL |
| tfm2_ingame_lab | TITLE_UPDATE_CALL | `0x96e9f9` | 0xc75b79 |  | NO_ALIGN |
| tfm2_ingame_lab | DROP_DRAW_STATE | `0xde0ad0` | 실패 |  | FAIL |
| tfm2_ingame_lab | TITLE_UPDATE | `0xdf5fa0` | 실패 |  | FAIL |
| tfm2_ingame_lab | SIM_STEP_CALL | `0xdf92f7` | 실패 | 0xd0b922 | FAIL_ALIGNED_WMNEM |
| tfm2_ingame_lab | DRAW_UPDATE_CALL | `0xdf9d90` | 실패 | 0xd0bba4 | FAIL_ALIGNED_WMNEM |
| tfm2_ingame_lab | KEEP_ARENA_VIEW_BRANCH | `0xdf9da1` | 실패 | 0xd0bbb5 | FAIL_ALIGNED_WMNEM |
| tfm2_ingame_lab | KEEP_ARENA_VIEW_TARGET | `0xdfedc5` | 실패 | 0xd11105 | FAIL_ALIGNED_WMNEM |
| tfm2_ingame_lab | EXPERIENCE | `0x19e6980` | 0x3556b10 |  | FN_WEAK(MID_OWNER_CG_NONE · 콜러 [3, 43] · 사영 0.67 · size 9.554) |
| tfm2_ingame_lab | REPLAY_PLAY_HANDLER_RVA | `0x2d70330` | 실패 |  | FAIL |
| tfm2_ingame_lab | MOBA_WORLD_VTABLE | `0x41cd8b8` | 실패 |  | FAIL |
| tfm2_ingame_lab | TITLE_PREFETCH_WORLD_VTABLE | `0x42213f0` | 실패 |  | FAIL |
| tfm2_inhibitor | RVA_AI_BUILDER | `0x19b5420` | 실패 |  | FAIL |
| tfm2_inhibitor | RVA_TOWER_UPDATE | `0x1be3ea0` | 실패 |  | FAIL |
| tfm2_inhibitor | RVA_MOBATICK | `0x1c1ca30` | 실패 |  | FAIL |
| tfm2_inhibitor | RVA_ENTITY_CLONE | `0x1c75a10` | 0xdfaaf0 |  | FN_WEAK(BYTES_UNIQUE · 콜러 [12, 2] · 사영 1.0 · size 0.6) |
| tfm2_inhibitor | RVA_VT_MOBA_A | `0x42213f0` | 실패 |  | FAIL |
| tfm2_custom_playoffs | CUP_DRAW_CALL | `0x131e571` | 실패 | 0x1454551 | FAIL_ALIGNED_LOOSE_GAP |
| tfm2_custom_playoffs | UI_VTABLE | `0x43734b8` | 실패 |  | FAIL |
| tfm2_summoner_spells | AI_KILL_TARGET(잡을 만한 적 · sret) | `0xf26450` | 0x1601110 |  | FN_WEAK(BYTES_UNIQUE · 콜러 [3, 1] · 사영 0.14 · size 0.242) |
| tfm2_summoner_spells | CAST_START_SKILL2 | `0x1bd3560` | 실패 |  | FAIL |
| tfm2_summoner_spells | CAST_START_ULT | `0x1be1e80` | 실패 |  | FAIL |
| tfm2_summoner_spells | CAST_START_SKILL1 | `0x1be33f0` | 실패 |  | FAIL |

</details>

<details><summary>(참고) 생성물 모드 180건 — repin 판정 불필요(③④ 도구가 따로 판정) · 앞 30</summary>

| 모드 | 이름 | 구 | repin | aligned | 판정 |
|---|---|---|---|---|---|
| tfm2_detail_tactics | CALLER_RETURN_0xe4780f | `0xe4780f` | 0xfaf69f |  | NO_ALIGN |
| tfm2_detail_tactics | CALLER_RETURN_0xe49f98 | `0xe49f98` | 0xfb1e28 |  | NO_ALIGN |
| tfm2_detail_tactics | CALLER_RETURN_0xe4a7c9 | `0xe4a7c9` | 0xfb2659 | 0xfb27c4 | DISAGREE_WLOOSE_GAP |
| tfm2_detail_tactics | RELOCATED_BRANCH_0xe4a7ec | `0xe4a7ec` | 0xfb267c | 0xfb27e7 | DISAGREE_WLOOSE_GAP |
| tfm2_detail_tactics | CALLER_RETURN_0xe4acfe | `0xe4acfe` | 0xfb2b8e | 0xfb2cec | DISAGREE_WMNEM |
| tfm2_detail_tactics | extra_c029@0xe4adae | `0xe4adae` | 0xfb2c3e |  | NO_ALIGN |
| tfm2_detail_tactics | RELOCATED_BRANCH_0xe4af92 | `0xe4af92` | 0xfb2e22 | 0xfb2edd | DISAGREE_WMNEM |
| tfm2_detail_tactics | CALLER_RETURN_0xe4b0e3 | `0xe4b0e3` | 0xfb2f73 | 0xfb302f | DISAGREE_WMNEM |
| tfm2_detail_tactics | liner_roam_self_hp_41@0xe4b92f | `0xe4b92f` | 0xfb37bf | 0xfb3d45 | DISAGREE_WMNEM |
| tfm2_detail_tactics | CALLER_RETURN_0xe4b955 | `0xe4b955` | 0xfb37e5 | 0xfb3d6b | DISAGREE_WMNEM |
| tfm2_detail_tactics | extra_c008@0xe4bd4e | `0xe4bd4e` | 0xfb3bde | 0xfb3922 | DISAGREE_WLOOSE |
| tfm2_detail_tactics | CALLER_RETURN_0xe4c122 | `0xe4c122` | 0xfb3fb2 | 0xfb4074 | DISAGREE_WMNEM |
| tfm2_detail_tactics | CALLER_RETURN_0xe4ee83 | `0xe4ee83` | 0xfb6d13 | 0xfb6e74 | DISAGREE_WMNEM |
| tfm2_detail_tactics | liner_roam_self_hp_41@0xe4f09d | `0xe4f09d` | 0xfb6f2d |  | NO_ALIGN |
| tfm2_detail_tactics | CALLER_RETURN_0xe5139d | `0xe5139d` | 0xfb922d | 0xfb90de | DISAGREE_WMNEM |
| tfm2_detail_tactics | CALLER_RETURN_0xe517ba | `0xe517ba` | 0xfb964a | 0xfb9757 | DISAGREE_WMNEM |
| tfm2_detail_tactics | CALLER_RETURN_0xe61f6d | `0xe61f6d` | 0xfcacbd | 0xfcaccd | DISAGREE_EXACT |
| tfm2_detail_tactics | CALLER_RETURN_0xe65c51 | `0xe65c51` | 0xfcec51 | 0xfcebad | DISAGREE_EXACT |
| tfm2_detail_tactics | CALLER_RETURN_0xe677dd | `0xe677dd` | 0xfd07dd | 0xfd0664 | DISAGREE_MNEM |
| tfm2_detail_tactics | RELOCATED_BRANCH_0xe6c530 | `0xe6c530` | 0xfd4ac0 |  | NO_ALIGN |
| tfm2_detail_tactics | extra_c018@0xe6c551 | `0xe6c551` | 0xfd4ae1 |  | NO_ALIGN |
| tfm2_detail_tactics | CALLER_RETURN_0xe6fcd7 | `0xe6fcd7` | 0xfd95b7 | 0xfd95e1 | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_e003@0xe72c64 | `0xe72c64` | 0xfdc854 |  | NO_ALIGN |
| tfm2_detail_tactics | extra_e003@0xe73088 | `0xe73088` | 0xfdcca4 | 0xfdcc04 | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_e003@0xe7312a | `0xe7312a` | 0xfdca0a | 0xfdcca4 | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_e003@0xe731cc | `0xe731cc` | 0xfdcaac | 0xfdcd44 | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_e003@0xe7326e | `0xe7326e` | 0xfdcb4e | 0xfdcde4 | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_e003@0xe73318 | `0xe73318` | 0xfdcbf8 | 0xfdce8c | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_e003@0xe73486 | `0xe73486` | 0xfdcd66 | 0xfdcfa6 | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_e003@0xe73560 | `0xe73560` | 0xfdce40 | 0xfdd080 | DISAGREE_EXACT |

</details>

## 5. 구조체 오프셋 (재핀 후보값 기준 지문 대조)

- tfm2_level_cap — 기준선 지문 없음
- tfm2_champion_exclude — 일치
- banpick_view_plus — 일치
- ★**tfm2_comptest_unlock — 변화 12개 함수**
  - `ORACLE_RVA` 0x199bb30→0x1feba80 Δ+0x60 ×4 
  - `REFRESH_RVA` 0x2073be0→0x27f0dd0 Δ+0x7e0 ×8 
  - `CSEND_RVA` 0x207a8e0→0x27f7ad0 Δ+0x228 ×2 
  - `CGATE_RVA` 0x207e690→0x27fb880 Δ+0x228 ×3 
  - `RUN_RVA` 0x208f2a0→0x280db30 Δ+0x228 ×15 
  - `RPLY3_RVA` 0x2095050→0x2813c60 Δ+0x5b0 ×293 
  - `RPLY2_RVA` 0x20a5e00→0x2820ce0 Δ+0x228 ×2 
  - `ARRIVE_RVA` 0x20a6670→0x2821550 Δ+0x20 ×9 
  - `RESULT_RVA` 0x22862f0→0x307a1a0 Δ+0x90 ×7 
  - `LIVEB_RVA` 0x2287ae0→ - 재핀 실패 — 지문 대조 불가
  - `CT_REGION_LO` 0x27741e0→0x2c4df70 Δ+0xd0 ×23 
  - `ITEMCONV_RVA` 0x27e35c0→ - 재핀 실패 — 지문 대조 불가
- ★**tfm2_elemental_serpen — 변화 8개 함수**
  - `SPAWN_HOOKS` 0xb85330→ - 재핀 실패 — 지문 대조 불가
  - `RENDER_STEP_RVA` 0xd24e80→0x98bcb0 Δ+0x40 ×10 
  - `SERPEN_RVA` 0x1be5aa0→ - 재핀 실패 — 지문 대조 불가
  - `DMGB_RVA` 0x19e46d0→0x1b66ac0 Δ+0x78 ×9 
  - `DMGA_RVA` 0x1be1110→ - 재핀 실패 — 지문 대조 불가
  - `LAUNCHER_RVA` 0x19a3370→0x1ff3220 Δ+0x40 ×1 
  - `MOBATICK_RVA` 0x1c1ca30→ - 재핀 실패 — 지문 대조 불가
  - `KEYRES_RVA` 0x238b840→0x2f1d7a0 Δ+0xa0 ×3 
- ★**tfm2_champ_pos_lock — 변화 3개 함수**
  - `RVA_POS_MASK` 0x18f3e20→0x1a5aff0 Δ+0xb8 ×2 ⚠재핀 후보가 WEAK — 이 행은 엉뚱한 함수를 본 것일 수 있다(재핀 판정 후 다시)
  - `RVA_SELECT_SWAP` 0x20b8740→0x2833b50 Δ-0xef5e ×1 
  - `RVA_SWAP_CONFIRM` 0x2d36640→0x23bebf0 Δ+0x82c ×2 
- training_view_plus — 기준선 지문 없음
- facility_view_plus — 기준선 지문 없음
- custom_tier_assignment — 기준선 지문 없음
- tfm2_detail_tactics — 기준선 지문 없음
- tfm2_transfer_fix — 일치
- ★**ui_kit — 변화 5개 함수**
  - `RVA_DROP_PLAN` 0x364880→0x3727c0 - 사라짐 - / 생김 0x198,0x1c8,0x1d0,0x1f8 ⚠재핀 후보가 CLONE — 이 행은 엉뚱한 함수를 본 것일 수 있다(재핀 판정 후 다시)
  - `RVA_CLONE` 0x21e78a0→0x21e78a0 - 사라짐 0x11,0x20,0x28,0x38,0x48,0x50,0x58,0x68,0x78,0x80,0x88,0x98 / 생김 -
  - `RVA_BUILD` 0x27d07f0→0x2cae940 - 사라짐 0x10,0x20,0x30,0x40,0x50 / 생김 - ⚠재핀 후보가 WEAK — 이 행은 엉뚱한 함수를 본 것일 수 있다(재핀 판정 후 다시)
  - `RVA_UPDATE` 0x219a6f0→ - 재핀 실패 — 지문 대조 불가
  - `RVA_RESPONSE` 0x2728a40→ - 재핀 실패 — 지문 대조 불가
- tfm2_battle_lab — 기준선 지문 없음
- ★**tfm2_ingame_lab — 변화 9개 함수**
  - `DRAW_UPDATE` 0xd24e80→0x98bcb0 Δ+0x40 ×10 
  - `DROP_DRAW_STATE` 0xde0ad0→ - 재핀 실패 — 지문 대조 불가
  - `TITLE_UPDATE` 0xdf5fa0→ - 재핀 실패 — 지문 대조 불가
  - `SIM_STEP` 0x199bb30→0x1feba80 Δ+0x60 ×4 
  - `GAME_LAUNCH` 0x19a3370→0x1ff3220 Δ+0x40 ×1 
  - `EXPERIENCE` 0x19e6980→0x3556b10 Δ-0x2c0 ×14 ⚠재핀 후보가 WEAK — 이 행은 엉뚱한 함수를 본 것일 수 있다(재핀 판정 후 다시)
  - `BASE_ROSTER` 0x1dc5100→0x1ea9770 Δ+0x300 ×3 
  - `MODDED_ROSTER` 0x1dd4b80→0x1eb91f0 Δ+0x300 ×3 
  - `REPLAY_PLAY_HANDLER_RVA` 0x2d70330→ - 재핀 실패 — 지문 대조 불가
- ★**tfm2_inhibitor — 변화 9개 함수**
  - `RVA_AI_BUILDER` 0x19b5420→ - 재핀 실패 — 지문 대조 불가
  - `RVA_RECALC` 0x1bd6e00→0x1c9b7b0 Δ+0x78 ×26 
  - `RVA_ADD_BUFF` 0x1be25a0→0x1ca6eb0 Δ+0x78 ×3 
  - `RVA_TOWER_UPDATE` 0x1be3ea0→ - 재핀 실패 — 지문 대조 불가
  - `RVA_ADD_ENTITY` 0x1c12a20→0x1b97630 Δ+0x60 ×1 
  - `RVA_MOBATICK` 0x1c1ca30→ - 재핀 실패 — 지문 대조 불가
  - `RVA_ENTITY_CLONE` 0x1c75a10→0xdfaaf0 Δ+0x130 ×29 ⚠재핀 후보가 WEAK — 이 행은 엉뚱한 함수를 본 것일 수 있다(재핀 판정 후 다시)
  - `RVA_KEYRES` 0x238b840→0x2f1d7a0 Δ+0xa0 ×3 
  - `RVA_MINIMAP` 0x23a18c0→0x2f33650 Δ+0x40 ×10 
- ★**tfm2_custom_playoffs — 변화 2개 함수**
  - `MATCH_INSERT` 0x13d9a20→0x151ce90 Δ+0x1 ×2 
  - `CUP_DRAW` 0x17befc0→0x1b24070 Δ+0x1 ×2 
- tfm2_summoner_spells — 기준선 지문 없음

> apply 뒤 정식 `offsets.py check` → `sources` 는 따로 돈다(이 표는 apply 전 예보). [json](offsets_shifts.json)

## 6. ★상세전술 (tfm2_detail_tactics — 전술 100 · 패치창 218)

- (track.json 없음 — 단계 상태: 건너뜀 --skip)

## 7. 주소록 (addrbook — KB 에 적힌 함수·지점)

- (주소록 산출물 없음 — 단계 상태: 건너뜀 --skip)

## 8. 핫픽스 노출 표 (게임을 켜기 전에 볼 것)

- (`F:\claude\tfm2mods\MIG\patchday\hotfix_exposure_0.7.4.json` 없음)

## 9. 다음에 사람이 할 일 (순서대로 — 정확한 명령 = MIG\patchday\README.md)

1. **게임은 아직 켜지 말 것** — 8절 노출 표에서 낡은 주소로 패치하는 모드가 있는지 확인
2. 6절 상세전술: `detail_tactics\track.md`·review_queue → 사람 판정 → draft_targets 승격 → `gen_sites.py --ver 0.8.0b` → `build_local.ps1 -RunTests` → 인게임 검증
3. tfm2_tactics_verify: `tools\migrate_targets.py` (sites.rs 생성물 — repin apply 대상 아님)
4. 4절 apply 대상 잔여 판정 83건(+동형 클론) → `MIG\_mkfinal080b.py` 로 final 맵 → `repin.py apply <MOD…> --write`(생성물 모드 tfm2_detail_tactics·tfm2_tactics_verify 제외) → `rebase` → `coverage` → `offsets.py check`·`sources` → `bump_deps.py` → `env.py` → `run.py` 0
5. 2절 EDITED 함수 = 재현코드(ai_adjust·judge 계층)에 닿는지 확인
6. 7절 `addrmap.md` 구→신 표로 KB 갱신(record-keeper 경유)
7. REPORT `_0.8.0b_마이그.md`·모드별 03_시행착오·DONE.md 기록
