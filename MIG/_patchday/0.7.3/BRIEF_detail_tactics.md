# 상세전술 0.7.3 서브세션 지시서 (메인 세션 작성 · 2026-11-18)

> 유저 지시(11-18): 「0.7.3 마이그 준비해 … 원래대로 상세전술모드 대응은 다른 세션에서 해」
> = 0.7.2 회차와 같은 분담(지시서 `MIG\_patchday\0.7.2\BRIEF_detail_tactics.md`). 메인 세션은 나머지 모드(재핀 6 · ui_kit 소비 3 · transfer_fix · ui_kit)를 맡는다. 언어는 전부 한국어.

## 이미 된 것 (다시 하지 말 것)
- 0.7.3 설치(정식 버전업, base_version `0.7.3`) · exe 94,547,968B · sha `629609B59BA96A918FBAD40BA7BC5694A31A28F8E9FCCF3EC3E7156DF4CFD846` · 설치 2026-11-18 12:11
- exe 백업 `F:\claude\tfm2\tfm2_0.7.3\`(exe + bundle.game_data) · 직전 = `F:\claude\tfm2\tfm2_0.7.2\`
- 런북 ⑧(0.7.2 몫)을 메인이 오늘 처리: `run_patchday.py` BASE = 0.7.2 · **상세전술 기준선 `tools\patchday\baseline_0.7.2.json` 생성**(현 targets `*_0.7.2.json` = v0.2.6 신설 4전술 포함 · 전술 104 · 창 227 · owner 85 · return_off 불일치 0)
- `run_patchday.py --skip addrbook` 완료(371s · 오류 0 · 비파괴 경고 0)
  → 출력 `F:\claude\tfm2mods\MIG\_patchday\0.7.3\` (`SUMMARY.md` · `aidiff.md` · `detail_tactics\track.md` · `review_queue.json` · `draft_targets\`)
  → pkl `F:\claude\tfm2mods\_fnidx_073.pkl` · `_cg_073.pkl`
- 상세전술 추적: 전술 104 → **AUTO 88 · REVIEW 16** · 창 227(SAME 190)
  - LOGIC_CHANGED 3 = #3 `lane_retreat_final` · #8 `jg_gank_hp_start`(창 안 분기 대상 어긋남) · #66 `front_ally_risk_scale`
  - REG_RENAME 13(전술) · COPIES 창 1 · 기본값 변경 0 · SITE/OWNER_MISSING 0
  - 매니페스트 check = STALE 357(생성물 — repin 대상 아님) · repin 참고 8건(SUMMARY 4절 끝)
- aidiff: AI 판단함수 **EDITED 1**(`game-ai\src\action_score.rs` `0x11525a0`→`0x11d8730`) · SHIFTED 35 · IDENTICAL 895 · 새로 생김 0 · 사라짐 0 ⟹ 작은 패치
- ★stable SDK: ABI **10 → 11** — 변경 = `ChampionCategoryV1::Tank`(enum code 5) 추가뿐(append-only · `lib.rs`·`values.rs`·`contract.rs`·`abi_v1.txt`). 게임 데이터(`bundle.game_data`)도 바뀜 → 「탱커」 분류 신설 가능성. 상세전술이 챔피언 분류(역할)를 읽는 곳이 있으면 code 5 처리 확인.

## 현 소스 상태 (주의)
- 게임 폴더 배포본 = **v0.2.6**(548,864B · 11-11 21:42 · deps `>=0.7.2, <0.7.3`)
- 소스 HEAD = **v0.2.7**(영어 지원 i18n · tfm2mods `e81025d` · 로컬 빌드 · 미배포 · 1호기 테스트 대기) → 0.7.3 마이그는 이 소스 위에서 한다. 버전 번호(0.2.7 그대로 / 0.2.8)는 유저에게 확인.

## 할 일
1. **상세전술 마이그** — 런북 `F:\claude\tfm2mods\MIG\patchday\README.md` ③ 그대로:
   track.md·review_queue 판정 → draft_targets 승격(`*_0.7.3.json`) → `gen_sites.py --exe F:\claude\tfm2\tfm2_0.7.3\TeamfightManager2.exe --ver 0.7.3`
   → `verify_default_equiv.py`(+`--samples 12 --mutate`) → callerframe/callercase 스캔(`MIG\_patchday\0.7.1\detail_tactics\widen\` 경로 버전만 바꿔)
   → `build_local.ps1 -RunTests` → 매니페스트 재생성 + `mig_verify.py check tfm2_detail_tactics --exe <신exe>` 전 PASS · `coverage` 클린 · 축② `offsets.py snap --ver 0.7.3` 은 상세전술 몫(0.7.2 때처럼).
   0.7.2 회차 절차·함정 = `REPORT\tfm2_detail_tactics\24_0.7.2_마이그.md` · `03_시행착오.md`.
2. **로직이 바뀐 기존 전술 재검토** — LOGIC_CHANGED 3 전술(+ 필요하면 REG_RENAME 중 Caller 콜사이트가 바뀐 것)마다 0.7.3 에서 판단이 어떻게 바뀌었는지
   RE(ghidra-re 등)로 확인하고 「그대로 이식 / 의미 수정 / 새 지점으로 재설계 / 삭제·비활성」 중 하나를 근거와 함께 정한다.
   - ⚠전술 **삭제·의미 변경·신규 추가는 유저에게 표로 제안하고 승인받은 뒤** 적용. 단순 이식(REG_RENAME 등)은 바로 진행.
3. **AI 판단함수 조사** — EDITED 1(`action_score.rs`) 만 0.7.2↔0.7.3 대조: 무엇이 바뀌었는지 · 상세전술 전술/창에 닿는지 · 새 전술 후보인지.
   결과 `REPORT\_0.7.3_AI변경점_종합.md`(짧게) + 원문 `REPORT\_0.7.3_RE\`. 0.7.2 방식 = `REPORT\_0.7.2_AI변경점_종합.md`.

## 경계 (메인 세션과 충돌 방지)
- `F:\claude\tfm2mods` 는 메인과 **같은 체크아웃**이다. 상세전술 세션이 쓰는 곳 = `tfm2_detail_tactics\` · `MIG\manifest\tfm2_detail_tactics.json`
  · `MIG\offsets\tfm2_detail_tactics.json` · `MIG\_patchday\0.7.3\detail_tactics\` · `MIG\_patchday\0.7.3\aiwide\`(필요 시).
  **`MIG\mig_verify.py` · `MIG\patchday\run_patchday.py` · 다른 모드의 `MIG\offsets\*.json` · `MIG\repin_map_073*` · `bump_deps.py` · 다른 모드 소스/매니페스트는 건드리지 않는다**(메인 몫 — 필요하면 메인에 메시지).
- deps 갱신(`>=0.7.3, <0.7.4`)은 상세전술 `mod.mod_info` 만 직접(또는 `bump_deps.py --mods tfm2_detail_tactics` — 메인과 시간 겹치지 않게 메시지로 알릴 것).
- 커밋은 명시 경로만(`git add -A` 금지 · tfm2mods 에 다른 세션 미커밋 변경 있음: `MIG\_spec\*`·`MIG\specgate.py` 등은 남의 것). `tfm2_tactics_verify` 는 보류 상태라 손대지 않는다.
- REPORT(`mods_report\`)는 자기 워크트리 안에 쓰고 자기 브랜치에 커밋(나중에 master 병합). MEM·ANA 반영은 record-keeper 경유, CURRENT.md 는 상세전술 줄만.
- RE 결과는 받는 즉시 `REPORT\tfm2_detail_tactics\RE\2026-11-18_0.7.3-*.md`(지시 → 요약 → 원문).
- 게임 실행·인게임 검증은 유저가 요청할 때만. 게임 폴더 dll 배포는 게임이 꺼져 있을 때만(`/deploy`).
  서브 PC(1호기) 설치는 메인이 일괄로 하니 하지 않는다. 릴리스 zip 은 유저 지시 뒤 `rel_commit.ps1 -ModId tfm2_detail_tactics -Summary …`.

## 끝
gen_sites 생성 + 등가검사 0 + 유닛테스트 통과 + `mig_verify check` 상세전술 전 PASS + 전술별 처리표(유저 승인 반영)
+ `_0.7.3_AI변경점_종합.md` + REPORT(`25_0.7.3_마이그.md` · 03 · 검증표) 갱신·커밋. 인게임 검증 대기면 그 상태를 명시해 보고.
