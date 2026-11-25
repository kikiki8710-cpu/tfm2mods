# 재핀 사람 판정 대기열 — 0.7.4 (구 0.7.3 → 신 0.7.4)

> run_patchday 생성. 판정 결과는 `MIG\_mkfinal074.py`(= `_mkfinal065.py` 복제) 의 FIX 표로 → `MIG\repin_map_074.final.json`.
> 근거 원문은 REPORT `<MOD>\RE\YYYY-MM-DD_0.7.4-재핀판정.md` 로 저장(§11).

## ★repin apply 대상 — 사람 판정 필요 12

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

## 동형 클론 주의 10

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

## (참고) 생성물 모드 12 — repin 판정 불필요

> tfm2_detail_tactics·tfm2_tactics_verify 는 sites.rs 생성물이라 `repin apply` 대상이 아니다. 상세전술 = `detail_tactics\track.md`(README ③), tactics_verify = `tools\migrate_targets.py`(README ④) 가 따로 판정한다. 이 표는 교차 확인용.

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
