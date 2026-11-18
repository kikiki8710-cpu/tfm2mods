# 재핀 사람 판정 대기열 — 0.7.3 (구 0.7.2 → 신 0.7.3)

> run_patchday 생성. 판정 결과는 `MIG\_mkfinal073.py`(= `_mkfinal065.py` 복제) 의 FIX 표로 → `MIG\repin_map_073.final.json`.
> 근거 원문은 REPORT `<MOD>\RE\YYYY-MM-DD_0.7.3-재핀판정.md` 로 저장(§11).

## ★repin apply 대상 — 사람 판정 필요 16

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

## 동형 클론 주의 10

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

## (참고) 생성물 모드 8 — repin 판정 불필요

> tfm2_detail_tactics·tfm2_tactics_verify 는 sites.rs 생성물이라 `repin apply` 대상이 아니다. 상세전술 = `detail_tactics\track.md`(README ③), tactics_verify = `tools\migrate_targets.py`(README ④) 가 따로 판정한다. 이 표는 교차 확인용.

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
