# 0.8.0b 상세전술 QA 결과 — v0.3.0 인게임 + 새 전술 후보 18개 다시보기 A/B (1호기 · 2026-12-03 05:38~09:01)

계획 = `PLAN.md` · 빌드 = QA `0.3.0-qa1`(dll 812,032B · SHA256 `9837882D41C4A6B24815671CDBB6735ACD2D512ED71D57DF1285052512DD906D` — 1호기 설치본 해시 일치) · 1호기 `C:\tfm2_stage\mig080b\` · 결과 원본 = `results\`.

## 0. 요약
- **v0.3.0 인게임**: 설치 **278곳 · 실패 0 · 패닉 0** · 상세전술 창 8탭 정상 · 값 바꾸기→확인→세이브 기록 OK · 경기 뒤 PLAN 이 꼽은 「주체 고친 창」 전부 **MINE>0 · BAD_SUBJECT 0** · 바꾼 전술 applied>0. 게임 정상 종료 `exit 0` · crash/panic 파일 0.
- **다시보기 A/B**: 다시보기 2개(SET1 7:26 · SET2 13:59) 모두 **결정적**(기본 반복 SET1 4회·SET2 3회 종료 기록 완전 일치).
  - **변화 2전술**(재반복 재현 확인): **F018 `recall_channel_guard` 끔**(SET1·SET2 둘 다 변화) · **F010 `lane_pressure_wait_radius` HIGH**(SET2 · LOW 는 동일).
  - **적용됐는데 동일 6전술**: F004 · F005 · F006 · F007 · F013 · F017(+F012·F011 은 적용 1~2회뿐).
  - **적용 미관측 8전술**: F001·F002·F003(매복 3종 — 프로세스 전체 호출 0) · F008 · F009 · F014 · F015 · F016(F016 프로세스 전체 호출 0).
- 도구 수정 2건(아래 §4) · QA 빌드 자체 문제는 없음. 주의 관찰 = §1-3(`basic_trade_hp_divisor` 0.8.0b 창 MINE 0·거절 96% · F011 거절 99.98%).

## 1. v0.3.0 인게임 판정 (A)
### 1-1. 설치·기동
| 항목 | 결과 | 근거 |
|---|---|---|
| 설치 | `pc1_qa_install.ps1 -Mode install` → dll 해시 `9837882D…` · mod_info 첫 바이트 `7b` · mods.json 첫 바이트 `7b` | 실행 출력 |
| 설치 창 수 | `[120] … 설치 (N곳)` 121줄 합계 **278** (전술 122 중 #99 `lane_opportunity_enemy_limit` 창 0 = v0.3.0 미지원 그대로) · 실패 줄 0 | `results\logs\detail_tactics_boot1.log` |
| 패닉 | `post_update panic` 0 · 최종 로그 `panic/패닉/실패/error` 0줄 | `results\logs\detail_tactics_final.log` |
| 종료 | 메뉴 「게임 종료」→확인 · stderr `exit 0`(오디오 장치 안내뿐) · `*crash*`·`*panic*` 파일 0 | `results\logs\stderr_final.txt` |
| `[stable mod]` 로드 줄 | 1호기 stdout/stderr 에 호스트 로드 줄이 남지 않음(stdout = 소환사 주문 LAB 줄뿐) — 대신 frame 120 설치 로그·팀전술 화면 「상세전술」 버튼으로 로드 확인 | 위 로그 · `results\shots\A_dtq_22.png` |

### 1-2. 화면·저장
- 새 게임 **`DTQA080`**(감독 · 한국 1부 Rapid Storm · 첫 이적시장 생략 · 2026-02-04 시작). 다른 세이브 열지 않음 · 마지막에 「저장하기」로 이 세이브만 저장.
- 경기 준비 → 팀 전술 화면에 「상세전술」·「소환사 주문」 버튼 → 상세전술 창: **8탭**(전투-생존·라인-이동·정글·갱-로밍·푸시-타워·기지 방어·오브젝트·위치-기술) · 「내 팀 적용 준비됨」 · 포지션 5열/팀 칸 (`A_dtq_22.png`).
- 기지 방어 탭 「기지 방어 출동 기준 적 미니언 수」 기본 6 → **낮게·4** → 확인 → 로그 `전술 확인: "v1\nbase_defense_min_enemies 0 0 0 0 0 1"` · `세이브 기록 OK: 40B` (`A_dtq_26.png`).
- 경기: 2/6 vs Cyber Vanguard BO3 **0:2**(1세트 관전 7:26 · 2세트 즉시 결과 13:59). 로그 `armed=true` · 내 팀 선수 13명.

### 1-3. 경기 뒤 카운터 (frame 23400 · 기동 뒤 누적 = 배경 경기 포함 · `results\counters_after_match1.json`)
번호는 PLAN 표기(TACTICS 0부터)와 같은 전술 id 로 적는다.

| PLAN 항목 | 전술 | 창 | HITS(calls) | MINE | APPLIED | BAD_SUBJECT | 판정 |
|---|---|---|---|---|---|---|---|
| #15 | minion_damage_ratio | 4 | 128,334 | 4,035 | 0 | **0** | ✅ |
| #21 | liner_roam_lane_healthy_hp | 5 | 1,394 | 45 | 0 | **0** | ✅ (5창 중 3창 MINE>0) |
| #24 | push_sustain_min_healthy | 1 | 531,287 | 18,838 | 0 | **0** | ✅ |
| #25 | push_sustain_margin | 1 | 531,287 | 18,838 | 0 | **0** | ✅ |
| #38 | objective_power_allowance (extra_c007) | 1 | 18,035 | 331 | 0 | **0** | ✅ |
| #66 | front_ally_risk_scale (extra_c039) | 3 | 9,680,017 | 279,456 | 0 | **0** | ✅ |
| #83 | mia_notice_caution_profile (extra_c060) | 4 | 66,756,074 | 2,392,023 | 0 | **0** | ✅ |
| #101 | weak_team_finish_caution (extra_e002) | 2 | 189,443 | 3,542 | 0 | **0** | ✅ (@116360f 호출 0 — 0.7.x 부터 같은 모양) |
| 전술 69 사본 8창 | movement_skill_period_margin (extra_c042 12창) | 12 | 230,416 | 4,399 | 0 | **0** | ✅ 6/8 호출: 1071f40 2창(MINE 1180·614) · 107f1b0 4창(158·213·81·85) · ⬜1089000(AroundRegion) 2창 **호출 0**(프로세스 전체 0 — 이 판에선 그 처리기 안 탐) |
| 바꾼 값 | base_defense_min_enemies | 3 | 201,099 | 5,892 | **579** | 0 | ✅ applied>0(@1013f1c) |

- **REDEFINE 3**(28 문서 번호): #48 `basic_trade_hp_divisor`(TACTICS 표 index 48 · extra_c019) ⚠**MINE 0 · BAD_SUBJECT 3,583/3,729(96%)**(세션 끝 누적 = 다시보기 57회 포함 MINE 1 · 거절 6,184/6,331) — 두 창 다 `Src::Caller` 한 갈래(ret 0x117f046 · 0x117f096)라 다른 호출자에서 오는 호출은 전부 거절로 센다. 0.7.4 판 같은 전술 창은 거절 0 이었다(메인 PC 로그 `E:\claude\tfm2\logs\game_mods\tfm2_detail_tactics\detail_tactics.log` 의 0.7.x 주소 줄). 메인 PC v0.3.0 배포본도 같은 비율(같은 로그 [3600] 줄). ⟹ **추정**: 0.8.0b 에서 이 판단이 주로 다른 호출 경로로 불린다 — 지정한 ret 경로가 내 팀 경기에서 한 번도 안 탔다. 확인 방법 = ghidra-re 로 117bec0/117af50 의 호출자 목록과 ret 주소 대조. #32 `enemy_base_allies_radius` 창 호출 0(이 경기 끝내기 상황 없음 · 프로세스 전체 0) · #78 `lane_attack_move_allowance` MINE 61,038 거절 0 ✅.
- 그 밖 MINE>0·BAD_SUBJECT>0 (기존 창): `pre_gank_engage_profile`(C004) 40% · `defense_leave_hp`(C030) 32% · `camp_deadline_arrival_seconds`(N006) 93% — **0.7.x 에서도 같은 비율**(메인 PC 로그 0.7.x 주소 줄 · Caller/팀 검사 설계상 거절) → 회귀 아님.
- 이 판 확인 못 한 것: ⬜REDEFINE 3 의 값 변경 뒤 행동 · ⬜저장·재기동 유지(재기동 안 함) · ⬜0.7.4 세이브 설정 이어짐(새 세이브라 해당 없음).

## 2. 다시보기 A/B (B)
- 방식: 기록 → 리그 → Rapid Storm 0:2 Cyber Vanguard 「리플레이」 → SET 1/2 「다시보기」. 회차마다 `control_pc1.py <label>` → receipt `applied:true`(새 run_number) 확인 → 다시보기 처음부터 끝(UI 사라짐 = `ui_hidden` · SDK `is_end=true` 블록 1개). 속도 = 관전 기본(x3/하이라이트 표시 그대로) · 회차당 SET1 ≈139초 · SET2 ≈250초.
- 종료 기록 비교 = SDK `is_end` 블록의 tick · score_diff · kill_log · 선수 10명(킬·데스·보유 골드·생존·라인). 비교기 `compare_ab.py` · 표 원문 `results\ab_compare.txt`/`ab_compare.json`.
- applied/mine/거절 = 그 회차 다시보기 구간(view_delta)의 해당 전술 창 합(프로세스 구간 · 배경 경기가 섞일 수 있으나 이번엔 전부 mine=applied).
- 모든 회차 `from_start=True` · `selection_unchanged=True` · `value_config_unchanged=True`.

### 2-1. 기본(결정성)
| 다시보기 | 회차 | 종료 기록 |
|---|---|---|
| SET1 (원 경기 7:26 · 4:17 패) | Q80_A1 r1 · A2 · A3 · **A1 r2(F018 뒤 복귀 확인)** | 전부 tick 26778 · 킬 4:17 · score −13 · 선수 10명 일치 |
| SET2 (원 경기 13:59 · 11:21 패) | Q80S2_A1 r1 · A2 · **A1 r2(마지막 복귀 확인)** | 전부 tick 50347 · 킬 11:21 · score −10 · 선수 10명 일치 |

(참고: SET1 기본 다시보기 = 원 경기 결과와도 같다 — 원 경기는 base_defense 낮게였으나 그 경기에선 결과가 안 갈림.)

### 2-2. 회차표
| label | 전술 | 단계(값/기본) | 다시보기 | 종료 기록 | applied | 거절 |
|---|---|---|---|---|---|---|
| Q80_F001_H / _L | lane_ambush_min_hp | H55 / L30 (41) | SET1 | 동일 / 동일 | 0 / 0 | 0 |
| Q80S2_F001_H | 〃 | H55 | SET2 | 동일 | 0 | 0 |
| Q80_F002_H / _L | lane_ambush_same_lane_retry_seconds | H14 / L6 (10) | SET1 | 동일 / 동일 | 0 / 0 | 0 |
| Q80S2_F002_H | 〃 | H14 | SET2 | 동일 | 0 | 0 |
| Q80_F003_H / _L | lane_ambush_counter_target_min_hp | H50 / L30 (40) | SET1 | 동일 / 동일 | 0 / 0 | 0 |
| Q80S2_F003_H | 〃 | H50 | SET2 | 동일 | 0 | 0 |
| Q80_F004_H / _L | regen_gap_gank_open_score | H200 / L50 (100) | SET1 | 동일 / 동일 | 61 / 61 | 0 |
| Q80_F005_H / _L | regen_gap_gank_score_floor | H200 / L50 (100) | SET1 | 동일 / 동일 | 1 / 1 | 0 |
| Q80S2_F005_H | 〃 | H200 | SET2 | 동일 | 1 | 0 |
| Q80_F006_H / _L | economy_lead_bonus_scale (Team) | H150 / L50 (100) | SET1 | 동일 / 동일 | 80 / 80 | 24 |
| Q80_F007_OFF | objective_economy_multiplier (Team 토글) | 끔 | SET1 | 동일 | 3,992 | 1,336 |
| Q80_F008_H / _L | recall_cancel_nexus_range | H150 / L70 (100) | SET1 | 동일 / 동일 | 0 / 0 | 0 |
| Q80S2_F008_H | 〃 | H150 | SET2 | 동일 | 0 | 0 |
| Q80_F009_H / _L | siege_base_front_radius | H200 / L50 (100) | SET1 | 동일 / 동일 | 0 / 0 | 0 |
| Q80S2_F009_H | 〃 | H200 | SET2 | 동일 | 0 | 0 |
| Q80_F010_H / _L | lane_pressure_wait_radius | H200 / L50 (100) | SET1 | 동일 / 동일 | 0 / 0 | 0 |
| **Q80S2_F010_H r1 · r2** | 〃 | **H200** | SET2 | **변화**(재현) — tick 50347→46106 · 킬 11:21→**19:10** · score −10→**+9**(승) | 14 | 0 |
| Q80S2_F010_L | 〃 | L50 | SET2 | 동일 | 8 | 0 |
| Q80_F011_H / _L | lane_wait_minion_attack_margin | H200 / L50 (100) | SET1 | 동일 / 동일 | 1 / 1 | 117,517 |
| Q80S2_F011_H | 〃 | H200 | SET2 | 동일 | 0 | 225,036 |
| Q80_F012_H / _L | tower_lasthit_safe_hp_margin | H200 / L50 (100) | SET1 | 동일 / 동일 | 0 / 0 | 0 |
| Q80S2_F012_H | 〃 | H200 | SET2 | 동일 | 2 | 0 |
| Q80_F013_H / _L | finish_engine_attacker_radius (Team) | H150 / L50 (100) | SET1 | 동일 / 동일 | 0 / 0 | 0 |
| Q80S2_F013_H | 〃 | H150 | SET2 | 동일 | 206 | 0 |
| Q80_F014_H / _L | self_skill_enemy_area_cap | H200 / L50 (100) | SET1 | 동일 / 동일 | 0 / 0 | 0 |
| Q80S2_F014_H | 〃 | H200 | SET2 | 동일 | 0 | 0 |
| Q80_F015_H / _L | self_skill_slow_cleanse_cap | H200 / L50 (100) | SET1 | 동일 / 동일 | 0 / 0 | 0 |
| Q80S2_F015_H | 〃 | H200 | SET2 | 동일 | 0 | 0 |
| Q80_F016_H / _L | rewind_refuse_penalty | H200 / L0 (100) | SET1 | 동일 / 동일 | 0 / 0 | 0 |
| Q80S2_F016_H | 〃 | H200 | SET2 | 동일 | 0 | 0 |
| Q80_F017_OFF | finish_race_min_margin_gate (Team 토글) | 끔 | SET1 | 동일 | 1,997 | 0 |
| **Q80_F018_OFF r1 · r2** | recall_channel_guard (토글) | **끔** | SET1 | **변화**(재현) — tick 26778→42825 · 킬 4:17→**13:7** · score −13→**+6**(승 · 11:53 · 포탑 7) | 12,276 | 0 |
| **Q80S2_F018_OFF** | 〃 | **끔** | SET2 | **변화** — tick 50347→46891 · 킬 11:21→10:15 · score −10→−5 | 14,516 | 0 |

### 2-3. 분류 (변화 / 동일 / 미관측)
| 분류 | 전술 |
|---|---|
| **변화(재현 확인)** | F018 `recall_channel_guard` 끔(SET1 r1=r2 · SET2 도 변화) · F010 `lane_pressure_wait_radius` HIGH(SET2 r1=r2 · LOW 동일 · SET1 은 호출 0) |
| **동일(적용 관측 · 이 경기에선 안 갈림 — 효과 없음 아님)** | F004 regen_gap_gank_open_score(61) · F006 economy_lead_bonus_scale(80) · F007 objective_economy_multiplier 끔(3,992) · F013 finish_engine_attacker_radius(SET2 206) · F017 finish_race_min_margin_gate 끔(1,997) · (적용 1~2회뿐: F005 · F011 · F012) |
| **적용 미관측(이 다시보기 2개에서 applied 0)** | F001·F002·F003 매복 3종(**기동 뒤 프로세스 전체 호출 0** — 배경 리그 경기 포함) · F008 recall_cancel_nexus_range(프로세스 MINE 1) · F009 siege_base_front_radius(프로세스 MINE 24 · 다시보기 구간엔 0) · F014 self_skill_enemy_area_cap(프로세스 MINE 0) · F015 self_skill_slow_cleanse_cap(프로세스 호출 1) · F016 rewind_refuse_penalty(프로세스 호출 0) |

- 매복 3종(F001~F003)·F016 은 다시보기를 늘려도 안 나올 가능성이 크다: 프로세스 전체(배경 경기 수백 판 + 다시보기 57회)에서 창이 한 번도 안 불렸다. **추정**: 매복은 0.8.0 새 팀 전술(`lane_ambush` 특성/옵션)을 쓰는 팀에서만, F016 은 해당 챔피언(되감기 기술)이 나온 경기에서만 탄다. 확인 방법 = 매복 전술을 켠 내 팀 경기 · 해당 챔피언 픽 경기의 다시보기로 재시험(또는 정적으로 진입 조건 확인).
- F011 `lane_wait_minion_attack_margin`: 창 호출의 **99.98% 가 주체 거절**(`Src::Caller` 2갈래 ret 0x119b6a5/0x119b768 밖 호출) · 프로세스 MINE 56 · applied 2. 창은 정상이나 지정 호출 경로가 드물다 — 전술로 내려면 다른 호출자 경로도 묶을지 검토 필요.
- F006·F007 도 일부 거절(F006 24/104 · F007 1,336) — 한 창(@1126d80)이 팀 검사·호출자 밖 호출을 거르는 것(배경 포함 프로세스 비율 12~13%).

## 3. 1호기 정리
- 게임 정상 종료(메뉴 「게임 종료」→확인) → `exit 0` · 1호기에 TeamfightManager2 없음 · python 3개 + adb 그대로(봇·adb·LDPlayer 건드리지 않음).
- `pc1_qa_install.ps1 -Mode restore` → `restored mods.json 773B55167B3CE75D…` = **설치 전 해시와 일치** · QA 폴더 → `mods\tfm2_detail_tactics.qa080_used_20261203_090117`(삭제 안 함 · mods.json 에 없음 · 원래 상세전술 폴더는 mig080b 에 없었으므로 되살릴 것 없음) · 백업 → `qa_dt080\backup\mods.json.restored_20261203_090117`.
- 세이브: 새로 만든 `DTQA080` 세이브 1개만 저장(mig080b 전용 APPDATA `profile\`). 다른 세션 세이브·sr080b·0.7.4 설치본·custom_playoffs 폴더 건드리지 않음.
- `F:\claude\tfm2mods\_tmp\sr080b\PC1_OK.txt` 작성(09:01).

## 4. 도구 수정·시행착오
1. **`pc1_qa_install.ps1` 첫 실행 실패** — `param()` 앞에 `[Console]::OutputEncoding=…` 실행문이 있어 `param` 이 명령으로 해석 → `$Mode` 빈 채 restore 분기 → `throw 'no backup'`(변경 없음 · `backup\` 빈 폴더만). → 그 줄을 `param` 뒤로 옮김. 교훈: PowerShell 스크립트는 `param` 이 첫 실행문이어야 한다.
2. **`control_pc1.py` scp 실패** — 로컬 절대 경로 `C:\Users\…\Temp\…json` 을 scp 가 「unexpected filename」으로 거절(드라이브 문자 `C:` 를 호스트로 해석). → 임시 폴더를 cwd 로 두고 파일 이름만 넘김. 또 `extra_cases.json`(시험 중 추가 회차: SET2 회차·재반복) 도 찾게 함.
3. **같은 제어 내용 재반복** — 모드는 제어 파일 SHA256 이 직전과 같으면 다시 읽지 않는다(`q.seen`). 같은 label 재반복 전 `control_pc1.py --clear` 로 파일을 지워 세션을 끊은 뒤 다시 씀.
4. 새 도구: `run_ab.py`(회차 자동 진행 · vd.py 데몬 경유 클릭 · receipt/capture 폴링 · `--set2`) · `compare_ab.py`(종료 기록 비교) · `counters.py`(로그 진단 블록 → 전술 단위 합계).
5. 메인 PC 에도 게임(TeamfightManager2 pid 43668)이 떠 있었다(05:5x 확인 · 이 세션이 띄운 것 아님 · 건드리지 않음). 메인 PC 로그 `E:\claude\tfm2\logs\game_mods\tfm2_detail_tactics\detail_tactics.log` 에 v0.3.0 배포본 줄이 쌓이는 중.

## 5. 증거 경로 (`qa_newtac\results\`)
- `logs\detail_tactics_boot1.log`(설치 278) · `logs\detail_tactics_after_match1.log`(A 카운터) · `logs\detail_tactics_final.log`(종료 직전 전체) · `logs\stderr_final.txt`·`stdout_final.txt`
- `counters_after_match1.json` · `counters_final.json`(전술 단위·창별)
- `replay_ab\<label>\`(1호기 replay_ab 전체 사본 · receipt·profile·runs·capture-*.json·live.json · 53 label + control_status.json)
- `ab_compare.txt`·`ab_compare.json` · `run_ab.log`(회차 진행 시각)
- `shots\`(A_dtq_*.png = A 단계 화면 · `<label>_mid/_end.png` = 회차별)

## 6. 다음
- REPORT `tfm2_detail_tactics\28` §4 검증표 갱신(설치 236/278·주체 고친 창·전술 69 사본 6/8 ✅ · REDEFINE #48 창 MINE 0 ⚠) — 이 세션은 문서 갱신 안 함(부모 세션 몫).
- ⬜ 매복 3종·F016 은 해당 상황이 나오는 다시보기로 재시험 · ⬜ #48 `basic_trade_hp_divisor` 호출 경로 RE · ⬜ F011 호출자 경로 검토 · ⬜ 1089000(AroundRegion) 2창 호출 조건.
