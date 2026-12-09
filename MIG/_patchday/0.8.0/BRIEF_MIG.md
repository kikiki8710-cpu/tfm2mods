# 0.8.0 정식 마이그 — 묶음별 공통 지침 (2026-12-09 · 유저 지시)

## 목표
마이그 대상 모드를 게임 **0.8.0 정식**(exe `F:\claude\tfm2\tfm2_0.8.0\TeamfightManager2.exe` · sha256 `7AA5B1308F7527B7…` · 103,913,984B · `mod-sdk-stable\base_version.txt` = `0.8.0`)으로 마이그하고 **빌드까지** 한다.
구(기준) = **0.8.0 베타**(`F:\claude\tfm2\tfm2_0.8.0b\TeamfightManager2.exe` · `2EAC6113C30D17C0…`) — 현행 소스·매니페스트 값은 0.8.0b 값이다.
**배포(게임 폴더 복사)·게임 실행·git 커밋·릴리스(zip)·1호기 조작은 하지 말 것** — 메인 세션이 모아서 한다(유저 지시: 시험은 1호기에서).
⛔제외(건드리지 말 것): `tfm2_summoner_spells`(다른 세션이 베타로 작업 중) · `tfm2_detail_tactics`(별도 서브 세션이 맡음). 두 모드의 소스·매니페스트·targets 는 읽기만.

