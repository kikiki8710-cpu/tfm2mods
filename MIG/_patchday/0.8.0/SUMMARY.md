# 패치날 요약 — 0.8.0

> 생성 2026-12-09 16:07:43 · `MIG\patchday\run_patchday.py` · 전체 소요 83s · 출력 = `F:\claude\tfm2mods\MIG\_patchday\0.8.0`

## 0. 버전

| | 기준(구) | 신 |
|---|---|---|
| 갈래 | **beta** — --branch beta 지정 | |
| 매니페스트 | 현행 `MIG\manifest` | |
| 라벨 | 0.8.0b | **0.8.0** |
| sha256 | `2EAC6113C30D17C0DA875035F2C0F3F7DC2167C06F3869DF857377E529EC5DA3` | `7AA5B1308F7527B7DE09196EF351A5552546084D93130F5AF46EB0F6F779C794` |
| 크기 | 101949952 B | 103913984 B |
| exe | `F:\claude\tfm2\tfm2_0.8.0b\TeamfightManager2.exe` | `F:\claude\tfm2\tfm2_0.8.0\TeamfightManager2.exe` |
| base_version.txt | — | `0.8.0` (C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2\mod-sdk-stable\base_version.txt) |

## 1. 단계 결과

| # | 단계 | 결과 | 종료코드 | 소요 | 메모 | 로그 |
|---|---|---|---|---|---|---|
| 0 | detect | 정상 | 0 | 0.3s | 0.8.0b → 0.8.0 · sha 7AA5B1308F7527B7 · 103913984 B | [log](logs/00_detect.log) |
| 1 | backup | 정상 (이전 실행 2026-12-09 15:03:49) | 0 | 3.9s | TeamfightManager2.exe: 복사 완료 103913984 B · sha 7AA5B1308F7527B7 / bundle.game_data: 복사 완료 1163515174 B · sha FA041BC6C57354AD | [log](logs/01_backup.log) |
| 2 | fnindex | 정상 (이전 실행 2026-12-09 15:04:51) | 0 | 61.5s | 기준 _fnidx_080b.pkl: 검증 통과 — 메타 경로 sha 일치 · 경계 181221/181221 일치 · skel 표본 48 일치 / 생성 후 검증: 메타 경로 sha 일치 · 경계 184876/184876 일치 · skel 표본 48 일치 | [log](logs/02_fnindex.log) |
| 3 | callgraph | 정상 (이전 실행 2026-12-09 15:05:32) | 0 | 41.0s | 기준 _cg_080b.pkl: 검증 통과 — callee 160541개 · 표본 40 일치 / 생성 후 검증: callee 164071개 · 표본 40 일치 | [log](logs/03_callgraph.log) |
| 4 | aidiff | 정상·검토 필요 (이전 실행 2026-12-09 15:08:59) | 0 | 206.8s | EDITED 289 · MERGED 0 · 사라짐 242 · 새로 생김 277 | [log](logs/04_aidiff.log) |
| 5 | check | 정상·검토 필요 (이전 실행 2026-12-09 15:08:59) | 1 | 0.3s | STALE·INVALID 649 (모드 18개 중 15개) | [log](logs/05_check.log) |
| 6 | repin | 정상·검토 필요 (이전 실행 2026-12-09 15:13:15) | 0 | 255.9s | 대상 649 · 엔진 해결 424 · 실패 225 · 사람 판정 필요 315(apply 대상 76 + 생성물 모드 239) · 동형 클론 주의 15 | [log](logs/06_repin.log) |
| 7 | offsets | 정상·검토 필요 (이전 실행 2026-12-09 15:13:17) | 1 | 1.9s | 변화 10개 모드 · 53개 함수 (기준 = repin_map.aligned.json) | [log](logs/07_offsets.log) |
| 8 | detail_tactics | 정상·검토 필요 | 1 | 83.0s | 검토 필요 항목 있음(정상) · 전술 AUTO 11 · REVIEW 95 · 창 242(자동 22) · 기본값 변경 전술 1 | [log](logs/08_detail_tactics.log) |
| 9 | addrbook | 건너뜀 |  | 0.0s | --only |  |
| 10 | summary | 정상 | 0 | 0s | SUMMARY.md |  |

## 2. AI 판단계층 (aidiff)

- ★**EDITED 289개** · MERGED 0 · SHIFTED 357 · IDENTICAL 136 · 사라짐 242 · 새로 생김 277 → 전문 [aidiff.md](aidiff.md)
  - `game-ai\src\action_score.rs` `0xf81080`→`0x11cd380`
  - `game-ai\src\action_score.rs` `0xf73280`→`0x11bf4f0`
  - `game-ai\src\action_score.rs` `0xf7d530`→`0x11c9190`
  - `game-ai\src\action_score.rs` `0xf81400`→`0x11b7cb0`
  - `game-ai\src\action_score.rs` `0xf76cb0`→`0x11c2df0`
  - `game-ai\src\action_score.rs` `0xf6f590`→`0x11bab30`
  - `game-ai\src\action_score.rs` `0x11a2fd0`→`0x11bce20`
  - `game-ai\src\action_score.rs` `0xf64ba0`→`0x11cd270`
  - `game-ai\src\action_score.rs` `0xf6e080`→`0x11bb310`
  - `game-ai\src\ai_utils.rs` `0x1184f70`→`0x10cdef0`
  - `game-ai\src\ai_utils.rs` `0x126d7d0`→`0xff4180`
  - `game-ai\src\ai_utils.rs` `0x126d6a0`→`0xff4290`
  - `game-ai\src\ai_utils.rs` `0x1121b30`→`0x12956d0`
  - `game-ai\src\ai_utils.rs` `0x10d45e0`→`0x10d5250`
  - `game-ai\src\ai_utils.rs` `0x102f7c0`→`0x1025040`
  - `game-ai\src\ai_utils.rs` `0x11ca1e0`→`0x106d040`
  - `game-ai\src\buff_value.rs` `0x10c3c00`→`0x111c1a0`
  - `game-ai\src\decision_trace.rs` `0x10acce0`→`0x126f000`
  - `game-ai\src\fight_check.rs` `0x12acbb0`→`0x11331d0`
  - `game-ai\src\fight_check.rs` `0x12b0e30`→`0x1137000`
  - `game-ai\src\fight_check.rs` `0x12a1c30`→`0x1127f80`
  - `game-ai\src\fight_check.rs` `0x12aeba0`→`0x1134c00`
  - `game-ai\src\fight_check.rs` `0x12a0cb0`→`0x1127000`
  - `game-ai\src\fight_check.rs` `0x12b71e0`→`0x113c510`
  - `game-ai\src\fight_check.rs` `0x12acfa0`→`0x11335c0`
  - `game-ai\src\fight_check.rs` `0x12a06a0`→`0x111a970`
  - `game-ai\src\fight_check.rs` `0x12b6530`→`0x113bbc0`
  - `game-ai\src\fight_check.rs` `0x12b52b0`→`0x113a970`
  - `game-ai\src\fight_check.rs` `0x12ab0a0`→`0xfd1190`
  - `game-ai\src\fight_check.rs` `0x12a2910`→`0x1047240`
  - `game-ai\src\finish_race.rs` `0x1108e40`→`0x10937b0`
  - `game-ai\src\finish_race.rs` `0x1165570`→`0x1197730`
  - `game-ai\src\finish_race.rs` `0x1173180`→`0x119bc90`
  - `game-ai\src\finish_race.rs` `0x115d7b0`→`0x118fdb0`
  - `game-ai\src\finish_race.rs` `0x1174af0`→`0x119a510`
  - `game-ai\src\finish_race.rs` `0x1163a90`→`0x1195a80`
  - `game-ai\src\finish_race.rs` `0x1166d30`→`0x1199130`
  - `game-ai\src\finish_race.rs` `0x11762c0`→`0x119d1b0`
  - `game-ai\src\finish_race.rs` `0x115c240`→`0x1071870`
  - `game-ai\src\finish_race.rs` `0x1193cd0`→`0xfb4800`
  - … 외 249개

