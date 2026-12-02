# 상세전술 0.7.4→0.8.0b 전술 분류 (track × aiwide 원문 · 자동 생성 classify.py)

| 분류 | 전술 | 그중 화면 표시 |
|---|---:|---:|
| PORT(자동) | 22 | 18 |
| RE(owner 행동변화) | 38 | 21 |
| RE(자리 재탐색) | 7 | 5 |
| 검토(로직 의심) | 10 | 9 |
| 검토(주체 재지정) | 27 | 10 |

| # | 전술 | 탭 | 표시 | 추적기 | 창 | 분류 | owner 구→신(Location) | 원문 행동변화 근거 |
|---|---|---|---|---|---|---|---|---|
| 0 | 본진 위협 중 후퇴 체력(%) `combat_retreat_hp` | 전투·생존 | O | SAME | 3 SAME3 | PORT(자동) | 11cb020→f707d0(IDENTICAL) · 11d3850→f7c1e0(IDENTICAL) |  |
| 4 | 수적 열세 후퇴 가중치 `crowd_retreat_weight` | 전투·생존 | O | SAME | 1 SAME1 | PORT(자동) | 11cb020→f707d0(IDENTICAL) |  |
| 15 | 챔피언 공격 시 미니언 피해 민감도(%) `minion_damage_ratio` | 라인·이동 | O | SAME | 4 SAME4 | PORT(자동) | 11b31d0→12cd0a0(None) |  |
| 17 | 라인 기회 — 건강 아군 최소(명) `lane_opportunity_own_min` | 라인·이동 | O | SAME | 1 SAME1 | PORT(자동) | 104eb60→114eb80(SHIFTED(opportunities.rs+0, simulation.rs-74)) |  |
| 18 | 서폿 라인 미니언 처리 금지 `support_minion_block` | 라인·이동 | O | SAME | 1 SAME1 | PORT(자동) | 11b5da0→12cfb50(IDENTICAL) |  |
| 21 | 로밍 대상 라인 — 건강 아군 기준(%) `liner_roam_lane_healthy_hp` | 갱·로밍 | O | SAME | 5 SAME5 | PORT(자동) | e87e90→ff1ed0(SHIFTED(scene_feedback.rs+227, simulation.rs-74)) |  |
| 23 | 위험 구역 비켜 걷기 여유 `hazard_avoid_padding` | 라인·이동 | O | SAME | 1 SAME1 | PORT(자동) | fcb630→103f2a0(IDENTICAL) |  |
| 26 | 타워 아래 추격 내 체력(%) `tower_chase_own_hp` | 푸시·타워 | O | SAME | 3 SAME3 | PORT(자동) | 1170a10→1227500(SHIFTED(local.rs+0, fight_model.rs+147)) |  |
| 28 | 기지 방어 중 후퇴 체력(%) `base_defense_hold_retreat_hp` | 기지 방어 | O | SAME | 1 SAME1 | PORT(자동) | 1129890→11f09e0(SHIFTED(defense_nexus.rs+0, entity.rs+146)) |  |
| 29 | 넥서스 위험 체력(%) `base_defense_hold_nexus_hp` | 기지 방어 | O | SAME | 2 SAME2 | PORT(자동) | 1129890→11f09e0(SHIFTED(defense_nexus.rs+0, entity.rs+146)) |  |
| 30 | 기지 방어 미니언 피해율 문턱(%) `base_defense_hold_dmg_ratio` | 기지 방어 | O | SAME | 1 SAME1 | PORT(자동) | 1129890→11f09e0(SHIFTED(defense_nexus.rs+0, entity.rs+146)) |  |
| 31 | 도주 중 저체력 군중제어 가산점 `lowhp_ult_bonus_low` | 전투·생존 | O | SAME | 1 SAME1 | PORT(자동) | 1045a20→101aa40(SHIFTED(battle_common.rs+6, simulation.rs-74)) |  |
| 44 | 근접 아군 연계 거리 여유 `near_ally_link_margin` | None | - | SAME | 1 SAME1 | PORT(자동) | 1057dc0→f23b70(SHIFTED(ai_utils.rs+121, battle.rs+567)) |  |
| 52 | 다른 라인 붕괴 경계 `other_lane_collapse_profile` | None | - | SAME | 6 SAME6 | PORT(자동) | 104d3b0→114d6f0(SHIFTED(opportunities.rs+0, simulation.rs-74)) |  |
| 68 | 라인 웨이브 위치 위험 할인(분모) `wave_position_risk_divisor` | None | - | SAME | 1 SAME1 | PORT(자동) | 11ad540→12c7540(EDITED) |  |
| 70 | 조기 갱 대상 최소 체력 `early_gank_target_min_hp` | None | - | SAME | 2 SAME2 | PORT(자동) | eecb90→1106d80(SHIFTED(+49)) |  |
| 88 | 구매 귀환 최소 도보시간(틱) `purchase_recall_walk_ticks` | 라인·이동 | O | SAME | 2 SAME2 | PORT(자동) | 1039bc0→117f9f0(IDENTICAL) |  |
| 89 | 구매 귀환 위협 반경 `purchase_recall_threat_radius` | 라인·이동 | O | SAME | 1 SAME1 | PORT(자동) | 1039bc0→117f9f0(IDENTICAL) |  |
| 90 | 구매 귀환 위협 기억 `purchase_recall_threat_memory` | 라인·이동 | O | SAME | 1 SAME1 | PORT(자동) | 1039bc0→117f9f0(IDENTICAL) |  |
| 96 | 등록 추적대상의 사거리 밖 추격 가산 `tracked_target_chase_bonus` | 전투·생존 | O | SAME | 1 SAME1 | PORT(자동) | 1109bc0→fa3b70(SHIFTED(-14)) |  |
| 97 | 챔피언 대상 궁극기 낭비 억제 감점 `champion_ultimate_waste_penalty` | 전투·생존 | O | SAME | 2 SAME2 | PORT(자동) | 1109bc0→fa3b70(SHIFTED(-14)) |  |
| 98 | 라인 기회 상대 수 상한 `lane_opportunity_enemy_limit` | 라인·이동 | O | SAME | 0  | PORT(자동) |  |  |
| 3 | 라인 후퇴 점수 문턱 `lane_retreat_final` | 라인·이동 | O | LOGIC_CHANGED | 2 LOGI2 | RE(owner 행동변화) | 113a600→11f7c20(EDITED(시프트 갈림)) · 113cb40→11fb650(EDITED) | W6.md:39 |
| 7 | 본진 위협 중 위험 무시 체력(%) `self_risk_ignore_hp` | 전투·생존 | O | LOGIC_CHANGED | 2 LOGI1,SAME1 | RE(owner 행동변화) | 11c9920→f6ef90(SHIFTED(action_score.rs+0, simulation.rs-74)) · 11d86e0→f81400(EDITED) | W4.md:13 W4.md:324 |
| 10 | 갱 포기 체력(%) `gank_abort_hp` | 갱·로밍 | O | LOGIC_CHANGED | 2 LOGI2 | RE(owner 행동변화) | f7e4a0→1246ca0(EDITED) | W6.md:15 |
| 11 | 로밍 중 내 라인 포탑 공격받으면 중단 `gank_abort_tower` | 갱·로밍 | O | LOGIC_CHANGED | 1 LOGI1 | RE(owner 행동변화) | f7e4a0→1246ca0(EDITED) | W6.md:15 |
| 20 | 로밍 최소 자기 체력(%) `liner_roam_self_hp` | None | - | LOGIC_CHANGED | 2 LOGI2 | RE(owner 행동변화) | e44c70→facb00(EDITED) | W1.md:16 |
| 22 | 로밍 팀 콜 확률(/1000) `liner_roam_call_chance` | None | - | LOGIC_CHANGED | 1 LOGI1 | RE(owner 행동변화) | e44c70→facb00(EDITED) | W1.md:16 |
| 24 | 교전 뒤 푸시 시작 최소 인원(명) `push_sustain_min_healthy` | 푸시·타워 | O | LOGIC_CHANGED | 1 LOGI1 | RE(owner 행동변화) | ebc550→1133080(EDITED) | W6.md:102 |
| 25 | 교전 뒤 푸시 시작 인원 여유(명) `push_sustain_margin` | 푸시·타워 | O | LOGIC_CHANGED | 1 LOGI1 | RE(owner 행동변화) | ebc550→1133080(EDITED) | W6.md:102 |
| 27 | 기지 방어 출동 기준 적 미니언 수 `base_defense_min_enemies` | 기지 방어 | O | SITE_MISSING | 3 SITE3 | RE(owner 행동변화) | fcfb40→10137d0(SHIFTED(+42)) | W1.md:24 W1.md:68 |
| 33 | 픽오프 저체력 기준(%) `pickoff_hp_bands` | None | - | OWNER_MISSING | 2 OWNE2 | RE(owner 행동변화) | 104f070→(None) | W6.md:102 |
| 35 | 갱 도착 전 라인 선공 `pre_gank_engage_profile` | None | - | SITE_MISSING | 6 SITE6 | RE(owner 행동변화) | e6e090→fd7970(EDITED) | W1.md:24 |
| 37 | 교전 콜 응답 시간 `battle_call_response_seconds` | None | - | LOGIC_CHANGED | 3 LOGI2,REG_1 | RE(owner 행동변화) | e78f90→fe2c10(SHIFTED(engage.rs+132, signal.rs+0, simulation.rs-74, utils.rs+0)) | W1.md:46 |
| 38 | 오브젝트 전력 보완값 `objective_power_allowance` | None | - | SITE_MISSING | 2 SITE2 | RE(owner 행동변화) | ea6240→1121b30(SHIFTED(+121)) | W4.md:42 W6.md:94 |
| 39 | 같은 라인 갱 재시도 `same_lane_gank_retry_seconds` | None | - | LOGIC_CHANGED | 1 LOGI1 | RE(owner 행동변화) | e44c70→facb00(EDITED) | W1.md:16 |
| 42 | 처치 가산점 상한 `kill_bonus_cap` | 전투·생존 | O | SITE_MISSING | 6 SITE6 | RE(owner 행동변화) | 11cef10→f76cb0(EDITED) | W4.md:12 W4.md:316 |
| 45 | 라인 공격 위험 허용치(%) `line_defense_approval_profile` | 라인·이동 | O | REG_RENAME | 3 REG_3 | RE(owner 행동변화) | eff7b0→11bf140(SHIFTED(line_defense.rs+7, entity.rs+146)) | W3.md:49 |
| 46 | 기지 교전 콜 허용 폭 `base_battle_call_range` | None | - | LOGIC_CHANGED | 1 LOGI1 | RE(owner 행동변화) | e6e090→fd7970(EDITED) | W1.md:24 |
| 47 | 집중 대상 따르기 최소 인원(명) `shared_battle_role_markers` | 갱·로밍 | O | SITE_MISSING | 1 SITE1 | RE(owner 행동변화) | e6c4c0→fa87f0(EDITED) | W1.md:23 W1.md:50 |
| 48 | 기본공격 교환 체력 여유(분모) `basic_trade_hp_divisor` | None | - | SITE_MISSING | 1 SITE1 | RE(owner 행동변화) | 1039620→117d680(SHIFTED(+173)) | U2.md:22 U2.md:97 W3.md:12 W3.md:18 |
| 49 | 회복·실드 평가 허용 배수 `support_cap_multiplier` | 위치·기술 | O | LOGIC_CHANGED | 4 LOGI4 | RE(owner 행동변화) | 11cda80→f73280(EDITED) · 11d86e0→f81400(EDITED) | W4.md:11 W4.md:13 W4.md:305 W4.md:324 |
| 50 | 지원 기술 도착 가치 기간(초) `buff_arrival_value_seconds` | None | - | LOGIC_CHANGED | 1 LOGI1 | RE(owner 행동변화) | 11d86e0→f81400(EDITED) | W4.md:13 W4.md:324 |
| 55 | 매복 교전 대상 반경 `ambush_engage_radius` | None | - | LOGIC_CHANGED | 2 LOGI1,SAME1 | RE(owner 행동변화) | 112c120→12e2d90(EDITED) · eea2a0→1104030(SHIFTED(+26)) | W3.md:14 |
| 57 | 로밍 재시도 추가 간격 `roam_retry_extra_seconds` | None | - | LOGIC_CHANGED | 1 LOGI1 | RE(owner 행동변화) | e44c70→facb00(EDITED) | W1.md:16 |
| 64 | 마무리 전략의 귀환 종료 여유(초) `active_recall_slack_profile` | None | - | SITE_MISSING | 2 LOGI1,SITE1 | RE(owner 행동변화) | 1144a30→11bed70(IDENTICAL) | W6.md:103 |
| 69 | 이동기 절약 보행 여유(틱) `movement_skill_period_margin` | 위치·기술 | O | SITE_MISSING | 4 SITE4 | RE(owner 행동변화) | f46360→104ba30(IDENTICAL) · f5d920→1060500(IDENTICAL) | W5.md:39 W5.md:48 |
| 73 | 시야 밖 자기 위험 할인(분모) `unseen_self_risk_divisor` | None | - | LOGIC_CHANGED | 1 LOGI1 | RE(owner 행동변화) | 11d86e0→f81400(EDITED) | W4.md:13 W4.md:324 |
| 75 | 챔피언 공격 후보 이동 여유(틱) `candidate_move_budget_margin` | 위치·기술 | O | LOGIC_CHANGED | 3 LOGI1,REG_2 | RE(owner 행동변화) | f0d850→12a2910(SHIFTED(fight_check.rs+42, entity.rs+146)) | W2.md:60 |
| 76 | 전진 후 피해 상쇄 비율(%) `forward_damage_credit_percent` | None | - | LOGIC_CHANGED | 1 LOGI1 | RE(owner 행동변화) | 11d86e0→f81400(EDITED) | W4.md:13 W4.md:324 |
| 77 | 압박 유지 시 도망 감점 `battle_move_candidate_penalty` | 전투·생존 | O | REG_RENAME | 2 SAME1,REG_1 | RE(owner 행동변화) | 1019740→fa2c20(IDENTICAL) · 1109bc0→fa3b70(SHIFTED(-14)) | W3.md:38 |
| 78 | 라인 공격 접근 여유(틱) `lane_attack_move_allowance` | 라인·이동 | O | LOGIC_CHANGED | 3 SAME2,LOGI1 | RE(owner 행동변화) | 1118c70→10d4ea0(SHIFTED(+17)) · 11b6130→12cfee0(SHIFTED(lane_minion.rs+0, entity.rs+146)) · f3eb40→11e9220(EDITED) | W3.md:18 W9a.md:27 |
| 81 | 라인 수적우세 확정 신중도 `lane_superiority_profile` | None | - | LOGIC_CHANGED | 3 LOGI3 | RE(owner 행동변화) | eb7cd0→112e420(EDITED) | W6.md:101 |
| 84 | 운영 신호 불사 잔여 허용 `relay_undying_limit_centiseconds` | None | - | SITE_MISSING | 1 SITE1 | RE(owner 행동변화) | e76fa0→fe0b40(SHIFTED(+8)) | W1.md:43 |
| 86 | 선두 아군 미니언 대기 거리 `lane_wait_front_minion_distance` | 라인·이동 | O | REG_RENAME | 2 REG_2 | RE(owner 행동변화) | 112e320→10fc140(SHIFTED(line_wait.rs+9, map_def.rs+0, utils.rs+0)) | W3.md:158 |
| 92 | 지원 기술 평가 0 감점 `support_zero_net_penalty` | 라인·이동 | O | LOGIC_CHANGED | 2 LOGI2 | RE(owner 행동변화) | 11cda80→f73280(EDITED) · 11d86e0→f81400(EDITED) | W4.md:11 W4.md:13 W4.md:305 W4.md:324 |
| 95 | 강 건너 매복 경유 거리 `ambush_wait_accept_radius` | 갱·로밍 | O | LOGIC_CHANGED | 2 LOGI2 | RE(owner 행동변화) | 112c120→12e2d90(EDITED) | W3.md:14 |
| 101 | 판단력 낮을 때 마무리 신중도(%) `weak_team_finish_caution` | 푸시·타워 | O | REG_RENAME | 2 REG_2 | RE(owner 행동변화) | 1024160→1163500(None) | W2.md:214 |
| 102 | 적 접근 시 교전 요청 거리(%) `enemy_approach_engage_range` | 전투·생존 | O | LOGIC_CHANGED | 11 LOGI11 | RE(owner 행동변화) | e6e090→fd7970(EDITED) | W1.md:24 |
| 103 | 솔로킬 시도 시 적 확인 거리(%) `pre_gank_enemy_check_range` | 갱·로밍 | O | LOGIC_CHANGED | 2 LOGI2 | RE(owner 행동변화) | e6e090→fd7970(EDITED) | W1.md:24 |
| 5 | 도주 중 궁극기 사용 체력(%) `combat_avoid_hp` | 전투·생존 | O | SITE_MISSING | 1 SITE1 | RE(자리 재탐색) | 10c9d20→f67fe0(EDITED) |  |
| 14 | 정글링 중단 체력(%) `jungle_stop_hp` | 정글 | O | SITE_MISSING | 4 SITE4 | RE(자리 재탐색) | f8ef60→10998c0(SHIFTED(+13)) |  |
| 19 | 원딜·서폿 짝 동행 확인 `bot_duo_partner` | 라인·이동 | O | SITE_MISSING | 1 SITE1 | RE(자리 재탐색) | f8f1d0→125d1e0(SHIFTED(+408)) |  |
| 34 | 추격 중 포탑에 맞았을 때 후퇴 체력(%) `structure_retreat_keep_hp` | None | - | OWNER_MISSING | 1 OWNE1 | RE(자리 재탐색) | f828f0→(None) |  |
| 62 | 보스 사냥 재배치 개선값 `boss_reposition_improvement` | 오브젝트 | O | SITE_MISSING | 1 SITE1 | RE(자리 재탐색) | 100dc30→11e3700(EDITED) |  |
| 87 | 서폿 로밍 원딜 최소 체력 `support_roam_adc_min_hp` | None | - | SITE_MISSING | 1 SITE1 | RE(자리 재탐색) | e87020→ff16c0(EDITED) |  |
| 94 | 넥서스 끝내기 아군 집결 반경 `enemy_base_allies_radius` | 갱·로밍 | O | SITE_MISSING | 1 SITE1 | RE(자리 재탐색) | fc4970→12b7d80(SHIFTED(game_finish.rs+182, simulation.rs-74)) |  |
| 1 | 포탑 위험 피하기 체력(%) `line_chase_retreat_hp` | 전투·생존 | O | LOGIC_CHANGED | 2 REG_1,LOGI1 | 검토(로직 의심) | 10343e0→10d0400(IDENTICAL) |  |
| 6 | 도주 중 궁극기 사용 인원 차(명) `combat_avoid_count_margin` | 전투·생존 | O | LOGIC_CHANGED | 1 LOGI1 | 검토(로직 의심) | 10c9d20→f67fe0(EDITED) |  |
| 8 | 눈에 띈 적 갱 시작 체력(%) `jg_gank_hp_start` | 정글 | O | LOGIC_CHANGED | 2 LOGI2 | 검토(로직 의심) | f75eb0→1076d20(SHIFTED(passive_jungle.rs-7, map_def.rs+0)) |  |
| 9 | 갱 출발 최소 체력(%) `jg_gank_hp_floor` | 정글 | O | LOGIC_CHANGED | 2 LOGI1,REG_1 | 검토(로직 의심) | f75eb0→1076d20(SHIFTED(passive_jungle.rs-7, map_def.rs+0)) |  |
| 41 | 타워 탱킹 필요 체력(타) `tower_tank_hits` | 푸시·타워 | O | LOGIC_CHANGED | 1 LOGI1 | 검토(로직 의심) | 1034b80→1178450(SHIFTED(local.rs+0, tower_discipline.rs+107, simulation.rs-74)) |  |
| 63 | 보스 견제 예상피해 가중치 `boss_poke_damage_factor` | None | - | LOGIC_CHANGED | 4 REG_1,LOGI3 | 검토(로직 의심) | 1117330→f6d9d0(SHIFTED(epic_poke.rs+0, entity.rs+146)) · 111d9b0→f9cc70(SHIFTED(epic_poke.rs+0, entity.rs+146)) · fb21a0→10c24a0(SHIFTED(serpen_poke.rs+0, entity.rs+146)) · fb3aa0→10d5840(SHIFTED(serpen_poke.rs+0, entity.rs+146)) |  |
| 65 | 고립 위치 위험 가산(%) `position_isolation_risk_percent` | 위치·기술 | O | LOGIC_CHANGED | 1 LOGI1 | 검토(로직 의심) | 11a0d70→12bacf0(EDITED) |  |
| 66 | 튼튼한 아군보다 앞섬 억제(%) `front_ally_risk_scale` | 위치·기술 | O | LOGIC_CHANGED | 3 REG_2,LOGI1 | 검토(로직 의심) | 11a0d70→12bacf0(EDITED) |  |
| 72 | 교전 위험 후퇴 문턱 `battle_risk_retreat_threshold` | 전투·생존 | O | LOGIC_CHANGED | 3 LOGI3 | 검토(로직 의심) | 10c9d20→f67fe0(EDITED) |  |
| 74 | 교전 재배치 거리 폭(%) `battle_reposition_distance_scale` | 위치·기술 | O | LOGIC_CHANGED | 7 LOGI7 | 검토(로직 의심) | 10c9d20→f67fe0(EDITED) |  |
| 2 | 포탑에 맞은 뒤 위험 피하기 체력(%) `line_chase_target_guard_hp` | 전투·생존 | O | REG_RENAME | 1 REG_1 | 검토(주체 재지정) | 10343e0→10d0400(IDENTICAL) |  |
| 12 | 갱 콜 수락 최소 체력(%) `gank_call_accept_hp` | 갱·로밍 | O | REG_RENAME | 1 REG_1 | 검토(주체 재지정) | e79fb0→fe3c70(IDENTICAL) |  |
| 13 | 상대 정글 매복 안전 반경 `jungle_safe_radius` | 정글 | O | REG_RENAME | 1 REG_1 | 검토(주체 재지정) | f8dd60→10983a0(SHIFTED(+13)) |  |
| 16 | 라인 배정 체력(%) `lane_assign_hp` | 라인·이동 | O | REG_RENAME | 1 REG_1 | 검토(주체 재지정) | 11379b0→f651c0(IDENTICAL) |  |
| 32 | 갱 콜 수락 난수 `gank_call_rng` | None | - | REG_RENAME | 1 REG_1 | 검토(주체 재지정) | e79fb0→fe3c70(IDENTICAL) |  |
| 36 | 정글 갱 이동 기한 `gank_travel_deadline` | None | - | REG_RENAME | 1 REG_1 | 검토(주체 재지정) | f75eb0→1076d20(SHIFTED(passive_jungle.rs-7, map_def.rs+0)) |  |
| 40 | 추격 속도비 기준(10분율) `chase_speed_ratio` | None | - | REG_RENAME | 2 REG_1,SAME1 | 검토(주체 재지정) | 105adb0→f267f0(IDENTICAL) · ecdb10→1146060(IDENTICAL) |  |
| 43 | 아군 간격 반경 `ally_spacing_radius` | None | - | REG_RENAME | 5 REG_5 | 검토(주체 재지정) | 1016910→f9fbe0(IDENTICAL) |  |
| 51 | 푸시 개시 기본 점수 `push_start_base` | None | - | REG_RENAME | 1 REG_1 | 검토(주체 재지정) | 104da90→114ddd0(SHIFTED(opportunities.rs+0, simulation.rs-74)) |  |
| 53 | 갱·매복 결정 뒤 쉬는 시간(초) `gank_reevaluate_seconds` | 갱·로밍 | O | REG_RENAME | 1 REG_1 | 검토(주체 재지정) | f75eb0→1076d20(SHIFTED(passive_jungle.rs-7, map_def.rs+0)) |  |
| 54 | 갱 후보 인원 여유 `gank_candidate_margin` | None | - | REG_RENAME | 1 REG_1 | 검토(주체 재지정) | f75eb0→1076d20(SHIFTED(passive_jungle.rs-7, map_def.rs+0)) |  |
| 56 | 오브젝트 전 라인 압박 문턱 `objective_lane_pressure_profile` | None | - | REG_RENAME | 9 REG_9 | 검토(주체 재지정) | ed8960→1232d20(IDENTICAL) |  |
| 58 | 방어 계획 이탈 체력(%) `defense_leave_hp` | None | - | REG_RENAME | 2 REG_2 | 검토(주체 재지정) | fd43c0→1015d80(IDENTICAL) |  |
| 59 | 구조물 기술 후보 가산 `structure_skill_bonus` | None | - | REG_RENAME | 2 REG_2 | 검토(주체 재지정) | 11295a0→10fb970(SHIFTED(+2)) |  |
| 60 | 에픽 최종 아군 인원 문턱 `epic_final_allies_min` | None | - | REG_RENAME | 1 REG_1 | 검토(주체 재지정) | fd9540→122ca10(SHIFTED(epic.rs+0, simulation.rs-74)) |  |
| 61 | 보스 리스폰 대기(초) `boss_respawn_wait_seconds` | None | - | REG_RENAME | 2 REG_2 | 검토(주체 재지정) | 105e6f0→129e290(IDENTICAL) · 1188a00→f29ea0(IDENTICAL) |  |
| 67 | 교전 기술 안전 거리 여유 `battle_skill_safety_margin` | None | - | REG_RENAME | 4 REG_4 | 검토(주체 재지정) | 11aef10→12c8f20(SHIFTED(+22)) |  |
| 71 | 캠프 경쟁 시간 여유(%) `camp_time_margin_profile` | None | - | REG_RENAME | 3 REG_2,SAME1 | 검토(주체 재지정) | f78d20→1079ab0(IDENTICAL) |  |
| 79 | 라인 방어 지원 인원 여유 `lane_defense_support_margin` | None | - | REG_RENAME | 1 REG_1 | 검토(주체 재지정) | 10e6720→10d27a0(SHIFTED(ai_utils.rs+0, simulation.rs-74)) |  |
| 80 | 라인 교환 시간 우위 `lane_exchange_advantage_ticks` | None | - | REG_RENAME | 1 REG_1 | 검토(주체 재지정) | 1147e80→f86680(SHIFTED(lane_ops.rs-2, map_def.rs+0)) |  |
| 82 | 라인 갱 콜 이동 상한 `lane_call_travel_seconds` | None | - | REG_RENAME | 2 REG_2 | 검토(주체 재지정) | e79fb0→fe3c70(IDENTICAL) · f8f1d0→125d1e0(SHIFTED(+408)) |  |
| 83 | 실종 알림 신중도 `mia_notice_caution_profile` | 라인·이동 | O | REG_RENAME | 4 REG_4 | 검토(주체 재지정) | ec3730→113bd20(SHIFTED(stdio.rs+0, team_plan.rs+72, audit.rs+1, entity.rs+146, jungle.rs+0, map_def.rs+0, utils.rs+0)) |  |
| 85 | 갱 후보 포탑·웨이브 경계 `gank_lane_tower_wave_profile` | None | - | REG_RENAME | 4 REG_4 | 검토(주체 재지정) | f77410→1078250(SHIFTED(passive_jungle.rs-7, simulation.rs-74)) |  |
| 91 | 같은라인 동료 근접반경 `same_lane_partner_radius` | 라인·이동 | O | REG_RENAME | 5 REG_5 | 검토(주체 재지정) | ef6250→118b780(SHIFTED(+4)) |  |
| 93 | 캠프 재생성 전 갱·귀환 검토 여유(초) `camp_deadline_arrival_seconds` | 정글 | O | REG_RENAME | 1 REG_1 | 검토(주체 재지정) | f8b7a0→1095cd0(SHIFTED(passive_jungle.rs+33, team_plan.rs+0, utils.rs+0)) |  |
| 99 | 투사체 도달 예측 단축(틱) `skill_arrival_prediction_margin` | 위치·기술 | O | REG_RENAME | 1 REG_1 | 검토(주체 재지정) | 10422f0→11893b0(SHIFTED(cast.rs+1, utils.rs+0)) |  |
| 100 | 넥서스 직행 거리(%) `nexus_finish_start_range` | 푸시·타워 | O | REG_RENAME | 2 REG_2 | 검토(주체 재지정) | eaa1f0→111f5f0(SHIFTED(+464)) |  |