## 정본 절차 (먼저 읽을 것)
- 런북 = `F:\claude\tfm2mods\MIG\patchday\README.md` §⑤ · 축 3개 정본 = `F:\claude\tfm2mods\MIG\README.md`.
- 이번 회차 실행기 결과 = `F:\claude\tfm2mods\MIG\_patchday\0.8.0\SUMMARY.md`(§2 aidiff EDITED 289 · §3 STALE · §4 재핀 · §5 구조체 오프셋 예보) · `repin_review.md`(사람 판정 76 + 동형 클론 15) · `repin_map.json`·`repin_map.aligned.json`·`repin_fncheck.json`·`offsets_shifts.json`·`aidiff.md` · `logs\`.
- 직전 회차 본보기 = `F:\claude\tfm2\.claude\worktrees\counterparty-swap-mechanics-341dd8\mods_report\_0.8.0b_마이그.md`(§2 재핀·★엔진 오답 사례·§2a RVA 밖 수정·§2b) · 지침 `F:\claude\tfm2mods\MIG\_patchday\0.8.0b\BRIEF_MIG.md` · final 맵 꼴 `MIG\repin_map_080b_G*.final.json` 과 그 생성 스크립트(`MIG\_mkfinal080b_*.py` 가 있으면 그것, 없으면 `MIG\_mkfinal074.py`).
- 정식 패치노트(베타 대비 새로 붙은 것 · 모드 영향 표) = `F:\claude\tfm2\.claude\worktrees\counterparty-swap-mechanics-341dd8\mods_report\_0.8.0_패치노트_정리.md` — 특히 플레이오프 개편·국제대회 진출권·이적 협상·라인별 티어·밴픽 선택 확인.
- 모드별 작업 문서 = 위 워크트리의 `mods_report\<MOD>\`(01_구조·02_구현정보·03_시행착오·RE\) · 매니페스트 = `F:\claude\tfm2mods\MIG\manifest\<MOD>.json`(notes·roles·contracts).
- 디스어셈·디컴 재료:
  - 구(0.8.0b): IDA DB `F:\claude\tfm2\tfm2_0.8.0b\TeamfightManager2.exe.i64` · 질의 도구 `F:\claude\tfm2\_tmp\ida_080b\run_query.ps1`(사용법 = `ida_query.py` 머리 주석) · 덤프 `F:\claude\tfm2\_tmp\ida_080b\raw\<rva>.c`.
  - 신(0.8.0): IDA 자동분석이 메인 세션에서 도는 중(16:05 전후 끝 예상) → `F:\claude\tfm2\tfm2_0.8.0\TeamfightManager2.exe.i64`. 그 전에는 `MIG\` 도구(sitealign·fnindex `_fnidx_080.pkl`·콜그래프 `_cg_080.pkl`)와 파이썬 디스어셈(capstone 등)으로.
  - ★**원본 DB 는 열지 말 것.** 쓰려면 `.i64` 를 `F:\claude\tfm2\_tmp\ida_080\q\<묶음>\` 폴더로 복사해 그 사본만 쓰고, 끝나면 `powershell -NoProfile -ExecutionPolicy Bypass -File F:\claude\_tools\storage\remove_tree_safe.ps1 -Path F:\claude\tfm2\_tmp\ida_080\q\<묶음> -Execute` 로 지운다(0.8.0b 사본도 같은 방식 · `_tmp\ida_080b\q\<묶음>\`). Ghidra 는 쓰지 말 것(0.8.0 미가져오기).
- SDK: 정식 동봉 `mod-sdk-stable` = **ABI_LEVEL 13 그대로**(베타와 같은 번호 · 이번에 `contract\frozen\abi_level_13.txt` 가 새로 생김). 베타 동봉본(`F:\claude\tfm2\tfm2_0.8.0b\mod-sdk-stable\`) 대비 바뀐 파일 = `mod-api-stable\src\{client_ctx,contract,host,lib,values}.rs`·`contract\abi_v1.txt`·README. **빌드 SDK 는 지금 쓰던 그대로**(CURRENT.md §1 · 모드별 Cargo.toml) — 단 그 모드가 쓰는 stable API(구조체 레이아웃·슬롯·시그니처)가 정식에서 바뀌었는지 베타 동봉본과 `diff` 로 확인하고 보고.

## 할 일 (내 묶음의 모드마다)
1. **재핀 판정**: `repin_review.md` 의 내 모드 행(★사람 판정·동형 클론·엔진 실패) + AGREE/STRONG 후보도 MIG\README 0.6.0 절 규칙으로 최종 확정. 근거(콜러·콜리·문자열·패닉 Location·vtable 슬롯·진입 바이트·디컴)를 적는다. ⚠「진입 12B 같음 = 맞는 함수」가 아니다(0.7.4 serpen MOBATICK 사고 — 같은 trait 형제). ⚠0.8.0b 회차 엔진 오답 사례(inhibitor ENTITY_CLONE·ui_kit SEND/CLONE·banpick IMG_COLOR·level_cap LEN_LOAD·comptest :147/:137 등)를 그대로 반복하지 않는지 확인.
2. **final 맵·apply**: `F:\claude\tfm2mods\MIG\_mkfinal080_<묶음>.py` 로 **내 모드 엔트리만** 담은 `F:\claude\tfm2mods\MIG\repin_map_080_<묶음>.final.json` 생성 → `python -X utf8 MIG\repin.py apply <내 모드…> --map <그 파일>`(dry) → `--write --ver 0.8.0` → 모드마다 `python -X utf8 MIG\mig_verify.py rebase <MOD> --exe F:\claude\tfm2\tfm2_0.8.0\TeamfightManager2.exe` → `mig_verify.py check <내 모드…> --exe <신exe>` 전 PASS. ⚠소스 치환은 바이트/`newline=''` 로만. ⚠`tfm2_summoner_spells` 와 같은 주소를 쓰는 엔트리가 있어도(battle_lab probe 의 AI 함수 등) summoner_spells 쪽은 고치지 말 것.
3. **RVA 밖 수정(§2a)**: 매니페스트에 없는 버전 민감 지점(구조체 오프셋 상수·크기 게이트·**게임 버전 게이트**(0.8.0b 때 custom_playoffs `(0,7,4)` 를 놓쳐 기능 전체가 꺼진 dll 을 배포했다)·vtable 슬롯 번호·인라인 바이트 패턴·mod_info 문구)을 모드 문서·소스에서 찾아 고친다. `offsets_shifts.json`(SUMMARY §5)이 내 모드 함수의 오프셋 이동 예보다 — 실제 디컴으로 확인해 고칠 것. ⚠`MIG\offsets.py check`·`snap`(전역 파일을 덮어씀)·`MIG\run.py`·`env.py` 는 **돌리지 말 것**(메인이 마지막에 한 번).
4. **패치노트 대조**: 정식에서 바뀐 게임 동작(패치노트 정리 §2a)이 내 모드의 가정(함수 인자·반환 계약·데이터 구조·화면 흐름)을 깨는지 디컴으로 확인. 깨지면 고치거나, 고치기 어려우면 「무엇이 왜 깨지는지」 보고.
5. **deps**: `python -X utf8 MIG\bump_deps.py --to 0.8.0 --mods <내 모드 쉼표>`(⚠`--mods` 필수) — 0.8.0b 판이 이미 `>=0.8.0, <0.8.1` 이면 그대로 둬도 된다. mod.mod_info BOM 없음(첫 바이트 7b) 확인 · 「Built for game 0.8.0」 류 문구 확인. **버전 번호(mod_info·Cargo.toml version)는 올린다**(패치 단위 +0.0.1, 이미 같은 번호로 0.8.0b 판이 공개됐으므로) — 올린 번호를 보고.
6. **빌드(배포 X)**: 그 모드의 평소 빌드 방법(모드 문서 02 「빌드/릴리스 규격」·CURRENT.md §1 · `cargo build --release` · toolchain `nightly-2026-05-24` · 플래그 = CLAUDE.md §2)으로 산출물만 만든다. ⚠`build_inj.ps1`·`deploy_stable.py`·`build.ps1` 중 **게임 폴더로 복사하는 단계는 빼고**(cargo 직접 등). 단위 테스트가 있으면 돌린다. 산출 dll 의 절대 경로·크기·SHA256 을 보고.
7. **기록(§11 — 즉시)**: 재핀 판정 원문 = `F:\claude\tfm2\.claude\worktrees\counterparty-swap-mechanics-341dd8\mods_report\<MOD>\RE\2026-12-09_0.8.0-재핀판정.md`(첫 줄 `지시:` → `요약:` → 원문) · 실패·함정 = 같은 워크트리 `mods_report\<MOD>\03_시행착오.md` 에 「0.8.0 정식」 절 추가 · 02 검증표에 0.8.0 확인 항목이 필요하면 추가. (폴더가 없으면 만들기 전에 `ls` 로 확인.)

## 지킬 것
- 다른 묶음의 모드·공용 파일을 건드리지 말 것(같은 저장소를 5개 에이전트 + 다른 세션이 동시에 쓴다). 공용 모듈 `ui_kit` 은 **G3 만** 고친다(ui_kit 소비 모드는 G3 가 고친 뒤 빌드).
- `git` 커밋·stash·checkout·reset 금지(메인이 커밋한다). 게임 실행·게임 폴더 쓰기 금지(bump_deps 가 게임 mods 사본의 mod_info 를 같이 고치면 그건 허용 — 고쳤으면 보고).
- 판정이 막히면(같은 접근 2회 실패) 그 엔트리를 「미판정」으로 남기고 이유를 보고 — 추정으로 apply 하지 말 것. 그 엔트리 때문에 모드 기능이 꺼지면 어떤 기능인지 적는다.
- 역슬래시 든 텍스트를 Bash heredoc 으로 쓰지 말 것(깨짐) — Write/Edit 도구 · 파이썬 안은 `chr(92)`/`os.path.join`. 쓴 문서는 제어문자 스캔.
- 모든 주장에 근거(파일:줄 / 디컴 / 로그). 근거 없으면 「추정」.

## 반환(≤60줄)
모드별: 엔트리 수·판정(엔진 그대로/정정/미판정) · RVA 밖 수정 목록 · 패치노트 대조 결과 · check 결과 · deps·새 버전 번호 · 빌드 산출물(경로·크기·SHA256) · 테스트 · 1호기 인게임에서 확인해야 할 것(02 검증표 기준) · 막힌 것.