## 3. 매니페스트 STALE (mig_verify check)

| 모드 | PASS | STALE·INVALID | (INVALID) |
|---|---|---|---|
| tfm2_level_cap | 0 | **2** |  |
| tfm2_champion_exclude | 0 | **1** |  |
| banpick_view_plus | 0 | **28** |  |
| tfm2_comptest_unlock | 2 | **66** |  |
| tfm2_elemental_serpen | 0 | **18** |  |
| tfm2_champ_pos_lock | 0 | **4** |  |
| training_view_plus | 0 | 0 |  |
| facility_view_plus | 0 | 0 |  |
| custom_tier_assignment | 0 | 0 |  |
| tfm2_detail_tactics | 0 | **371** |  |
| tfm2_transfer_fix | 0 | **10** |  |
| ui_kit | 0 | **11** |  |
| tfm2_battle_lab | 0 | **47** |  |
| tfm2_ingame_lab | 0 | **33** |  |
| tfm2_inhibitor | 0 | **12** |  |
| tfm2_custom_playoffs | 1 | **23** |  |
| tfm2_summoner_spells | 0 | **8** |  |
| tfm2_salary_rework | 0 | **15** |  |

합계 STALE·INVALID = **649** · 전문 [log](logs/05_check.log)

## 4. 재핀 계획 (repin plan + sitealign) — ★apply 안 함

- 대상 649 · 엔진 해결 424 · 실패 225 · 사람 판정 필요 315 (실패 + sitealign AGREE 아님 + 함수시작 WEAK) · 동형 클론 주의 15 · 파일 [repin_map.aligned.json](repin_map.aligned.json)
  - ★**repin apply 대상 사람 판정 = 76건** (아래 표 전부) · 생성물 모드 239건(tfm2_detail_tactics)은 **repin 판정 불필요** — sites.rs 가 생성물이라 6절 상세전술(③ track_update)·④ migrate_targets 가 따로 추적한다(참고용으로만 repin_review.md 뒤쪽에 둔다)
- 엔진 판별 종류: BYTES_UNIQUE=241, FAIL=225, MID_OWNER_CG_NONE=60, MID_OWNER_HEAD_UNIQUE=39, FN_UNIQUE=27, MID_OWNER_UNIQUE=24, FN_HEAD_UNIQUE=14, MID_OWNER_CG_MULTI=8, MID_OWNER_CG_NONE_caller=7, MID_OWNER_CG_MULTI_caller=4
- sitealign(함수 중간 사이트): AGREE=187, DISAGREE_EXACT=29, DISAGREE_LOOSE_GAP=8, DISAGREE_MNEM=12, DISAGREE_WLOOSE=1, DISAGREE_WMNEM=3, FAIL_ALIGNED_EXACT=34, FAIL_ALIGNED_LOOSE_GAP=5, FAIL_ALIGNED_MNEM=9, FAIL_ALIGNED_WLOOSE=1, FAIL_ALIGNED_WLOOSE_GAP=5, FAIL_ALIGNED_WMNEM=10, FAIL_NO_ALIGN=27, FAIL_OWNER=101, NO_ALIGN=29
- 함수시작 교차검증(콜러 수·callee 사영·size 비 2/3, [repin_fncheck.json](repin_fncheck.json)): CLONE=15, STRONG=121
- ⚠「사람 판정 필요」 밖(AGREE·STRONG)도 **후보**다 — apply 전 MIG\README 0.6.0 절 규칙으로 최종 확정.

| 모드 | 대상 | 해결 | 실패 | 정렬 AGREE | 함수 WEAK | 클론 | 사람 판정 |
|---|---|---|---|---|---|---|---|
| tfm2_level_cap | 2 | 1 | 1 | 1 | 0 | 0 | **1** |
| tfm2_champion_exclude | 1 | 1 | 0 | 0 | 0 | 1 | 0 |
| banpick_view_plus | 28 | 28 | 0 | 6 | 0 | 2 | 0 |
| tfm2_comptest_unlock | 66 | 62 | 4 | 31 | 0 | 3 | **8** |
| tfm2_elemental_serpen | 18 | 14 | 4 | 0 | 0 | 1 | **6** |
| tfm2_champ_pos_lock | 4 | 4 | 0 | 0 | 0 | 0 | 0 |
| training_view_plus | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| facility_view_plus | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| custom_tier_assignment | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| tfm2_detail_tactics (생성물 — ③④, apply 안 함) | 371 | 200 | 171 | 132 | 0 | 0 | 239(참고) |
| tfm2_transfer_fix | 10 | 7 | 3 | 0 | 0 | 0 | **9** |
| ui_kit | 11 | 9 | 2 | 0 | 0 | 5 | **2** |
| tfm2_battle_lab | 47 | 32 | 15 | 0 | 0 | 2 | **15** |
| tfm2_ingame_lab | 33 | 23 | 10 | 12 | 0 | 1 | **10** |
| tfm2_inhibitor | 12 | 7 | 5 | 0 | 0 | 0 | **5** |
| tfm2_custom_playoffs | 23 | 19 | 4 | 5 | 0 | 0 | **8** |
| tfm2_summoner_spells | 8 | 5 | 3 | 0 | 0 | 0 | **3** |
| tfm2_salary_rework | 15 | 12 | 3 | 0 | 0 | 0 | **9** |

