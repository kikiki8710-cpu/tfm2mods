# 상세전술 0.7.4 서브세션 지시서 (메인 세션 작성 · 2026-11-25)

> 유저 지시(11-25 · 원문): 「0.7.4 업데이트 나왔어. 마이그해줘. 상세전술모드는 서브세션에서하고 얘는 분석해둔 ai판단함수 참고하면서 해」
> = 0.7.3 회차와 같은 분담(지시서 `MIG\_patchday\0.7.3\BRIEF_detail_tactics.md`). 메인 세션은 나머지 모드(재핀 6 · ui_kit 소비 3 · transfer_fix · ui_kit)를 맡는다. 언어는 전부 한국어.
> ★이번에 다른 점: **분석해 둔 AI 판단함수 명세(명세_073)를 창 판정의 근거로 쓴다**(아래 「할 일 1」).

## 이미 된 것 (다시 하지 말 것)
- 0.7.4 설치(정식 버전업, base_version `0.7.4`) · exe 94,511,104B · sha `C74955E11F4845F93DCB73F90C5CDD442615AC72F40ED642A1FDEB5F41DEF01E` · 설치 2026-11-25 13:16 (스팀 빌드 26911607)
- exe 백업 `F:\claude\tfm2\tfm2_0.7.4\`(exe + bundle.game_data) · 직전 = `F:\claude\tfm2\tfm2_0.7.3\`
- 런북 ⑧(0.7.3 몫): `run_patchday.py` BASE = 0.7.3 · 상세전술 기준선 `tfm2_detail_tactics\tools\patchday\baseline_0.7.3.json`(전술 104 · 창 227 · owner 85 · return_off 불일치 0) — 메인이 만들었고 아직 커밋 전(메인이 커밋한다)
- `run_patchday.py --skip addrbook` 완료(1404s · 오류 0) → `F:\claude\tfm2mods\MIG\_patchday\0.7.4\` (`SUMMARY.md` · `aidiff.md` · `detail_tactics\track.md` · `review_queue.json` · `draft_targets\`) · pkl `_fnidx_074.pkl` · `_cg_074.pkl`
- 상세전술 추적: 전술 104 → **AUTO 100 · REVIEW 4** · 창 227(SAME 215) · 기본값 변경 0 · SITE/OWNER_MISSING 0
  - LOGIC_CHANGED 2 = #27 `base_defense_min_enemies`(창 3) · #81 `lane_superiority_profile`(창 1 + REG_RENAME)
  - REG_RENAME 2 = #38 `objective_power_allowance`(호출자 프레임) · #83 `mia_notice_caution_profile`(owner 프레임 0x3b8→0x3c8)
- aidiff: AI 판단함수 EDITED 0 · SHIFTED 0 · IDENTICAL 931 · 새로 생김·사라짐 0.
  ⚠aidiff 는 Location 이 있는 931함수의 **소스 줄·꼴**만 본다. 위 4전술의 함수 본문이 바뀌었으니 「IDENTICAL = 안 바뀜」으로 읽지 말 것(aiclass·소스 줄 동일 · 코드 생성만 다를 가능성 = 추정).
- stable SDK: `base_version.txt` 만 다름 → **ABI 11 그대로**.
- 번들: 레코드 2,626 그대로 · 신규·삭제 0 · 변경 170(대부분 fanim·sprite_sheet 크기 동일) · i18n champion/item 문구 · `champion_info` 시트 1명 분류 Melee→Tank · **ui 레이아웃 변경 0**(`_ui074\recdiff.log`).

## 할 일
1. **창 판정 — 명세_073 을 근거로**. 자료 위치(다른 세션의 워크트리 · **읽기만**):
   `F:\claude\tfm2\.claude\worktrees\teamfarmacy2-decompile-c7ab05\mods_report\tfm2_judge_verify\명세_073\`
   (README 먼저 · `함수목록.csv` 에서 RVA → 구역 md 의 절 · `이름표.md`·`공식이름.md` · `종합_전투판단.md`·`종합_점수식.md` · `실행대조\` = 원본 기계어를 게임 밖에서 직접 호출하는 도구 `orc073.py`·`seh20.py`)
   - ⚠명세의 RVA 는 전부 **0.7.3** 값이다. 0.7.4 로는 `_fnidx_073/074.pkl`·`_cg_073/074.pkl` 로 짝지어 옮긴다.
   - ⓐ 명세_073 의 2,015함수 **전부**를 0.7.3↔0.7.4 로 짝지어 정규화 명령 대조 → 「같음 / 레지스터·프레임만 / 내용 바뀜 / 짝 없음」 표를 만든다(스크립트 · 결과 `MIG\_patchday\0.7.4\aiwide\`). 이것이 aidiff EDITED 0 을 확인하는 독립 검사이자 「AI 판단함수 조사」의 본체다. 내용 바뀜이 있으면 명세의 그 절을 펴서 **무엇이(어느 식·임계·분기) 바뀌었는지** 적는다.
   - ⓑ REVIEW 4전술의 owner 함수와 **AUTO 100전술의 owner 85함수**가 ⓐ 표에서 어느 칸인지 표시한다. 「레지스터·프레임만」이 아닌 owner 가 있으면 AUTO 여도 창을 직접 본다.
   - ⓒ REVIEW 4전술은 명세의 해당 함수 절(식·임계·인자 자리·반환 뜻)로 「창이 막는/바꾸는 판단이 무엇인가」를 먼저 적고, 0.7.4 코드가 같은 판단을 같은 자리에서 하는지 기계어로 확인한다. 명세가 틀렸거나 빈 곳을 만나면 그것도 적는다(명세 파일은 고치지 말 것 — 남의 세션 몫, 결과 보고에 목록으로).
   - 필요하면 `실행대조\` 도구를 자기 폴더로 **복사**해 0.7.4 exe 로 돌려 owner 함수의 구/신 출력이 같은지 확인(판정이 애매한 함수만).
2. **상세전술 마이그** — 런북 `F:\claude\tfm2mods\MIG\patchday\README.md` ③ 그대로:
   판정 → draft_targets 승격(`*_0.7.4.json` · 0.7.3 회차 `MIG\_patchday\0.7.3\detail_tactics\promote_073.py`·`decisions_073.py`·`regen_manifest_073.py` 이식) → `gen_sites.py --exe F:\claude\tfm2\tfm2_0.7.4\TeamfightManager2.exe --ver 0.7.4`
   → `verify_default_equiv.py`(+`--samples 12 --mutate`) → callerframe/callercase 스캔 → `build_local.ps1 -RunTests` → 매니페스트 재생성 + `mig_verify.py check tfm2_detail_tactics --exe <신exe>` 전 PASS · `coverage` 클린.
   - 함정 = `REPORT\tfm2_detail_tactics\25_0.7.3_마이그.md` §2·§3(추적기가 틀린 7건: 사본 겹침·team_chk·Caller 사례 프레임·콜백 입력 레지스터) · `03_시행착오.md`. **AUTO 는 콜백 Compute 입력과 호출자 프레임을 보지 않는다.**
   - `gen_sites` 가 `src\presentation.rs` 손 주석을 지우는 현상(0.7.2·0.7.3) → git 원본으로 되돌릴 것.
   - 버전 번호 = 배포본 v0.2.8. 이번 판 번호(0.2.8 그대로 / 0.2.9)는 **유저에게 확인**(기능 변화가 없으면 기본 제안 = 0.2.9).
3. **전술 삭제·의미 변경·신규 추가는 유저에게 표로 제안하고 승인받은 뒤** 적용. 단순 이식(REG_RENAME 등)은 바로 진행.
4. `REPORT\_0.7.4_AI변경점_종합.md`(짧게 · ⓐ 표 요약) + 원문 `REPORT\_0.7.4_RE\`.

## 경계 (메인 세션과 충돌 방지)
- `F:\claude\tfm2mods` 는 메인과 **같은 체크아웃**이다. 쓰는 곳 = `tfm2_detail_tactics\` · `MIG\manifest\tfm2_detail_tactics.json` · `MIG\offsets\tfm2_detail_tactics.json` · `MIG\_patchday\0.7.4\detail_tactics\` · `MIG\_patchday\0.7.4\aiwide\`.
  **`MIG\mig_verify.py` · `MIG\patchday\run_patchday.py` · 다른 모드의 `MIG\offsets\*.json` · `MIG\repin_map_074*` · `bump_deps.py` · 다른 모드 소스/매니페스트는 건드리지 않는다**(메인 몫).
- deps 갱신(`>=0.7.4, <0.7.5`)은 상세전술 `mod.mod_info` 만 직접(BOM 없음 · 첫 바이트 7b).
- 커밋은 명시 경로만(`git add -A` 금지 · stash 금지 · 푸시 금지). `MIG\_spec\*`·`MIG\specgate.py` 등 미커밋 변경은 남의 것. `tfm2_tactics_verify` 는 보류라 손대지 않는다.
- REPORT 는 자기 워크트리에 쓰고 자기 브랜치에 커밋(그 브랜치는 `claude/practical-gauss-253618` 에서 갈라져 25 문서가 들어 있다). MEM·ANA 반영은 record-keeper 경유, CURRENT.md 는 상세전술 줄만.
- RE 결과는 받는 즉시 `REPORT\tfm2_detail_tactics\RE\2026-11-25_0.7.4-*.md`(지시 → 요약 → 원문). 역슬래시가 든 텍스트는 Bash heredoc 으로 쓰지 말 것.
- 게임 실행·인게임 검증은 유저가 요청할 때만. 게임 폴더 dll 배포·1호기 설치·릴리스 zip 은 유저 지시 뒤(메인이 배포를 일괄로 물을 수 있다 — 배포 준비가 되면 보고).

## 끝
gen_sites 생성 + 등가검사 불일치 0 + 유닛테스트 통과 + `mig_verify check` 상세전술 전 PASS + 명세 2,015함수 대조표 + `_0.7.4_AI변경점_종합.md` + REPORT(`26_0.7.4_마이그.md` · 02 검증표 · 03) 갱신·커밋.
마지막 보고에 = 창 판정 4전술 결과 · 명세 대조표 수치 · 로컬 빌드 dll 크기·sha256 · 커밋 해시 · 유저 결정이 필요한 것(버전 번호·배포).
