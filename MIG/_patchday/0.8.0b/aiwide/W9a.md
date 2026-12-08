# W9a — game-core `simulation*` (시뮬·Blackboard·효과·아이템 계획기) 0.7.4 → 0.8.0b · 2026-12-02
> ⚠**12-08 정정(코덱스 대조 · 통합 §3-1 M3)**: 「SGD 아이템 학습 삭제」는 **틀렸다** — 학습은 `0x1a8de70`→`0x1a250a0`→`0x1a24c10` 으로 남아 있고 exe 에 `skipping item learning`·`self_item`·`champ_pos_build` 문자열이 있다(코덱스 `draft_winrate_20261205/33`·`47`). 맞는 결론 = 자동 빌드 생성기 `0x1a8dae0` 가 모델 포인터를 덮어써 **자동 빌드엔 학습 결과가 안 쓰인다**(`34`).

> 정적 대조만(capstone · 게임 미실행 · Ghidra/IDA 미사용). RVA = abs − 0x140000000. 구 = 0.7.4 · 신 = 0.8.0b.
> 도구 = `tools\` 의 `semlib.delta`(토큰 차이) + 스크래치 스크립트(`survey.py` Location·콜러·문자열 / `oldsib.py` 호출자 경유 구 후보 / `dz.py` 디스어셈 / `disp.py` 변위 전수 / `cckind.py` CC 종류 비교 전수 / `xref.py` 문자열·즉치 참조).
> ⚠이 묶음의 `simulation.rs:2044:5→1970:5`·`entity.rs:1511:7→1657:7`·`entity.rs:2261:22→2453:22` 는 **인라인된 공용 패닉 지점**(팀 배열 `[team]` 범위검사·효과 적용 진입)이라, 그 Location 하나뿐인 작은 함수들은 aidiff 가 **아무끼리나 짝지었다**. 그래서 EDITED 34 중 13행이 짝정정이다(호출자 사상·명령 유사도로 다시 찾음).

## ① 표 (95행)

| # | 구→신 RVA | 모듈 | 명세 구역/이름 | 분류 | 쉬운 말 한 줄 | 플랜 | 확신 |
|---|---|---|---|---|---|---|---|
| 1 | 0x114b9a0→0xf8a460 | simulation.rs | 01 lane_ops 「라인에 보낼 아군 고르기」 | 코드젠 | 평타 DPS 계산 블록이 utils 헬퍼 0xf89e70·0x12a2300 호출로 빠짐(아웃라인). 단 새 헬퍼가 부르는 피해 추정기 0x1dd7fe0 에 **포지션 보너스**가 들어가 결과값은 간접적으로 달라질 수 있다 | 라인 운영 | 추정 |
| 2 | 0x1196870→0x11fd4d0 | simulation.rs | 07 buff_value 「자기 대상 효과 피해 가치(최대 160)」 | 짝정정 | 신 0x11fd4d0 = 구 0x113e900 의 단형화 복제(r=1.000·passive_line 호출). 구 0x1196870 의 후신은 미확정(후보 0x10ca5d0 buff_value.rs 짝없음 / action_score 0xf73280 인라인) — W4 action_score 자기대상 개편과 함께 볼 것 | 미상 | 추정 |
| 3 | 0x15e2970→0xf2db70 | simulation.rs | – | 짝정정 | 구 = 사라진 jungle_move_speed 적용 함수(#5 0x19e6050)의 하위 → 함께 삭제. 신 0xf2db70 = 구 0x1061d40 꼴 복제(r=0.871) | – | 추정 |
| 4 | 0x19b5420→0x1b3d450 | simulation.rs | (명세 밖 · tfm2_inhibitor `RVA_AI_BUILDER`) | 행동변화 | AI 빌더(틱마다 5×5 챔피언 쌍 피해 행렬을 채움)의 피해 추정이 새 식으로: 관통%를 직접 적용하고 0x1e305e0 로 **공격자의 포지션 피해 보너스**(개체 +0x760/+0x768/+0x770)를 더한다 | 전 플랜 공통 입력 | 확정(구조)·뜻 추정 |
| 5 | 0x19e6050→0x117bec0 | simulation.rs | – | 짝정정 | 구 = **정글 이동속도 버프(`jungle_move_speed`) 적용 함수**(설정 +0x1530 이 0 이면 건너뜀) → 신에서 **삭제**(신 .text 에 `jungle_m` 즉치 0곳). 신 0x117bec0 = 짝 없는 새 헬퍼(tower_discipline·utils 호출, 정체 미상) | 정글 | 확정(삭제) |
| 6 | 0xeb0390→0xff26f0 | simulation.rs | 02 objective_handlers 「오브젝트 근처 아군 HP% 합 / 적 HP% 합」 | 짝정정→행동변화 | 올바른 짝 = **0x1126a60**(r=0.663, 호출자 engage·objective_handlers·cascade). 신은 아군 HP% 합에 **팀 전력 우위 계수(1.0~1.4배)**를 곱한다(`[ctx+0xe18]≥4` 일 때). 신 0xff26f0 = 구 0x114b0e0(lane_ops) 꼴(r=0.856) | 오브젝트(팀플랜) | 확정(코드)·조건 뜻 추정 |
| 7 | 0xfc50e0→0xfe0870 | simulation.rs | 09 game_finish 「라인별 넥서스 공격 허용 판정」 | 짝정정 | 올바른 후신 = **0x12b84e0**(game_finish.rs 6565B · W2 NEW · r=0.523, 보조 #13·#14 로 쪼개짐). 신 0xfe0870 = 구 0xe76d60 꼴 goblin 복제(r=0.737) | 끝내기 | 추정 |
| 8 | NEW 0x10cb810 | simulation.rs | – | 공통원인 | 구 0x119dea0 꼴(r=0.824) + goblin_rider 사거리 고리(공통원인(goblin_rider 고리 · W2 판정)) · action_score 0xf81400 전용 복제 | 행동점수 | 확정 |
| 9 | NEW 0x10cbf90 | simulation.rs | – | 행동변화 | action_score 자기대상 0xf73280·position_eval 0x12c6f40 의 새 보조: Blackboard 팀 슬롯(+0x238)에서 목록을 모아 fight_check 0x12b0170 로 평가 | 행동점수 | 추정 |
| 10 | NEW 0x117feb0 | simulation.rs | – | 행동변화 | **도발 판정 0x1183bc0 의 하위**: 6칸(챔피언) 각각 새 필드 `[개체+0x784]==1`·`[개체+0x750]` 검사 후 거리² 비교로 대상 고름 | 전투 | 추정 |
| 11 | NEW 0x1231d50 | simulation.rs | – | 코드젠 | cascade 0x11288a0 전용 작은 보조(objective_helpers 0x1232d20 호출·상태값 3 비교) · 구 0xea5890 꼴(r=0.611) | 팀플랜 | 추정 |
| 12 | NEW 0x129ba70 | simulation.rs | – | 공통원인 | 구 0x1186160 꼴(r=0.811) + goblin_rider 고리 · path_finder/path_field/lane_minion 호출 | 경로·라인 | 확정 |
| 13 | NEW 0x12b74f0 | simulation.rs | – | 코드젠 | 새 game_finish 0x12b84e0 의 보조(구 0xfc50e0 안 simulation.rs 1949~1951 인라인 블록이 1875~1877 로 아웃라인) | 끝내기 | 추정 |
| 14 | NEW 0x12b75f0 | simulation.rs | – | 코드젠 | game_finish.rs:239 보조 · 구 0xfde970 꼴(r=0.709) | 끝내기 | 추정 |
| 15 | NEW 0x12b7a70 | simulation.rs | – | 코드젠 | engage 0xfd7970 보조 · game.rs:251 팀 배열 `[game+0x240+팀×8]` 읽기 | 교전 | 추정 |
| 16 | NEW 0xf4bd50 | simulation.rs | – | 코드젠 | jungle sub_plan → battle.rs 0x11a75d0 호출 래퍼(팀 슬롯 +0x210/+0x238) | 정글 | 추정 |
| 17 | NEW 0xf4fa10 | simulation.rs | – | 행동변화 | line_defense 0x11e9220 전용 새 2.9KB 헬퍼(battle.rs 함수 3개 + #60 호출) — W3 line_defense 개편의 일부 | line_defense | 추정 |
| 18 | NEW 0xf50f80 | simulation.rs | – | 코드젠 | engage → 0x11a7b70 호출 래퍼 | 교전 | 추정 |
| 19 | GONE 0x19a5ed0 | ai_interface.rs | – | 코드젠 | 일시정지 UI(pause_ui) 가 부르던 AI 인터페이스 보조 — 판단 무관(인라인 추정) | – | 추정 |
| 20 | GONE 0x117ef20 | ai_reactive.rs | 14 「AiReactive AI 쌍 캐시 꺼내기」 | 짝정정 | 후신 = 0x1296ab0(토큰 완전 동일 r=1.000) | – | 확정 |
| 21 | 0x1919cc0→0x20e5f10 | effect\type\spawn_bear.rs | – | 공통원인 | 개체 변위 이동(Δ+0x88·+0xd0)·썽크만 | – | 확정 |
| 22 | 0x1a7f9d0→0x20e64d0 | effect\type\spawn_eagle.rs | – | 공통원인 | 같음 | – | 확정 |
| 23 | NEW 0x1caab60 | effect\type\taunt.rs | – | 행동변화 | **도발 효과**: 대상 CC 목록(+0x318, 원소 0x28B)에 종류 7·지속·도발자 기록, 지속시간 ×(100−[대상+0x498])/100 | 전투 | 확정 |
| 24 | 0x10076c0→0xf8d630 | entity.rs | 05 death_battle 「쓸 수 있는 평타·스킬 후보 모으기」 | 공통원인 | goblin_rider 고리 15곳·슬롯 사상·변위만(W3 겹침) | 데스매치 전투 | 확정 |
| 25 | 0x10df040→0x1cc8620 | entity.rs | 13 world_gen 「월드 상황 요약(128B)」 | 짝정정 | 신 0x1cc8620 = 작살꾼 궁(harpooner_ult_tension · 구 0x1d84be0). 구 world_gen 후신 미확정(후보 0xf4a840 r=0.715 — 단 구 0x17c30c0 와 이미 짝) | 공통 | 추정 |
| 26 | 0x10e0640→0xf95fb0 | entity.rs | 05 battle 「Battle 후보 모으기」 | 공통원인 | goblin 4곳·슬롯·변위만(W3 겹침) | 전투 | 확정 |
| 27 | 0x1703100→0x1cb0c50 | entity.rs | – | 짝정정 | 구 spellbreaker 궁 → 신 0x1d40c80(Location 없음). 신 0x1cb0c50 = 석궁병 표식(구 0x1eddf30) | – | 확정 |
| 28 | 0x1bd7630→0x1c9c9f0 | entity.rs | (명세 밖 · 개체 틱) | 행동변화 | **도발된 챔피언은 AI 명령 대신 도발자를 공격**: CC 가 전부 「행동 가능한 CC」(종류 3·4·5·7·8·9)일 때 마지막 도발(7)의 도발자를 찾아 그쪽 사거리(goblin 감산 포함)로 강제 행동 | 전 플랜 | 확정(블록)·세부 추정 |
| 29 | 0x1bfe030→0x1ccc390 | entity.rs | – | 짝정정 | 신 0x1ccc390 = 역병의사 궁(= 구 #30 0x1c47120). 구 0x1bfe030 후신 미확정 | – | 확정 |
| 30 | 0x1c47120→0x214e4e0 | entity.rs | – | 짝정정 | 구 역병의사 궁 → 0x1ccc390. 신 0x214e4e0 = 고르곤(새) 허물·경직 | – | 확정 |
| 31 | 0x3510310→0x1cc6590 | entity.rs | – | 짝정정 | 신 0x1cc6590 = 작살꾼 궁 적중(구 0x1d803a0). 구 0x3510310(mod-loader 호출) 후신 미확정 | – | 확정 |
| 32 | NEW 0x1022b90 | entity.rs | – | 코드젠 | 구 0xfc7c50 꼴 복제(r=0.917) | – | 확정 |
| 33 | NEW 0x11054e0 | entity.rs | – | 행동변화 | 구 0xeeb370 계열 교전 대상 필터 변형(r=0.82) — 본진 구역 제외 상자 추정(W2 ⑤c 겹침) | 교전 | 추정 |
| 34 | NEW 0x110b6a0 | entity.rs | – | 공통원인 | auction 전용, goblin 사거리 헬퍼 0x1fe3e50 호출(E) | 경매 | 확정 |
| 35 | NEW 0x115e700 | entity.rs | – | 공통원인 | 구 0xfc1380 꼴 + goblin 고리 | – | 확정 |
| 36 | NEW 0x11931a0 | entity.rs | – | 행동변화 | 구 0xeeb370(→0x1105270) 꼴 + **새 상수 −0xdac00 비교 2곳**(본진 상자 제외) | 교전 | 추정 |
| 37 | NEW 0x12649d0 | entity.rs | – | 코드젠 | 구 0xef81c0 와 토큰 동일(r=1.000) | – | 확정 |
| 38 | NEW 0x132bd50 | entity.rs | – | 행동변화 | 새 챔피언(고르곤 쪽 호출자 0x215a2e0) 기술 보조 | 새 챔피언 | 추정 |
| 39 | NEW 0x132c110 | entity.rs | – | 행동변화 | 새 챔피언(문어 장수 쪽 0x2044ca0) 기술 보조 | 새 챔피언 | 추정 |
| 40 | NEW 0x15a35c0 | entity.rs | – | 코드젠 | 개체 문자열화(entity.rs:792 · string.rs 호출) — 판단 무관 | – | 추정 |
| 41 | NEW 0x1625f50 | entity.rs | – | 짝정정 | 바드 궁 루프 = 구 0x1abef70(호출 이름만 다름) | – | 확정 |
| 42 | NEW 0x179f970 | entity.rs | – | 행동변화 | 고블린 기술(goblin_rider · 사거리 헬퍼) | 새 챔피언 | 추정 |
| 43 | NEW 0x1b7c4d0 | entity.rs | – | 행동변화 | 고블린 기술(goblin.rs 호출) | 새 챔피언 | 추정 |
| 44 | NEW 0x1b7d640 | entity.rs | – | 행동변화 | 스켈레톤 소환 위치(skeleton.rs · map_def) | 새 챔피언 | 추정 |
| 45 | NEW 0x1b7d9e0 | entity.rs | – | 행동변화 | **새 챔피언 기술 사용 조건**(threat_range·escape_gain·safety_range·loss_threshold · 스켈레톤/고르곤) | 새 챔피언 | 추정 |
| 46 | NEW 0x1b7e970 | entity.rs | – | 행동변화 | 허수아비 부채꼴(fan_angle) 대상 판정 + goblin 고리 | 새 챔피언 | 추정 |
| 47 | NEW 0x1ca5de0 | entity.rs | – | 행동변화 | 새 챔피언 공용 개체 헬퍼(미믹·문어 장수·simulation 호출) | 새 챔피언 | 추정 |
| 48 | NEW 0x1d29450 | entity.rs | – | 코드젠 | 구 0x1a672d0 꼴(r=0.810, 토큰 차이 0) | – | 확정 |
| 49 | NEW 0x1fa56b0 | entity.rs | – | 행동변화 | champions_080.rs:190 새 챔피언 공용 보조 | 새 챔피언 | 추정 |
| 50 | NEW 0x1fbcf20 | entity.rs | – | 행동변화 | 새 챔피언 작은 보조 | 새 챔피언 | 추정 |
| 51 | NEW 0x1fdac40 | entity.rs | – | 행동변화 | 시계공 기술 조건 하위(move_distance·radius·line_width·ally_hp_ratio) | 새 챔피언 | 추정 |
| 52 | NEW 0x1fdb820 | entity.rs | – | 공통원인 | goblin 사거리 헬퍼 0x1fe3e50 래퍼 | – | 추정 |
| 53 | NEW 0x2033d40 | entity.rs | – | 행동변화 | **시계공 기술 사용 조건**(rewind_ticks·travel_threshold·loss_threshold·min_targets) | 새 챔피언 | 추정 |
| 54 | NEW 0x204ce00 | entity.rs | – | 행동변화 | 새 챔피언 작은 보조 | 새 챔피언 | 추정 |
| 55 | NEW 0x2052e00 | entity.rs | – | 행동변화 | 새 챔피언 기술 효과 적용(entity.rs:2453×3) | 새 챔피언 | 추정 |
| 56 | NEW 0x20e6d90 | entity.rs | – | 짝정정 | 정령술사 궁 = 구 0x15ada80. 새 비교(cmp 0xf·5·4)와 ÷100 2곳 추가 → 궁 처리 자체도 조금 바뀜 | – | 추정 |
| 57 | NEW 0x21286a0 | entity.rs | – | 행동변화 | 스켈레톤 해골(skeleton_skull radius) | 새 챔피언 | 추정 |
| 58 | NEW 0x213fb20 | entity.rs | – | 행동변화 | 미믹 기술 조건(execute_hp_ratio·mimic_drop) | 새 챔피언 | 추정 |
| 59 | NEW 0x21404c0 | entity.rs | – | 행동변화 | **고르곤 기술 사용 조건**(fan_angle·required_stacks·min_targets·threat_range) | 새 챔피언 | 추정 |
| 60 | NEW 0xf4dec0 | entity.rs | – | 행동변화 | line_defense·jungle 용 새 보조 — **도발 판정 0x1183bc0 호출**(도발된 아군 제외) | line_defense·정글 | 추정 |
| 61 | NEW 0xf9ec00 | entity.rs | – | 코드젠 | 효과 type.rs 호출 작은 보조(utils 0x1241f70) | – | 추정 |
| 62 | 0x1b3c130→0x12b78d0 | game.rs | – | 짝정정 | 구 = 게임 루프 btree 보조(인라인 흡수 추정). 신 0x12b78d0 = game.rs:251 새 접근자 `[game+0x240+팀×8]≠0`(objective_handlers 용) | 오브젝트 | 추정 |
| 63 | 0x1b3c240→0x114c690 | game.rs | – | 짝정정→행동변화 | 신 0x114c690 = **팀 전력 우위 계수**(game.rs:252 NEW): 팀 가치 = Σ(골드−소비 + 레벨×1200 + 8600) × (100+2×팀버프)/100, 우위면 1000+(차/상대)×1500‰, 상한 1400‰ | 오브젝트·교전 | 확정(식) |
| 64 | 0x1bef210→0x1b72650 | game.rs | – | 행동변화 | 새 소스 행 1353:62·rand::seq 호출·즉치 0x3f92 추가(용도 미해석 · 판단 무관 추정) | – | 추정 |
| 65 | 0x1c14930→0x1b9a6e0 | game.rs | – | 공통원인 | 개체 크기 0x6b8→0x788·썽크·변위만(Location 3592:36 하나 사라짐) | – | 추정 |
| 66 | 0x1c1ca30→0x1ba2ab0 | game.rs | (tfm2_elemental_serpen `MOBATICK_RVA`) | 행동변화 | 일반 경기 틱: **jungle_move_speed 적용 호출 삭제**, 개체 틱을 utils 0x1b6cbb0 경유로, 새 처리 다수 추가(goblin 2곳 등) | 시뮬 | 확정(호출 삭제)·나머지 미해석 |
| 67 | 0x1c3b130→0x1bc1e50 | game.rs | – | 행동변화 | 두 번째 모드 틱: 66 과 같은 개편 | 시뮬 | 추정 |
| 68 | 0x1c48a60→0x1bdce00 | game.rs | – | 행동변화 | 세 번째 모드 틱: 같은 개편 + 설정 필드 Δ+0x40 이동 | 시뮬 | 추정 |
| 69 | 0x19c77f0→0x1ffd770 | blackboard.rs | – | 행동변화 | Blackboard 채우기에 vcall +0x108·+0x110·cmp 6 추가 → 칸 2개 추가 기록 추정 | 공통 입력 | 추정 |
| 70 | 0xf96180→0x119c900 | blackboard.rs | 04 passive_line 「후퇴 판정용 적 거르기」 | 공통원인 | 변위 Δ+0x78/+0x88/+0x60 만(토큰 동일) | passive_line | 확정 |
| 71 | 0xf96540→0x119ccd0 | blackboard.rs | 04 passive_line 「추적/라인 변경용 적 거르기」 | 공통원인 | 같음 | passive_line | 확정 |
| 72 | NEW 0x1ffd370 | blackboard.rs | – | 행동변화 | 도발 판정 0x1183bc0 의 하위: Blackboard `[bb+0xa08+칸×8]` 와 대상 비교(칸 ≤5) | 전투 | 추정 |
| 73 | NEW 0xfa8ef0 | blackboard.rs | – | 행동변화 | handler 용 Blackboard 라인 상태(+0x970/+0x971) 검사 — scene_feedback.rs:280(W1 겹침) | 처리기 | 추정 |
| 74 | 0x19c8cc0→0x19ae180 | chat_pipeline.rs | – | 짝정정 | 올바른 짝 0x19ad470(r=0.891) · 채팅 — 판단 무관 | – | 확정 |
| 75 | 0x19cd960→0x20030d0 | chat_pipeline.rs | – | 코드젠 | 채팅·중계 문구(소스 1716:16 추가) — 판단 무관 | – | 추정 |
| 76 | 0x19d0250→0x20056b0 | chat_pipeline.rs | – | 코드젠 | 같음(판단 무관) | – | 추정 |
| 77 | NEW 0x19adde0 | chat_pipeline.rs | – | 코드젠 | 채팅 보조(구 0x19c94c0 꼴 r=0.714) | – | 추정 |
| 78 | NEW 0x19ae5c0 | chat_pipeline.rs | – | 코드젠 | 채팅 보조(같은 꼴) | – | 추정 |
| 79 | GONE 0x1c12d80 | game\data.rs | – | 코드젠 | 인라인 흡수(data.rs:423:33 이 신 game.rs 틱 안에 남음) | – | 확정 |
| 80 | 0x199bb30→0x1feba80 | game\runner.rs | – | 코드젠 | 실행기: 시간 예산 상수(0x186a0·0x3e8 다수) 정리 — 판단 무관 | – | 추정 |
| 81 | NEW 0x1e30b80 | item_network\planner.rs | – | 행동변화 | **아이템 계획기**: 대응 범주 아이템 찾기 + **같은 완성템 다른 칸에 이미 2개면 원래 계획**(reason_copy_limit) | 아이템 구매 | 확정(규칙)·범주 이름 추정 |
| 82 | NEW 0x1e3fce0 | item_network\planner.rs | – | 행동변화 | **칸별 대응 범주 고르기**: 상대 위협 수 − (기본+능력 보정 2/1/0) 이 가장 큰 범주. 서포터(칸 4)는 별도 규칙(문턱 5/4/3) | 아이템 구매 | 확정(식)·입력 뜻 추정 |
| 83 | NEW 0x1e40030 | item_network\planner.rs | – | 코드젠 | 아이템 정보 UI 용(war_banner·sanctuary_lantern 특례) | – | 추정 |
| 84 | NEW 0x1e41200 | item_network\planner.rs | – | 코드젠 | 훈련·전략 UI 용 대응 아이템 목록(13종 이름) | – | 추정 |
| 85 | GONE 0x18cb070 | item_network\sgd.rs | – | 행동변화 | 아이템 네트워크 **SGD 학습 특징 추출**(self_item·champ_pos_build·lane_counter·global_counter·synergy) 삭제 | 아이템 구매 | ~~확정(삭제)~~ → **틀림**(12-08: exe 에 `self_item`·`champ_pos_build`·`skipping item learning` 문자열이 남아 있고 학습 `0x1a8de70`→`0x1a250a0`→`0x1a24c10` 이 돈다 · 코덱스 DW 33 — 구 함수의 후신을 못 찾은 것) |
| 86 | GONE 0x18cb7f0 | item_network\sgd.rs | – | 행동변화 | 위 학습의 무작위 시드 보조 삭제 | 아이템 구매 | 확정 |
| 87 | GONE 0x18cba80 | item_network\sgd.rs | – | 행동변화 | ~~SGD 학습 루프 삭제~~(12-08: 학습은 남음 · DW 33) — 같은 호출 위치(legacy·solo_rank 계통 0x35cbd80)가 이제 **계획기 0x1e42090** 를 부른다 | 아이템 구매 | 추정(대체) |
| 88 | NEW 0x11173f0 | map_def.rs | – | 짝정정→행동변화 | 구 0x10c7bf0(위치정보 없음, r=0.692) 후신: 큰 플랜 진입 분기 — 새 경우(열거값 5·6·7) 처리 추가 | 처리기(큰 플랜 선택) | 추정 |
| 89 | NEW 0x1176050 | map_def.rs | – | 행동변화 | free_dist 용 맵 정의 조회(map_def.rs:313 + free_dist.rs:113) | 위치 | 추정 |
| 90 | 0x19e76f0→0x1b73070 | mode.rs | – | 코드젠 | 경기 생성(서버 worker) — 새 보조 #92·#93 호출. 판단 무관 | – | 추정 |
| 91 | 0x19faf80→0x1bcda60 | mode.rs | – | 공통원인 | 시뮬 생성: Blackboard·AI 빌더 연결. Vec 원소 0x60→0x68 등 크기 변화 + 새 초기화 호출 3개(0x1ffb2c0 등) | – | 추정 |
| 92 | NEW 0x13488a0 | mode.rs | – | 코드젠 | 경기 생성 보조(mode.rs:394) | – | 추정 |
| 93 | NEW 0x134c560 | mode.rs | – | 코드젠 | 같음 | – | 추정 |
| 94 | NEW 0x1f97b50 | prof.rs | – | 코드젠 | 계측 타이머 — 무관 | – | 확정 |
| 95 | 0x19e2bb0→0x1b64b90 | state\player.rs | – | 행동변화 | 선수 상태 갱신에 시계공(clockmaker) 보조 호출·cmp 90 추가 — 되감기용 위치 기록 추정(판단 무관) | – | 추정 |

**처리 수 대조**: 목록 95행 = EDITED 34 + NEW 55 + GONE 6 → 표 95행, 미처리 0.
분류 집계(95): 행동변화 40 · 짝정정 14 · 짝정정→행동변화 3(#6·#63·#88) · 공통원인 13 · 코드젠 25. 행동변화 40 중 21 은 새 챔피언 기술·보조(판단 아님에 가까움), AI 판단에 직접 닿는 것은 #4·#9·#10·#17·#23·#28·#33·#36·#60·#72·#73·#81·#82·#85~87 과 짝정정→행동변화 3.

## ② 게임플레이 관점 변화 요약

1. **도발(taunt)이 생겼다.** 도발당한 챔피언은 AI 가 무엇을 시키든 **도발한 상대를 향해 공격**한다(개체 틱 0x1c9c9f0). 지속시간은 대상의 CC 저항(+0x498, %)만큼 줄어든다. AI 쪽에서는 도발당한 아군을 「지금 명령할 수 있는 전투원」에서 뺀다(ai_utils 0x1183bc0 → line_defense·정글·battle·fight_model 경로).
2. **포지션 보너스가 피해 공식 안으로 들어왔다.** 챔피언 개체에 (최대HP 비례 추가 피해·기술 피해%·평타 피해%) 세 값이 붙고, AI 가 쓰는 **피해 추정기**(utils 0x1dd7fe0 → 0x1e305e0)가 그것을 반영한다. 그래서 AI 의 「누가 누구를 몇 틱에 잡나」 계산이 탑 근접·미드·바텀 원거리 챔피언 쪽으로 커진다. AI 빌더(0x1b3d450)의 5×5 피해 행렬도 같다.
3. **정글 이동속도 버프는 사라졌다**(적용 함수 삭제). 옛 보너스 필드(top_hp_regen·mid_exp·bottom_gold)는 설정에 이름이 남아 있지만 번들 값이 비었다.
4. **오브젝트 싸움 판단에 「팀 전력 우위」가 곱해진다.** 오브젝트 근처 아군 HP% 합에, 골드·레벨로 계산한 팀 가치가 상대보다 높으면 최대 1.4배까지 가중(0x1126a60 + 0x114c690). 앞선 팀이 오브젝트를 더 과감하게 노린다.
5. **아이템 빌드가 상대 조합에 반응한다.** ~~학습형 SGD 아이템 네트워크 갱신이 빠지고~~ → (12-08 정정: 학습은 계속 돌지만 생성기 `0x1a8dae0` 가 모델 포인터를 덮어써 자동 빌드엔 안 쓰이고), 칸마다 상대의 위협 수(돌진·회복·마법·물리·원거리·보호막)를 세어 **문턱을 넘는 범주 중 가장 많이 넘친 것**에 대응 아이템을 고르는 규칙형 계획기로 바뀌었다. 같은 완성템은 3개까지 사지 않는다.
6. **새 챔피언 8종**은 각자 기술 사용 조건 함수(threat_range·escape_gain·min_targets·fan_angle·rewind_ticks 등 번들 값)로 시전을 결정한다. 고블린 탑승(goblin_rider) 효과는 사거리 계산을 줄인다(공통원인 · W2).

## ③ 함수별 상세

### 3-1. 도발 — `taunt.rs` NEW 0x1caab60 (#23) · 개체 틱 #28 · AI 판정 0x1183bc0
- 0x1caab60: `call [r8+0x210]`(월드에서 대상 개체) → `cmp byte [rax+0x4d8],0`(죽음/무적류면 빈 결과) → 1caabdf `mov ecx,0x64; sub rcx,[r12+0x498]; cmovae` · `imul rax,rsi; …mul 0x28f5c28f5c28f5c3` = 지속 × (100−저항)/100 → 1caac0d `mov byte [r12+0x780],1`(CC 갱신 표시 — 공포·기절 등 다른 CC 효과도 같은 칸에 1을 쓴다) → 1caac1e `mov dword [rbp+0x40],7` 를 CC Vec(`[r12+0x318]`, 원소 0x28B: 종류·지속·도발자)에 push → 대상의 효과 목록(+0x360)마다 vt+0xc0 알림.
- 개체 틱 0x1c9c9f0 @1c9cc55 `mov r9d,0x3b8; bt r9d,r10d`(CC 전부가 {3,4,5,7,8,9} 인가) → @1c9cc8d `cmp dword [r10+0x28],7`(마지막 도발 찾기) → @1c9cce1 `mov r13,[r8+0x10]`(도발자) → `call [rbp+0x160]`(개체 얻기) → 사거리 `[rdi+0x4a8]` + goblin_rider 감산(@1c9cd52) 경로. 구 0x1bd7630 에는 종류 7 비교가 없다(`cckind.py old 7` = 0곳).
- AI: 0x1183bc0(ai_utils.rs:731 · NEW · W2/W4 몫) @1183d55 `cmp dword [rax+rdx],7` → 있으면 0(false) 반환. 같은 함수가 `bombardier_deployed` 효과·CC 종류 2~5 를 함께 본다. 하위 = #10 0x117feb0 · #72 0x1ffd370. 호출자 = big_plan battle 0xf2b2d0 · fight_model 0x1205e40/0x12184d0/0x1204170 · #60 0xf4dec0(line_defense·jungle) · utils 0x1224820.
- 그 밖 정적 전수(`cckind2.py`): 종류 7 비교는 handler 0xfacb00·0xfc83b0 · engage 0x115b6a0 · objective_handlers 0x1133080 · transfer team_plan 0x1707630 · utils 0x1180ec0 에도 있으나 원소 0x28 보폭 문맥이 아니어서 다른 열거형일 수 있다(미확인). .pdata 없는 잎 0x1b96e00(vtable 0x47a78e0 +0x68)은 「도발이 있으면 false, 종류 8 이 있으면 true」 판정.

### 3-2. 포지션 보너스 — 피해 추정기 0x1dd7fe0(구 0x1cfd270) · 0x1e305e0 · AI 빌더 #4
- 구 0x1cfd270: 관통(`[stats+0xa8]`/`[+0xb0]`)·계수(`[+0xd0]/[+0xd8]/[+0xe0]/[+0xf0]`)로 물리·마법 피해 추정.
- 신 0x1dd7fe0: 같은 관통 처리 뒤 물리·마법 원피해마다 `call 0x1e305e0`. 0x1e305e0 @1e306f0 `call [r13+0x60]` = 공격자 vtable(0x479e2e0)+0x60 → 0xf54060 = `[개체+0x760]·[+0x768]·[+0x770]` 3값 반환. @1e30713 `cmp dword [rbp+0xc8],0xf`(대상 종류 15) · `call [r13+0x68]`(팀 다름) 일 때만, 피해 종류 표(0x4802060): 종류0 → `+stat×A/1000` 후 ×(100+C)/100 · 종류1 → `+stat×A/1000` 후 ×(100+B)/100 · 종류2·3 → ×(100+B)/100. (A,B,C)=(+0x760,+0x768,+0x770). 번들 대응(추정): A=top_melee_max_hp_damage 10 · B=top_melee_skill_damage_bonus 10 / mid_skill_damage_bonus 12 · C=bottom_ranged_attack_damage_bonus 15.
- 호출자(0x1dd7fe0): action_score 0xf81080 · battle_common 0x1020cd0 · finish_race 0x1158970/0x115d7b0/0x1173180/0x11762c0 · fight_check 0x1162280 · rl 0x110f9f0 · score_parameter 0x1041b10 · buff_value 0x10cd9e0 · tower_discipline 0x1179840 · ai_utils 0x1184f70 등 — **AI 피해 예측 전반이 포지션 보너스를 반영**.
- AI 빌더 #4: 구 19b7140~ `call 0x1cfd270`(5곳) → 신 1b3f2e2~1b3f396 관통 인라인 + `call 0x1e305e0`(10곳). 0x64 20→59 · ÷100 상수 0→19.
- GameSetting: 새 u64 8개(=0x40)가 구 0x14c8~0x1500 사이에 끼어 뒤 필드가 Δ+0x40(게임 틱 0x1c48a60 `[rdx+0x1528]/[+0x1520]/[+0x1508]/[+0x1510]` → 0x1bdce00 `[rax+0x1568]/[+0x1560]/[+0x1548]/[+0x1550]` 같은 코드). jungle_hard_cc_cooldown_reduction·support_* 의 적용 지점은 찾지 못함(⑤).

### 3-3. 정글 이동속도 버프 삭제 (#5·#3·#66)
- 구 0x19e6050 @19e609d `mov eax,[rax+0x1530]; test eax,eax; je 끝`(jungle_move_speed_bonus) → 정글 포지션 챔피언에 이름 `jungle_move_speed`(17자) 효과를 붙였다 떼었다(@19e6398 lea "jungle_move_speed", @19e64d0 movabs "jungle_m"). 구 게임 틱 0x1c1ca30 @1c1d940 가 호출.
- 신: `xref.py new jungle_move_speed` = 설정 직렬화 3곳뿐, 즉치 `jungle_m` 0곳. 신 0x1ba2ab0 에 해당 호출 없음(delta `call 117bec0 1->0`).

### 3-4. 팀 전력 우위 계수 (#6·#63)
- 0x114c690(game.rs:252) @114c6d9~114c70e: 자기 팀 개체마다 `max(0,[+0x478]−[+0x8e8]) + [+0x8e0]×0x4b0 + 0x2198` 합(골드 잔액·레벨×1200·기본 8600 — 필드 뜻 추정) → `[game+0x260+팀×8]×2+100` % 가중 → 상대 팀 합과 비교 → @114c8fb `imul rax,r8,0x5dc`(1500) `/상대` `+0x3e8` · `cmp 0x578` 상한 1400. 우위가 아니면 1000.
- 0x1126a60 @1126d7b `mov ebx,0x3e8; cmp qword [rcx+0xe18],4; jb` → 4 이상이면 `call 0x114c690` → @112726e `imul rbx,rcx; …÷1000`: 아군 HP% 합 × 계수/1000. 구 0xeb0390 에는 없는 단계.

### 3-5. 아이템 계획기 (#81~#87)
- 0x1e3fce0(planner.rs:429, 칸 0~3 범위검사): 보정 `r15 = (x<50 ? 2 : 1)`, `x≥80 이면 0`(@1e3fe19~1e3fe30). 범주 후보 바이트 {1,5,3,7,9,0xb}(@1e3fe9f) 중 허용 마스크 0x555 에 든 것마다 `위협수[범주] − (기본(최소1)+r15)` 가 0 이상이면 후보, **가장 많이 넘친 범주** 선택(@1e3ff3e~). 칸 인자 `edx==4`(서포터 추정)면 역할 비트 7 → 0xc · 0x58 → 0xd, 아니면 두 위협 합 ≥ (x<50:5 / 50~79:4 / ≥80:3) 이면 0xc 아니면 0xd(@1e3ffc9~). x = 호출자가 주는 0~100 값(선수 능력치 추정).
- 0x1e30b80(planner.rs:336): 범주별로 아이템 종류(vt+0x98) == 1/2/3/4/5/6 · 태그(8·9·0xc·0xe) 일치하는 완성템(vt+0x70 ≥4) 탐색 → 다른 칸 같은 아이템 수 >1 이면 0xfe(=원래 계획) 반환(@1e31027 `cmp r8,1; ja`).
- 호출 계통: 0x1e42090/0x1e42960/0x1e42f30(위치정보 없음) ← 0x17ad860 ← 0x1e41a80 ← 훈련 UI·전략 UI / 0x1a8dae0 ← 0x35cbd80 ← logic\system\legacy.rs·solo_rank.rs. 구 sgd 학습 0x18cba80 의 호출자 0x2bd1200 도 legacy·solo_rank·worker 계통 → 같은 자리 교체로 본다(추정).

### 3-6. 그 밖 짝정정 근거 요약
- #2 `oldsib`: 신 0x11fd4d0 ↔ 구 0x113e900 r=1.000 · 구 0x1196870 ↔ 신 0x10c37b0 r=0.691(단 0x10c37b0 은 구 0xf2cc40 와 gmap 짝).
- #6 구 0xeb0390 ↔ 신 0x1126a60 r=0.663(gmap 은 구 0x1186160→0x1126a60 — 같은 꼴 다중 단형화라 1:1 아님). #7 구 0xfc50e0 ↔ 신 0x12b84e0 r=0.523.
- 챔피언 기술 짝(문자열 대조 `xref.py`): spellbreaker_ult_cast 구 0x1703100 ↔ 신 0x1d40c80 · plague_doctor 구 0x1c47120 ↔ 신 0x1ccc390 · crossbowman 구 0x1eddf30 ↔ 신 0x1cb0c50 · harpooner_ult_tension 구 0x1d84be0 ↔ 신 0x1cc8620 · harpooner_ult_hit 구 0x1d803a0 ↔ 신 0x1cc6590 · bard_ult 구 0x1abef70 ↔ 신 0x1625f50 · spirit_caller_ult 구 0x15ada80 ↔ 신 0x20e6d90.
- #24·#26 delta: `0x725f6e696c626f67` 0→15/0→4 · vcall +228→+2b8 · +220→+2b0 · 변위 0x588/0x598→0x610/0x620 — 공통원인 표 그대로. `cmp 3` 5→7·`0x35a4e9000`(=120000²) 6→2 는 인라인 복제 수 변화로 본다(추정 · W3 확인 권장).

## ④ 명세_074 정정 목록

| 구역 | 0.7.4 rva | 틀리게 된 문장 | 0.8.0b 사실 |
|---|---|---|---|
| 02_팀플랜 | eb0390 | 「오브젝트 지점 근처 아군 HP% 합 / 보이는 적 HP% 합」 | 후신 0x1126a60: `[ctx+0xe18]≥4` 이면 아군 합에 팀 전력 우위 계수(1000~1400‰, 0x114c690)를 곱한다 |
| 09_마무리경주 | fc50e0 | game_finish 「라인별 넥서스 공격 허용 판정」 위치 | 0x12b84e0(6565B)로 옮겨 감 + 보조 0x12b74f0·0x12b75f0(W2 상세) |
| 13_그밖 | 10df040 | world_gen 「월드 상황 요약(128B)」 짝 0x1cc8620 | 0x1cc8620 은 작살꾼 궁. 후신 미확정(후보 0xf4a840) |
| 07_행동점수_버프 | 1196870 | 짝 0x11fd4d0 | 0x11fd4d0 은 구 0x113e900 복제. 후신 미확정 |
| 14_공용헬퍼 | 117ef20 | 「사라짐」 | 0x1296ab0 로 그대로 있음(명령 동일) |
| 05_서브플랜 | 10076c0·10e0640 | vt 슬롯·개체 변위 숫자 | goblin_rider 사거리 감산이 붙고 슬롯 +0x228→+0x2b8 등(공통원인) — 판단 문장은 유효 |
| (피해 추정 공용 · 명세 밖) | 1cfd270 → 0x1dd7fe0 | (명세에 이 함수의 절이 있으면) 「관통·계수로 물리/마법 피해」 | 각 피해에 공격자 포지션 보너스(+0x760/+0x768/+0x770, 대상 종류 15·적 팀일 때) 추가 |

## ⑤ 남은 불확실

- 포지션 보너스 3값이 개체에 **어디서 써지는지**(스폰 시 설정 → +0x760) 못 찾음. `jungle_hard_cc_cooldown_reduction`·`support_buff/cc/heal_shield_bonus` 적용 지점도 미확인. → 개체 생성 함수의 memcpy 원본 구조체를 따라가거나 런타임에서 +0x760 쓰기 감시. 정적으로는 GameSetting serde visit_map(0x394e970) 의 최종 저장 변위표를 풀면 필드 변위가 나온다.
- 피해 종류 0/1/2/3 의 이름(평타·기술·궁·고정?)과 대상 종류 15 의 뜻 — `공식이름.md` 의 열거형과 대조 필요.
- 0x1126a60 의 문턱 `[ctx+0xe18]≥4` 가 무엇의 수인지(분·파괴한 탑 수 등) — ctx 구조체 정체 확인.
- 계획기 입력 x(50/80 문턱)의 정체 — 0x1e42090 의 인자 출처(선수 구조체 변위)를 따라가면 풀림.
- 짝 미확정: 구 0x1196870(#2) · 0x10df040(#25) · 0x1bfe030(#29) · 0x3510310(#31) · 신 0x117bec0(#5) 정체.
- game.rs 틱 3종(#66~68)·#64·#69 의 새 처리 각각의 뜻 — 토큰 차이만 확인, 줄별 해석 안 함.
- 종류 7 비교가 handler·engage·objective_handlers 에도 있는데 CC 목록 문맥인지 미확인(W1·W6 몫으로 넘김).

## ⑥ 모드 영향 + 새 전술 후보

**모드 영향**
- `tfm2_inhibitor` 매니페스트 `RVA_AI_BUILDER = 0x19b5420` → 신 **0x1b3d450**(EDITED · 18730B→21692B · 피해 식 변경). 재핀 필요.
- `tfm2_elemental_serpen` `MOBATICK_RVA = 0x1c1ca30` → 신 **0x1ba2ab0**(EDITED · 틱 구조 변경). 재핀 필요.
- 피해 추정 재현(완전 재구현 원칙)으로 구 0x1cfd270 를 Rust 로 옮긴 모드가 있으면 포지션 보너스 단계가 빠져 game≠mine 이 된다.
- 개체 구조체 새 필드: +0x760/+0x768/+0x770(포지션 보너스) · +0x750/+0x784(0x117feb0 이 읽음) · CC Vec +0x318 종류 7(도발).

**새 전술 후보**(유저가 조절하고 싶을 만한 상수)
1. 팀 전력 우위 계수 — 0x114c690: 레벨당 가치 1200(`imul …,0x4b0` @114c6fd/114c7c7) · 기본 8600(`0x2198`) · 기울기 1500(`0x5dc` @114c8fb) · 상한 1400‰(`0x578` @114c926) · 팀 버프 스택당 +2%(`lea rax,[rax*2+0x64]` @114c8c1). 0x1126a60 의 적용 시작 문턱 4(`cmp qword [rcx+0xe18],4` @1126d80). 기본값 = 위 그대로.
2. 아이템 계획기 반응 문턱 — 0x1e3fce0: 능력 구간 50·80(@1e3fe19/@1e3fe2c), 구간별 추가 필요 위협 수 2/1/0, 서포터 합 문턱 5/4/3(@1e3ffce~1e3ffdf). 같은 완성템 최대 개수 2(0x1e30b80 @1e31027).
3. 도발 대상 제외 스위치 — 0x1183bc0 @1183d55(종류 7 이면 false): 「도발당한 아군도 명령 대상에 넣기」 실험용.
4. 포지션 보너스의 AI 예측 반영 스위치 — 0x1dd7fe0 의 `call 0x1e305e0`(@1dd80b9·@1dd80d4): 끄면 AI 가 보너스를 모르는 채 판단(실험용).