<details><summary>동형 클론 주의 15건 (같은 skel 의 함수가 신 exe 에 여럿 — 콜러 문맥으로 확인)</summary>

| 모드 | 이름 | 구 | 후보 | 비고 |
|---|---|---|---|---|
| tfm2_champion_exclude | HOOK_RVA | `0x21f0e40` | 0x226e0d0 | MID_OWNER_CG_MULTI · 같은 skel 2개 |
| banpick_view_plus | RVA_ASSET_GET | `0x159820` | 0x269f80 | MID_OWNER_CG_MULTI · 같은 skel 30개 |
| banpick_view_plus | RVA_ANIM_GET | `0x264830` | 0x26a3c0 | MID_OWNER_CG_MULTI · 같은 skel 30개 |
| tfm2_comptest_unlock | LOADER_RVA | `0x3bfc60` | 0x3c8840 | MID_OWNER_CG_MULTI · 같은 skel 30개 |
| tfm2_comptest_unlock | CTX_DROP_RVA | `0x27526d0` | 0x23760c0 | MID_OWNER_CG_MULTI_caller · 같은 skel 4개 |
| tfm2_comptest_unlock | CLONE_CHAMP_RVA | `0x24a5ba0` | 0x256ba50 | MID_OWNER_CG_NONE · 같은 skel 5개 |
| tfm2_elemental_serpen | UILOADER_RVA | `0xc96080` | 0x3c8840 | MID_OWNER_CG_MULTI · 같은 skel 30개 |
| ui_kit | RVA_DROP_MAP | `0x35ecc0` | 0x366b90 | MID_OWNER_CG_MULTI · 같은 skel 2개 |
| ui_kit | RVA_DROP_PLAN | `0x3727c0` | 0x37aea0 | MID_OWNER_CG_MULTI_caller · 같은 skel 2개 |
| ui_kit | RVA_INSERT | `0x8864f0` | 0xea8f60 | MID_OWNER_CG_MULTI_caller · 같은 skel 6개 |
| ui_kit | RVA_SEND | `0x3057200` | 0x26e5f40 | BYTES_UNIQUE · 같은 skel 3개 |
| ui_kit | RVA_RESPONSE | `0x2be33b0` | 0x30beea0 | BYTES_UNIQUE · 같은 skel 2개 |
| tfm2_battle_lab | FRAME_DROP | `0x24e9db0` | 0xd51690 | MID_OWNER_CG_MULTI · 같은 skel 6개 |
| tfm2_battle_lab | GROW_DC | `0x44c87f0` | 0x465f550 | MID_OWNER_CG_MULTI_caller · 같은 skel 13개 |
| tfm2_ingame_lab | GROW_PAUSE_STACK | `0x4493f30` | 0x4626de0 | BYTES_UNIQUE · 같은 skel 70개 |

</details>
- 전 목록 = [repin_review.md](repin_review.md)

<details open><summary>★repin apply 대상 사람 판정 76건</summary>

