# 0.8.0 베타 마이그 — 묶음별 공통 지침 (2026-12-02 · 유저 지시)

## 목표
상세전술(`tfm2_detail_tactics`)을 **뺀** 마이그 대상 모드 전부를 게임 **0.8.0 베타**(exe `F:\claude\tfm2\tfm2_0.8.0b\TeamfightManager2.exe` · sha256 `2EAC6113C30D17C0…` · `mod-sdk-stable\base_version.txt` = `0.8.0`)로 마이그하고 **빌드까지** 한다.
**배포(게임 폴더 복사)·게임 실행·git 커밋·릴리스(zip)는 하지 말 것** — 메인 세션이 모아서 한다. 구 = 0.7.4(`F:\claude\tfm2\tfm2_0.7.4\TeamfightManager2.exe`).
⛔상세전술은 유저 지시로 이번에 제외 — `tfm2_detail_tactics` 의 소스·targets·매니페스트를 건드리지 말 것.

## 정본 절차 (먼저 읽을 것)
- 런북 = `F:\claude\tfm2mods\MIG\patchday\README.md` §⑤(나머지 모드 표준 절차) · 축 3개 정본 = `F:\claude\tfm2mods\MIG\README.md`.
- 이번 회차 실행기 결과 = `F:\claude\tfm2mods\MIG\_patchday\0.8.0b\SUMMARY.md`(§3 STALE · §4 재핀 · §5 구조체 오프셋 예보) · `repin_review.md`(★사람 판정 83 + 동형 클론 18) · `repin_map.json`·`repin_map.aligned.json`·`repin_fncheck.json`·`offsets_shifts.json` · `logs\`.
- 직전 회차 본보기 = `F:\claude\tfm2\.claude\worktrees\salary-transfer-fee-analysis-1bf168\mods_report\_0.7.4_마이그.md`(§2 재핀 판정 표·엔진 오답 사례·§2a·§2b) · `F:\claude\tfm2mods\MIG\_mkfinal074.py`(final 맵 만드는 꼴).
- 모드별 작업 문서 = `F:\claude\tfm2\mods_report\<MOD>\`(01_구조·02_구현정보·03_시행착오·RE\) — 각 모드의 재핀 주의점·검증표가 있다. 매니페스트 = `F:\claude\tfm2mods\MIG\manifest\<MOD>.json`(notes·roles·contracts).
- 0.8.0b AI·구조 변화 분석(재핀 판정 근거로 쓸 것) = `F:\claude\tfm2\.claude\worktrees\counterparty-swap-mechanics-341dd8\mods_report\_0.8.0b_AI변경점_종합.md`(§4 모드 영향) · `F:\claude\tfm2mods\MIG\_patchday\0.8.0b\aiwide\공통원인.md`(구조체 이동: 효과 trait 메서드 80/81→101/102 · Blackboard 보폭 0x1010→0x1018 · BigPlan 0x4d8→0x518 · 챔피언 개체 필드 앞 Δ+0x78·뒤 Δ+0x88 · 슬롯 점프표 Δ+0x60) · 묶음 원문 `…\aiwide\W*.md`·`U*.md`.
- 0.8.0b 디컴: IDA 덤프 `F:\claude\tfm2\_tmp\ida_080b\raw\<rva hex>.c`(AI 위주 2,374) · IDA 질의 도구 `F:\claude\tfm2\_tmp\ida_080b\run_query.ps1`(사용법 = `ida_query.py` 머리 주석) — **원본 DB 는 열지 말고** `F:\claude\tfm2\tfm2_0.8.0b\TeamfightManager2.exe.i64` 를 `F:\claude\tfm2\_tmp\ida_080b\q\<네 묶음>.i64` 로 복사해 그 사본만 쓴 뒤, 끝나면 그 사본을 지울 것(`powershell -NoProfile -ExecutionPolicy Bypass -File F:\claude\_tools\storage\remove_tree_safe.ps1 -Path <그 .i64 가 든 폴더> -Execute` 는 폴더 단위라 `q\<묶음>\` 폴더에 넣어 쓸 것). 0.7.4 IDA 덤프 `F:\claude\tfm2\_tmp\ida_074\raw\`. Ghidra 는 쓰지 말 것(분석 중).
- 0.8.0 SDK: 게임 동봉 `mod-sdk-stable` ABI_LEVEL 13(단조 증가 · 기존 dll 의 하위 레벨 선언을 받는다). **빌드 SDK 는 지금 쓰던 그대로**(CURRENT.md §1: `sdk_073_stable`·`sdk_064_stable`·`sdk_060_stable`) — 단 그 모드가 쓰는 stable API 시그니처가 0.8.0 SDK 에서 바뀌었는지 `diff` 로 확인(게임 동봉본 `C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2\mod-sdk-stable\mod-api-stable\src\` vs `F:\claude\tfm2mods\sdk_073_stable\mod-api-stable\src\`).

## 할 일 (네 묶음의 모드마다)
1. **재핀 판정**: `repin_review.md` 의 네 모드 행(★사람 판정·동형 클론·엔진 실패) + AGREE/STRONG 후보도 MIG\README 0.6.0 절 규칙으로 최종 확정. 근거(콜러·콜리·문자열·Location·vtable 슬롯·진입 바이트·디컴)를 적는다. ⚠「진입 12B 같음 = 맞는 함수」가 아니다(0.7.4 serpen MOBATICK 사고 — 같은 trait 형제). 분석 문서 §4 의 알려진 값(inhibitor `RVA_AI_BUILDER` 0x1b3d450 · serpen `MOBATICK_RVA` 0x1ba2ab0 · pos_lock `RVA_POS_MASK` 0x1a4ed80(복제 0x13507a0·0x17da520 주의 · 본문 변경) · transfer_fix 0x1e31d00·0x1a247f0)은 **대조 근거**로 쓰되 다시 확인.
2. **final 맵·apply**: `F:\claude\tfm2mods\MIG\_mkfinal080b_<묶음>.py` 를 `_mkfinal074.py` 꼴로 만들어 **네 모드 엔트리만** 담은 `F:\claude\tfm2mods\MIG\repin_map_080b_<묶음>.final.json` 생성 → `python -X utf8 MIG\repin.py apply <네 모드…> --map <그 파일>`(dry) → `--write --ver 0.8.0b` → 모드마다 `python -X utf8 MIG\mig_verify.py rebase <MOD> --exe F:\claude\tfm2\tfm2_0.8.0b\TeamfightManager2.exe` → `mig_verify.py check <네 모드…> --exe <신exe>` 전 PASS. ⚠소스 치환은 바이트/`newline=''` 로만.
3. **RVA 밖 수정(§2a)**: 매니페스트에 없는 버전 민감 지점(구조체 오프셋 상수·크기 게이트·버전 문자열·vtable 슬롯 번호·인라인 바이트 패턴)을 모드 문서·소스에서 찾아 고친다. `offsets_shifts.json`(SUMMARY §5)이 네 모드 함수의 오프셋 이동 예보다 — 소스의 해당 상수를 실제 디컴으로 확인해 고칠 것. ⚠`MIG\offsets.py check`·`snap`(전역 파일을 덮어씀)·`MIG\run.py`·`env.py` 는 **돌리지 말 것**(메인이 마지막에 한 번).
4. **deps**: `python -X utf8 MIG\bump_deps.py --to 0.8.0 --mods <네 모드 쉼표>`(⚠`--mods` 필수) → mod.mod_info 가 `>=0.8.0, <0.8.1` · BOM 없음(첫 바이트 7b) 확인. 순수 stable 이라 deps 상한이 없는 모드는 건너뜀.
5. **빌드(배포 X)**: 그 모드의 평소 빌드 방법(모드 문서 02 「빌드/릴리스 규격」·CURRENT.md §1 · `cargo build --release` · toolchain `nightly-2026-05-24`)으로 산출물만 만든다. ⚠`build_inj.ps1`·`deploy_stable.py`·`build.ps1` 중 **게임 폴더로 복사하는 단계가 있으면 그 단계는 빼고** 돌릴 것(필요하면 그 스크립트의 「배포 안 함」 옵션 또는 cargo 직접). 단위 테스트가 있으면 돌린다. 산출 dll 의 절대 경로·크기·SHA256 을 보고.
6. **기록(§11 — 즉시)**: 재핀 판정 원문 = `F:\claude\tfm2\.claude\worktrees\counterparty-swap-mechanics-341dd8\mods_report\<MOD>\RE\2026-12-02_0.8.0b-재핀판정.md`(첫 줄 `지시:` → `요약:` → 원문) · 실패·함정 = 같은 워크트리 `mods_report\<MOD>\03_시행착오.md` 에 0.8.0b 절 추가(그 파일이 워크트리에 있으면 거기 · 없으면 `F:\claude\tfm2\mods_report\<MOD>\03_시행착오.md` 를 워크트리 같은 경로로 복사한 뒤 추가). 02 검증표에 0.8.0b 확인 항목이 필요하면 추가.

## 지킬 것
- 다른 묶음의 모드·공용 파일을 건드리지 말 것(같은 저장소를 4개 에이전트 + 다른 세션이 동시에 쓴다). 공용 모듈 `ui_kit` 은 **G3 만** 고친다.
- `git` 커밋·stash·checkout·reset 금지(메인이 커밋한다). 게임 실행·게임 폴더 쓰기 금지(bump_deps 가 게임 mods 사본의 mod_info 를 같이 고치는 것은 허용).
- 판정이 막히면(같은 접근 2회 실패) 그 엔트리를 「미판정」으로 남기고 이유를 보고 — 추정으로 apply 하지 말 것. 그 엔트리 때문에 모드 기능이 꺼지면 어떤 기능인지 적는다.
- 역슬래시 든 텍스트를 Bash heredoc 으로 쓰지 말 것(깨짐) — Write/Edit 도구. 쓴 문서는 제어문자 스캔.
- 모든 주장에 근거. 근거 없으면 「추정」.

## 반환(≤60줄)
모드별: 엔트리 수·판정(엔진 그대로/정정/미판정) · RVA 밖 수정 목록 · check 결과 · deps · 빌드 산출물(경로·크기·SHA256) · 테스트 · 인게임에서 확인해야 할 것(02 검증표 기준) · 막힌 것.
