| 창 | 전술 | 추적기 | 신 후보 rva | 콜백 | 입력(창 시점) |
|---|---|---|---|---|---|
| `liner_roam_self_hp_41@0xfb3d45` | liner_roam_self_hp | LOGIC_CHANGED | 0xf9ecc3 | `tactical_roam_self_hp` (extra_lane.rs) | Mem(14,0x6a8) · Mem(14,0x6f0) · r14 |
| `extra_c005@0x1077c1f` | gank_travel_deadline | LOGIC_CHANGED | 0x127cfac | `gank_deadline` (extra_lane.rs) | rdi |
| `extra_c006@0xfe31b4` | battle_call_response_seconds | LOGIC_CHANGED | 0xfc123b | `call_early` (extra_lane.rs) | rcx |
| `extra_c006@0xfe33ab` | battle_call_response_seconds | LOGIC_CHANGED | 0xfc14fd | `call_diagnostic` (extra_lane.rs) | rcx |
| `extra_c006@0xfe3532` | battle_call_response_seconds | SITE_MISSING | None | `call_general` (extra_lane.rs) | rax |
| `extra_c008@0xfb3922` | same_lane_gank_retry_seconds | LOGIC_CHANGED | 0xf9f51e | `same_lane_retry` (extra_lane.rs) | rax |
| `extra_c010@0xf292c5` | chase_speed_ratio | OWNER_MISSING | None | `chase_ratio_rdx` (extra_combat.rs) | rdx |
| `extra_c010@0x1148b94` | chase_speed_ratio | OWNER_MISSING | None | `chase_ratio_rcx` (extra_combat.rs) | rcx |
| `extra_c011@0x11789b3` | tower_tank_hits | SAME | 0xf78613 | `tower_hits` (extra_combat.rs) | rax |
| `extra_c019@0x117c5af` | basic_trade_hp_divisor | SITE_MISSING | 0xf7bc49 | `trade_hp_divisor_rdx` (extra_combat.rs) | rdx |
| `extra_c019@0x117be0e` | basic_trade_hp_divisor | SITE_MISSING | 0xf7b4df | `trade_hp_divisor_rax` (extra_combat.rs) | rax |
| `extra_c020@0xf83b36` | support_cap_multiplier | SITE_MISSING | None | `heal_rsi` (extra_combat.rs) | rcx · rsi |
| `extra_c020@0xf83b4f` | support_cap_multiplier | SITE_MISSING | None | `shield_rsi` (extra_combat.rs) | rsi |
| `extra_c020@0xf735ee` | support_cap_multiplier | LOGIC_CHANGED | 0x11bf710 | `heal_rdx_rcx` (extra_combat.rs) | rcx · rdx |
| `extra_c020@0xf73607` | support_cap_multiplier | LOGIC_CHANGED | 0x11bf722 | `shield_rcx` (extra_combat.rs) | rcx |
| `extra_c021@0xf83fd8` | buff_arrival_value_seconds | SITE_MISSING | None | `buff_arrival_ticks` (extra_combat.rs) | rcx |
| `extra_c025@0x1076d75` | gank_reevaluate_seconds | LOGIC_CHANGED | 0x127c135 | `gank_recheck` (extra_lane.rs) | rsi |
| `extra_c029@0xfc0f15` | roam_retry_extra_seconds | SITE_MISSING | None | `roam_extra` (extra_lane.rs) | rcx |
| `extra_c031@0x10fbb26` | structure_skill_bonus | SITE_MISSING | None | `structure_rcx` (extra_ops.rs) | rcx |
| `extra_c031@0x10fbb87` | structure_skill_bonus | SITE_MISSING | None | `structure_rdx` (extra_ops.rs) | rdx |
| `extra_c033@0x129e438` | boss_respawn_wait_seconds | SITE_MISSING | None | `respawn_seconds` (extra_ops.rs) | Mem2(15,8,0x12f8) |
| `extra_c033@0xf2a045` | boss_respawn_wait_seconds | SITE_MISSING | None | `respawn_seconds` (extra_ops.rs) | Mem2(15,8,0x12f8) |
| `extra_c035@0xf6de11` | boss_poke_damage_factor | LOGIC_CHANGED | 0x11080da | `damage_increment` (extra_ops.rs) | rax |
| `extra_c035@0x10c28f2` | boss_poke_damage_factor | OWNER_MISSING | None | `damage_increment` (extra_ops.rs) | rax |
| `extra_c035@0xf9d8b2` | boss_poke_damage_factor | OWNER_MISSING | None | `damage_increment` (extra_ops.rs) | rax |
| `extra_c035@0x10d640c` | boss_poke_damage_factor | OWNER_MISSING | None | `damage_increment` (extra_ops.rs) | rax |
| `extra_c037@0x11bef06` | active_recall_slack_profile | LOGIC_CHANGED | 0x1241c43 | `finish_seconds3` (extra_ops.rs) | r9 |
| `extra_c037@0x11bef00` | active_recall_slack_profile | LOGIC_CHANGED | 0x1241c3d | `finish_increment2` (extra_ops.rs) | r9 |
| `extra_c038@0x12c2af4` | position_isolation_risk_percent | LOGIC_CHANGED | 0xf69aeb | `isolated_percent` (extra_combat.rs) | rax |
| `extra_c039@0x12c43b0` | front_ally_risk_scale | REG_RENAME | 0xf6b860 | `front_ally_distance_score` (extra_combat.rs) | rax |
| `extra_c041@0x12c8b4e` | wave_position_risk_divisor | LOGIC_CHANGED | 0xf7029f | `wave_risk_divisor` (extra_combat.rs) | r13 |
| `extra_c045@0x107a052` | camp_time_margin_profile | LOGIC_CHANGED | 0x127f0ac | `camp_survival_margin` (extra_ops.rs) | Mem(5,-0x8) |
| `extra_c045@0x107a58b` | camp_time_margin_profile | LOGIC_CHANGED | 0x127f5e5 | `camp_survival_margin` (extra_ops.rs) | Mem(5,-0x8) |
| `extra_c045@0x107a8e2` | camp_time_margin_profile | LOGIC_CHANGED | 0x127f8ef | `camp_arrival_margin` (extra_ops.rs) | rcx |
| `extra_c048@0xf68653` | battle_risk_retreat_threshold | LOGIC_CHANGED | 0x11aca06 | `risk_retreat_pressure` (extra_combat.rs) | rax |
| `extra_c049@0xf81c35` | unseen_self_risk_divisor | LOGIC_CHANGED | 0x11b85bc | `unseen_risk_divisor` (extra_combat.rs) | rdi |
| `extra_c050@0xf68d1d` | battle_reposition_distance_scale | LOGIC_CHANGED | 0x11afc2c | `relocate_mid_result` (extra_combat.rs) | rdi · rdx |
| `extra_c050@0xf68d25` | battle_reposition_distance_scale | LOGIC_CHANGED | 0x11afc34 | `relocate_outer_result` (extra_combat.rs) | rdi · rdx |
| `extra_c051@0x12a2cc8` | candidate_move_budget_margin | SITE_MISSING | None | `candidate_move_budget_rcx` (extra_combat.rs) | rcx |
| `extra_c051@0x12a3088` | candidate_move_budget_margin | SITE_MISSING | None | `candidate_move_budget` (extra_combat.rs) | rax |
| `extra_c051@0x12a325e` | candidate_move_budget_margin | SITE_MISSING | None | `candidate_move_budget` (extra_combat.rs) | rax |
| `extra_c052@0xf826e0` | forward_damage_credit_percent | LOGIC_CHANGED | 0x11b9065 | `forward_credit_percent` (extra_combat.rs) | rdi |
| `extra_c053@0xfa2d67` | battle_move_candidate_penalty | SITE_MISSING | None | `move_penalty_result_rsi` (extra_combat.rs) | rsi |
| `extra_c054@0x12d0457` | lane_attack_move_allowance | LOGIC_CHANGED | 0xf80d7b | `lane_range_a` (extra_lane.rs) | rdx |
| `extra_c054@0x11e9ddb` | lane_attack_move_allowance | LOGIC_CHANGED | 0x10350bd | `lane_range_b` (extra_lane.rs) | rdi |
| `extra_c054@0x10d5433` | lane_attack_move_allowance | SITE_MISSING | None | `lane_range_c` (extra_lane.rs) | r14 |
| `extra_c058@0x125d254` | lane_call_travel_seconds | SAME | 0x1255114 | `lane_call_cap` (extra_lane.rs) | Mem2(6,8,0x12f8) |
| `extra_c058@0xfe4110` | lane_call_travel_seconds | LOGIC_CHANGED | 0xfc2205 | `lane_call_deadline_half` (extra_lane.rs) | rax |
| `extra_c060@0x113ee03` | mia_notice_caution_profile | SITE_MISSING | None | `mia_global` (extra_lane.rs) | rcx |
| `extra_c060@0x113ee2e` | mia_notice_caution_profile | LOGIC_CHANGED | 0x121b2da | `mia_memory` (extra_lane.rs) | rcx · rdx |
| `extra_c061@0xfe0d75` | relay_undying_limit_centiseconds | SITE_MISSING | 0xfbece0 | `relay_limit` (extra_lane.rs) | Mem(9,0x12f8) |
| `extra_n006@0x1095f75` | camp_deadline_arrival_seconds | SITE_MISSING | None | `ops_camp_tps` (verified_candidates.rs) | Mem(1,0x12f8) |
| `extra_n007@0x12b7dcd` | enemy_base_allies_radius | OWNER_MISSING | None | `ops_gather_square` (verified_candidates.rs) | Mem(14,0x880) · Mem(14,0x910) · Mem(2,crate::micro::CACHE_CHAMP+slot) · Mem(2,crate::micro::CACHE_PLAYER+slot) · r14 · r9 |
| `extra_n009@0xfa4aa2` | tracked_target_chase_bonus | LOGIC_CHANGED | 0x11ec296 | `combat_rsi_add` (verified_candidates.rs) | r12 |
| `extra_e002@0x1163645` | weak_team_finish_caution | SITE_MISSING | 0x1195635 | `finish_caution_scale` (extra_ops.rs) | rcx |

창×콜백 130 · 입력 없는 순수 콜백 75(표 제외)