| 모드 | 이름 | 구 | repin | aligned | 판정 |
|---|---|---|---|---|---|
| tfm2_level_cap | RVA_UI_CMP | `0x98396b` | 실패 | 0xd26f2b | FAIL_ALIGNED_WLOOSE_GAP |
| tfm2_comptest_unlock | DRIVE_RVA | `0xeab7ea` | 실패 | 0xc2a08a | FAIL_ALIGNED_WMNEM |
| tfm2_comptest_unlock | DRIVE_RESUME_RVA | `0xeab7fd` | 실패 | 0xc2a0a8 | FAIL_ALIGNED_WLOOSE |
| tfm2_comptest_unlock | INLINE@src/tfm2_comptest_unlock.rs:110 | `0x290fd15` | 0x2520875 | 0x25208b4 | DISAGREE_WLOOSE |
| tfm2_comptest_unlock | INLINE@src/tfm2_comptest_unlock.rs:147 | `0x2c6217d` | 0x31306dd | 0x313163a | DISAGREE_WMNEM |
| tfm2_comptest_unlock | INLINE@src/tfm2_comptest_unlock.rs:137 | `0x2c659cf` | 0x3133f2f | 0x31353b9 | DISAGREE_WMNEM |
| tfm2_comptest_unlock | CT_REGION_HI | `0x2c7e837` | 실패 |  | FAIL |
| tfm2_comptest_unlock | CT_CLIENT_LO | `0x253eb82` | 0x30a6592 | 0x30a64f9 | DISAGREE_WMNEM |
| tfm2_comptest_unlock | RUNNER_VT_RVA | `0x4893568` | 실패 |  | FAIL |
| tfm2_elemental_serpen | LAUNCHER_RET_A | `0xe4b930` | 실패 | 0xbc9776 | FAIL_ALIGNED_WLOOSE_GAP |
| tfm2_elemental_serpen | LAUNCHER_RET_B | `0xe50506` | 실패 | 0xbce617 | FAIL_ALIGNED_WLOOSE_GAP |
| tfm2_elemental_serpen | SPAWN_HOOKS | `0x861e70` | 실패 |  | FAIL |
| tfm2_elemental_serpen | MOBATICK_RVA | `0x1ba2ab0` | 실패 |  | FAIL |
| tfm2_elemental_serpen | LAUNCHER_RET_D | `0x2817edd` | 0x23f27cd | 0x23f4d9e | DISAGREE_EXACT |
| tfm2_elemental_serpen | LAUNCHER_RET_C | `0x260dec9` | 0x27624b9 | 0x2764ae0 | DISAGREE_EXACT |
| tfm2_transfer_fix | RIP_SITES | `0x1e321ba` | 0x190360a | 0x19035de | DISAGREE_MNEM |
| tfm2_transfer_fix | RIP_SITES | `0x1e321e9` | 0x1903639 | 0x1903606 | DISAGREE_LOOSE_GAP |
| tfm2_transfer_fix | RIP_SITES | `0x1e3224f` | 0x190369f | 0x190366d | DISAGREE_LOOSE_GAP |
| tfm2_transfer_fix | RVA_S_MAX | `0x1e32257` | 0x19036a7 | 0x1903675 | DISAGREE_EXACT |
| tfm2_transfer_fix | RIP_SITES | `0x1e3225b` | 0x19036ab | 0x1903679 | DISAGREE_LOOSE_GAP |
| tfm2_transfer_fix | INLINE@src/lib.rs:62 | `0x1e323ab` | 0x19037fb |  | NO_ALIGN |
| tfm2_transfer_fix | RIP_SITES | `0x474eff0` | 실패 |  | FAIL |
| tfm2_transfer_fix | RIP_SITES | `0x4761b88` | 실패 |  | FAIL |
| tfm2_transfer_fix | INLINE@src/lib.rs:62 | `0x47f3d70` | 실패 |  | FAIL |
| ui_kit | RVA_DROP | `0x2b83d40` | 실패 |  | FAIL |
| ui_kit | RVA_UPDATE | `0x2926c60` | 실패 |  | FAIL |
| tfm2_battle_lab | PARSE_DC | `0x3e78a0` | 실패 |  | FAIL |
| tfm2_battle_lab | INLINE@lab/src/probe.rs:251 | `0xfdff00` | 실패 |  | FAIL |
| tfm2_battle_lab | INLINE@lab/src/probe.rs:260 | `0x118ccb0` | 실패 |  | FAIL |
| tfm2_battle_lab | INLINE@lab/src/probe.rs:252 | `0x117a580` | 실패 |  | FAIL |
| tfm2_battle_lab | INLINE@lab/src/probe.rs:272 | `0xf23650` | 실패 |  | FAIL |
| tfm2_battle_lab | INLINE@lab/src/probe.rs:258 | `0xf4b5e0` | 실패 |  | FAIL |
| tfm2_battle_lab | INLINE@lab/src/probe.rs:266 | `0x10d4230` | 실패 |  | FAIL |
| tfm2_battle_lab | INLINE@lab/src/main.rs:275 | `0x3a0b850` | 실패 |  | FAIL |
| tfm2_battle_lab | VT_AI | `0x46ffa50` | 실패 |  | FAIL |
| tfm2_battle_lab | INLINE@lab/src/lab.rs:473 | `0x483ed80` | 실패 |  | FAIL |
| tfm2_battle_lab | VT_DC | `0x4810358` | 실패 |  | FAIL |
| tfm2_battle_lab | SIMVT | `0x499c078` | 실패 |  | FAIL |
| tfm2_battle_lab | ORACLE_SENTINEL | `0x5dfc008` | 실패 |  | FAIL |
| tfm2_battle_lab | AI_FACTORY_FN_SLOT | `0x5dfc620` | 실패 |  | FAIL |
| tfm2_battle_lab | AI_FACTORY_STATE | `0x5dfc628` | 실패 |  | FAIL |
| tfm2_ingame_lab | TITLE_UPDATE_CALL | `0xc75ba9` | 실패 |  | FAIL_OWNER |
| tfm2_ingame_lab | DROP_SIM | `0xcf7e80` | 실패 |  | FAIL |
| tfm2_ingame_lab | DROP_DRAW_STATE | `0xcef5f0` | 실패 |  | FAIL |
| tfm2_ingame_lab | TITLE_UPDATE | `0xd07800` | 실패 |  | FAIL |
| tfm2_ingame_lab | SIM_STEP_CALL | `0xd0b922` | 실패 | 0x979297 | FAIL_ALIGNED_WLOOSE_GAP |
| tfm2_ingame_lab | DRAW_UPDATE_CALL | `0xd0bba4` | 실패 | 0x979506 | FAIL_ALIGNED_WLOOSE_GAP |
| tfm2_ingame_lab | KEEP_ARENA_VIEW_BRANCH | `0xd0bbb5` | 실패 | 0x979517 | FAIL_ALIGNED_WMNEM |
| tfm2_ingame_lab | KEEP_ARENA_VIEW_TARGET | `0xd11105` | 실패 |  | FAIL_NO_ALIGN |
| tfm2_ingame_lab | MOBA_WORLD_VTABLE | `0x483ed80` | 실패 |  | FAIL |
| tfm2_ingame_lab | TITLE_PREFETCH_WORLD_VTABLE | `0x479dc50` | 실패 |  | FAIL |
| tfm2_inhibitor | RVA_AI_BUILDER | `0x1b3d450` | 실패 |  | FAIL |
| tfm2_inhibitor | RVA_TOWER_UPDATE | `0x20130d0` | 실패 |  | FAIL |
| tfm2_inhibitor | RVA_MOBATICK | `0x1ba2ab0` | 실패 |  | FAIL |
| tfm2_inhibitor | RVA_VT_MOBA_A | `0x479dc50` | 실패 |  | FAIL |
| tfm2_inhibitor | RVA_MINION_RANGE_GATE | `0x1b62517` | 실패 | 0x1bc7aba | FAIL_ALIGNED_EXACT |
| tfm2_custom_playoffs | UI_VTABLE | `0x49a4d60` | 실패 |  | FAIL |
| tfm2_custom_playoffs | LEAGUE_LAST | `0x2c22aac` | 실패 |  | FAIL_OWNER |
| tfm2_custom_playoffs | SEASON_LAST | `0x1af8b51` | 실패 |  | FAIL_OWNER |
| tfm2_custom_playoffs | RANK_CORE_CALL | `0x1ff7ede` | 0x15cf9ee | 0x15cf9f0 | DISAGREE_LOOSE_GAP |
| tfm2_custom_playoffs | RANK_VIEW | `0x31e31b0` | 실패 |  | FAIL |
| tfm2_custom_playoffs | RANK_VIEW_CALL_1 | `0x270093a` | 0x267a6ea |  | NO_ALIGN |
| tfm2_custom_playoffs | RANK_VIEW_CALL_2 | `0x2700976` | 0x267a726 |  | NO_ALIGN |
| tfm2_custom_playoffs | RANK_LEN | `0x354d43f` | 0x2c26dbf |  | NO_ALIGN |
| tfm2_summoner_spells | AI_FLEE_DECIDE(그냥 도망=3) | `0xfdff00` | 실패 |  | FAIL |
| tfm2_summoner_spells | AI_KILL_TARGET(잡을 만한 적 · sret) | `0x118ccb0` | 실패 |  | FAIL |
| tfm2_summoner_spells | AI_ESCAPE_DMG(탈출 중 맞을 피해) | `0x117a580` | 실패 |  | FAIL |
| tfm2_salary_rework | RIP_SITES | `0x1e321ba` | 0x190360a | 0x19035de | DISAGREE_MNEM |
| tfm2_salary_rework | RIP_SITES | `0x1e321e9` | 0x1903639 | 0x1903606 | DISAGREE_LOOSE_GAP |
| tfm2_salary_rework | RIP_SITES | `0x1e3224f` | 0x190369f | 0x190366d | DISAGREE_LOOSE_GAP |
| tfm2_salary_rework | RVA_S_MAX | `0x1e32257` | 0x19036a7 | 0x1903675 | DISAGREE_EXACT |
| tfm2_salary_rework | RIP_SITES | `0x1e3225b` | 0x19036ab | 0x1903679 | DISAGREE_LOOSE_GAP |
| tfm2_salary_rework | RIP_SITES | `0x1e323ab` | 0x19037fb |  | NO_ALIGN |
| tfm2_salary_rework | RIP_SITES | `0x474eff0` | 실패 |  | FAIL |
| tfm2_salary_rework | RIP_SITES | `0x4761b88` | 실패 |  | FAIL |
| tfm2_salary_rework | RIP_SITES | `0x47f3d70` | 실패 |  | FAIL |

