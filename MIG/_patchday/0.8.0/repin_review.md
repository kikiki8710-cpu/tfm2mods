# 재핀 사람 판정 대기열 — 0.8.0 (구 0.8.0b → 신 0.8.0)

> run_patchday 생성. 판정 결과는 `MIG\_mkfinal080.py`(= `_mkfinal065.py` 복제) 의 FIX 표로 → `MIG\repin_map_080.final.json`.
> 근거 원문은 REPORT `<MOD>\RE\YYYY-MM-DD_0.8.0-재핀판정.md` 로 저장(§11).

## ★repin apply 대상 — 사람 판정 필요 76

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

## 동형 클론 주의 15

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

## (참고) 생성물 모드 239 — repin 판정 불필요

> tfm2_detail_tactics·tfm2_tactics_verify 는 sites.rs 생성물이라 `repin apply` 대상이 아니다. 상세전술 = `detail_tactics\track.md`(README ③), tactics_verify = `tools\migrate_targets.py`(README ④) 가 따로 판정한다. 이 표는 교차 확인용.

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
| tfm2_detail_tactics | extra_c020@0xf83b36 | `0xf83b36` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c020@0xf83b4f | `0xf83b4f` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c021@0xf83fd8 | `0xf83fd8` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_n005@0xf84812 | `0xf84812` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | CALLER_RETURN_0xf876ed | `0xf876ed` | 0x12243fd | 0x12243aa | DISAGREE_EXACT |
| tfm2_detail_tactics | CALLER_RETURN_0xf87737 | `0xf87737` | 0x1224447 | 0x12243f4 | DISAGREE_EXACT |
| tfm2_detail_tactics | CALLER_RETURN_0xf8777d | `0xf8777d` | 0x122448d | 0x122443a | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_c035@0xf9d8b2 | `0xf9d8b2` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c014@0xfa020b | `0xfa020b` | 0x11e605a |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c014@0xfa022b | `0xfa022b` | 0x11e607a |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c014@0xfa04bf | `0xfa04bf` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c014@0xfa04da | `0xfa04da` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c014@0xfa0513 | `0xfa0513` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c053@0xfa2d67 | `0xfa2d67` | 0x11e8a57 | 0x11e8a4e | DISAGREE_MNEM |
| tfm2_detail_tactics | extra_c053@0xfa3f23 | `0xfa3f23` | 0x11ebac3 | 0x11eba9f | DISAGREE_MNEM |
| tfm2_detail_tactics | extra_n009@0xfa4aa2 | `0xfa4aa2` | 0x11ec642 | 0x11ec296 | DISAGREE_MNEM |
| tfm2_detail_tactics | extra_n010@0xfa52ed | `0xfa52ed` | 0x11ece8d |  | NO_ALIGN |
| tfm2_detail_tactics | extra_n010@0xfa5301 | `0xfa5301` | 0x11ecea1 |  | NO_ALIGN |
| tfm2_detail_tactics | CALLER_RETURN_0xfaac1c | `0xfaac1c` | 실패 | 0xfbe55b | FAIL_ALIGNED_EXACT |
| tfm2_detail_tactics | CALLER_RETURN_0xfad4aa | `0xfad4aa` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | CALLER_RETURN_0xfaf152 | `0xfaf152` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | CALLER_RETURN_0xfb27c4 | `0xfb27c4` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | RELOCATED_BRANCH_0xfb27e7 | `0xfb27e7` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | RELOCATED_BRANCH_0xfb2c9a | `0xfb2c9a` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | CALLER_RETURN_0xfb302f | `0xfb302f` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c008@0xfb3922 | `0xfb3922` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | liner_roam_self_hp_41@0xfb3d45 | `0xfb3d45` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | CALLER_RETURN_0xfb3d6b | `0xfb3d6b` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | CALLER_RETURN_0xfb3dd7 | `0xfb3dd7` | 0xf992b1 |  | FAIL_OWNER |
| tfm2_detail_tactics | CALLER_RETURN_0xfb4074 | `0xfb4074` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | CALLER_RETURN_0xfb6e74 | `0xfb6e74` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | CALLER_RETURN_0xfb6eda | `0xfb6eda` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | CALLER_RETURN_0xfb9757 | `0xfb9757` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | CALLER_RETURN_0xfc0e65 | `0xfc0e65` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c029@0xfc0f15 | `0xfc0f15` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | liner_roam_self_hp_41@0xfc0ffc | `0xfc0ffc` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | CALLER_RETURN_0xfc107a | `0xfc107a` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | liner_roam_call_chance_700@0xfc1e0b | `0xfc1e0b` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | CALLER_RETURN_0xfcdc26 | `0xfcdc26` | 0xfabf46 | 0xfabf2a | DISAGREE_EXACT |
| tfm2_detail_tactics | CALLER_RETURN_0xfd0dd7 | `0xfd0dd7` | 0xfaefa7 | 0xfaefa8 | DISAGREE_EXACT |
| tfm2_detail_tactics | CALLER_RETURN_0xfd0e1b | `0xfd0e1b` | 0xfaefeb |  | NO_ALIGN |
| tfm2_detail_tactics | extra_c004@0xfd4fec | `0xfd4fec` | 0xfb2c4c | 0xfb2c36 | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_c004@0xfd50b4 | `0xfd50b4` | 0xfb2d14 | 0xfb2f4a | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_c004@0xfd5178 | `0xfd5178` | 0xfb2dd8 | 0xfb2dc8 | DISAGREE_MNEM |
| tfm2_detail_tactics | extra_c004@0xfd523c | `0xfd523c` | 0xfb2e9c | 0xfb2e8b | DISAGREE_MNEM |
| tfm2_detail_tactics | extra_c004@0xfd52fc | `0xfd52fc` | 0xfb2f5c | 0xfb2f4a | DISAGREE_MNEM |
| tfm2_detail_tactics | CALLER_RETURN_0xfd9634 | `0xfd9634` | 실패 | 0xfb82cb | FAIL_ALIGNED_EXACT |
| tfm2_detail_tactics | CALLER_RETURN_0xfd9923 | `0xfd9923` | 실패 | 0xfb8adc | FAIL_ALIGNED_WMNEM |
| tfm2_detail_tactics | extra_e003@0xfdc854 | `0xfdc854` | 실패 |  | FAIL_NO_ALIGN |
| tfm2_detail_tactics | extra_e003@0xfdcc04 | `0xfdcc04` | 실패 |  | FAIL_NO_ALIGN |
| tfm2_detail_tactics | extra_e003@0xfdcca4 | `0xfdcca4` | 실패 |  | FAIL_NO_ALIGN |
| tfm2_detail_tactics | extra_e003@0xfdcd44 | `0xfdcd44` | 실패 |  | FAIL_NO_ALIGN |
| tfm2_detail_tactics | extra_e003@0xfdcde4 | `0xfdcde4` | 실패 |  | FAIL_NO_ALIGN |
| tfm2_detail_tactics | extra_e003@0xfdce8c | `0xfdce8c` | 실패 |  | FAIL_NO_ALIGN |
| tfm2_detail_tactics | extra_e003@0xfdcfa6 | `0xfdcfa6` | 실패 | 0xfb99e1 | FAIL_ALIGNED_WMNEM |
| tfm2_detail_tactics | extra_e003@0xfdd080 | `0xfdd080` | 실패 | 0xfb9fef | FAIL_ALIGNED_WMNEM |
| tfm2_detail_tactics | extra_e003@0xfdd15a | `0xfdd15a` | 실패 |  | FAIL_NO_ALIGN |
| tfm2_detail_tactics | extra_e003@0xfdd234 | `0xfdd234` | 실패 |  | FAIL_NO_ALIGN |
| tfm2_detail_tactics | extra_e003@0xfdd30a | `0xfdd30a` | 실패 |  | FAIL_NO_ALIGN |
| tfm2_detail_tactics | extra_c017@0xfde0b4 | `0xfde0b4` | 실패 | 0xfbb09f | FAIL_ALIGNED_EXACT |
| tfm2_detail_tactics | CALLER_RETURN_0xfde1a5 | `0xfde1a5` | 실패 | 0xfbb19e | FAIL_ALIGNED_EXACT |
| tfm2_detail_tactics | extra_e004@0xfde1f0 | `0xfde1f0` | 실패 |  | FAIL_NO_ALIGN |
| tfm2_detail_tactics | extra_e004@0xfde1fa | `0xfde1fa` | 실패 |  | FAIL_NO_ALIGN |
| tfm2_detail_tactics | CALLER_RETURN_0xfe0c2f | `0xfe0c2f` | 실패 | 0xfbebaa | FAIL_ALIGNED_EXACT |
| tfm2_detail_tactics | extra_c061@0xfe0d75 | `0xfe0d75` | 실패 | 0xfbece0 | FAIL_ALIGNED_EXACT |
| tfm2_detail_tactics | CALLER_RETURN_0xfe1cdf | `0xfe1cdf` | 실패 | 0xfbf859 | FAIL_ALIGNED_EXACT |
| tfm2_detail_tactics | CALLER_RETURN_0xfe22eb | `0xfe22eb` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c006@0xfe31b4 | `0xfe31b4` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c006@0xfe33ab | `0xfe33ab` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c006@0xfe3532 | `0xfe3532` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | gank_call_accept_hp_60@0xfe4009 | `0xfe4009` | 0xfc2059 | 0xfc2106 | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_c001@0xfe4045 | `0xfe4045` | 0xfc2095 | 0xfc2134 | DISAGREE_MNEM |
| tfm2_detail_tactics | extra_c058@0xfe4110 | `0xfe4110` | 0xfc2160 |  | NO_ALIGN |
| tfm2_detail_tactics | RELOCATED_BRANCH_0xfe41d7 | `0xfe41d7` | 0xfc2227 |  | NO_ALIGN |
| tfm2_detail_tactics | base_defense_min_enemies_6@0x1013f1c | `0x1013f1c` | 0x1059bfc | 0x1059b8c | DISAGREE_EXACT |
| tfm2_detail_tactics | base_defense_min_enemies_6@0x1013fdc | `0x1013fdc` | 0x1059cbc | 0x1059c3c | DISAGREE_EXACT |
| tfm2_detail_tactics | base_defense_min_enemies_6@0x10140ac | `0x10140ac` | 0x1059d8c | 0x1059cec | DISAGREE_EXACT |
| tfm2_detail_tactics | RELOCATED_BRANCH_0x10140b2 | `0x10140b2` | 0x1059d92 | 0x1059cf2 | DISAGREE_EXACT |
| tfm2_detail_tactics | RELOCATED_BRANCH_0x10140c0 | `0x10140c0` | 0x1059da0 | 0x1059d00 | DISAGREE_LOOSE_GAP |
| tfm2_detail_tactics | extra_c042@0x104c22d | `0x104c22d` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c042@0x104c667 | `0x104c667` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c042@0x1060e2a | `0x1060e2a` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c042@0x1061133 | `0x1061133` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c042@0x1075bbc | `0x1075bbc` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c042@0x1075ed6 | `0x1075ed6` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c005@0x1077c1f | `0x1077c1f` | 0x127cfdf | 0x127cfac | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_d001@0x107861a | `0x107861a` | 0x127dcaa | 0x127dca3 | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_d001@0x10786c9 | `0x10786c9` | 0x127dd59 | 0x127dd52 | DISAGREE_EXACT |
| tfm2_detail_tactics | CALLER_RETURN_0x1078dd4 | `0x1078dd4` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c045@0x107a052 | `0x107a052` | 실패 | 0x127f0ac | FAIL_ALIGNED_LOOSE_GAP |
| tfm2_detail_tactics | CALLER_RETURN_0x107a2c0 | `0x107a2c0` | 실패 | 0x127f30f | FAIL_ALIGNED_EXACT |
| tfm2_detail_tactics | extra_c045@0x107a58b | `0x107a58b` | 실패 | 0x127f5e5 | FAIL_ALIGNED_LOOSE_GAP |
| tfm2_detail_tactics | extra_c045@0x107a8e2 | `0x107a8e2` | 실패 | 0x127f8ef | FAIL_ALIGNED_EXACT |
| tfm2_detail_tactics | CALLER_RETURN_0x107af12 | `0x107af12` | 0x127fe92 |  | NO_ALIGN |
| tfm2_detail_tactics | CALLER_RETURN_0x107b0b3 | `0x107b0b3` | 0x1280033 | 0x127ff7a | DISAGREE_EXACT |
| tfm2_detail_tactics | CALLER_RETURN_0x107b83a | `0x107b83a` | 0x12807ba |  | NO_ALIGN |
| tfm2_detail_tactics | CALLER_RETURN_0x107bb14 | `0x107bb14` | 0x1280a94 |  | NO_ALIGN |
| tfm2_detail_tactics | CALLER_RETURN_0x107bc8c | `0x107bc8c` | 0x1280c0c |  | NO_ALIGN |
| tfm2_detail_tactics | extra_c042@0x1080404 | `0x1080404` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c042@0x10806e3 | `0x10806e3` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c042@0x1083a23 | `0x1083a23` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c042@0x1083d4b | `0x1083d4b` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | CALLER_RETURN_0x1086e3d | `0x1086e3d` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | CALLER_RETURN_0x10883ab | `0x10883ab` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c042@0x108c8ff | `0x108c8ff` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c042@0x108cc2c | `0x108cc2c` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | CALLER_RETURN_0x1099e4f | `0x1099e4f` | 0x106616f | 0x106615c | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_c035@0x10c28f2 | `0x10c28f2` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c035@0x10d640c | `0x10d640c` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c031@0x10fbb26 | `0x10fbb26` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c031@0x10fbb87 | `0x10fbb87` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_d002@0x10fc446 | `0x10fc446` | 0x10d8184 | 0x11ed4e8 | DISAGREE_MNEM |
| tfm2_detail_tactics | extra_c027@0x110416c | `0x110416c` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | RELOCATED_BRANCH_0x1106e03 | `0x1106e03` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c044@0x1106f19 | `0x1106f19` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c044@0x1106f29 | `0x1106f29` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | CALLER_RETURN_0x111590c | `0x111590c` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | CALLER_RETURN_0x1115939 | `0x1115939` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | CALLER_RETURN_0x1116dc7 | `0x1116dc7` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | CALLER_RETURN_0x1116deb | `0x1116deb` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | CALLER_RETURN_0x111ba63 | `0x111ba63` | 0x11f5d80 |  | FAIL_OWNER |
| tfm2_detail_tactics | CALLER_RETURN_0x111bf07 | `0x111bf07` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c007@0x1121f59 | `0x1121f59` | 0x120f570 |  | FAIL_OWNER |
| tfm2_detail_tactics | CALLER_RETURN_0x1124d55 | `0x1124d55` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | CALLER_RETURN_0x11251d3 | `0x11251d3` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | CALLER_RETURN_0x1125ad8 | `0x1125ad8` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | CALLER_RETURN_0x11263d4 | `0x11263d4` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | CALLER_RETURN_0x112672b | `0x112672b` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | CALLER_RETURN_0x11273b5 | `0x11273b5` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | CALLER_RETURN_0x1128867 | `0x1128867` | 0x11f8f37 | 0x11f8f31 | DISAGREE_EXACT |
| tfm2_detail_tactics | CALLER_RETURN_0x112b728 | `0x112b728` | 실패 | 0x11fc640 | FAIL_ALIGNED_WMNEM |
| tfm2_detail_tactics | CALLER_RETURN_0x1130efc | `0x1130efc` | 실패 | 0x1202727 | FAIL_ALIGNED_EXACT |
| tfm2_detail_tactics | extra_c057@0x113151f | `0x113151f` | 실패 | 0x1202ce9 | FAIL_ALIGNED_EXACT |
| tfm2_detail_tactics | extra_c057@0x113179f | `0x113179f` | 실패 | 0x1202f5b | FAIL_ALIGNED_EXACT |
| tfm2_detail_tactics | RELOCATED_BRANCH_0x113184d | `0x113184d` | 실패 | 0x120300d | FAIL_ALIGNED_EXACT |
| tfm2_detail_tactics | extra_c057@0x1131a61 | `0x1131a61` | 실패 | 0x12031f7 | FAIL_ALIGNED_WMNEM |
| tfm2_detail_tactics | RELOCATED_BRANCH_0x1131b02 | `0x1131b02` | 실패 | 0x12032a1 | FAIL_ALIGNED_EXACT |
| tfm2_detail_tactics | CALLER_RETURN_0x113378f | `0x113378f` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | CALLER_RETURN_0x1134e16 | `0x1134e16` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | push_sustain_margin_2@0x11364ff | `0x11364ff` | 0x12070bb |  | FAIL_OWNER |
| tfm2_detail_tactics | push_sustain_min_healthy_3@0x1136539 | `0x1136539` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | RELOCATED_BRANCH_0x11366a3 | `0x11366a3` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c002@0x1138127 | `0x1138127` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c002@0x1138133 | `0x1138133` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c060@0x113ee03 | `0x113ee03` | 0x121b233 |  | NO_ALIGN |
| tfm2_detail_tactics | extra_c060@0x113ee2e | `0x113ee2e` | 0x121b25e |  | NO_ALIGN |
| tfm2_detail_tactics | extra_c060@0x113ee42 | `0x113ee42` | 0x121b272 |  | NO_ALIGN |
| tfm2_detail_tactics | extra_c060@0x113ee64 | `0x113ee64` | 0x121b294 |  | NO_ALIGN |
| tfm2_detail_tactics | extra_c010@0x1148b94 | `0x1148b94` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c023@0x114d80f | `0x114d80f` | 실패 | 0x105fd74 | FAIL_ALIGNED_EXACT |
| tfm2_detail_tactics | extra_c023@0x114d839 | `0x114d839` | 실패 | 0x105fd9d | FAIL_ALIGNED_MNEM |
| tfm2_detail_tactics | extra_c023@0x114d843 | `0x114d843` | 실패 | 0x105fda7 | FAIL_ALIGNED_MNEM |
| tfm2_detail_tactics | extra_c023@0x114d877 | `0x114d877` | 실패 | 0x105fdc9 | FAIL_ALIGNED_EXACT |
| tfm2_detail_tactics | extra_c023@0x114d881 | `0x114d881` | 실패 | 0x105fdd3 | FAIL_ALIGNED_EXACT |
| tfm2_detail_tactics | RELOCATED_BRANCH_0x114d887 | `0x114d887` | 실패 | 0x105fdd9 | FAIL_ALIGNED_EXACT |
| tfm2_detail_tactics | RELOCATED_BRANCH_0x114d890 | `0x114d890` | 실패 | 0x105fde9 | FAIL_ALIGNED_EXACT |
| tfm2_detail_tactics | extra_c022@0x114eaff | `0x114eaff` | 실패 | 0x106109b | FAIL_ALIGNED_EXACT |
| tfm2_detail_tactics | lane_opportunity_own_min_2@0x114efa4 | `0x114efa4` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | RELOCATED_BRANCH_0x114efc9 | `0x114efc9` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c019@0x117be0e | `0x117be0e` | 0xf7b6de |  | NO_ALIGN |
| tfm2_detail_tactics | CALLER_RETURN_0x117f096 | `0x117f096` | 0xf7eaa6 | 0xf7eab8 | DISAGREE_MNEM |
| tfm2_detail_tactics | extra_n001@0x117fc16 | `0x117fc16` | 0x10c8cc6 | 0x10c8cc0 | DISAGREE_EXACT |
| tfm2_detail_tactics | CALLER_RETURN_0x1191435 | `0x1191435` | 0x11040a5 |  | NO_ALIGN |
| tfm2_detail_tactics | RELOCATED_BRANCH_0x11b3a57 | `0x11b3a57` | 0xfb9de7 |  | NO_ALIGN |
| tfm2_detail_tactics | CALLER_RETURN_0x11b3e10 | `0x11b3e10` | 실패 | 0x10b324d | FAIL_ALIGNED_LOOSE_GAP |
| tfm2_detail_tactics | extra_c003@0x11b3e52 | `0x11b3e52` | 실패 | 0x10b32b7 | FAIL_ALIGNED_EXACT |
| tfm2_detail_tactics | extra_c037@0x11bef00 | `0x11bef00` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c037@0x11bef06 | `0x11bef06` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | RELOCATED_BRANCH_0x11bef0e | `0x11bef0e` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c034@0x11e237e | `0x11e237e` | 실패 | 0x102864e | FAIL_ALIGNED_WMNEM |
| tfm2_detail_tactics | extra_c054@0x11e9ddb | `0x11e9ddb` | 0x11e5274 |  | NO_ALIGN |
| tfm2_detail_tactics | CALLER_RETURN_0x11eb418 | `0x11eb418` | 실패 | 0x1036767 | FAIL_ALIGNED_EXACT |
| tfm2_detail_tactics | base_defense_hold_dmg_ratio_49@0x11f0f16 | `0x11f0f16` | 실패 | 0x110e1be | FAIL_ALIGNED_EXACT |
| tfm2_detail_tactics | RELOCATED_BRANCH_0x11f0f62 | `0x11f0f62` | 실패 | 0x110e200 | FAIL_ALIGNED_MNEM |
| tfm2_detail_tactics | base_defense_hold_nexus_hp_50@0x11f0fa2 | `0x11f0fa2` | 실패 | 0x110e23c | FAIL_ALIGNED_EXACT |
| tfm2_detail_tactics | RELOCATED_BRANCH_0x11f0fa8 | `0x11f0fa8` | 실패 | 0x110e242 | FAIL_ALIGNED_LOOSE_GAP |
| tfm2_detail_tactics | base_defense_hold_retreat_hp_45@0x11f0fdd | `0x11f0fdd` | 실패 | 0x110e277 | FAIL_ALIGNED_EXACT |
| tfm2_detail_tactics | lane_retreat_final_50@0x11f90cb | `0x11f90cb` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_e006@0x11fb7cf | `0x11fb7cf` | 0x124942f | 0x124940d | DISAGREE_MNEM |
| tfm2_detail_tactics | lane_retreat_final_50@0x11fcd74 | `0x11fcd74` | 0x124a9d4 |  | NO_ALIGN |
| tfm2_detail_tactics | CALLER_RETURN_0x11ff60c | `0x11ff60c` | 실패 | 0x124c463 | FAIL_ALIGNED_EXACT |
| tfm2_detail_tactics | extra_e006@0x12029b9 | `0x12029b9` | 0x124f459 | 0x124f463 | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_c032@0x122e567 | `0x122e567` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | CALLER_RETURN_0x122f06b | `0x122f06b` | 0x11cf21b |  | NO_ALIGN |
| tfm2_detail_tactics | gank_abort_hp_41@0x1246e4e | `0x1246e4e` | 실패 | 0x1242ee7 | FAIL_ALIGNED_EXACT |
| tfm2_detail_tactics | RELOCATED_BRANCH_0x1246e58 | `0x1246e58` | 실패 | 0x1242ef1 | FAIL_ALIGNED_LOOSE_GAP |
| tfm2_detail_tactics | gank_abort_hp_41@0x12470ab | `0x12470ab` | 실패 | 0x124314b | FAIL_ALIGNED_EXACT |
| tfm2_detail_tactics | RELOCATED_BRANCH_0x12470b5 | `0x12470b5` | 실패 |  | FAIL_NO_ALIGN |
| tfm2_detail_tactics | gank_abort_tower_reason9@0x124731b | `0x124731b` | 실패 | 0x124339e | FAIL_ALIGNED_MNEM |
| tfm2_detail_tactics | RELOCATED_BRANCH_0x1247338 | `0x1247338` | 실패 | 0x12433bb | FAIL_ALIGNED_MNEM |
| tfm2_detail_tactics | CALLER_RETURN_0x124dacb | `0x124dacb` | 실패 |  | FAIL_NO_ALIGN |
| tfm2_detail_tactics | CALLER_RETURN_0x124f8a1 | `0x124f8a1` | 실패 |  | FAIL_NO_ALIGN |
| tfm2_detail_tactics | CALLER_RETURN_0x12569fe | `0x12569fe` | 실패 |  | FAIL_NO_ALIGN |
| tfm2_detail_tactics | CALLER_RETURN_0x1258271 | `0x1258271` | 실패 | 0xf5be87 | FAIL_ALIGNED_MNEM |
| tfm2_detail_tactics | CALLER_RETURN_0x129e1dc | `0x129e1dc` | 실패 | 0xf4c057 | FAIL_ALIGNED_MNEM |
| tfm2_detail_tactics | extra_c033@0x129e438 | `0x129e438` | 0x1227bb6 |  | FAIL_OWNER |
| tfm2_detail_tactics | CALLER_RETURN_0x12b758c | `0x12b758c` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_n007@0x12b7dcd | `0x12b7dcd` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | CALLER_RETURN_0x12b9173 | `0x12b9173` | 0x11b7903 |  | NO_ALIGN |
| tfm2_detail_tactics | CALLER_RETURN_0x12b91c1 | `0x12b91c1` | 0x11b7951 |  | NO_ALIGN |
| tfm2_detail_tactics | CALLER_RETURN_0x12b950c | `0x12b950c` | 0x11b7c9c |  | NO_ALIGN |
| tfm2_detail_tactics | extra_c041@0x12c8b4e | `0x12c8b4e` | 0xf6ffde | 0xf7029f | DISAGREE_EXACT |
| tfm2_detail_tactics | extra_c040@0x12c96a1 | `0x12c96a1` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c040@0x12c993a | `0x12c993a` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c040@0x12c9bc7 | `0x12c9bc7` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | extra_c040@0x12c9e4f | `0x12c9e4f` | 실패 |  | FAIL_OWNER |
| tfm2_detail_tactics | support_minion_block_role_4@0x12cfb92 | `0x12cfb92` | 실패 | 0xf804c2 | FAIL_ALIGNED_EXACT |
| tfm2_detail_tactics | extra_n008@0x12e3784 | `0x12e3784` | 실패 | 0x11ea1e2 | FAIL_ALIGNED_EXACT |
| tfm2_detail_tactics | extra_c027@0x12e3b6e | `0x12e3b6e` | 실패 | 0x11ea492 | FAIL_ALIGNED_EXACT |
