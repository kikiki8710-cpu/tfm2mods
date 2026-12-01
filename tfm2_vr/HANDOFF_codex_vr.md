# 인계: TFM2 VR 리플레이 뷰어 1차 시제품 (Claude → Codex · 2026-11-24)

> 모든 출력·보고·문서는 **한국어**(코드·경로·명령은 원문). 이 문서만 읽고 시작할 수 있게 썼다.
> 게임 버전 = **0.7.3**. 버전 사실 정본 = `C:\Users\jungs\.claude\projects\F--claude-tfm2\memory\CURRENT.md`.

## 세션 유지 규칙 — 턴을 끝내지 말 것 (유저 지시 2026-11-02)
턴을 마치면 대화가 비워지고 Codex 앱이 권한을 가져가 버린다. 그래서:
1. **어떤 경우에도 턴을 끝내지 않는다** — 과제 완료·단계 보고·막혀서 질문할 때도 마찬가지.
   보고·질문은 진행 중 메시지로 쓰고, `F:\claude\tfm2mods\tfm2_vr\_tmp\codex\codex_inbox\outbox.md` 에
   `- YYYY-MM-DD HH:MM 내용` 한 줄을 덧붙인 뒤 계속한다.
0. **승인 요청 창을 띄우지 않는다**(유저가 원격이라 못 누른다). 이 세션은 승인 정책 `never` 다.
   샌드박스에 막힌 명령은 우회하지 말고, 샌드박스 안에서 되는 다른 방법(PowerShell·node)이 있으면 그걸 쓰고,
   없으면 outbox 에 「막힘: 명령 · 오류 원문 · 필요한 권한」을 적고 할 수 있는 다음 일로 넘어간다. Python 은 샌드박스에서 막힌다(2026-11-24 확인).
2. 할 일이 없으면 우편함을 기다린다: `powershell -NoProfile -ExecutionPolicy Bypass -File F:\claude\tfm2mods\tfm2_vr\_tmp\codex\codex_wait.ps1 -Minutes 10`
   - 종료코드 3(`NO_MESSAGE`) = 새 지시 없음 → 같은 명령 반복. 종료코드 0 = 출력된 지시를 수행하고 다시 대기.
   - 명령 시간 제한에 걸리면 `-Minutes` 를 줄인다.
3. 긴 작업 중에도 단계마다 `-Minutes 0` 으로 우편함을 확인한다.

## 1. 유저가 원하는 것 (원문 요지)
- 데스크톱 화면을 VR 에 띄우는 방식이 **아니다**. 맵은 평면으로 눕고, 캐릭터·오브젝트 도트가 그 위에 **수직으로 서서** 돌아다닌다.
- 도트를 3D 모델로 다시 만들지 않는다. **2D-HD 풍 유사 3D** 느낌.
- UI 는 **HUD 처럼 시선을 따라오는** 느낌.

## 2. 이번 범위 = 1차 시제품
저장된 경기 하나를 **게임을 켜지 않고** 재생해 VR(WebXR)과 일반 화면 양쪽에서 보여 준다.
**설치된 게임의 파일과 코드를 읽어 보여 주는 뷰어**다. 게임 규칙·AI 를 다시 구현하지 않는다(전투 계산은 게임 exe 그대로).

결정된 것:
- 뷰어 = 브라우저 **WebXR + three.js**. 헤드셋 없이 검증하도록 **일반 화면 모드(궤도 카메라)** 를 반드시 같이 둔다.
  (설치된 Unity 는 2019.4.31f1 뿐. OpenXR 런타임은 Oculus 로 등록돼 있다.)
- 시점 = 눈앞 테이블에 경기장이 놓인 **디오라마**. 도트에 뒷모습이 없으니 남쪽 반원에서 보는 것을 기본으로 한다.
- 데이터 형식은 뷰어와 분리해 문서로 남긴다(나중에 실시간 연결·다른 엔진으로 바꿀 수 있게).