</details>

<details><summary>(참고) 생성물 모드 239건 — repin 판정 불필요(③④ 도구가 따로 판정) · 앞 30</summary>

| 모드 | 이름 | 구 | repin | aligned | 판정 |
|---|---|---|---|---|---|
| tfm2_detail_tactics | extra_c010@0xf292c5 | `0xf292c5` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c033@0xf2a045 | `0xf2a045` | 0x1227bb6 |  | FAIL_OWNER |
| tfm2_detail_tactics | CALLER_RETURN_0xf4247c | `0xf4247c` | 실패 |  | FAIL_NO_ALIGN |
| tfm2_detail_tactics | extra_c048@0xf68483 | `0xf68483` | 실패 |  | FAIL_NO_ALIGN |
| tfm2_detail_tactics | extra_c048@0xf6862d | `0xf6862d` | 실패 | 0x11ac9d9 | FAIL_ALIGNED_WMNEM |
| tfm2_detail_tactics | extra_c048@0xf68653 | `0xf68653` | 실패 |  | FAIL_NO_ALIGN |
| tfm2_detail_tactics | RELOCATED_BRANCH_0xf68671 | `0xf68671` | 실패 |  | FAIL_NO_ALIGN |
| tfm2_detail_tactics | extra_c050@0xf68d05 | `0xf68d05` | 실패 |  | FAIL_NO_ALIGN |
| tfm2_detail_tactics | extra_c050@0xf68d1d | `0xf68d1d` | 실패 |  | FAIL_NO_ALIGN |
| tfm2_detail_tactics | extra_c050@0xf68d25 | `0xf68d25` | 실패 |  | FAIL_NO_ALIGN |
| tfm2_detail_tactics | extra_c050@0xf68de1 | `0xf68de1` | 실패 |  | FAIL_NO_ALIGN |
| tfm2_detail_tactics | extra_c050@0xf68e08 | `0xf68e08` | 실패 |  | FAIL_NO_ALIGN |
| tfm2_detail_tactics | combat_avoid_hp_41@0xf6ab7c | `0xf6ab7c` | 실패 | 0x11aedb5 | FAIL_ALIGNED_EXACT |
| tfm2_detail_tactics | combat_avoid_count_margin_2@0xf6ab86 | `0xf6ab86` | 실패 | 0x11aedbf | FAIL_ALIGNED_EXACT |
| tfm2_detail_tactics | extra_c050@0xf6b392 | `0xf6b392` | 실패 | 0x11b0757 | FAIL_ALIGNED_WMNEM |
| tfm2_detail_tactics | extra_c050@0xf6c2a5 | `0xf6c2a5` | 실패 |  | FAIL_NO_ALIGN |
| tfm2_detail_tactics | extra_c035@0xf6de11 | `0xf6de11` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | self_risk_ignore_hp_35@0xf6f1fd | `0xf6f1fd` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | combat_retreat_hp_35@0xf71f82 | `0xf71f82` | 0x11be5d2 |  | NO_ALIGN |
| tfm2_detail_tactics | RELOCATED_BRANCH_0xf71fea | `0xf71fea` | 0x11be63a |  | NO_ALIGN |
| tfm2_detail_tactics | extra_c020@0xf735ee | `0xf735ee` | 실패 | 0x11bf710 | FAIL_ALIGNED_MNEM |
| tfm2_detail_tactics | extra_c020@0xf73607 | `0xf73607` | 실패 | 0x11bf722 | FAIL_ALIGNED_MNEM |
| tfm2_detail_tactics | extra_n005@0xf762a0 | `0xf762a0` | 실패 |  | FAIL_NO_ALIGN |
| tfm2_detail_tactics | extra_c013@0xf78bf1 | `0xf78bf1` | 0x11c49b1 | 0x11c49a1 | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_c013@0xf78c0a | `0xf78c0a` | 0x11c49ca | 0x11c49ba | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_c013@0xf78cd3 | `0xf78cd3` | 0x11c4a93 | 0x11c4a89 | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_c013@0xf78e6c | `0xf78e6c` | 0x11c4c2c | 0x11c4c22 | DISAGREE_EXACT |
| tfm2_detail_tactics | self_risk_ignore_hp_35@0xf815e9 | `0xf815e9` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c049@0xf81c35 | `0xf81c35` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c052@0xf826e0 | `0xf826e0` | 실패 |  | FAIL_OWNER |

</details>

## 5. 구조체 오프셋 (재핀 후보값 기준 지문 대조)

- tfm2_level_cap — 기준선 지문 없음
- tfm2_champion_exclude — 일치
- ★**banpick_view_plus — 변화 1개 함수**
  - `RVA_FX_SET` 0x284b0f0→0x2429c90 Δ+0x48 ×10 
- ★**tfm2_comptest_unlock — 변화 9개 함수**
  - `ORACLE_RVA` 0x1feba80→0x15af8d0 Δ+0xc0 ×4 
  - `REFRESH_RVA` 0x27f0dd0→0x23cb400 Δ+0xe8 ×13 
  - `CGATE_RVA` 0x27fb880→0x23d5fb0 Δ+0xe8 ×3 
  - `RUN_RVA` 0x280db30→0x23e8420 Δ+0xe8 ×6 
  - `RPLY3_RVA` 0x2813c60→0x23ee550 Δ+0xe8 ×285 
  - `LIVEB_RVA` 0x307bd20→0x36a9260 Δ+0xe8 ×294 
  - `CLONE_CHAMP_RVA` 0x24a5ba0→0x256ba50 Δ-0x8 ×269 ⚠재핀 후보가 CLONE — 이 행은 엉뚱한 함수를 본 것일 수 있다(재핀 판정 후 다시)
  - `CT_REGION_LO` 0x2c4df70→0x311c4d0 Δ+0x30 ×20 
  - `SREG_RVA` 0x2cb2c10→0x317c210 Δ+0x8 ×1 
- ★**tfm2_elemental_serpen — 변화 4개 함수**
  - `SPAWN_HOOKS` 0x861e70→ - 재핀 실패 — 지문 대조 불가
  - `RENDER_STEP_RVA` 0x98bcb0→0xd2f130 Δ+0x18 ×18 
  - `DMGB_RVA` 0x1b66ac0→0x1bcbc90 Δ+0xc0 ×2 
  - `MOBATICK_RVA` 0x1ba2ab0→ - 재핀 실패 — 지문 대조 불가
