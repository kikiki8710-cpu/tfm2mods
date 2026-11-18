| 창 | 전술 | 추적기 | 신 후보 rva | 콜백 | 입력(창 시점) |
|---|---|---|---|---|---|
| `liner_roam_self_hp_41@0xe4300f` | liner_roam_self_hp | SAME | 0xe4fcff | `tactical_roam_self_hp` (extra_lane.rs) | Mem(6,0x620) · Mem(6,0x668) · rsi |
| `extra_c005@0xf6e3be` | gank_travel_deadline | REG_RENAME | 0xf7b54a | `gank_deadline` (extra_lane.rs) | Mem(5,0x130) |
| `extra_c006@0xe712eb` | battle_call_response_seconds | SAME | 0xe7e0bb | `call_early` (extra_lane.rs) | rcx |
| `extra_c006@0xe70bf2` | battle_call_response_seconds | SAME | 0xe7d9c2 | `call_diagnostic` (extra_lane.rs) | rcx |
| `extra_c006@0xe70d50` | battle_call_response_seconds | SAME | 0xe7db20 | `call_general` (extra_lane.rs) | rax |
| `extra_c008@0xe4342e` | same_lane_gank_retry_seconds | SAME | 0xe5011e | `same_lane_retry` (extra_lane.rs) | rax |
| `extra_c010@0x1054c02` | chase_speed_ratio | SAME | 0x1062112 | `chase_ratio_rdx` (extra_combat.rs) | rdx |
| `extra_c010@0xec8282` | chase_speed_ratio | SAME | 0xed4fe2 | `chase_ratio_rcx` (extra_combat.rs) | rcx |
| `extra_c011@0x102c3bd` | tower_tank_hits | REG_RENAME | 0x103970d | `tower_hits` (extra_combat.rs) | rax |
| `extra_c019@0x1030be6` | basic_trade_hp_divisor | SAME | 0x103df36 | `trade_hp_divisor` (extra_combat.rs) | rcx |
| `extra_c020@0x1158a50` | support_cap_multiplier | SAME | 0x11debe0 | `heal_r8` (extra_combat.rs) | r8 · rcx |
| `extra_c020@0x1158a62` | support_cap_multiplier | SAME | 0x11debf2 | `shield_r8` (extra_combat.rs) | r8 |
| `extra_c020@0x114bccd` | support_cap_multiplier | SAME | 0x11d1e3d | `heal_rdx_rcx` (extra_combat.rs) | rcx · rdx |
| `extra_c020@0x114bcdf` | support_cap_multiplier | SAME | 0x11d1e4f | `shield_rcx` (extra_combat.rs) | rcx |
| `extra_c021@0x1159059` | buff_arrival_value_seconds | SAME | 0x11df1e9 | `buff_arrival_ticks` (extra_combat.rs) | rcx |
| `extra_c025@0xf6d529` | gank_reevaluate_seconds | REG_RENAME | 0xf7a6a9 | `gank_recheck` (extra_lane.rs) | rsi |
| `extra_c029@0xe4248e` | roam_retry_extra_seconds | SAME | 0xe4f17e | `roam_extra` (extra_lane.rs) | rcx |
| `extra_c031@0x11c96e3` | structure_skill_bonus | SAME | 0x112d8f3 | `structure_rcx` (extra_ops.rs) | rcx |
| `extra_c031@0x11c9741` | structure_skill_bonus | SAME | 0x112d951 | `structure_rdx` (extra_ops.rs) | rdx |
| `extra_c033@0x10559a8` | boss_respawn_wait_seconds | SAME | 0x1062eb8 | `respawn_seconds` (extra_ops.rs) | Mem2(15,8,0x12f8) |
| `extra_c033@0x1106315` | boss_respawn_wait_seconds | SAME | 0x118cc45 | `respawn_seconds` (extra_ops.rs) | Mem2(15,8,0x12f8) |
| `extra_c035@0x11b7761` | boss_poke_damage_factor | SAME | 0x111b881 | `damage_increment` (extra_ops.rs) | rax |
| `extra_c035@0xfa99df` | boss_poke_damage_factor | SAME | 0xfb6bdf | `damage_increment` (extra_ops.rs) | rax |
| `extra_c035@0x11be606` | boss_poke_damage_factor | SAME | 0x1122726 | `damage_increment` (extra_ops.rs) | rax |
| `extra_c035@0xfaba87` | boss_poke_damage_factor | SAME | 0xfb8ca7 | `damage_increment` (extra_ops.rs) | rax |
| `extra_c037@0x10c24e2` | active_recall_slack_profile | SAME | 0x1148c42 | `finish_seconds3` (extra_ops.rs) | r15 |
| `extra_c037@0x10c24dd` | active_recall_slack_profile | SAME | 0x1148c3d | `finish_increment2` (extra_ops.rs) | r15 |
| `extra_c038@0x11268e4` | position_isolation_risk_percent | REG_RENAME | 0x11ad214 | `isolated_percent` (extra_combat.rs) | rax |
| `extra_c039@0x1128240` | front_ally_risk_scale | REG_RENAME | 0x11aeaf0 | `front_ally_distance_score` (extra_combat.rs) | rax |
| `extra_c041@0x112c3eb` | wave_position_risk_divisor | SAME | 0x11b2beb | `wave_risk_divisor` (extra_combat.rs) | r13 |
| `extra_c045@0xf708c2` | camp_time_margin_profile | SAME | 0xf7da52 | `camp_survival_margin` (extra_ops.rs) | Mem(5,-0x10) |
| `extra_c045@0xf70e09` | camp_time_margin_profile | SAME | 0xf7df99 | `camp_survival_margin` (extra_ops.rs) | Mem(5,-0x10) |
| `extra_c045@0xf71122` | camp_time_margin_profile | SAME | 0xf7e2b2 | `camp_arrival_margin` (extra_ops.rs) | rcx |
| `extra_c048@0x116ab8f` | battle_risk_retreat_threshold | SAME | 0x10ceb9f | `risk_retreat_pressure` (extra_combat.rs) | rax |
| `extra_c049@0x1156e2f` | unseen_self_risk_divisor | SAME | 0x11dcfbf | `unseen_risk_divisor` (extra_combat.rs) | rdi |
| `extra_c050@0x116b265` | battle_reposition_distance_scale | SAME | 0x10cf275 | `relocate_mid_result` (extra_combat.rs) | rcx · rdx |
| `extra_c050@0x116b26d` | battle_reposition_distance_scale | SAME | 0x10cf27d | `relocate_outer_result` (extra_combat.rs) | rcx · rdx |
| `extra_c051@0xf05073` | candidate_move_budget_margin | SAME | 0xf121f3 | `candidate_move_budget_rcx` (extra_combat.rs) | rcx |
| `extra_c051@0xf0557c` | candidate_move_budget_margin | SAME | 0xf126fc | `candidate_move_budget` (extra_combat.rs) | rax |
| `extra_c051@0xf0570c` | candidate_move_budget_margin | SAME | 0xf1288c | `candidate_move_budget` (extra_combat.rs) | rax |
| `extra_c052@0x1157891` | forward_damage_credit_percent | SAME | 0x11dda21 | `forward_credit_percent` (extra_combat.rs) | rdi |
| `extra_c053@0x1010b66` | battle_move_candidate_penalty | SAME | 0x101deb6 | `move_penalty_result` (extra_combat.rs) | r12 |
| `extra_c054@0x1134071` | lane_attack_move_allowance | SAME | 0x11ba5b1 | `lane_range_a` (extra_lane.rs) | rdx |
| `extra_c054@0xf36c5f` | lane_attack_move_allowance | SAME | 0xf43ddf | `lane_range_b` (extra_lane.rs) | rbx |
| `extra_c054@0x11b9281` | lane_attack_move_allowance | SAME | 0x111d3a1 | `lane_range_c` (extra_lane.rs) | r14 |
| `extra_c058@0xf86796` | lane_call_travel_seconds | SAME | 0xf93a06 | `lane_call_cap` (extra_lane.rs) | Mem2(7,8,0x12f8) |
| `extra_c058@0xe71a50` | lane_call_travel_seconds | SAME | 0xe7e820 | `lane_call_deadline_half` (extra_lane.rs) | rax |
| `extra_c060@0xebe0a0` | mia_notice_caution_profile | SAME | 0xecae00 | `mia_global` (extra_lane.rs) | rcx |
| `extra_c060@0xebe0cc` | mia_notice_caution_profile | SAME | 0xecae2c | `mia_memory` (extra_lane.rs) | rcx · rdx |
| `extra_c061@0xe6e7c2` | relay_undying_limit_centiseconds | SAME | 0xe7b592 | `relay_limit` (extra_lane.rs) | Mem(9,0x12f8) |
| `extra_n006@0xf82f95` | camp_deadline_arrival_seconds | SAME | 0xf901f5 | `ops_camp_tps` (verified_candidates.rs) | Mem(1,0x12f8) |
| `extra_n007@0xfbbe0d` | enemy_base_allies_radius | SAME | 0xfc902d | `ops_gather_square` (verified_candidates.rs) | Mem(2,crate::micro::CACHE_CHAMP+slot) · Mem(2,crate::micro::CACHE_PLAYER+slot) · Stack(0x30) · StackMem(0x30,0x820) · StackMem(0x30,0x8b0) · r9 |
| `extra_n009@0x11aab48` | tracked_target_chase_bonus | SAME | 0x110f0c8 | `combat_rsi_add` (verified_candidates.rs) | r12 |
| `extra_e002@0x101b575` | weak_team_finish_caution | SAME | 0x10288c5 | `finish_caution_scale` (extra_ops.rs) | rcx |

창×콜백 127 · 입력 없는 순수 콜백 73(표 제외)