## 3. 작업 위치와 금지
- **쓰기는 `F:\claude\tfm2mods\tfm2_vr\` 안에서만.** 큰 임시 출력도 `tfm2_vr\_tmp\`. C 드라이브에 큰 파일을 만들지 않는다.
- `tfm2_battle_lab\` 은 **git 이 추적하지 않는다** = 망가지면 되돌릴 수 없다. **읽기만** 하고 `host\src` 는 복사해서 고친다.
- 금지: 게임 실행·종료, 게임 설치 폴더 쓰기·모드 배포, 서브 PC·태블릿·LDPlayer 접근, git 커밋·푸시·브랜치 변경,
  프로그램 설치, 지식베이스(`memory\`·`팀파매2모드 분석\`) 수정, 다른 모드 폴더 수정. 필요하면 멈춰서 outbox 에 묻는다.
- 추출한 게임 그림·소리는 `tfm2_vr\_cache\` 에만 두고 **외부로 올리거나 배포물에 넣지 않는다**(실행할 때 로컬 설치본에서 뽑는다).
- 내려받기는 npm 의 `three`(정확한 버전 고정)와 화면 검증에 꼭 필요한 npm 패키지만. npm 캐시 = `tfm2_vr\_tmp\npm-cache`.
  시스템에 설치된 Chrome 을 쓰고 브라우저를 새로 받지 않는다. 로컬 서버는 127.0.0.1 로만 연다.
- 폴더 삭제 주의: F 의 프로젝트에는 E 를 가리키는 정션이 있다. 재귀 삭제는 `tfm2_vr` 안의 자기가 만든 것만.
- 역슬래시가 든 문서는 heredoc 으로 쓰지 말 것(제어문자로 깨진 사고가 반복됨).

## 4. 재료 (전부 읽기)
| 무엇 | 위치 |
|---|---|
| 독립 실행 전투 재생기 소스 | `F:\claude\tfm2mods\tfm2_battle_lab\host\src\` (`main.rs`·`sim.rs`) · 인자 = 세이브 경로, (선택) exe 경로 |
| 재생기 문서(정본) | `F:\claude\tfm2\.claude\worktrees\0-7-1-migration-a61329\mods_report\tfm2_battle_lab\` 01·02·03·RE |
| 재생기 심볼 원장 | `F:\claude\tfm2mods\tfm2_battle_lab\re\syms_0.7.3.json` |
| 바닐라 세이브 | `F:\claude\tfm2mods\tfm2_battle_lab\_tmp\subpc_saves\` (복사본. 원본은 건드리지 말 것) |
| IDA 덤프 0.7.3 | `F:\claude\tfm2\_tmp\ida_decomp_073\` (★임시 폴더라 사라질 수 있음) · DB = `F:\claude\tfm2\tfm2_0.7.3\TeamfightManager2.exe.i64` |
| 공식 stable SDK | `C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2\mod-sdk-stable\` |
| 맵 레이어·번들 포맷 | `memory\tfm2-map-background-textures.md` · 추출 예 `F:\claude\tfm2mods\feedback_tools\make_mapbg.py` · `F:\claude\tfm2\bundle_extract_all.py` |
| 렌더 파이프라인(구버전 0.4.14 주소) | `memory\tfm2-render-pipeline.md` |
| 판정 레지스트리 | `memory\DONE.md` — 착수 전 grep, DONE·재시도금지·폐기 판정은 다시 조사하지 않는다 |

Claude 가 오늘 확인한 것(0.7.3, 덤프 목록 수준·함수 본문은 미분석):
- 렌더러 = Skia Ganesh **OpenGL**(`gpu_ganesh_gl` · glutin 0.32.1). 2D 전용이라 3D 장면이 없다.
- 전투 화면 코드 = `game-view\src\view\`(`game.rs` 약 1MB + `entity\` 12 · `effect\` 6 · `projectile\` 15 파일 + `view.rs`·`buff.rs`·`effect.rs`).
- stable `EntityViewVtableV1` = id·team·level·kind·hp·stat·pos·shield·buff·cc. **애니메이션 프레임은 목록에 없었다.**
- 재생기는 바닐라 세이브 리플레이 124/124 재현(모드 켠 경기 기록은 대상 아님).

## 5. 순서
0. IDA 덤프에서 `game-view\src\view*`, `engine-backend-skia`, `engine-core`, `engine-ui` 를 `tfm2_vr\ref\ida_073\` 로 복사.
1. 재생기를 `tfm2_vr\host\` 로 복사·확장해 한 경기의 틱별 상태(종류·팀·좌표·체력 등)를 파일로 뽑는다.
   **완료 기준** = 결과(승패·킬·틱 수)가 확장 전 재생기 출력과 같다. 형식은 `docs\data_format.md`.
2. 번들에서 맵 레이어(바닥·벽·부쉬·그림자)와 챔피언·구조물·정글·미니언 도트를 뽑는다(키·애니메이션 태그 표 포함).
3. 뷰어: 바닥 평면 + 벽·부쉬 세우기 + 수직 빌보드(세로축만 회전, 약간 뒤로 기울임) + 발밑 그림자 + 도트 필터(nearest) +
   틱 사이 보간 + 재생·정지·탐색 + 늦게 따라오는 HUD(점수·시간·양 팀 체력) + WebXR 진입 버튼.
4. 애니메이션: 우선 상태에서 추정(이동·대기·공격·사망). **추정으로 고른 동작임을 문서에 표시.**
5. 조사만: `game-view` 의 그리기 명령 생성 코드를 재생기에서 화면 없이 돌려 원본 애니메이션·이펙트를 얻을 수 있는가.
   필요한 입력·초기화·막히는 지점을 `docs\view_headless_조사.md` 로. 구현은 유저 확인 뒤.

## 6. 보고 규칙
- "됐다"는 **이 세션의 실행 출력·스크린샷**이 있을 때만. 못 한 것은 "미검증". 헤드셋 확인은 유저 몫이라 "미검증"으로 둔다.
- 0~5 단계가 하나 끝날 때마다 outbox 한 줄 + 스크린샷 경로(`tfm2_vr\_tmp\shots\`).
- 같은 접근이 두 번 실패하면 멈추고 outbox 에 증상·시도·추정 원인을 적은 뒤 다음 단계로 넘어갈 수 있으면 넘어간다.
- 문서 = `tfm2_vr\docs\01_구조.md`·`02_구현정보.md`·`03_시행착오.md`(실패는 반드시 기록). 주소·오프셋에는 0.7.3 태그와 근거.
- 1차 시제품이 끝나면 실행 방법 한 줄(예: 서버 명령과 주소)을 `tfm2_vr\README.md` 와 outbox 에 적고 우편함을 기다린다.