- ★**tfm2_champ_pos_lock — 변화 3개 함수**
  - `RVA_SELECT_SWAP` 0x2833b50→0x24125d0 Δ+0x48 ×5 
  - `RVA_PICK_CLICK` 0x23be330→0x32b9b00 Δ+0x48 ×3 
  - `RVA_SWAP_CONFIRM` 0x23bebf0→0x32ba470 Δ+0x48 ×4 
- training_view_plus — 기준선 지문 없음
- facility_view_plus — 기준선 지문 없음
- custom_tier_assignment — 기준선 지문 없음
- tfm2_detail_tactics — 기준선 지문 없음
- tfm2_transfer_fix — 일치
- ★**ui_kit — 변화 1개 함수**
  - `RVA_UPDATE` 0x2926c60→ - 재핀 실패 — 지문 대조 불가
- ★**tfm2_battle_lab — 변화 17개 함수**
  - `PARSE_DC` 0x3e78a0→ - 재핀 실패 — 지문 대조 불가
  - `INLINE@lab/src/probe.rs:251` 0xfdff00→ - 재핀 실패 — 지문 대조 불가
  - `INLINE@lab/src/probe.rs:260` 0x118ccb0→ - 재핀 실패 — 지문 대조 불가
  - `INLINE@lab/src/probe.rs:252` 0x117a580→ - 재핀 실패 — 지문 대조 불가
  - `INLINE@lab/src/probe.rs:272` 0xf23650→ - 재핀 실패 — 지문 대조 불가
  - `INLINE@lab/src/probe.rs:258` 0xf4b5e0→ - 재핀 실패 — 지문 대조 불가
  - `INLINE@lab/src/probe.rs:283` 0xf4e9d0→0x11a3950 Δ+0xc8 ×9 
  - `INLINE@lab/src/probe.rs:266` 0x10d4230→ - 재핀 실패 — 지문 대조 불가
  - `INLINE@lab/src/ai.rs:47` 0x10d7f60→0x12a2a20 Δ-0x320 ×2 
  - `INLINE@lab/src/probe.rs:259` 0x1222580→0x1052070 Δ-0x320 ×2 
  - `DB_DECODE` 0x14c0be0→0x14af2f0 Δ+0x50 ×16 
  - `PAST_DC` 0x14f7f60→0x14e7050 Δ+0x18 ×3 
- ★**tfm2_ingame_lab — 변화 9개 함수**
  - `DROP_SIM` 0xcf7e80→ - 재핀 실패 — 지문 대조 불가
  - `DRAW_UPDATE` 0x98bcb0→0xd2f130 Δ+0x18 ×18 
  - `DROP_DRAW_STATE` 0xcef5f0→ - 재핀 실패 — 지문 대조 불가
  - `TITLE_UPDATE` 0xd07800→ - 재핀 실패 — 지문 대조 불가
  - `SIM_STEP` 0x1feba80→0x15af8d0 Δ+0xc0 ×4 
  - `EXPERIENCE` 0x1b68d60→0x1bcdf30 Δ+0xc0 ×9 
  - `BASE_ROSTER` 0x1ea9770→0x1981710 Δ+0x18 ×2 
  - `MODDED_ROSTER` 0x1eb91f0→0x1991460 Δ+0x18 ×1 
  - `REPLAY_PLAY_HANDLER_RVA` 0x23fd640→0x32eaca0 Δ+0xe8 ×5 
- ★**tfm2_inhibitor — 변화 4개 함수**
  - `RVA_AI_BUILDER` 0x1b3d450→ - 재핀 실패 — 지문 대조 불가
  - `RVA_TOWER_UPDATE` 0x20130d0→ - 재핀 실패 — 지문 대조 불가
  - `RVA_MOBATICK` 0x1ba2ab0→ - 재핀 실패 — 지문 대조 불가
  - `RVA_MINIMAP` 0x2f33650→0x3541b30 Δ+0x18 ×7 
- ★**tfm2_custom_playoffs — 변화 1개 함수**
  - `UI_STATE_GET` 0x3a60cd0→0x3c0de80 Δ+0x18 ×1 
- ★**tfm2_summoner_spells — 변화 4개 함수**
  - `AI_FLEE_DECIDE(그냥 도망=3)` 0xfdff00→ - 재핀 실패 — 지문 대조 불가
  - `AI_KILL_TARGET(잡을 만한 적 · sret)` 0x118ccb0→ - 재핀 실패 — 지문 대조 불가
  - `AI_ESCAPE_DMG(탈출 중 맞을 피해)` 0x117a580→ - 재핀 실패 — 지문 대조 불가
  - `AI_CANT_CATCH(도망치는 적 못 따라잡음)` 0x1222580→0x1052070 Δ-0x320 ×2 
- tfm2_salary_rework — 기준선 지문 없음

> apply 뒤 정식 `offsets.py check` → `sources` 는 따로 돈다(이 표는 apply 전 예보). [json](offsets_shifts.json)

## 6. ★상세전술 (tfm2_detail_tactics — 전술 100 · 패치창 218)

- 전술 106개 → **자동확정(AUTO) 11 · 검토 필요(REVIEW) 95** · 창 242 (자동 22)

| 전술의 가장 나쁜 창 판정 | 뜻 | 전술 수 | 창 수 |
|---|---|---|---|
| `SAME` | 이동만(자동확정) | 11 | 22 |
| `REG_RENAME` | 레지스터·스택 재배치 | **6** | 21 |
| `VALUE_CHANGED` | 게임 기본값 변경 | 0 | 0 |
| `COPIES` | 사본 분기 | 0 | 0 |
| `LOGIC_CHANGED` | 로직 변경 | **43** | 103 |
| `SITE_MISSING` | 창 소실 | **36** | 81 |
| `OWNER_MISSING` | 함수 소실 | **10** | 15 |

