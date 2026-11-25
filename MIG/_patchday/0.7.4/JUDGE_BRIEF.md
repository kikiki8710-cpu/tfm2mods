# 0.7.3 → 0.7.4 재핀 판정 공통 브리프 (2026-11-25)

너는 TFM2(게임 exe, PE32+ x64, 심볼 없음, image base 0x140000000, RVA = abs − base) 패치 마이그의 **판정 담당**이다.
맡은 모드의 매니페스트 엔트리 **전부**에 대해 0.7.4 RVA 를 확정하고, RVA 외에 고쳐야 할 소스 상수를 찾아낸다.
모든 출력은 한국어. 코드·경로·식별자는 원문.

## 하지 말 것
- 모드 소스(.rs)·매니페스트(`MIG\manifest\`)·`MIG\offsets\`·`mig_verify.py` 를 고치지 말 것. 이 작업은 **판정만** 한다. 적용은 메인이 한다.
- 게임을 실행하지 말 것. `git commit`·`git stash` 하지 말 것.
- 역슬래시가 든 텍스트를 Bash heredoc 으로 쓰지 말 것(경로가 제어문자로 깨진다). 문서·스크립트는 Write 도구로 쓴다.
- 큰 출력은 작업 폴더에만. C 드라이브에 만들지 말 것.
- `tfm2_detail_tactics` 는 범위 밖이다(별도 세션이 같은 체크아웃에서 작업 중). 그 폴더·매니페스트·`MIG\_patchday\0.7.4\detail_tactics\`·`aiwide\` 를 건드리지 말 것.

## 재료
| 무엇 | 경로 |
|---|---|
| 구 exe (0.7.3, sha 629609B5…) | `F:\claude\tfm2\tfm2_0.7.3\TeamfightManager2.exe` |
| 신 exe (0.7.4, sha C74955E1…) | `F:\claude\tfm2\tfm2_0.7.4\TeamfightManager2.exe` |
| 함수 지문 | `F:\claude\tfm2mods\_fnidx_073.pkl` · `_fnidx_074.pkl` |
| 콜그래프 | `F:\claude\tfm2mods\_cg_073.pkl` · `_cg_074.pkl` |
| 패치날 요약 | `F:\claude\tfm2mods\MIG\_patchday\0.7.4\SUMMARY.md` |
| 재핀 후보 | `F:\claude\tfm2mods\MIG\_patchday\0.7.4\repin_map.aligned.json` (`new` = 엔진값, `new_aligned` = 정렬값, `align` = 근거) |
| 함수시작 교차검증 | `...\0.7.4\repin_fncheck.json` |
| 사람 판정 대기열 | `...\0.7.4\repin_review.md` |
| 오프셋 예보 (0.7.3 기준선 대비) | `...\0.7.4\offsets_shifts.json` · SUMMARY 5절 |
| AI 함수 대조 | `...\0.7.4\aidiff.md` |
| 번들 대조 | `...\0.7.4\_ui074\recdiff.log` · `i18n_diff.log` · 레코드 원본 `_ui074\recdiff\*.old/.new` |
| 매니페스트 | `F:\claude\tfm2mods\MIG\manifest\<MOD>.json` |
| 지난 회차 판정 원문 | `F:\claude\tfm2\.claude\worktrees\salary-transfer-fee-analysis-1bf168\mods_report\<MOD>\RE\2026-11-18_0.7.3-재핀판정*.md` (없으면 `F:\claude\tfm2\mods_report\<MOD>\RE\`) |
| 지난 회차 판정 JSON | `F:\claude\tfm2mods\MIG\_patchday\0.7.3\judge_*.json` |
| 지난 회차 RVA 외 수정 목록 | `F:\claude\tfm2\mods_report\_0.7.3_마이그.md` §2·§2a·§2b·§6 (없으면 위 워크트리 경로) |
| 지난 회차 판정 도구 | `F:\claude\tfm2mods\MIG\_patchday\0.7.3\work_*\` (`h.py` 콜슬롯 계보 투표, `adiff.py`·`idiff.py` 정규화 명령 diff, `fnpair.py` 등) — 복사해서 0.7.3/0.7.4 로 경로만 바꿔 재사용 |
| 방법 라우팅 | `F:\claude\tfm2mods\MIG\METHOD_MAP.md` §0 · `MIG\README.md` 「0.6.0 추가」 절 |

Ghidra 프로젝트에는 0.6.5 이후 exe 가 들어 있지 않다. 기본 도구는 capstone 으로 exe 를 직접 읽는 파이썬이다.
`F:\claude\tfm2mods\` 의 `fnindex.py` 와 지난 회차 `h.py` 를 먼저 볼 것.

## 이번 패치에서 이미 아는 것 (사실만 — 해석은 「추정」)
- 정식 버전업(base_version `0.7.4`). 함수 166,983 → 166,867 (−116). 코드 전체 재배치.
- AI 판단함수(Location 있는 931) EDITED 0 · SHIFTED 0 · IDENTICAL 931.
- stable SDK: 게임 동봉 `mod-sdk-stable` 은 `base_version.txt` 말고 0.7.3 과 파일이 같다(ABI 11 그대로).
- 번들(`_ui074\recdiff.log`): 레코드 2626 → 2626 · 신규 0 · 삭제 0 · 변경 170 = fanim·sprite_sheet·lanim(크기 동일) + i18n champion·item 문구 + champion_info 시트 1명 `category` Melee→Tank. **ui 레코드 변경 0.**
- 오프셋 예보(재핀 후보값 기준): comptest `ARRIVE_RVA` Δ-0x20 ×9(0x76..→0x56..) · serpen `RENDER_STEP_RVA` 0x148/0x158 「사라짐」(Δ 없음) · serpen `MOBATICK_RVA` 「사라짐」 다수(⚠후보 WEAK). 예보일 뿐이니 함수별로 확인.
- 엔진 FAIL 6: level_cap `RVA_UI_CMP`(FAIL_NO_ALIGN) · comptest `CT_REGION_HI`·`CT_CLIENT_LO`·`RUNNER_VT_RVA` · transfer_fix `RIP_SITES` 0x41b6030(.rdata) · ui_kit `RVA_DROP`.
- 0.7.3 회차에서 RVA 외로 고친 것(이번에도 다시 볼 것 — 되돌아가거나 또 움직일 수 있다): comptest `HPUSH_PROLOGUE`(12B `55 56 57 48 83 ec 60 48 8d 6c 24 60`)·`DRIVE_ORIG[3]` 0x60(프레임 0x18008)·shim disp `[rbp+0x16c60]`·`[rbp+0x18000]` · ui_kit `OFF_SENDER_IN_LOOP` 0x450·`OFF_ADDR_IN_LOOP` 0x290·`UNICAST` 0x5d · transfer_fix `GAME_VER`.
- 0.7.3 회차 엔진 오답 6: view_plus `RVA_IMG_COLOR` · serpen `LAUNCHER_RET_A/B` · comptest INLINE:147/:137 · `CT_CLIENT_LO`(정렬값이 정답이었다 — 이번에도 그런지는 새로 판정).

## 판정 규칙 (전부 실사고에서 나온 것)
1. **엔진값은 후보다.** `BYTES_UNIQUE` 도 오답이 있었다. 정렬값도 한 명령 밀린 적이 있다. AGREE·STRONG 도 표본이 아니라 전 엔트리를 근거와 함께 확인한다.
2. ★**check PASS 엔트리도 재판정한다**(0.7.2 교훈: serpen `LAUNCHER_RVA` 는 구 주소에 진입 12B 만 같은 다른 함수가 있어 PASS 가 거짓이었다). 맡은 모드 매니페스트의 PASS 엔트리 전부 = 「신 exe 같은 주소가 같은 함수인가」를 함수 경계·콜러·본문으로 확인.
3. **함수 시작** = 콜러 수 · callee 사영 · size 비 3종 중 2종 일치. 동형 클론은 콜슬롯 계보 투표로. 클론 skel 일치만으로 채택하지 말 것.
4. **함수 중간 사이트** = owner 명령열 정렬로 대응시키고, 콜사이트면 call 타깃이 독립 재핀된 피호출 함수와 일치하는지, 바이트패치면 orig 바이트가 소스 기대값과 같은지 본다.
5. **RET(리턴주소) 엔트리** = 피호출 함수의 콜사이트 전수 대응. (comptest `INLINE@…:147`·`:137`, serpen `LAUNCHER_RET_A/B` 는 회차마다 엔진 오답 — 정렬값이 정답이었던 적이 많다.)
6. **vtable 슬롯 함수** = 표를 먼저 재핀하고 슬롯에서 읽는다. .rdata 엔트리는 그 표·상수를 참조하는 코드 쪽에서 역으로 확정한다.
7. **PASS·바이트 일치 ≠ 구조 일치.** 함수가 바뀌었으면 소스가 기대하는 인자·필드·호출 규약이 그대로인지 본다.
8. **소스의 orig/SIG/프롤로그 상수**: 훅 진입부·패치 지점의 새 바이트를 소스 기대값과 대조해 달라진 것을 전부 보고한다(파일:줄).
9. **오프셋 예보의 Δ ≠ 소스 수정.** 함수별로 「소스가 그 필드를 쓰나」를 가린다. 반대로 예보에 안 잡히는 변경(imul 즉값, 구조체 stride, `const` 오프셋, 인라인 `+0x..`)은 소스의 오프셋 상수를 전수로 훑어서 신 exe 의 대응 명령으로 직접 확인한다. `offsets.py sources` 는 `const` 를 못 본다. 구조체 Δ 를 다른 모드에서 복사하지 말 것(0.7.2 교훈 — 모드마다 자기 접근 명령으로 확인).
10. **owner 함수 자체가 바뀌었으면(FAIL_OWNER·aidiff EDITED) 로직 대조가 먼저다.** 게임이 그 동작을 스스로 고쳤으면 「패치 불필요 → 제거 권고」로 판정할 수 있다.
11. 신뢰도는 HIGH / MED / LOW 로 쓰고 근거를 붙인다. 근거 없는 값은 쓰지 말 것. 못 찾았으면 `null` 과 이유를 쓴다.
12. 판정에는 적용 범위를 쓴다(「X 불가」가 아니라 「A 방식으로 X 불가」).

## 산출물 3가지
1. **판정 JSON** `F:\claude\tfm2mods\MIG\_patchday\0.7.4\judge_<갈래>.json`
   형식(지난 회차 `MIG\_patchday\0.7.3\judge_*.json` 과 동일, UTF-8 BOM 없이):
   `{"<MOD>": {"<구 RVA hex>": ["<신 RVA hex 또는 null>", "HIGH · 근거 한 줄"], ...}}`
   키 = `repin_map.aligned.json` 의 해당 모드 키 **전부**(엔진값 채택분 포함) + **재판정 결과 값이 바뀌는 check PASS 엔트리**(PASS 그대로면 안 넣어도 된다 — 대신 반환 메시지에 「PASS N건 전부 같은 함수 확인」을 적는다). 빠진 키가 없게 스크립트로 검사할 것.
2. **RE 원문** `F:\claude\tfm2\.claude\worktrees\salary-transfer-fee-analysis-1bf168\mods_report\<MOD>\RE\2026-11-25_0.7.4-재핀판정<-주제>.md`
   (⚠ `F:\claude\tfm2\mods_report\` 가 아니라 이 워크트리 경로에 쓴다.) Write 도구로 쓴다.
   첫 줄 `지시:` → 다음 줄 `요약:`(3~5줄) → 원문 전체. 형식은 지난 회차 파일을 볼 것.
3. **최종 반환 메시지** (메인에게): 아래만.
   - 판정 분포(HIGH/MED/LOW, 엔진값 그대로 / 엔진 오답 / FAIL→확정) · check PASS 재판정 결과
   - 엔진 오답 표(이름·엔진값·정답·왜 위험한가)
   - **RVA 외 소스 수정 필요 목록**: `파일:줄` · 상수명 · 구값 → 신값 · 근거. 이게 가장 중요하다.
   - orig/SIG/프롤로그 변화
   - 게임 로직 자체가 바뀐 곳(그래서 모드 기능을 고치거나 빼야 할 수 있는 곳) · Tank 분류 영향
   - 남은 불확실·런타임 확인이 필요한 것
   - 쓴 파일 경로

작업 폴더 = `F:\claude\tfm2mods\MIG\_patchday\0.7.4\work_<갈래>\`.
