# 0.8.0b 상세전술 QA 시험 계획 — v0.3.0 인게임 + 새 전술 후보 18개 다시보기 A/B (2026-12-03)

유저 지시(12-03): 「새 전술 후보는 테스트할 준비 해봐」 → 「그럼 그렇게」 · 「다른 세션이랑 얘기해서 순서 정해 알아서 해」.
1호기 순서(세션 간 합의 12-03): Summoner's Rift 이식 시험(sr080b) → **이 시험**(mig080b) → pos_lock 밴 게이트.

## 빌드
- QA 프로젝트 `F:\claude\tfm2mods\_qa_dt080_newtac\` (배포판 `tfm2_detail_tactics` v0.3.0 은 그대로) · 생성 = `..\qa_build_080.py` → `tools\gen_sites.py --exe 0.8.0b --ver 0.8.0` → `cargo rustc --release --features replay_ab`.
- 창 278 = 배포판 236 + 새 전술 후보 18전술 42창(F001~F018 · 화면 표시 안 함) · CAP 320.
- 기본값 등가 **277/277**(제외 1 = 기존 로밍 체력 추가 창) · 유닛테스트 = 개수·영어 이름 고정 테스트 3개만 실패(새 전술 수·영어 이름 없음 — 기능 무관 · `--skip` 하지 않은 실패 = `lang::every_tactic…english` · `presentation::tabs_cover…` · `replay_ab::strict_profiles…(줄 수 89 고정)`).
- 패키지 = `qa_newtac\pkg\`(dll 812,032B · SHA256 `9837882D41C4A6B2…` · mod_info version `0.3.0-qa1` · cfg = 배포판 기본 cfg).

## 1호기 준비
1. 게임 프로세스 없음 확인(다른 세션 게임이면 기다림 · 강제 종료 금지).
2. `pkg\*` 와 `pc1_qa_install.ps1` 을 1호기 `C:\tfm2_stage\mig080b\qa_dt080\`(pkg\ 아래) 로 scp → `powershell -File C:\tfm2_stage\mig080b\qa_dt080\pc1_qa_install.ps1 -Mode install` (mods.json 백업 · 기존 상세전술 폴더는 `.pre_qa080` 로 이름만 바꿈 · 켜기·코드 모드 동의 목록 추가).
3. `C:\tfm2_stage\mig080b\run080b.bat` 으로 기동(APPDATA 분리 · Steam 없이). 첫 로딩은 검은 화면이 길다 — 입력 없이 기다린다. 모드 화면에서 코드 모드 동의가 다시 뜨면 동의 → 재시작.
4. 로그 확인: 상세전술 로그(`mods\tfm2_detail_tactics\` 아래 또는 `_log_root.txt` 경로) 에서 **설치 278 · 실패 0 · 패닉 0** · `[stable mod]` 로드 줄.

## A. v0.3.0 인게임 확인 (같은 기동에서 · 배포판 236창이 QA 빌드에 그대로 들어 있다)
- 세이브 = 이쪽 세이브(4/17 계열)만. **「Tester 2026.05.04」(다른 세션)·「이어하기」 금지** — 이름으로 골라 연다.
- 팀전술 → 상세전술 창이 뜨는지 · 8탭 · 값 바꾸기(예: #27 기지 방어 출동 기준 낮게) → 확인 → 경기 1판(또는 스킵 시뮬) → 로그의 HITS/MINE/APPLIED · BAD_SUBJECT.
- 특히 주체를 고친 창: #15 minion_damage_ratio · #21 liner_roam_lane_healthy_hp · #24/#25 push_sustain · #38 objective_power_allowance · #66 front_ally_risk_scale · #83 mia_notice · #101 weak_team_finish_caution · 전술 69 사본 8창 → 내 팀 호출(MINE)>0 이면 BAD_SUBJECT=0 이어야 한다.

## B. 새 전술 후보 다시보기 A/B
- 시험표 = `cases.json`(36회 = 기본 A1~A3 + 후보 33 · 한 회차 = 전술 하나만 HIGH 또는 LOW(토글=끔)).
- 같은 다시보기(같은 경기 · 같은 seed)를 매 회차 처음부터 끝(`is_end=true`)까지 본다. 회차 전 `python -X utf8 control_pc1.py <label>` 로 제어 파일을 쓴다(메인 PC 에서 scp). 다시보기 시작 때 모드가 읽고 `receipt.json`·결과를 `replay_ab\<label>\` 에 남긴다.
- 기록 수집 = 1호기 로그 폴더의 `replay_ab\` 전체를 메인 PC `qa_newtac\results\` 로 가져온다.
- 판정(이전 33정책 시험과 같은 원칙): 기본 A1~A3 가 서로 같아야 그 다시보기가 결정적이다 → 후보 회차 종료 기록이 기본과 다르면 「변화」 · 같으면 「동일(효과 없음 아님 — 그 경기에서 그 판단이 안 갈렸을 수 있음)」. 변화가 난 회차는 같은 설정으로 1회 재반복해 재현을 확인. 프로세스 구간 카운터의 applied(후보 창) 가 0 이면 「적용 미관측」.
- 기대: 매복·리젠 빈틈 갱·귀환 계열은 그 상황이 나온 경기에서만 변화 — 다시보기 1개로 다 안 나오면 다른 다시보기로 미관측 전술만 다시.

## 끝
- 게임 정상 종료(Alt+F4 또는 메뉴) → `pc1_qa_install.ps1 -Mode restore` → mods.json 해시 원복 확인.
- 결과 = `qa_newtac\RESULT.md`(회차표 · 변화/동일/미관측 · v0.3.0 인게임 판정) → REPORT `tfm2_detail_tactics\28` §4 검증표 갱신.