- 전문: [track.md](detail_tactics/track.md) · [review_queue.json](detail_tactics/review_queue.json) · 초안 `detail_tactics\draft_targets\`

### ★게임이 기본값을 바꾼 전술 (1)

| # | 탭 | 전술 | 구 기본값 → 신 | 창 |
|---|---|---|---|---|
| 27 | 기지 방어 | 기지 방어 출동 기준 적 미니언 수 | 6 → **5** (즉치 6→5) | `base_defense_min_enemies_6@0x1013f1c` |
| 27 | 기지 방어 | 기지 방어 출동 기준 적 미니언 수 | 6 → **7** (즉치 5→6) | `base_defense_min_enemies_6@0x10140ac` |

### 검토 필요 전술 (95 · 나쁜 판정 순 앞 30)

- [7] **본진 위협 중 위험 무시 체력(%)** (`self_risk_ignore_hp`, 전투·생존) — `OWNER_MISSING` 함수 소실 · self_risk_ignore_hp_35@0xf6f1fd: OWNER_MISSING: owner 0xf6ef90 대응 없음 (Location LOC_GONE · repin NONE skel 후보0 / head후보 0 | midpin A:ALIGN_AMBIG 0.13/0.12)
- [24] **교전 뒤 푸시 시작 최소 인원(명)** (`push_sustain_min_healthy`, 푸시·타워) — `OWNER_MISSING` 함수 소실 · push_sustain_min_healthy_3@0x1136539: OWNER_MISSING: owner 0x1133080 대응 없음 (Location LOC_GONE · repin NONE skel 후보0 / head후보 0 | midpin A:ALIGN_AMBIG 0.19/0.05)
- [25] **교전 뒤 푸시 시작 인원 여유(명)** (`push_sustain_margin`, 푸시·타워) — `OWNER_MISSING` 함수 소실 · push_sustain_margin_2@0x11364ff: OWNER_MISSING: owner 0x1133080 대응 없음 (Location LOC_GONE · repin NONE skel 후보0 / head후보 0 | midpin A:ALIGN_AMBIG 0.19/0.05)
- [33] **픽오프 저체력 기준(%)** (`pickoff_hp_bands`, 숨김) — `OWNER_MISSING` 함수 소실 · extra_c002@0x1138127: OWNER_MISSING: owner 0x1133080 대응 없음 (Location LOC_GONE · repin NONE skel 후보0 / head후보 0 | midpin A:ALIGN_AMBIG 0.19/0.05)
- [40] **추격 속도비 기준(10분율)** (`chase_speed_ratio`, 숨김) — `OWNER_MISSING` 함수 소실 · extra_c010@0xf292c5: OWNER_MISSING: owner 0xf267f0 대응 없음 (Location LOC_GONE · repin NONE skel 후보0 / head후보 0 | midpin A:ALIGN_AMBIG 0.12/0.08)
- [55] **매복 교전 대상 반경** (`ambush_engage_radius`, 숨김) — `OWNER_MISSING` 함수 소실 · extra_c027@0x110416c: OWNER_MISSING: owner 0x1104030 대응 없음 (Location LOC_GONE · repin NONE skel 후보0 / head후보 0 | midpin A:ALIGN_AMBIG 0.21/0.18)
- [60] **에픽 최종 아군 인원 문턱** (`epic_final_allies_min`, 숨김) — `OWNER_MISSING` 함수 소실 · extra_c032@0x122e567: OWNER_MISSING: owner 0x122ca10 대응 없음 (Location LOC_GONE · repin NONE skel 후보0 / head후보 0 | midpin A:ALIGN_AMBIG 0.39/0.03)
- [63] **보스 견제 예상피해 가중치** (`boss_poke_damage_factor`, 숨김) — `OWNER_MISSING` 함수 소실 · extra_c035@0x10c28f2: OWNER_MISSING: owner 0x10c24a0 대응 없음 (Location LOC_GONE · repin NONE skel 후보0 / head후보 0 | midpin A:ALIGN_AMBIG 0.12/0.09)
- [70] **조기 갱 대상 최소 체력** (`early_gank_target_min_hp`, 숨김) — `OWNER_MISSING` 함수 소실 · extra_c044@0x1106f19: OWNER_MISSING: owner 0x1106d80 대응 없음 (Location LOC_GONE · repin NONE skel 후보0 / head후보 0 | midpin A:ALIGN_AMBIG 0.19/0.14)
- [94] **넥서스 끝내기 아군 집결 반경** (`enemy_base_allies_radius`, 갱·로밍) — `OWNER_MISSING` 함수 소실 · extra_n007@0x12b7dcd: OWNER_MISSING: owner 0x12b7d80 대응 없음 (Location LOC_GONE · repin NONE skel 후보0 / head후보 0 | midpin A:ALIGN_AMBIG 0.10/0.09)
- [3] **라인 후퇴 점수 문턱** (`lane_retreat_final`, 라인·이동) — `SITE_MISSING` 창 소실 · lane_retreat_final_50@0x11f90cb: SITE_MISSING: owner 0x11f7c20→0x11f1fb0 안에서 창 대응 실패 (꼴 후보 0개 [])
- [13] **상대 정글 매복 안전 반경** (`jungle_safe_radius`, 정글) — `SITE_MISSING` 창 소실 · jungle_safe_radius_150000@0x10983cc: SITE_MISSING: Caller 반환 콜사이트 0x1078dd4 소실 — caller 함수 대응 없음(NONE skel 후보0 / head후보 0 | midpin A:ALIGN_AMBIG 0.07/0.06)
- [14] **정글링 중단 체력(%)** (`jungle_stop_hp`, 정글) — `SITE_MISSING` 창 소실 · jungle_stop_hp_41@0x1099b19: SITE_MISSING: Caller 반환 콜사이트 0x107b83a 소실 — call 정렬 실패 · 같은 꼴 후보 96 → 호출 대상 0x129cf20 로 거르면 3
- [17] **라인 기회 — 건강 아군 최소(명)** (`lane_opportunity_own_min`, 라인·이동) — `SITE_MISSING` 창 소실 · lane_opportunity_own_min_2@0x114efa4: SITE_MISSING: owner 0x114eb80→0x10615b0 안에서 창 대응 실패 (꼴 후보 0개 [])
- [20] **로밍 최소 자기 체력(%)** (`liner_roam_self_hp`, 숨김) — `SITE_MISSING` 창 소실 · liner_roam_self_hp_41@0xfc0ffc: SITE_MISSING: owner 0xfacb00→0xf9c330 안에서 창 대응 실패 (꼴 후보 9개 ['0xf9fdb7', '0xf9fde6', '0xf9fe11', '0xf9fe32', '0xf9fe51', '0xf9ff6
- [22] **로밍 팀 콜 확률(/1000)** (`liner_roam_call_chance`, 숨김) — `SITE_MISSING` 창 소실 · liner_roam_call_chance_700@0xfc1e0b: SITE_MISSING: owner 0xfacb00→0xf9c330 안에서 창 대응 실패 (꼴 후보 107개 ['0xf9c3a8', '0xf9c425', '0xf9c54f', '0xf9c72f', '0xf9c7d6', '
- [27] **기지 방어 출동 기준 적 미니언 수** (`base_defense_min_enemies`, 기지 방어) — `SITE_MISSING` 창 소실 · base_defense_min_enemies_6@0x1013f1c: SITE_MISSING: Caller 반환 콜사이트 0x11263d4 소실 — call 정렬 실패 · 같은 꼴 후보 7 → 호출 대상 0x10594b0 로 거르면 0
- [35] **갱 도착 전 라인 선공** (`pre_gank_engage_profile`, 숨김) — `SITE_MISSING` 창 소실 · extra_c004@0xfd4fec: SITE_MISSING: Caller 반환 콜사이트 0xfde1a5 소실 — call 정렬 실패 · 같은 꼴 후보 217 → 호출 대상 0xfb29c0 로 거르면 2
- [37] **교전 콜 응답 시간** (`battle_call_response_seconds`, 숨김) — `SITE_MISSING` 창 소실 · extra_c006@0xfe3532: SITE_MISSING: owner 0xfe2c10→0xfc0c90 안에서 창 대응 실패 (꼴 후보 0개 []) · 참고: 값 조각 `lea rdi, [rax + rax*4]` 와 같은 꼴·즉치 위치 8개 ['0xfc0e60', '0xfc0f09',
- [38] **오브젝트 전력 보완값** (`objective_power_allowance`, 숨김) — `SITE_MISSING` 창 소실 · extra_c007@0x1121f59: SITE_MISSING: owner 0x1121b30→0x12956d0 안에서 창 대응 실패 (꼴 후보 14개 ['0x129570e', '0x12958ae', '0x1295907', '0x129597e', '0x12959c7', '0x12959e0
- [43] **아군 간격 반경** (`ally_spacing_radius`, 숨김) — `SITE_MISSING` 창 소실 · extra_c014@0xfa020b: SITE_MISSING: owner 0xf9fbe0→0x11d4f30 안에서 창 대응 실패 (꼴 후보 8개 ['0x11d5085', '0x11d50a9', '0x11d5180', '0x11d51aa', '0x11d5417', '0x11d54d5', 
- [48] **기본공격 교환 체력 여유(분모)** (`basic_trade_hp_divisor`, 숨김) — `SITE_MISSING` 창 소실 · extra_c019@0x117c5af: SITE_MISSING: Caller 반환 콜사이트 0x117f046 소실 — call 정렬 실패 · 같은 꼴 후보 8 → 호출 대상 0xf7b560 로 거르면 0
- [49] **회복·실드 평가 허용 배수** (`support_cap_multiplier`, 위치·기술) — `SITE_MISSING` 창 소실 · extra_c020@0xf83b36: SITE_MISSING: owner 0xf81400→0x11b7cb0 안에서 창 대응 실패 (꼴 후보 0개 [])
- [50] **지원 기술 도착 가치 기간(초)** (`buff_arrival_value_seconds`, 숨김) — `SITE_MISSING` 창 소실 · extra_c021@0xf83fd8: SITE_MISSING: owner 0xf81400→0x11b7cb0 안에서 창 대응 실패 (꼴 후보 0개 [])
- [56] **오브젝트 전 라인 압박 문턱** (`objective_lane_pressure_profile`, 숨김) — `SITE_MISSING` 창 소실 · extra_c028@0x1232dfd: SITE_MISSING: Caller 반환 콜사이트 0x11273b5 소실 — caller 함수 대응 없음(NONE skel 후보0 / head후보 0 | midpin A:ALIGN_AMBIG 0.07/0.05)
- [57] **로밍 재시도 추가 간격** (`roam_retry_extra_seconds`, 숨김) — `SITE_MISSING` 창 소실 · extra_c029@0xfc0f15: SITE_MISSING: owner 0xfacb00→0xf9c330 안에서 창 대응 실패 (꼴 후보 0개 [])
- [59] **구조물 기술 후보 가산** (`structure_skill_bonus`, 숨김) — `SITE_MISSING` 창 소실 · extra_c031@0x10fbb26: SITE_MISSING: owner 0x10fb970→0x11e5860 안에서 창 대응 실패 (꼴 후보 0개 [])
- [61] **보스 리스폰 대기(초)** (`boss_respawn_wait_seconds`, 숨김) — `SITE_MISSING` 창 소실 · extra_c033@0x129e438: SITE_MISSING: owner 0x129e290→0x1208b50 안에서 창 대응 실패 (꼴 후보 0개 [])
- [62] **보스 사냥 재배치 개선값** (`boss_reposition_improvement`, 오브젝트) — `SITE_MISSING` 창 소실 · extra_c034@0x11e237e: SITE_MISSING: owner 0x11def60→0x1025700 안에서 창 대응 실패 (꼴 후보 0개 []) · 참고: 값 조각 `add rcx, 8` 와 같은 꼴·즉치 위치 3개 ['0x1025a53', '0x1027adf', '0x102
- [69] **이동기 절약 보행 여유(틱)** (`movement_skill_period_margin`, 위치·기술) — `SITE_MISSING` 창 소실 · extra_c042@0x104c22d: SITE_MISSING: Caller 반환 콜사이트 0x1086e3d 소실 — call 정렬 실패 · 같은 꼴 후보 25 → 호출 대상 0x1173000 로 거르면 0
- … 외 65 (track.md)
- 검토 대기열 파일: [review_queue.json](detail_tactics/review_queue.json)

## 7. 주소록 (addrbook — KB 에 적힌 함수·지점)

- (주소록 산출물 없음 — 단계 상태: 건너뜀 --only)

## 8. 핫픽스 노출 표 (게임을 켜기 전에 볼 것)

- (`F:\claude\tfm2mods\MIG\patchday\hotfix_exposure_0.8.0b.json` 없음)

## 9. 다음에 사람이 할 일 (순서대로 — 정확한 명령 = MIG\patchday\README.md)

1. **게임은 아직 켜지 말 것** — 8절 노출 표에서 낡은 주소로 패치하는 모드가 있는지 확인
2. 6절 상세전술: `detail_tactics\track.md`·review_queue → 사람 판정 → draft_targets 승격 → `gen_sites.py --ver 0.8.0` → `build_local.ps1 -RunTests` → 인게임 검증
3. tfm2_tactics_verify: `tools\migrate_targets.py` (sites.rs 생성물 — repin apply 대상 아님)
4. 4절 apply 대상 잔여 판정 76건(+동형 클론) → `MIG\_mkfinal080.py` 로 final 맵 → `repin.py apply <MOD…> --write`(생성물 모드 tfm2_detail_tactics·tfm2_tactics_verify 제외) → `rebase` → `coverage` → `offsets.py check`·`sources` → `bump_deps.py` → `env.py` → `run.py` 0
5. 2절 EDITED 함수 = 재현코드(ai_adjust·judge 계층)에 닿는지 확인
6. 7절 `addrmap.md` 구→신 표로 KB 갱신(record-keeper 경유)
7. REPORT `_0.8.0_마이그.md`·모드별 03_시행착오·DONE.md 기록
