# 재핀 사람 판정 대기열 — 0.8.0b (구 0.7.4 → 신 0.8.0b)

> run_patchday 생성. 판정 결과는 `MIG\_mkfinal080b.py`(= `_mkfinal065.py` 복제) 의 FIX 표로 → `MIG\repin_map_080b.final.json`.
> 근거 원문은 REPORT `<MOD>\RE\YYYY-MM-DD_0.8.0b-재핀판정.md` 로 저장(§11).

## ★repin apply 대상 — 사람 판정 필요 83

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

## 동형 클론 주의 18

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

## (참고) 생성물 모드 180 — repin 판정 불필요

> tfm2_detail_tactics·tfm2_tactics_verify 는 sites.rs 생성물이라 `repin apply` 대상이 아니다. 상세전술 = `detail_tactics\track.md`(README ③), tactics_verify = `tools\migrate_targets.py`(README ④) 가 따로 판정한다. 이 표는 교차 확인용.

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
| tfm2_detail_tactics | extra_e003@0xe7363a | `0xe7363a` | 0xfdcf1a | 0xfdd15a | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_e003@0xe73714 | `0xe73714` | 0xfdcff4 | 0xfdd234 | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_c004@0xe7429d | `0xe7429d` | 0xfddb7d |  | NO_ALIGN |
| tfm2_detail_tactics | RELOCATED_BRANCH_0xe742c1 | `0xe742c1` | 0xfddba1 |  | NO_ALIGN |
| tfm2_detail_tactics | extra_c017@0xe74ee4 | `0xe74ee4` | 0xfde0b4 |  | NO_ALIGN |
| tfm2_detail_tactics | extra_c004@0xe751d8 | `0xe751d8` | 0xfdeab8 |  | NO_ALIGN |
| tfm2_detail_tactics | extra_c004@0xe752a9 | `0xe752a9` | 0xfdeb89 |  | NO_ALIGN |
| tfm2_detail_tactics | extra_c004@0xe7537d | `0xe7537d` | 0xfdec5d |  | NO_ALIGN |
| tfm2_detail_tactics | extra_c004@0xe75443 | `0xe75443` | 0xfded23 |  | NO_ALIGN |
| tfm2_detail_tactics | extra_c004@0xe75509 | `0xe75509` | 0xfdede9 |  | NO_ALIGN |
| tfm2_detail_tactics | CALLER_RETURN_0xe78698 | `0xe78698` | 0xfe22eb | 0xfe22d9 | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_c006@0xe79750 | `0xe79750` | 0xfe33d0 | 0xfe3532 | DISAGREE_MNEM |
| tfm2_detail_tactics | extra_c006@0xe79ceb | `0xe79ceb` | 0xfe31b4 |  | NO_ALIGN |
| tfm2_detail_tactics | RELOCATED_BRANCH_0xe7a50b | `0xe7a50b` | 0xfe41cb | 0xfe41d7 | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_c007@0xea6332 | `0xea6332` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c007@0xea6430 | `0xea6430` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | CALLER_RETURN_0xea9a38 | `0xea9a38` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | CALLER_RETURN_0xeaed8a | `0xeaed8a` | 0x1124f8a |  | NO_ALIGN |
| tfm2_detail_tactics | CALLER_RETURN_0xeaf44e | `0xeaf44e` | 0x1125abe |  | NO_ALIGN |
| tfm2_detail_tactics | CALLER_RETURN_0xeb005c | `0xeb005c` | 0x112672c | 0x112672b | DISAGREE_EXACT |
| tfm2_detail_tactics | CALLER_RETURN_0xeb4fa9 | `0xeb4fa9` | 0x112b6e9 | 0x112b728 | DISAGREE_EXACT |
| tfm2_detail_tactics | CALLER_RETURN_0xeba5ee | `0xeba5ee` | 0x1130d3e | 0x1130f92 | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_c057@0xebac04 | `0xebac04` | 0x1131354 | 0x113151f | DISAGREE_EXACT |
| tfm2_detail_tactics | RELOCATED_BRANCH_0xebad62 | `0xebad62` | 0x11314b2 | 0x113184d | DISAGREE_WMNEM |
| tfm2_detail_tactics | extra_c057@0xebaf70 | `0xebaf70` | 0x11316c0 | 0x1131a61 | DISAGREE_WLOOSE_GAP |
| tfm2_detail_tactics | RELOCATED_BRANCH_0xebb011 | `0xebb011` | 0x105d94 | 0x1131b02 | DISAGREE_WMNEM |
| tfm2_detail_tactics | CALLER_RETURN_0xebcc2d | `0xebcc2d` | 실패 | 0x113378f | FAIL_ALIGNED_EXACT |
| tfm2_detail_tactics | CALLER_RETURN_0xebe09f | `0xebe09f` | 실패 | 0x1134e7e | FAIL_ALIGNED_WLOOSE |
| tfm2_detail_tactics | push_sustain_min_healthy_3@0xebf568 | `0xebf568` | 실패 | 0x1136539 | FAIL_ALIGNED_EXACT |
| tfm2_detail_tactics | RELOCATED_BRANCH_0xebf704 | `0xebf704` | 실패 | 0x11366a3 | FAIL_ALIGNED_WMNEM |
| tfm2_detail_tactics | CALLER_RETURN_0xec317d | `0xec317d` | 0x113b760 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c060@0xec6710 | `0xec6710` | 0x113ed00 | 0x113ee03 | DISAGREE_EXACT |
| tfm2_detail_tactics | CALLER_RETURN_0xed5e3c | `0xed5e3c` | 실패 | 0x1191435 | FAIL_ALIGNED_EXACT |
| tfm2_detail_tactics | extra_c051@0xf0da83 | `0xf0da83` | 0x12a2b43 |  | NO_ALIGN |
| tfm2_detail_tactics | extra_c051@0xf0df8c | `0xf0df8c` | 0x12a304c | 0x12a3088 | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_c051@0xf0e11c | `0xf0e11c` | 0x12a31dc | 0x12a325e | DISAGREE_EXACT |
| tfm2_detail_tactics | CALLER_RETURN_0xf3f21a | `0xf3f21a` | 0x11e98fa | 0x11e9990 | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_c054@0xf3f63f | `0xf3f63f` | 0x108dcf7 | 0x11e9ddb | DISAGREE_WLOOSE |
| tfm2_detail_tactics | CALLER_RETURN_0xf40b8c | `0xf40b8c` | 0x11eb26c | 0x11eb418 | DISAGREE_EXACT |
| tfm2_detail_tactics | CALLER_RETURN_0xf4239a | `0xf4239a` | 0x11eca7a | 0x11ecb3e | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_c042@0xf46cb2 | `0xf46cb2` | 0x104c382 | 0x104c22d | DISAGREE_MNEM |
| tfm2_detail_tactics | extra_c042@0xf4723c | `0xf4723c` | 0x104c90c |  | NO_ALIGN |
| tfm2_detail_tactics | extra_c042@0xf5e461 | `0xf5e461` | 0x1061041 |  | NO_ALIGN |
| tfm2_detail_tactics | extra_c042@0xf5e92c | `0xf5e92c` | 0x106150c |  | NO_ALIGN |
| tfm2_detail_tactics | CALLER_RETURN_0xf75fda | `0xf75fda` | 실패 | 0x1076e4b | FAIL_ALIGNED_EXACT |
| tfm2_detail_tactics | jg_gank_hp_floor_40@0xf7600a | `0xf7600a` | 실패 | 0x1076e7d | FAIL_ALIGNED_EXACT |
| tfm2_detail_tactics | RELOCATED_BRANCH_0xf76010 | `0xf76010` | 실패 | 0x1076e83 | FAIL_ALIGNED_MNEM |
| tfm2_detail_tactics | jg_gank_hp_floor_40@0xf7602f | `0xf7602f` | 실패 | 0x1076ea3 | FAIL_ALIGNED_EXACT |
| tfm2_detail_tactics | RELOCATED_BRANCH_0xf76035 | `0xf76035` | 실패 | 0x1076ea9 | FAIL_ALIGNED_MNEM |
| tfm2_detail_tactics | jg_gank_hp_start_50@0xf76165 | `0xf76165` | 실패 | 0x1076fd5 | FAIL_ALIGNED_MNEM |
| tfm2_detail_tactics | RELOCATED_BRANCH_0xf7642b | `0xf7642b` | 실패 |  | FAIL_NO_ALIGN |
| tfm2_detail_tactics | jg_gank_hp_start_50@0xf76b73 | `0xf76b73` | 실패 | 0x10779cd | FAIL_ALIGNED_EXACT |
| tfm2_detail_tactics | extra_c026@0xf76c6d | `0xf76c6d` | 실패 | 0x1077ac1 | FAIL_ALIGNED_EXACT |
| tfm2_detail_tactics | extra_c005@0xf76daa | `0xf76daa` | 실패 | 0x1077c1f | FAIL_ALIGNED_MNEM |
| tfm2_detail_tactics | extra_c045@0xf792b2 | `0xf792b2` | 실패 | 0x107a052 | FAIL_ALIGNED_LOOSE_GAP |
| tfm2_detail_tactics | CALLER_RETURN_0xf7951b | `0xf7951b` | 실패 | 0x107a2c0 | FAIL_ALIGNED_LOOSE_GAP |
| tfm2_detail_tactics | extra_c045@0xf797f9 | `0xf797f9` | 실패 | 0x107a58b | FAIL_ALIGNED_LOOSE_GAP |
| tfm2_detail_tactics | extra_c045@0xf79b12 | `0xf79b12` | 실패 | 0x107a8e2 | FAIL_ALIGNED_EXACT |
| tfm2_detail_tactics | CALLER_RETURN_0xf7a0e5 | `0xf7a0e5` | 0x107af15 | 0x107af19 | DISAGREE_EXACT |
| tfm2_detail_tactics | CALLER_RETURN_0xf7a20f | `0xf7a20f` | 0x107b03f | 0x107b0b3 | DISAGREE_EXACT |
| tfm2_detail_tactics | CALLER_RETURN_0xf7a9e4 | `0xf7a9e4` | 0x107b814 | 0x107b841 | DISAGREE_EXACT |
| tfm2_detail_tactics | CALLER_RETURN_0xf7acd4 | `0xf7acd4` | 0x107bb04 | 0x107bb14 | DISAGREE_MNEM |
| tfm2_detail_tactics | CALLER_RETURN_0xf7af5a | `0xf7af5a` | 0x107bd8a | 0x107bc93 | DISAGREE_EXACT |
| tfm2_detail_tactics | gank_abort_hp_41@0xf7e516 | `0xf7e516` | 0x1246d16 | 0x1246ddf | DISAGREE_EXACT |
| tfm2_detail_tactics | RELOCATED_BRANCH_0xf7e51c | `0xf7e51c` | 0x1246d1c | 0x1246e58 | DISAGREE_SHIFTED |
| tfm2_detail_tactics | gank_abort_hp_41@0xf7e553 | `0xf7e553` | 0x1246d53 | 0x1246ea6 | DISAGREE_EXACT |
| tfm2_detail_tactics | RELOCATED_BRANCH_0xf7e559 | `0xf7e559` | 0x1246d59 | 0x12470b5 | DISAGREE_MNEM |
| tfm2_detail_tactics | gank_abort_tower_reason9@0xf7e64e | `0xf7e64e` | 0x1246e4e | 0x124731b | DISAGREE_MNEM |
| tfm2_detail_tactics | RELOCATED_BRANCH_0xf7e665 | `0xf7e665` | 0x1246e65 | 0x1247338 | DISAGREE_MNEM |
| tfm2_detail_tactics | RELOCATED_BRANCH_0xf84c9d | `0xf84c9d` | 0x108b092 |  | FAIL_OWNER |
| tfm2_detail_tactics | CALLER_RETURN_0xf85163 | `0xf85163` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c003@0xf851a7 | `0xf851a7` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | RELOCATED_BRANCH_0xf8f261 | `0xf8f261` | 0x125d271 | 0x125d25f | DISAGREE_EXACT |
| tfm2_detail_tactics | bot_duo_partner_required@0xf8f27b | `0xf8f27b` | 0x125d28b |  | NO_ALIGN |
| tfm2_detail_tactics | CALLER_RETURN_0xf959b7 | `0xf959b7` | 0x119c127 | 0x119c12d | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_c035@0xfb256f | `0xfb256f` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c035@0xfb4637 | `0xfb4637` | 실패 | 0x10d640c | FAIL_ALIGNED_EXACT |
| tfm2_detail_tactics | CALLER_RETURN_0xfc589c | `0xfc589c` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | CALLER_RETURN_0xfc5a2a | `0xfc5a2a` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | base_defense_min_enemies_6@0xfd02ac | `0xfd02ac` | 0x1013f3c | 0x1013f1c | DISAGREE_EXACT |
| tfm2_detail_tactics | base_defense_min_enemies_6@0xfd036c | `0xfd036c` | 0x1013ffc | 0x1013fdc | DISAGREE_EXACT |
| tfm2_detail_tactics | base_defense_min_enemies_6@0xfd043c | `0xfd043c` | 0x10140cc | 0x10140ac | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_c032@0xfdb094 | `0xfdb094` | 0x122e564 | 0x122e567 | DISAGREE_LOOSE_GAP |
| tfm2_detail_tactics | CALLER_RETURN_0xfdec7d | `0xfdec7d` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | CALLER_RETURN_0xfe6476 | `0xfe6476` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | CALLER_RETURN_0xfed7f3 | `0xfed7f3` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | CALLER_RETURN_0xfedd11 | `0xfedd11` | 0x3d1b4a9 |  | FAIL_OWNER |
| tfm2_detail_tactics | CALLER_RETURN_0xfee729 | `0xfee729` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | CALLER_RETURN_0xfef9a2 | `0xfef9a2` | 0x3740153 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c034@0x1011677 | `0x1011677` | 0x11e29a7 | 0x11e237e | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_c053@0x1019896 | `0x1019896` | 0xfa2d76 | 0xfa2d67 | DISAGREE_MNEM |
| tfm2_detail_tactics | line_chase_retreat_hp_45@0x1034476 | `0x1034476` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | line_chase_retreat_hp_45@0x103448d | `0x103448d` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | RELOCATED_BRANCH_0x1034497 | `0x1034497` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | RELOCATED_BRANCH_0x103464b | `0x103464b` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | line_chase_target_guard_hp_65@0x10348f7 | `0x10348f7` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c011@0x10350ed | `0x10350ed` | 0x11789bd | 0x11789b3 | DISAGREE_EXACT |
| tfm2_detail_tactics | CALLER_RETURN_0x103946e | `0x103946e` | 0x3b1ed99 | 0x117f55c | DISAGREE_EXACT |
| tfm2_detail_tactics | CALLER_RETURN_0x10396be | `0x10396be` | 0x117eeee | 0x117eee8 | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_c019@0x1039916 | `0x1039916` | 0x117f146 |  | NO_ALIGN |
| tfm2_detail_tactics | extra_n012@0x1042603 | `0x1042603` | 실패 | 0x1189743 | FAIL_ALIGNED_EXACT |
| tfm2_detail_tactics | extra_c022@0x104eae0 | `0x104eae0` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c002@0x105047b | `0x105047b` | 0x1138127 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c002@0x1050487 | `0x1050487` | 0x1138133 |  | FAIL_OWNER |
| tfm2_detail_tactics | CALLER_RETURN_0x1074bd6 | `0x1074bd6` | 0xf42556 | 0xf4247c | DISAGREE_WMNEM |
| tfm2_detail_tactics | CALLER_RETURN_0x10c763c | `0x10c763c` | 0x1116e3c | 0x1116e42 | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_c048@0x10ca3c6 | `0x10ca3c6` | 0xf68686 | 0xf68483 | DISAGREE_WLOOSE |
| tfm2_detail_tactics | extra_c048@0x10ca572 | `0x10ca572` | 0xf68832 | 0xf6862d | DISAGREE_WLOOSE |
| tfm2_detail_tactics | RELOCATED_BRANCH_0x10ca5ca | `0x10ca5ca` | 0xf6888a |  | NO_ALIGN |
| tfm2_detail_tactics | extra_c050@0x10cac75 | `0x10cac75` | 0xf68f35 | 0xf68d1d | DISAGREE_WLOOSE_GAP |
| tfm2_detail_tactics | extra_c050@0x10cac7d | `0x10cac7d` | 0xf68f3d | 0xf68d25 | DISAGREE_WLOOSE_GAP |
| tfm2_detail_tactics | extra_c050@0x10cad47 | `0x10cad47` | 0xf69007 | 0xf68dda | DISAGREE_WMNEM |
| tfm2_detail_tactics | extra_c050@0x10cad6e | `0x10cad6e` | 0xf6902e | 0xf68e01 | DISAGREE_WMNEM |
| tfm2_detail_tactics | extra_c050@0x10cc7ad | `0x10cc7ad` | 0xf6c2a5 |  | NO_ALIGN |
| tfm2_detail_tactics | combat_avoid_hp_41@0x10ccfc8 | `0x10ccfc8` | 0xf6b288 | 0xf6ab7c | DISAGREE_WMNEM |
| tfm2_detail_tactics | RELOCATED_BRANCH_0x10ccfdb | `0x10ccfdb` | 0xf6b29b | 0xf6ab93 | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_n010@0x110b32b | `0x110b32b` | 0xfa52db | 0xfa5301 | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_c035@0x11176e1 | `0x11176e1` | 0xf6dd81 | 0xf6de11 | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_c035@0x111e586 | `0x111e586` | 0xf9d846 | 0xf9d8b2 | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_n008@0x112c76e | `0x112c76e` | 0x12e33de | 0x12e327e | DISAGREE_EXACT |
| tfm2_detail_tactics | lane_retreat_final_50@0x113babf | `0x113babf` | 0x11f90df | 0x11f90cb | DISAGREE_EXACT |
| tfm2_detail_tactics | lane_retreat_final_50@0x113e301 | `0x113e301` | 0x11fcd74 |  | FAIL_OWNER |
| tfm2_detail_tactics | CALLER_RETURN_0x1144386 | `0x1144386` | 실패 |  | FAIL_NO_ALIGN |
| tfm2_detail_tactics | extra_c037@0x1144b9d | `0x1144b9d` | 0x11beedd |  | NO_ALIGN |
| tfm2_detail_tactics | extra_c037@0x1144ba2 | `0x1144ba2` | 0x11beee2 |  | NO_ALIGN |
| tfm2_detail_tactics | RELOCATED_BRANCH_0x1144bb0 | `0x1144bb0` | 0x11beef0 | 0x11bef3e | DISAGREE_MNEM |
| tfm2_detail_tactics | CALLER_RETURN_0x1148ee0 | `0x1148ee0` | 0xf876e0 | 0xf876ed | DISAGREE_EXACT |
| tfm2_detail_tactics | CALLER_RETURN_0x1148f2a | `0x1148f2a` | 0xf8772a | 0xf87737 | DISAGREE_EXACT |
| tfm2_detail_tactics | CALLER_RETURN_0x1148f70 | `0x1148f70` | 0xf87770 | 0xf8777d | DISAGREE_EXACT |
| tfm2_detail_tactics | CALLER_RETURN_0x1188942 | `0x1188942` | 실패 | 0x129e1dc | FAIL_ALIGNED_MNEM |
| tfm2_detail_tactics | CALLER_RETURN_0x118b7e5 | `0x118b7e5` | 실패 | 0x124dacb | FAIL_ALIGNED_WMNEM |
| tfm2_detail_tactics | CALLER_RETURN_0x118d5d0 | `0x118d5d0` | 실패 | 0x124f8a1 | FAIL_ALIGNED_EXACT |
| tfm2_detail_tactics | CALLER_RETURN_0x1192a45 | `0x1192a45` | 0x12569e5 | 0x1256a01 | DISAGREE_EXACT |
| tfm2_detail_tactics | CALLER_RETURN_0x11942f8 | `0x11942f8` | 0x1258298 | 0x1258271 | DISAGREE_EXACT |
| tfm2_detail_tactics | CALLER_RETURN_0x11a3df7 | `0x11a3df7` | 0x12c0e1f |  | NO_ALIGN |
| tfm2_detail_tactics | extra_c040@0x11af7ba | `0x11af7ba` | 0x12c97ca | 0x12c993a | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_c040@0x11af9bd | `0x11af9bd` | 0x12c99cd | 0x12c9bc7 | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_c040@0x11afbb7 | `0x11afbb7` | 0x12c9bc7 | 0x12c9e4f | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_c020@0x11cdd9d | `0x11cdd9d` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c020@0x11cddaf | `0x11cddaf` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_n005@0x11ce668 | `0x11ce668` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c013@0x11cf52e | `0x11cf52e` | 0xf78b5e | 0xf78b4a | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_c013@0x11cf5db | `0x11cf5db` | 0xf78c0b | 0xf78bf1 | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_c013@0x11cf605 | `0x11cf605` | 0xf78c35 | 0xf78c0a | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_c013@0x11cf6d4 | `0x11cf6d4` | 0xf78d04 | 0xf78cd3 | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_c013@0x11cf7be | `0x11cf7be` | 0xf78dee | 0xf78db2 | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_c013@0x11cf885 | `0x11cf885` | 0xf78eb5 | 0xf78e6c | DISAGREE_MNEM |
| tfm2_detail_tactics | extra_c049@0x11d8f1f | `0x11d8f1f` | 0xf6776f | 0xf81c35 | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_c020@0x11dab40 | `0x11dab40` | 0xf83860 | 0xf83b36 | DISAGREE_MNEM |
| tfm2_detail_tactics | extra_c020@0x11dab52 | `0x11dab52` | 0xf83872 | 0xf83b4f | DISAGREE_MNEM |
