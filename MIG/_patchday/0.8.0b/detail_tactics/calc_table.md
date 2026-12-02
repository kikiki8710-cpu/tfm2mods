| 창 | 전술 | 추적기 | 신 후보 rva | 콜백 | 입력(창 시점) |
|---|---|---|---|---|---|
| `liner_roam_self_hp_41@0xe4b92f` | liner_roam_self_hp | LOGIC_CHANGED | 0xfb3c81 | `tactical_roam_self_hp` (extra_lane.rs) | Mem(6,0x620) · Mem(6,0x668) · rsi |
| `extra_c005@0xf76daa` | gank_travel_deadline | REG_RENAME | 0x1077c1f | `gank_deadline` (extra_lane.rs) | Mem(5,0x138) |
| `extra_c006@0xe79ceb` | battle_call_response_seconds | LOGIC_CHANGED | 0xfe33ab | `call_early` (extra_lane.rs) | rcx |
| `extra_c006@0xe795f2` | battle_call_response_seconds | LOGIC_CHANGED | 0xfe33ab | `call_diagnostic` (extra_lane.rs) | rcx |
| `extra_c006@0xe79750` | battle_call_response_seconds | REG_RENAME | 0xfe3532 | `call_general` (extra_lane.rs) | rax |
| `extra_c008@0xe4bd4e` | same_lane_gank_retry_seconds | LOGIC_CHANGED | 0xfb42cc | `same_lane_retry` (extra_lane.rs) | rax |
| `extra_c010@0x105daf2` | chase_speed_ratio | REG_RENAME | 0xf292c5 | `chase_ratio_rdx` (extra_combat.rs) | rdx |
| `extra_c010@0xed0862` | chase_speed_ratio | SAME | 0x1148b94 | `chase_ratio_rcx` (extra_combat.rs) | rcx |
| `extra_c011@0x10350ed` | tower_tank_hits | LOGIC_CHANGED | 0x11789b3 | `tower_hits` (extra_combat.rs) | rax |
| `extra_c019@0x1039916` | basic_trade_hp_divisor | SITE_MISSING | None | `trade_hp_divisor` (extra_combat.rs) | rcx |
| `extra_c020@0x11dab40` | support_cap_multiplier | LOGIC_CHANGED | 0xf83b36 | `heal_r8` (extra_combat.rs) | r8 · rcx |
| `extra_c020@0x11dab52` | support_cap_multiplier | LOGIC_CHANGED | 0xf83b4f | `shield_r8` (extra_combat.rs) | r8 |
| `extra_c020@0x11cdd9d` | support_cap_multiplier | LOGIC_CHANGED | 0xf735ee | `heal_rdx_rcx` (extra_combat.rs) | rcx · rdx |
| `extra_c020@0x11cddaf` | support_cap_multiplier | LOGIC_CHANGED | 0xf73607 | `shield_rcx` (extra_combat.rs) | rcx |
| `extra_c021@0x11db149` | buff_arrival_value_seconds | LOGIC_CHANGED | 0xf83fd8 | `buff_arrival_ticks` (extra_combat.rs) | rcx |
| `extra_c025@0xf75f09` | gank_reevaluate_seconds | REG_RENAME | 0x1076d75 | `gank_recheck` (extra_lane.rs) | rsi |
| `extra_c029@0xe4adae` | roam_retry_extra_seconds | LOGIC_CHANGED | 0xfb391f | `roam_extra` (extra_lane.rs) | rcx |
| `extra_c031@0x1129753` | structure_skill_bonus | REG_RENAME | 0x10fbb26 | `structure_rcx` (extra_ops.rs) | rcx |
| `extra_c031@0x11297b1` | structure_skill_bonus | REG_RENAME | 0x10fbb87 | `structure_rdx` (extra_ops.rs) | rdx |
| `extra_c033@0x105e898` | boss_respawn_wait_seconds | REG_RENAME | 0x129e438 | `respawn_seconds` (extra_ops.rs) | Mem2(15,8,0x12f8) |
| `extra_c033@0x1188ba5` | boss_respawn_wait_seconds | REG_RENAME | 0xf2a045 | `respawn_seconds` (extra_ops.rs) | Mem2(15,8,0x12f8) |
| `extra_c035@0x11176e1` | boss_poke_damage_factor | REG_RENAME | 0xf6de11 | `damage_increment` (extra_ops.rs) | rax |
| `extra_c035@0xfb256f` | boss_poke_damage_factor | LOGIC_CHANGED | 0x10c28f2 | `damage_increment` (extra_ops.rs) | rax |
| `extra_c035@0x111e586` | boss_poke_damage_factor | LOGIC_CHANGED | 0xf9d8b2 | `damage_increment` (extra_ops.rs) | rax |
| `extra_c035@0xfb4637` | boss_poke_damage_factor | LOGIC_CHANGED | 0x10d640c | `damage_increment` (extra_ops.rs) | rax |
| `extra_c037@0x1144ba2` | active_recall_slack_profile | LOGIC_CHANGED | 0x11bef06 | `finish_seconds3` (extra_ops.rs) | r15 |
| `extra_c037@0x1144b9d` | active_recall_slack_profile | SITE_MISSING | None | `finish_increment2` (extra_ops.rs) | r15 |
| `extra_c038@0x11a9174` | position_isolation_risk_percent | LOGIC_CHANGED | 0x12c2af4 | `isolated_percent` (extra_combat.rs) | rax |
| `extra_c039@0x11aaa50` | front_ally_risk_scale | REG_RENAME | 0x12c43b0 | `front_ally_distance_score` (extra_combat.rs) | rax |
| `extra_c041@0x11aeb4b` | wave_position_risk_divisor | SAME | 0x12c8b4e | `wave_risk_divisor` (extra_combat.rs) | r13 |
| `extra_c045@0xf792b2` | camp_time_margin_profile | REG_RENAME | 0x107a052 | `camp_survival_margin` (extra_ops.rs) | Mem(5,-0x10) |
| `extra_c045@0xf797f9` | camp_time_margin_profile | REG_RENAME | 0x107a58b | `camp_survival_margin` (extra_ops.rs) | Mem(5,-0x10) |
| `extra_c045@0xf79b12` | camp_time_margin_profile | SAME | 0x107a8e2 | `camp_arrival_margin` (extra_ops.rs) | rcx |
| `extra_c048@0x10ca59f` | battle_risk_retreat_threshold | LOGIC_CHANGED | 0xf68653 | `risk_retreat_pressure` (extra_combat.rs) | rax |
| `extra_c049@0x11d8f1f` | unseen_self_risk_divisor | LOGIC_CHANGED | 0xf81c35 | `unseen_risk_divisor` (extra_combat.rs) | rdi |
| `extra_c050@0x10cac75` | battle_reposition_distance_scale | LOGIC_CHANGED | 0xf68d1d | `relocate_mid_result` (extra_combat.rs) | rcx · rdx |
| `extra_c050@0x10cac7d` | battle_reposition_distance_scale | LOGIC_CHANGED | 0xf68d25 | `relocate_outer_result` (extra_combat.rs) | rcx · rdx |
| `extra_c051@0xf0da83` | candidate_move_budget_margin | LOGIC_CHANGED | 0x12a2cc8 | `candidate_move_budget_rcx` (extra_combat.rs) | rcx |
| `extra_c051@0xf0df8c` | candidate_move_budget_margin | REG_RENAME | 0x12a3088 | `candidate_move_budget` (extra_combat.rs) | rax |
| `extra_c051@0xf0e11c` | candidate_move_budget_margin | REG_RENAME | 0x12a325e | `candidate_move_budget` (extra_combat.rs) | rax |
| `extra_c052@0x11d9981` | forward_damage_credit_percent | LOGIC_CHANGED | 0xf826e0 | `forward_credit_percent` (extra_combat.rs) | rdi |
| `extra_c053@0x1019896` | battle_move_candidate_penalty | REG_RENAME | 0xfa2d67 | `move_penalty_result` (extra_combat.rs) | r12 |
| `extra_c054@0x11b6511` | lane_attack_move_allowance | SAME | 0x12d0457 | `lane_range_a` (extra_lane.rs) | rdx |
| `extra_c054@0xf3f63f` | lane_attack_move_allowance | LOGIC_CHANGED | 0x11e9ddb | `lane_range_b` (extra_lane.rs) | rbx |
| `extra_c054@0x1119201` | lane_attack_move_allowance | SAME | 0x10d5433 | `lane_range_c` (extra_lane.rs) | r14 |
| `extra_c058@0xf8f256` | lane_call_travel_seconds | REG_RENAME | 0x125d254 | `lane_call_cap` (extra_lane.rs) | Mem2(7,8,0x12f8) |
| `extra_c058@0xe7a450` | lane_call_travel_seconds | REG_RENAME | 0xfe4110 | `lane_call_deadline_half` (extra_lane.rs) | rax |
| `extra_c060@0xec6710` | mia_notice_caution_profile | REG_RENAME | 0x113ee03 | `mia_global` (extra_lane.rs) | rcx |
| `extra_c060@0xec673c` | mia_notice_caution_profile | REG_RENAME | 0x113ee2e | `mia_memory` (extra_lane.rs) | rcx · rdx |
| `extra_c061@0xe771c2` | relay_undying_limit_centiseconds | SITE_MISSING | 0xfe0d75 | `relay_limit` (extra_lane.rs) | Mem(9,0x12f8) |
| `extra_n006@0xf8ba45` | camp_deadline_arrival_seconds | REG_RENAME | 0x1095f75 | `ops_camp_tps` (verified_candidates.rs) | Mem(1,0x12f8) |
| `extra_n007@0xfc49bd` | enemy_base_allies_radius | SITE_MISSING | 0x12b7dcd | `ops_gather_square` (verified_candidates.rs) | Mem(2,crate::micro::CACHE_CHAMP+slot) · Mem(2,crate::micro::CACHE_PLAYER+slot) · Stack(0x30) · StackMem(0x30,0x820) · StackMem(0x30,0x8b0) · r9 |
| `extra_n009@0x110aac8` | tracked_target_chase_bonus | SAME | 0xfa4aa2 | `combat_rsi_add` (verified_candidates.rs) | r12 |
| `extra_e002@0x10242a5` | weak_team_finish_caution | REG_RENAME | 0x1163645 | `finish_caution_scale` (extra_ops.rs) | rcx |

창×콜백 127 · 입력 없는 순수 콜백 73(표 제외)
