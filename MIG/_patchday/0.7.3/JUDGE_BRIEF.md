# 0.7.2 → 0.7.3 재핀 판정 공통 브리프 (2026-11-18)

너는 TFM2(게임 exe, PE32+ x64, 심볼 없음, image base 0x140000000, RVA = abs − base) 패치 마이그의 **판정 담당**이다.
맡은 모드의 매니페스트 엔트리 **전부**에 대해 0.7.3 RVA 를 확정하고, RVA 외에 고쳐야 할 소스 상수를 찾아낸다.
모든 출력은 한국어. 코드·경로·식별자는 원문.

## 하지 말 것
- 모드 소스(.rs)·매니페스트(`MIG\manifest\`)·`MIG\offsets\`·`mig_verify.py` 를 고치지 말 것. 이 작업은 **판정만** 한다. 적용은 메인이 한다.
- 게임을 실행하지 말 것. `git commit`·`git stash` 하지 말 것.
- 역슬래시가 든 텍스트를 Bash heredoc 으로 쓰지 말 것(경로가 제어문자로 깨진다). 문서·스크립트는 Write 도구로 쓴다.
- 큰 출력은 작업 폴더에만. C 드라이브에 만들지 말 것.
- `tfm2_detail_tactics` 는 범위 밖이다(별도 세션이 같은 체크아웃에서 작업 중). 그 폴더·매니페스트·`MIG\_patchday\0.7.3\detail_tactics\`·`aiwide\` 를 건드리지 말 것.

## 재료
| 무엇 | 경로 |
|---|---|
| 구 exe (0.7.2, sha 4B324F31…) | `F:\claude\tfm2\tfm2_0.7.2\TeamfightManager2.exe` |
| 신 exe (0.7.3, sha 629609B5…) | `F:\claude\tfm2\tfm2_0.7.3\TeamfightManager2.exe` |
| 함수 지문 | `F:\claude\tfm2mods\_fnidx_072.pkl` · `_fnidx_073.pkl` |
| 콜그래프 | `F:\claude\tfm2mods\_cg_072.pkl` · `_cg_073.pkl` |
| 패치날 요약 | `F:\claude\tfm2mods\MIG\_patchday\0.7.3\SUMMARY.md` |
| 재핀 후보 | `F:\claude\tfm2mods\MIG\_patchday\0.7.3\repin_map.aligned.json` (`new` = 엔진값, `new_aligned` = 정렬값, `align` = 근거) |
| 함수시작 교차검증 | `...\0.7.3\repin_fncheck.json` |
| 사람 판정 대기열 | `...\0.7.3\repin_review.md` |
| 오프셋 예보 (0.7.2 기준선 대비) | `...\0.7.3\offsets_shifts.json` · SUMMARY 5절 |
| AI 함수 대조 | `...\0.7.3\aidiff.md` |
| 번들 대조 | `...\0.7.3\_ui073\recdiff.log` · `i18n_diff.log` · 레코드 원본 `_ui073\recdiff\*.old/.new` |
| 매니페스트 | `F:\claude\tfm2mods\MIG\manifest\<MOD>.json` |
| 지난 회차 판정 원문 | `F:\claude\tfm2\.claude\worktrees\counterparty-swap-mechanics-341dd8\mods_report\<MOD>\RE\2026-11-11_0.7.2-재핀판정*.md` (없으면 `F:\claude\tfm2\mods_report\<MOD>\RE\`) |
| 지난 회차 판정 JSON | `F:\claude\tfm2mods\MIG\_patchday\0.7.2\judge_*.json` |
| 지난 회차 RVA 외 수정 목록 | `F:\claude\tfm2\mods_report\_0.7.2_마이그.md` §2·§2a·§2b·§6 (없으면 위 워크트리 경로) |
| 지난 회차 판정 도구 | `F:\claude\tfm2mods\MIG\_patchday\0.7.2\work_*\` (`h.py` 콜슬롯 계보 투표, `adiff.py`·`idiff.py` 정규화 명령 diff, `fnpair.py` 등) — 복사해서 0.7.2/0.7.3 로 경로만 바꿔 재사용 |
| 방법 라우팅 | `F:\claude\tfm2mods\MIG\METHOD_MAP.md` §0 · `MIG\README.md` 「0.6.0 추가」 절 |

Ghidra 프로젝트에는 0.6.5 이후 exe 가 들어 있지 않다. 기본 도구는 capstone 으로 exe 를 직접 읽는 파이썬이다.
`F:\claude\tfm2mods\` 의 `fnindex.py` 와 지난 회차 `h.py` 를 먼저 볼 것.

## 이번 패치에서 이미 아는 것
- 정식 버전업(base_version `0.7.3`). 함수 167,313 → 166,983 (−330). 코드 전체 재배치.
- AI 판단함수 EDITED **1**(`game-ai\src\action_score.rs` `0x11525a0`→`0x11d8730`) · SHIFTED 35 · IDENTICAL 895 · 새로 생김·사라짐 0 ⟹ 경기 AI 쪽은 거의 안 바뀜.
- ★stable SDK ABI **10 → 11**: `ChampionCategoryV1::Tank`(enum code 5) 추가뿐. 구 SDK(ABI 9/10)로 빌드한 모드는 `from_code(5)` = `None`(크래시 없음 · 기능 저하). 게임 데이터: `strongman` 의 `category` `Melee` → `Tank`.
  ⟹ **게임 코드 쪽 enum ChampionCategory 에 값이 하나 늘었다.** category 로 분기하는 게임 함수(match/jump table·배열 인덱스·`cmp reg, 4` 류 범위검사)가 늘어났을 수 있다 — 모드가 그런 함수나 category 로 인덱싱하는 표(배열 길이 5 → 6)를 직접 읽거나 패치하면 반드시 확인.
- 번들: 레코드 2625 → 2626 · 신규 1 `ui/layout/champion_info_component/champion_slot_c` · 변경 246(ui 70 · fanim 118 · sprite_sheet 48 · i18n 3 · svg 2 · lanim 3 · data_champion 1 · champion_info_sheet 1)
  - **밴픽 챔피언 검색창 신설**(i18n `banpick.champion_search_placeholder` · `banpick/layout_c`·`blue_pick_slot_c`·`red_pick_slot_c`·`champion_slot_c` 변경) → 밴픽 씬 구조체·UI 노드 표가 바뀌었을 수 있다.
  - 튜토리얼 선택 팝업 개편(`tutorial_skip_warning` → `tutorial_choice` · tutorial i18n +127KB) · `new_game` 커스텀 챔피언 팝업 변경 · 데이터베이스 편집 화면 다수 · 인게임·pause·strategy·main 레이아웃 변경.
- 오프셋 예보(재핀 후보값 기준): view_plus `RVA_IMG_COLOR` Δ+0x68 ×7(⚠후보 WEAK) · comptest `CT_REGION_LO` Δ-0x38 ×3 · 재핀 실패라 지문 못 본 것 = comptest `HPUSH_RVA` · serpen `SERPEN_RVA`·`MOBATICK_RVA` · ui_kit `RVA_UPDATE`. 예보일 뿐이니 함수별로 확인.
- 0.7.2 회차에서 RVA 외로 고친 것(이번에도 다시 볼 것): transfer_fix c 레지스터 xmm7→xmm6 · comptest World +0x5670·`HPUSH_PROLOGUE` 13B · serpen +0x5670(SEED/TICK)·+0x5688(MobaMode 대역)·DMGA 프롤로그 · ui_kit 서버루프 재배치·UNICAST.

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
1. **판정 JSON** `F:\claude\tfm2mods\MIG\_patchday\0.7.3\judge_<갈래>.json`
   형식(지난 회차 `MIG\_patchday\0.7.2\judge_*.json` 과 동일, UTF-8 BOM 없이):
   `{"<MOD>": {"<구 RVA hex>": ["<신 RVA hex 또는 null>", "HIGH · 근거 한 줄"], ...}}`
   키 = `repin_map.aligned.json` 의 해당 모드 키 **전부**(엔진값 채택분 포함) + **재판정 결과 값이 바뀌는 check PASS 엔트리**(PASS 그대로면 안 넣어도 된다 — 대신 반환 메시지에 「PASS N건 전부 같은 함수 확인」을 적는다). 빠진 키가 없게 스크립트로 검사할 것.
2. **RE 원문** `F:\claude\tfm2\.claude\worktrees\prepare-tomorrow-update-e34a5c\mods_report\<MOD>\RE\2026-11-18_0.7.3-재핀판정<-주제>.md`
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

작업 폴더 = `F:\claude\tfm2mods\MIG\_patchday\0.7.3\work_<갈래>\`.
