# specdiff 0.6.1 → 0.6.2  (2026-09-30)

EDITED 44 · CODECHG 45 · LOST 18 · GUESS 4 · SHIFTED 191 · SKEL 36 · IDENTICAL 317 · NOADDR 2

## EDITED (44)
- #14 update  0xef0c70 → 0xe09980  EDITED
    사라진 행: ganker.rs:836, ganker.rs:851, ganker.rs:881
- #46 need_defense_nexus  0xf13230 → 0xf45da0  EDITED
    사라진 행: defense_nexus.rs:484, defense_nexus.rs:484
    생긴 행: defense_nexus.rs:372, defense_nexus.rs:407, defense_nexus.rs:414, simulation.rs:1834, simulation.rs:1835, simulation.rs:1836
- #78 objective_defense_role  0xf147f0 → 0xf47420  EDITED
    생긴 행: defense_nexus.rs:649
- #104 handle_chat_inner  0xd64060 → 0xd639c0  EDITED
    생긴 행: chat.rs:356, chat.rs:376, chat.rs:413, chat.rs:434, chat.rs:443, chat.rs:451, chat.rs:463, chat.rs:473, chat.rs:496, chat.rs:506, chat.rs:517, chat.rs:527
- #105 passive_plan  0xd40310 → 0xd3a0f0  EDITED
    사라진 행: handler.rs:4960, handler.rs:5139, handler.rs:5297
    생긴 행: handler.rs:5240, handler.rs:5419, handler.rs:5577, handler.rs:5596
- #107 TeamPlan::handle_none_or_gank_objective  0xdd56b0 → 0xda51e0  EDITED
    사라진 행: objective_handlers.rs:30, objective_handlers.rs:55
    생긴 행: objective_handlers.rs:38, objective_handlers.rs:66, objective_handlers.rs:1679, objective_handlers.rs:1772, objective_handlers.rs:1792, objective_handlers.rs:1842, objective_handlers.rs:1871, objective_handlers.rs:1877, objective_handlers.rs:1878, objective_handlers.rs:1883, objective_handlers.rs:1885, objective_handlers.rs:1889
- #108 TeamPlan::update_objective_after_steal  0xde3e70 → 0xdb44b0  EDITED
    사라진 행: team_plan.rs:1546, team_plan.rs:1547, team_plan.rs:1578, team_plan.rs:3019, team_plan.rs:3697
    생긴 행: team_plan.rs:1563, team_plan.rs:1564, team_plan.rs:1595, team_plan.rs:1620, team_plan.rs:1633, team_plan.rs:2311, team_plan.rs:2315, team_plan.rs:2429, team_plan.rs:2446, team_plan.rs:2501, team_plan.rs:2526, team_plan.rs:2559
- #109 BattlePlan::update_v32  0xfa2ac0 → 0xe0d840  EDITED
    사라진 행: battle.rs:1285, battle.rs:1348, battle.rs:1746, battle.rs:1885, battle.rs:2259, battle.rs:2261, battle.rs:2268
    생긴 행: battle.rs:1368, battle.rs:1431, battle.rs:1864, battle.rs:2010, battle.rs:2442, battle.rs:2444, battle.rs:2451
- #110 LegacyPlanHandler::handle_interact_battle  0xd68dc0 → 0xd68c70  EDITED
    사라진 행: engage.rs:624, engage.rs:635, engage.rs:642, engage.rs:727, engage.rs:1143, engage.rs:1235, engage.rs:1322, engage.rs:1328, engage.rs:1329, engage.rs:1431, engage.rs:1468
    생긴 행: engage.rs:319, engage.rs:660, engage.rs:671, engage.rs:678, engage.rs:719, engage.rs:728, engage.rs:763, engage.rs:778, engage.rs:784, engage.rs:1131, engage.rs:1216, engage.rs:1244
- #111 LegacyPlanHandler::update  0xd453a0 → 0xd41790  EDITED
    사라진 행: vec.rs:2710, vec.rs:2716, handler.rs:1157, handler.rs:1351, handler.rs:1599, handler.rs:1774, handler.rs:1835, handler.rs:1868, handler.rs:1872, handler.rs:1922, handler.rs:1981, handler.rs:2009
    생긴 행: handler.rs:1204, handler.rs:1215, handler.rs:1219, handler.rs:1400, handler.rs:1652, handler.rs:1762, handler.rs:1771, handler.rs:1774, handler.rs:1781, handler.rs:1814, handler.rs:1831, handler.rs:1844
- #146 SmallActionAroundBush::new_with_out_line  0xf0a830 → 0x1060cc0  EDITED
    생긴 행: mod.rs:500
- #181 calculate_interaction_action_score  0xe63dc0 → 0x100ca70  EDITED
    사라진 행: action_score.rs:1390, action_score.rs:1447, action_score.rs:1577, action_score.rs:1615, action_score.rs:1748
    생긴 행: action_score.rs:1421, action_score.rs:1485, action_score.rs:1622, action_score.rs:1660, action_score.rs:1793
- #183 interaction_score  0xe5ebc0 → 0x10065a0  EDITED
    사라진 행: action_score.rs:811, action_score.rs:811, action_score.rs:903, action_score.rs:904, action_score.rs:1069, action_score.rs:1076, action_score.rs:1083, action_score.rs:1095, action_score.rs:1101, action_score.rs:1106, action_score.rs:1129
    생긴 행: action_score.rs:816, action_score.rs:816, action_score.rs:908, action_score.rs:909, action_score.rs:1087, action_score.rs:1094, action_score.rs:1101, action_score.rs:1113, action_score.rs:1119, action_score.rs:1124, action_score.rs:1150
- #186 calculate_action_score  0xe60f40 → 0x1009570  EDITED
    사라진 행: action_score.rs:559
    생긴 행: action_score.rs:563
- #188 BattleSubPlan::action_candidates  0xe05900 → 0xffacb0  EDITED
    사라진 행: battle.rs:1050
    생긴 행: battle.rs:1060
- #202 LineGankerPlan::next_plan  0xef1130 → 0xe09cd0  EDITED
    사라진 행: ganker.rs:618, ganker.rs:618, ganker.rs:635, ganker.rs:642, ganker.rs:666
    생긴 행: ganker.rs:660, ganker.rs:660, ganker.rs:677, ganker.rs:684, ganker.rs:708
- #203 PassiveJunglePlan::next_plan  0xeeca70 → 0xfd0fa0  EDITED
    사라진 행: passive_jungle.rs:1107
    생긴 행: passive_jungle.rs:1114
- #205 LegacyPlanHandler::get_small_action  0xd74970 → 0xd756d0  EDITED
    사라진 행: auction.rs:37, auction.rs:37, auction.rs:252, auction.rs:294, auction.rs:351
    생긴 행: auction.rs:37, auction.rs:37, auction.rs:275, auction.rs:317, auction.rs:378
- #206 PassiveLinePlan::update  0xf97cf0 → 0xe42ef0  EDITED
    사라진 행: passive_line.rs:330, passive_line.rs:331, passive_line.rs:349, passive_line.rs:350, passive_line.rs:593, passive_line.rs:717
    생긴 행: passive_line.rs:338, passive_line.rs:339, passive_line.rs:357, passive_line.rs:358, passive_line.rs:601, passive_line.rs:725
- #208 get_input  0xeae610 → 0xe83320  EDITED
    사라진 행: lib.rs:1227
    생긴 행: lib.rs:1282
- #211 fight_check::check_kill_die_tick_uncached  0xf2ed70 → 0xf93ae0  EDITED
    사라진 행: fight_check.rs:1336, fight_check.rs:1337, fight_check.rs:1394, fight_check.rs:1399
    생긴 행: fight_check.rs:1341, fight_check.rs:1342, fight_check.rs:1401, fight_check.rs:1406
- #214 BattleSubPlan::score  0xe0ca40 → 0x1001de0  EDITED
    사라진 행: battle.rs:707, battle.rs:712, battle.rs:749, battle.rs:755
    생긴 행: battle.rs:709, battle.rs:714, battle.rs:752, battle.rs:758
- #228 TeamPlan::handle_nexus_attack  0xdd0e60 → 0xd9f530  EDITED
    생긴 행: objective_handlers.rs:2384, game.rs:239
- #239 around::SmallActionAroundBush::update_state  0xf0a1d0 → 0x1060850  EDITED
    사라진 행: rng.rs:134, around.rs:1058
- #244 move_actions::SmallActionRecall::is_end  0x1002990 → 0xf82150  EDITED
    사라진 행: move_actions.rs:1063, move_actions.rs:1063
- #248 cast::SmallActionUlt::is_end  0x1002990 → 0xf82150  EDITED
    사라진 행: move_actions.rs:1063, move_actions.rs:1063
- #302 handle_repair_objective  0xdd2040 → 0xda11d0  EDITED
    생긴 행: objective_handlers.rs:85
- #304 handle_nexus_objective  0xdd1cb0 → 0xd9fee0  EDITED
    사라진 행: objective_handlers.rs:123
- #307 handle_split_epic_objective  0xdd4060 → 0xda38b0  EDITED
    사라진 행: objective_handlers.rs:30, objective_handlers.rs:55
    생긴 행: objective_handlers.rs:38, objective_handlers.rs:66, objective_handlers.rs:528, objective_handlers.rs:529, objective_handlers.rs:534, objective_handlers.rs:540, objective_handlers.rs:541, objective_handlers.rs:548, objective_handlers.rs:563, objective_handlers.rs:568, objective_handlers.rs:575, objective_handlers.rs:582
- #308 handle_dive_objective  0xdd1290 → 0xda01c0  EDITED
    사라진 행: objective_handlers.rs:30, objective_handlers.rs:55
    생긴 행: objective_handlers.rs:38, objective_handlers.rs:66, objective_handlers.rs:247, objective_handlers.rs:248, objective_handlers.rs:253, objective_handlers.rs:258, objective_handlers.rs:259, objective_handlers.rs:266, objective_handlers.rs:267, objective_handlers.rs:289, objective_handlers.rs:292, objective_handlers.rs:293
- #309 handle_press_epic_objective  0xdd3630 → 0xda2e20  EDITED
    사라진 행: objective_handlers.rs:30, objective_handlers.rs:55
    생긴 행: objective_handlers.rs:38, objective_handlers.rs:66, objective_handlers.rs:444, objective_handlers.rs:445, objective_handlers.rs:450, objective_handlers.rs:456, objective_handlers.rs:457, objective_handlers.rs:464, objective_handlers.rs:474, objective_handlers.rs:491, objective_handlers.rs:496, objective_handlers.rs:503
- #311 handle_comeback_pick_objective  0xddb4f0 → 0xdaaf80  EDITED
    사라진 행: objective_handlers.rs:30, objective_handlers.rs:55
    생긴 행: objective_handlers.rs:38, objective_handlers.rs:66, objective_handlers.rs:590, objective_handlers.rs:591, objective_handlers.rs:597, objective_handlers.rs:603, objective_handlers.rs:604, objective_handlers.rs:636, objective_handlers.rs:637, objective_handlers.rs:645, objective_handlers.rs:646, objective_handlers.rs:659
- #312 handle_serpen_objective  0xdd2120 → 0xda12c0  EDITED
    사라진 행: objective_handlers.rs:30, objective_handlers.rs:55
    생긴 행: objective_handlers.rs:38, objective_handlers.rs:66, objective_handlers.rs:765, objective_handlers.rs:766, objective_handlers.rs:771, objective_handlers.rs:781, objective_handlers.rs:782, objective_handlers.rs:791, objective_handlers.rs:793, objective_handlers.rs:832, objective_handlers.rs:840, objective_handlers.rs:860
- #313 handle_morgard_objective  0xdd2b50 → 0xda2180  EDITED
    사라진 행: objective_handlers.rs:30, objective_handlers.rs:55
    생긴 행: objective_handlers.rs:38, objective_handlers.rs:66, objective_handlers.rs:945, objective_handlers.rs:946, objective_handlers.rs:959, objective_handlers.rs:961, objective_handlers.rs:968, objective_handlers.rs:978, objective_handlers.rs:979, objective_handlers.rs:1011, objective_handlers.rs:1018, objective_handlers.rs:1037
- #328 start_objective_hunt_direct  0xdcf7c0 → 0xd9de20  EDITED
    생긴 행: objective_handlers.rs:1575
- #426 LegacyPlanHandler::handle_battle_chat (가칭)  0xd65e10 → 0xd659a0  EDITED
    생긴 행: chat.rs:221
- #469 handle_interact_battle::{closure} any_available_ally_near (가칭)  0xd3db80 → 0xec3ab0  EDITED
    사라진 행: engage.rs:1115, team_plan.rs:1373
    생긴 행: engage.rs:877
- #503 LegacyPlanHandler::update 의 라인 선택 `filter(..).min_by_key(..)` 인스턴스 (가칭: pick_tower_help_line)  0xd3e400 → 0xd381e0  EDITED
    사라진 행: handler.rs:522
    생긴 행: handler.rs:546
- #558 <LegacyPlanHandler as PlanSystem>::update — update + v3 FLIPBUDGET (가칭)  0xd63020 → 0xd83130  EDITED
    생긴 행: handler.rs:3389, handler.rs:3392
- #613 LegacyPlanHandler::update::v3_jungle_gank_line min_by_key (가칭)  0xd3e930 → 0xd38710  EDITED
    사라진 행: handler.rs:522
    생긴 행: handler.rs:546
- #624 tower_dive_is_viable — dive_allies collect_in (가칭)  0xe855c0 → 0xed7930  EDITED
    사라진 행: fight_model.rs:1256
    생긴 행: fight_model.rs:1235
- #626 tower_dive_is_viable — dive_enemies filter 술어 (가칭)  0xf85b30 → 0x1027b10  EDITED
    사라진 행: fight_model.rs:1261
    생긴 행: fight_model.rs:1240
- #632 pick_tower_help_line 의 `filter(..).min_by_key(..)` fold (가칭 — 호출자 0xd3e400 의 new 초안 이름)  0xe31c60 → 0xeb8c20  EDITED
    사라진 행: handler.rs:522
    생긴 행: handler.rs:546
- #633 update 캠프 대기 라인 선택(0xd3e930)의 `filter(..).min_by_key(from_mid)` fold (가칭)  0xe321f0 → 0xeb91b0  EDITED
    사라진 행: handler.rs:522
    생긴 행: handler.rs:546

## CODECHG (45)
- #18 v3_epicops_buff_window  0xdc7d40 → 0xd95fb0  SHIFTED(+3) · 골격 일치율 0.930
- #19 best_jungle_goal  0xef72d0 → 0xfe6160  SHIFTED(passive_jungle.rs+7, jungle.rs+0) · 골격 일치율 0.839
- #36 calculate_nexus_defense_count  0xd7de20 → 0xd7fd20  SHIFTED(handler.rs+306, game.rs+2) · 골격 일치율 0.872
- #40 v3_assign_anchor  0xd5d8c0 → 0xd5b7d0  SHIFTED(+280) · 골격 일치율 0.882
- #54 TeamPlan::update  0xdebb80 → 0xdbc5f0  SHIFTED(stdio.rs+0, team_plan.rs+17, entity.rs+0) · 골격 일치율 0.931
- #56 PassiveLinePlan::sub_plan  0xf9be60 → 0xe46fe0  SHIFTED(passive_line.rs+11, entity.rs+0, map_def.rs+0) · 골격 일치율 0.666
- #69 try_engage_dive  0xd68630 → 0xd68460  SHIFTED(+17) · 골격 일치율 0.917
- #70 tower_dive_is_viable  0xf7d470 → 0x1015460  SHIFTED(+135) · 골격 일치율 0.637
- #75 SerpenStanceData::update_plan  0xe5a2d0 → 0xe79930  SHIFTED(goal_data.rs+2, simulation.rs+0, map_def.rs+0) · 골격 일치율 0.910
- #115 is_cleared  0xef65a0 → 0xfe5360  SHIFTED(passive_jungle.rs+7, team_plan.rs+0) · 골격 일치율 0.865
- #195 LineWaitSubPlan::action_candidates  0xea9620 → 0xf69a70  SHIFTED(line_wait.rs+8, simulation.rs+0) · 골격 일치율 0.930
- #207 resolve_fight_uncached  0xf7eb80 → 0x101af40  SHIFTED(+32) · 골격 일치율 0.838
- #212 AgentVerHamster::update_small_action  0xeac7f0 → 0xe80ab0  SHIFTED(+55) · 골격 일치율 0.756
- #224 v21_defensive_cc_score  0xf57720 → 0xfa1300  SHIFTED(battle_common.rs+23, simulation.rs+0) · 골격 일치율 0.830
- #231 LineWaitSubPlan::score  0xeaaa70 → 0xf6aef0  SHIFTED(+8) · 골격 일치율 0.883
- #292 group_outlasts_objective  0xdcd290 → 0xd9b700  SHIFTED(goal_data.rs+2, simulation.rs+0) · 골격 일치율 0.940
- #365 line_gank_plan  0xeeb6a0 → 0xfcfad0  SHIFTED(+7) · 골격 일치율 0.772
- #611 AgentVerHamster::new  0xeb2960 → 0xe876d0  SHIFTED(+13) · 골격 일치율 0.894
- #62 v23_enemy_object_pressure  0x1043390 → 0xf4dab0  IDENTICAL · 골격 일치율 0.836
- #64 v25_objective_splitter_can_stay  0x1044210 → 0xf4e770  IDENTICAL · 골격 일치율 0.940
- #77 DefenseNexusPlan::sub_plan  0xf06230 → 0xf3d940  IDENTICAL · 골격 일치율 0.880
- #91 PassiveJunglePlan::sub_plan  0xeebcd0 → 0xfd0180  IDENTICAL · 골격 일치율 0.909
- #106 TeamPlan::v25_objective_posture  0xddca80 → 0xdac440  IDENTICAL · 골격 일치율 0.945
- #112 nontarget_windup_perceived  0xe16400 → 0xe25c50  IDENTICAL · 골격 일치율 0.744
- #168 SmallActionAroundBush::get_input  0xf0a9f0 → 0x1060fc0  IDENTICAL · 골격 일치율 0.930
- #171 line_projected_punish_damage_at  0xf0d4e0 → 0xf6fc70  IDENTICAL · 골격 일치율 0.686
- #172 SmallActionPositioning::get_input  0xf06ac0 → 0x105d1b0  IDENTICAL · 골격 일치율 0.863
- #178 SmallActionAroundPosition::get_input  0xf085d0 → 0x105eab0  IDENTICAL · 골격 일치율 0.873
- #179 SmallActionAround::get_input  0xf04670 → 0x1043a80  IDENTICAL · 골격 일치율 0.900
- #182 SmallActionRunAway::get_input  0x100d9c0 → 0xf27e30  IDENTICAL · 골격 일치율 0.948
- #191 EpicCheckSubPlan::action_candidates  0xe4fe20 → 0xf5dd30  IDENTICAL · 골격 일치율 0.725
- #192 SerpenCheckSubPlan::action_candidates  0xe03a80 → 0xf8a4a0  IDENTICAL · 골격 일치율 0.336
- #210 StealSubPlan::action_candidates  0x102b5c0 → 0x10556c0  IDENTICAL · 골격 일치율 0.794
- #230 LineSafeSubPlan::score  0x10325a0 → 0xf69680  IDENTICAL · 골격 일치율 0.883
- #246 SerpenCheckSubPlan::score  0xe3dc80 → 0xfd9720  IDENTICAL · 골격 일치율 0.611
- #250 next_plan  0xf644b0 → 0xe07220  IDENTICAL · 골격 일치율 0.927
- #284 recall_then_return_in_time  0xdc8ea0 → 0xd97110  IDENTICAL · 골격 일치율 0.931
- #364 advance_camp_target  0xeeaf50 → 0xfcf2c0  IDENTICAL · 골격 일치율 0.942
- #429 BattleSubPlan::action_candidates::{closure#2} (near_enemies 필터 술어)  0xe26b70 → 0x1026f30  IDENTICAL · 골격 일치율 0.712
- #494 DeathBattleSubPlan::action_candidates  0x1026880 → 0x104fe40  IDENTICAL · 골격 일치율 0.881
- #514 around::find_safe_cell_route (가칭)  0xf123e0 → 0x1068260  IDENTICAL · 골격 일치율 0.889
- #538 SerpenHuntAndBattlePlan::update  0xfa2720 → 0x105cde0  IDENTICAL · 골격 일치율 0.889
- #621 EpicHuntAndBattlePlan::update  0xf628f0 → 0x105ca10  IDENTICAL · 골격 일치율 0.889
- #628 DeathBattleSubPlan::score  0x102a630 → 0x10545f0  IDENTICAL · 골격 일치율 0.863
- #635 ambient_objective_line_plan (가칭 — 앰비언트 오브젝트 라인 플랜, ambient.rs)  0xe1edf0 → 0xe2fe50  IDENTICAL · 골격 일치율 0.868

## LOST (18)
- #5 v50_fold_dive_episode  0xd636d0 → -  골격 후보 0개
- #11 v3_fall_back_to_passive  0xd602f0 → -  골격 후보 0개
- #15 single_try_engage  0xd672c0 → -  골격 후보 0개
- #48 v25_scoped_battle_objective  0xf82d10 → -  골격 후보 0개
- #89 TeamPlan::v24_objective_setup_should_check_camp  0xde00a0 → -  골격 후보 0개
- #256 LegacyPlanHandler::update_on_dead  0xd59bb0 → -  골격 후보 0개
- #257 v30_wave_danger_chase_guard  0xfb6b50 → -  골격 후보 0개
- #262 SmallActionLaneMinionPosition::target_score  0x101e950 → -  짝 없음(삭제?)
- #263 get_small_action_score_closure  0xe8e1a0 → -  골격 후보 0개
- #293 contest_hp_sums  0xdcee80 → -  골격 후보 0개
- #297 contest_decisive_gate  0xdc90a0 → -  골격 후보 0개
- #298 ally_arrival_ticks_sorted  0xdcecc0 → -  골격 후보 0개
- #300 objective_presence  0xdf0b50 → -  골격 후보 0개
- #301 handle_defense_objective  0xdd2ad0 → -  골격 후보 0개
- #306 handle_defense_line_objective  0xdd5020 → -  골격 후보 0개
- #310 handle_press_tower_objective  0xdd4560 → -  골격 후보 0개
- #42 SinglePlanBattle::with_runaway  0xf9d6a0 → -  신 주소 0xe01ea0 를 여러 구 함수가 가리킴
- #43 BattlePlan::with_runaway  0xfae410 → -  신 주소 0xe01ea0 를 여러 구 함수가 가리킴

## GUESS (4)
- #323 record_serpen_abandon_snapshot  0xde39c0 → 0xdb4000  쌍둥이 2개 · 주소 순위 추정
- #324 retry_serpen_allowed  0xde3920 → 0xdb3f60  쌍둥이 2개 · 주소 순위 추정
- #326 record_morgard_abandon_snapshot  0xde3ae0 → 0xdb4120  쌍둥이 2개 · 주소 순위 추정
- #327 retry_morgard_allowed  0xde3a40 → 0xdb4080  쌍둥이 2개 · 주소 순위 추정

## SHIFTED (191)
- #1 calculate_jungle_action_score  0xe63c50 → 0x100c900  SHIFTED(+4)
- #9 check_favorable_engage_formation  0xf33680 → 0xf98250  SHIFTED(+7)
- #21 upgrade_item  0xe96a60 → 0xe69d20  SHIFTED(+256)
- #23 buy_item  0xe977c0 → 0xe6aa80  SHIFTED(+256)
- #25 v22_visible_enemy_is_runaway_threat  0xf838b0 → 0x10203e0  SHIFTED(+147)
- #27 nexus_under_direct_attack  0xf165b0 → 0xf49530  SHIFTED(+7)
- #28 v21_should_defer_support_target  0xf83300 → 0x101fe30  SHIFTED(+147)
- #31 v3_epic_formation_role  0xe1d900 → 0xe93fe0  SHIFTED(+3)
- #32 serpen_giveup_chat_reason  0xfbcd90 → 0xe2f8b0  SHIFTED(serpen.rs+0, game.rs+2)
- #33 v2_obj_restore_safe  0xd5e5c0 → 0xd5c5a0  SHIFTED(+128)
- #34 has_line_defense_threat  0xf14fe0 → 0xf47f60  SHIFTED(+337)
- #37 i_am_chosen_defender  0xf14090 → 0xf45640  SHIFTED(+259)
- #41 fight_participants  0xf7a560 → 0x1017670  SHIFTED(fight_model.rs+32, team_plan.rs+17)
- #47 TeamPlan::handle_epic_line_change  0xdc8160 → 0xd963d0  SHIFTED(epic.rs+3, simulation.rs+0)
- #49 resolve_join_stake  0xf7b5a0 → 0x10186d0  SHIFTED(fight_model.rs+32, team_plan.rs+17, simulation.rs+0)
- #51 check_press_tower_opportunity  0xdf22c0 → 0xdc3350  SHIFTED(team_plan.rs+82, simulation.rs+0)
- #58 target_bush_v41  0xef8f00 → 0xe30c20  SHIFTED(+62)
- #59 is_unreasonable_tower_dive_enemy  0xf83510 → 0x1020040  SHIFTED(fight_model.rs+32, simulation.rs+0)
- #63 should_keep_object_for_contested_wave_priority  0xdeb7e0 → 0xdbc250  SHIFTED(team_plan.rs+17, simulation.rs+0)
- #65 check_epic_kill_time_with_hp  0xe68cf0 → 0xe8cb50  SHIFTED(+2)
- #66 evaluate_gank_opportunity_with_score  0xef88a0 → 0xfe7820  SHIFTED(passive_jungle.rs+7, simulation.rs+0)
- #71 should_recall_to_shop  0xe96eb0 → 0xe6a170  SHIFTED(+256)
- #74 GoalData::update  0xe4efc0 → 0xe6cdf0  SHIFTED(+2)
- #76 EpicStanceData::update_plan  0xe5c5c0 → 0xe87e00  SHIFTED(goal_data.rs+2, simulation.rs+0, map_def.rs+0)
- #79 engage::can_battle_triggered_filtered  0xe3e200 → 0xec1ff0  SHIFTED(engage.rs+105, entity.rs+0)
- #80 try_engage  0xd67ad0 → 0xd677b0  SHIFTED(engage.rs+17, simulation.rs+0)
- #85 should_disengage_object_hunt  0xf31c90 → 0xf96860  SHIFTED(+7)
- #87 check_kill  0xd7b1c0 → 0xd7d0c0  SHIFTED(handler.rs+306, entity.rs+0)
- #90 v3_epicops_defer_serpen  0x1042d60 → 0xf4d4f0  SHIFTED(objective_helpers.rs+0, game.rs+2)
- #93 check_serpen_giveup  0xfba0c0 → 0xe2cac0  SHIFTED(serpen.rs+0, game.rs+2)
- #95 check_serpen_setup  0xfb9270 → 0xe2bc70  SHIFTED(serpen.rs+0, simulation.rs+0, game.rs+2)
- #100 TeamPlan::update_steal  0xde15a0 → 0xdb11d0  SHIFTED(+54)
- #102 BattlePlan::update  0xfaead0 → 0xe1c070  SHIFTED(battle.rs+65, entity.rs+0)
- #118 base_attacking_minion_uncached  0xf17100 → 0xf4b0c0  SHIFTED(+259)
- #137 v48_on_cast_line  0xe1fbe0 → 0x1020990  SHIFTED(+10)
- #155 LineGankerPlan::make_gank_battle  0xef0590 → 0xe08e70  SHIFTED(+42)
- #159 battle_ally_action  0xf2b4d0 → 0xf901c0  SHIFTED(+7)
- #160 get_die_tick_player  0xe68fb0 → 0xe8ce10  SHIFTED(+2)
- #180 position_eval_at_uncached  0xf67570 → 0xfdad90  SHIFTED(position_eval.rs+0, score_parameter.rs+0, game.rs+2)
- #194 HideSubPlan::action_candidates  0xea5690 → 0xe75da0  SHIFTED(hide.rs+5, entity.rs+0)
- #213 PassiveLinePlan::v46_stage1  0xf95730 → 0xe40990  SHIFTED(passive_line.rs+8, simulation.rs+0, entity.rs+0)
- #218 AgentVerHamster::update_state  0xeab7b0 → 0xe7bc90  SHIFTED(+55)
- #219 BattleSubPlan::calculate_score_parameter_value  0xe0bd40 → 0x10010e0  SHIFTED(+10)
- #220 PassiveLinePlan::v46_stage2  0xf96e60 → 0xe42060  SHIFTED(+8)
- #222 nexus_last_stand_uncached  0xf15190 → 0xf48110  SHIFTED(+259)
- #225 AgentVerHamster::item_v26  0xeae220 → 0xe82f30  SHIFTED(+256)
- #226 build_game_finish_check_state  0xe97230 → 0xe6a4f0  SHIFTED(+256)
- #229 AgentVerHamster::count_nearby_enemies  0xeadd00 → 0xe82a10  SHIFTED(+55)
- #233 nexus_final_stand_uncached  0xf16980 → 0xf49900  SHIFTED(+259)
- #245 AgentVerHamster::upgrade_item  0xeac3f0 → 0xe7c8f0  SHIFTED(+256)
- #247 AgentVerHamster::buy_item  0xeae130 → 0xe82e40  SHIFTED(+256)
- #268 lane_not_outnumbered  0xd60ad0 → 0xd5eaf0  SHIFTED(handler.rs+109, simulation.rs+0)
- #299 enemies_reaching_camp_within  0xdcea30 → 0xd9cfb0  SHIFTED(+46)
- #303 nexus_push_snapshot  0xfbd1d0 → 0x1073700  SHIFTED(objective_handlers.rs+8, simulation.rs+0)
- #305 chat_press_tower_unless_called  0xdd11b0 → 0xd9fe00  SHIFTED(+8)
- #314 count_healthy_in_slice  0xdf4530 → 0xdc55c0  SHIFTED(+46)
- #315 count_perceived_enemies_near_line  0xdf43e0 → 0xdc5470  SHIFTED(+46)
- #316 count_healthy_allies_on_line  0xdf4be0 → 0xdc5c70  SHIFTED(+46)
- #317 count_enemies_near_line_perceived  0xdf4280 → 0xdc5310  SHIFTED(+46)
- #318 count_healthy_allies_near_line  0xdf4ab0 → 0xdc5b40  SHIFTED(+46)
- #319 is_first_alive_slot  0xdcf660 → 0xd9dcb0  SHIFTED(+8)
- #320 collect_healthy_allies_1441  0xe82ab0 → 0xed4e20  SHIFTED(+46)
- #321 collect_healthy_allies_1317  0xe82c90 → 0xed5000  SHIFTED(+46)
- #329 count_hp50_in_slice  0xdf4830 → 0xdc58c0  SHIFTED(+82)
- #330 count_hp40_in_slice  0xdf4a00 → 0xdc5a90  SHIFTED(+82)
- #331 count_perceived_enemies_near_line  0xdf48b0 → 0xdc5940  SHIFTED(+82)
- #332 count_same_side_healthy_allies  0xdf4d30 → 0xdc5dc0  SHIFTED(+82)
- #333 in_active_call_and_healthy  0xdf1eb0 → 0xdc2f40  SHIFTED(+82)
- #334 enemy_perceived_within_250k  0xdf4170 → 0xdc5200  SHIFTED(+17)
- #341 press_tower_viable_v3  0xdf1090 → 0xdc1fb0  SHIFTED(team_plan.rs+82, simulation.rs+0)
- #342 contest_debug_trace  0xde2f10 → 0xdb3410  SHIFTED(+54)
- #343 update_objective  0xde2030 → 0xdb24e0  SHIFTED(+54)
- #344 team_call_condition  0xdf1710 → 0xdc2630  SHIFTED(+17)
- #345 line_under_pressure  0xdf0190 → 0xdc1070  SHIFTED(+17)
- #346 can_near_enemies_range_filter_iter  0xe80a70 → 0xed2de0  SHIFTED(+17)
- #347 gank_line_enemies_collect  0xe8aa00 → 0xedd090  SHIFTED(+7)
- #349 gank_line_allies_collect  0xe850c0 → 0xed7430  SHIFTED(passive_jungle.rs+7, blackboard.rs+3)
- #350 deep_push_line_allies_collect  0xe84bc0 → 0xed6f30  SHIFTED(passive_jungle.rs+0, blackboard.rs+3)
- #351 line_gank_feasible_allies_collect  0xe846c0 → 0xed6a30  SHIFTED(passive_jungle.rs+0, blackboard.rs+3)
- #354 enemy_laner_near_point  0xef7f00 → 0xfe6e80  SHIFTED(+7)
- #355 bush_cells_near_point_next  0xe37600 → 0xebe6a0  SHIFTED(+7)
- #356 camps_min_respawn_fold  0xe38dd0 → 0xec02e0  SHIFTED(passive_jungle.rs+7, jungle.rs+0)
- #357 camps_min_arrival_clear_fold  0xe391c0 → 0xec06d0  SHIFTED(+7)
- #361 recall_urgency_score  0xef8630 → 0xfe75b0  SHIFTED(+7)
- #363 plan_counter_jungle_ambush  0xeeaa80 → 0xfcedf0  SHIFTED(+7)
- #366 camp_wait_slack  0xdf0530 → 0xdc1410  SHIFTED(+82)
- #367 gank_line_candidates  0xe7f0e0 → 0xed1450  SHIFTED(+82)
- #368 serpen_ally_champs_range  0xe81cc0 → 0xed4030  SHIFTED(+2)
- #369 serpen_enemy_champs_range  0xe81f40 → 0xed42b0  SHIFTED(+2)
- #370 serpen_ally_champs_of_slots  0xe821d0 → 0xed4540  SHIFTED(+2)
- #371 serpen_enemy_champs_of_slots  0xe82330 → 0xed46a0  SHIFTED(+2)
- #372 epic_ally_champs_of_slots  0xe82490 → 0xed4800  SHIFTED(+2)
- #373 epic_enemy_champs_of_slots  0xe825f0 → 0xed4960  SHIFTED(+2)
- #374 serpen_allies_near_slots  0xe90210 → 0xee3610  SHIFTED(+2)
- #375 epic_allies_in_pit_slots  0xe90720 → 0xee3b20  SHIFTED(goal_data.rs+2, map_def.rs+0)
- #376 serpen_enemy_may_be_near  0xe6db10 → 0xe999c0  SHIFTED(goal_data.rs+2, map_def.rs+0)
- #377 epic_enemy_may_be_in_pit  0xe6dcb0 → 0xe99b60  SHIFTED(goal_data.rs+2, map_def.rs+0)
- #378 enemy_threat_events_collect  0xe8e9b0 → 0xee19a0  SHIFTED(goal_data.rs+2, utils.rs+0)
- #379 nearest_perceived_enemy_fold_a  0xe35ab0 → 0xebca70  SHIFTED(+42)
- #380 nearest_perceived_enemy_fold_b  0xe35c40 → 0xebcc00  SHIFTED(+62)
- #381 nearest_enemy_excluding_aux_line  0xe355f0 → 0xebc5b0  SHIFTED(+42)
- #382 nearest_healthy_enemy_excluding_aux_line  0xe35830 → 0xebc7f0  SHIFTED(+42)
- #383 near_enemy_slot_pred  0xef9280 → 0xe31c00  SHIFTED(+62)
- #384 ally_near_target_slot_pred  0xef93a0 → 0xe31d20  SHIFTED(+62)
- #385 enemy_near_target_slot_pred  0xef94b0 → 0xe31e30  SHIFTED(+62)
- #400 repair_state  0xe1db70 → 0xe94250  SHIFTED(epic.rs+26, simulation.rs+0)
- #433 BattleSubPlan::action_candidates — near_allies collect_in (closure#3 필터 · closure#4 filter_map 인라인)  0xe80470 → 0xed27e0  SHIFTED(battle.rs+0, team_plan.rs+17)
- #435 BattleSubPlan::calculate_score_parameter_value::{closure} tower_pred (가칭)  0xf01e50 → 0xf3c740  SHIFTED(battle.rs+10, simulation.rs+0)
- #436 HideSubPlan::action_candidates — 부쉬 근처 최근접 인지 적 min_by_key fold (가칭)  0xe32610 → 0xeb95d0  SHIFTED(+5)
- #438 cover_provider_for_line (가칭 — 원장 #88 은 cover_provider, #105 는 free_laner_for 로 부름)  0xd7d440 → 0xd7f340  SHIFTED(+297)
- #439 line_needs_cover (가칭 — 원장 #105 는 lane_open 으로 부름)  0xd7d730 → 0xd7f630  SHIFTED(+297)
- #440 pushed_line (가칭 — 원장 #105 이름. 가장 깊이 밀린 아군 라인)  0xd7d820 → 0xd7f720  SHIFTED(+24)
- #441 wave_losing (가칭 — 원장 #88 이름)  0xd7dad0 → 0xd7f9d0  SHIFTED(+297)
- #442 mf2_cover_need_excluding_me (game_ai::plan_legacy::handler 자유 함수 — 0.5.8 심볼명과 동작 일치)  0xd7db90 → 0xd7fa90  SHIFTED(+297)
- #443 LegacyPlanHandler::update::{closure} — 아군 챔피언 수(나 제외) count (가칭)  0xd818d0 → 0xd845e0  SHIFTED(+240)
- #444 LegacyPlanHandler::update::{closure} — 적 챔피언 수 count (가칭)  0xd81980 → 0xd84690  SHIFTED(+240)
- #445 LegacyPlanHandler::update::{closure} — Battle 시작 ally_count (가칭)  0xd81a90 → 0xd842b0  SHIFTED(+280)
- #446 LegacyPlanHandler::passive_plan::{closure} — 라인 근처 아군 수 count (가칭 — 원장 #105 는 count_allies_near_line)  0xd81dc0 → 0xd847a0  SHIFTED(+297)
- #447 is_first_ally_battling_under_tower (가칭)  0xf7cf70 → 0x101a0a0  SHIFTED(+32)
- #448 resolve_join_stake::{closure} — 합류 적 필터 술어 (가칭)  0xf85670 → 0x1027940  SHIFTED(+32)
- #449 PassiveLinePlan::update near_enemies from_iter_in (V46 회귀 판정용 · 가칭)  0xe7fe50 → 0xed21c0  SHIFTED(passive_line.rs+11, blackboard.rs+3)
- #450 update_v46_lane_recall near_enemies from_iter_in (가칭)  0xe80170 → 0xed24e0  SHIFTED(passive_line.rs+8, blackboard.rs+3)
- #454 CAST_BEAMS.with(v48_cast_beams::{closure#0}) (가칭)  0xdbc420 → 0xdfc1c0  SHIFTED(local.rs+0, battle.rs+10, simulation.rs+0)
- #456 BattlePlan::update_v32 — any_threat: focused 말고 champ 근처에 인지된 적이 있나 (Iterator::any) (가칭)  0xf93930 → 0xe00a00  SHIFTED(+249)
- #457 BattlePlan::update_v32 — any_in_engage: 교전 사거리+30000 안에 인지된 전투 대상 적이 있나 (Iterator::any) (가칭)  0xf93b90 → 0xe00c60  SHIFTED(+256)
- #458 BattlePlan::allies_engaged (가칭)  0xfadf00 → 0xe1b410  SHIFTED(+22)
- #459 BattlePlan::update_v32 — chase_ok: chase 후보 필터 술어 (FnMut::call_mut) (가칭)  0xfc0b50 → 0xe32850  SHIFTED(+87)
- #462 resolve_fight_uncached — their_soaker 재선정 max_by_key fold (가칭)  0xe36cc0 → 0xebdd00  SHIFTED(+32)
- #463 resolve_fight_uncached — soaker 재선정 max_by_key fold (가칭)  0xe36e50 → 0xebde90  SHIFTED(+32)
- #464 dive_entry_soaker  0xf79f60 → 0x1016d70  SHIFTED(+147)
- #465 LegacyPlanHandler::update_trait_audit (가칭)  0xd5ad40 → 0xd58ba0  SHIFTED(+134)
- #466 check_kill::{closure} collect_healthy_allies (가칭)  0xe89d10 → 0xedc3a0  SHIFTED(+306)
- #467 handle_chat_inner::{closure} find_bush_cell (가칭)  0xd3d7c0 → 0xd37620  SHIFTED(+3)
- #468 handle_chat_inner::{closure} bot_partner_ok (가칭)  0xd3fde0 → 0xd39bc0  SHIFTED(+3)
- #470 kill_threat::{closure} collect_perceived_enemies_250k (가칭)  0xe869d0 → 0xed8d40  SHIFTED(+17)
- #472 BattlePlan::update_v32::{closure} chase_nearest_fold (가칭)  0xe35dd0 → 0xebcd90  SHIFTED(+87)
- #474 BattlePlan::update_v32::{closure} collect_near_allies (가칭)  0xe80770 → 0xed2ae0  SHIFTED(battle.rs+65, team_plan.rs+17)
- #476 calculate_interaction_action_score::{closure} enemy_targets_champ (가칭) — `(0..5).any(..)` 의 Range<usize>::try_fold 단형화  0xe4e180 → 0xff7360  SHIFTED(+45)
- #477 interaction_score::tower_in_range (가칭 — 원장 #183 이 붙인 이름)  0xe4e840 → 0xff7920  SHIFTED(+5)
- #478 tb_veto (가칭 — 원장 #205 · #263 이 붙인 이름. TB = turn-back 으로 추정)  0xe5dbb0 → 0x1005590  SHIFTED(+46)
- #479 trade_eval (가칭 — 원장 #196 이 붙인 이름)  0xe5e560 → 0x1005f40  SHIFTED(+4)
- #480 interaction_score::{closure} collect_die_enemies (가칭) — `FromIteratorIn::from_iter_in` 단형화  0xe89520 → 0xedbbb0  SHIFTED(+11)
- #481 calculate_interaction_action_score::{closure} collect_die_enemies (가칭) — `FromIteratorIn::from_iter_in` 단형화  0xe89740 → 0xedbdd0  SHIFTED(+25)
- #498 AgentVerHamster::get_input 의 `Filter<…>::count` 클로저 (가칭: count_perceived_enemies_near)  0xec6910 → 0xe99fa0  SHIFTED(+61)
- #500 LegacyPlanHandler::passive_plan 의 `any` 클로저 — laner_claims (가칭)  0xd3d6c0 → 0xd37520  SHIFTED(+280)
- #501 LegacyPlanHandler::update 의 `any` 클로저 — ally_on_line (가칭)  0xd3d880 → 0xd376e0  SHIFTED(+240)
- #502 LegacyPlanHandler::passive_plan 의 `any` 클로저 — other_claims (가칭)  0xd3da80 → 0xd378e0  SHIFTED(+280)
- #509 handle_nexus_attack::min_by_key fold (가칭)  0xe3a720 → 0xec1cb0  SHIFTED(+90)
- #520 interaction_ctx — nearest_vis_enemy min_by_key fold (가칭)  0xe33060 → 0xeba020  SHIFTED(+4)
- #521 tb_veto — 버스트 판정용 근접 적 필터 클로저 (가칭)  0xe6de10 → 0x1027260  SHIFTED(+46)
- #526 max_range_cached::{closure} — LocalKey::with 캐시 (가칭)  0xdb29d0 → 0xdf2770  SHIFTED(local.rs+0, battle.rs+256)
- #527 fight_kit_range_cached::{closure} — LocalKey::with 캐시 (가칭)  0xdb2f80 → 0xdf2d20  SHIFTED(local.rs+0, battle.rs+256)
- #528 BattlePlan::update_v32 타워 사거리 필터 — Option<&Entity>::filter (가칭)  0xf92010 → 0xdff2c0  SHIFTED(+125)
- #529 BattlePlan::update_v32::{closure} near_enemies 필터 술어 (가칭)  0xfc0260 → 0xe31f20  SHIFTED(+65)
- #530 BattlePlan::update_v32::{closure} threat_enemies 필터 술어 (가칭)  0xfc0400 → 0xe320c0  SHIFTED(+65)
- #531 BattlePlan::update_v32::{closure} 지원 대상 주변 적(nfe) 필터 술어 (가칭)  0xfc0550 → 0xe32210  SHIFTED(+118)
- #532 tower_dive_is_viable::{{closure}} near_enemies 술어 (가칭)  0xf85c40 → 0x1027660  SHIFTED(+135)
- #533 is_unreasonable_tower_dive_enemy::enemies_near_target count (가칭)  0xf85fc0 → 0x1027cc0  SHIFTED(+32)
- #541 single_tower_dive_is_viable::{closure} collect_near_allies (가칭)  0xe81880 → 0xed3bf0  SHIFTED(single_battle.rs+0, team_plan.rs+17)
- #542 SinglePlanBattle::update::{closure} collect_near_allies (가칭)  0xe84370 → 0xed66e0  SHIFTED(single_battle.rs+0, team_plan.rs+17)
- #543 SinglePlanBattle::update — any_threat_in_battle (Iterator::any) (가칭)  0xf93e50 → 0xe00f20  SHIFTED(single_battle.rs+0, blackboard.rs+3)
- #549 SingleLinePlan::update near_enemies from_iter_in (가칭)  0xe7fb30 → 0xed1ea0  SHIFTED(single_line.rs+0, blackboard.rs+3)
- #550 LegacyPlanHandler::update 클로저 — 추격 에피소드 통계 flush (가칭)  0xd3f500 → 0xd392e0  SHIFTED(+270)
- #551 LegacyPlanHandler::update 클로저 — pick_line_partner (가칭)  0xd3f7e0 → 0xd395c0  SHIFTED(+35)
- #552 LegacyPlanHandler::update 클로저 — line_claimed_by_other (가칭)  0xd3f9e0 → 0xd397c0  SHIFTED(+35)
- #553 LegacyPlanHandler::passive_plan 클로저 — lane_claim_count (가칭)  0xd3fc60 → 0xd39a40  SHIFTED(+297)
- #554 LegacyPlanHandler::update 클로저 — adc_bot_healthy (가칭)  0xd3fd70 → 0xd39b50  SHIFTED(+109)
- #555 lane_extremes (가칭)  0xd5ddb0 → 0xd5bd00  SHIFTED(+280)
- #556 laners_away_from_line (가칭)  0xd5df50 → 0xd5bea0  SHIFTED(+49)
- #557 LegacyPlanHandler::line_call_plan (가칭)  0xd5eb10 → 0xd5caf0  SHIFTED(+280)
- #559 BattlePlan::update_v32::{closure} 버스트 판정용 적 필터 (가칭)  0xfc0690 → 0xe32350  SHIFTED(+118)
- #560 BattlePlan::update_v32::{closure} 재합류 target_enemies 필터 (가칭)  0xfc07a0 → 0xe32460  SHIFTED(+125)
- #561 BattlePlan::update_v32::{closure} !busy_on_ally 필터 (가칭)  0xfc08e0 → 0xe325a0  SHIFTED(+83)
- #562 BattlePlan::update::{closure} 도움 콜 near_enemies 필터 (가칭)  0xfc0e50 → 0xe32b90  SHIFTED(+65)
- #563 DeathMatchBattle::update — RunAway 안전 판정 any (try_fold) (가칭)  0xdf8a20 → 0x10414c0  SHIFTED(death_battle.rs+0, blackboard.rs+3)
- #598 Battle::v48_kite_position::nearest_visible_enemy_fold (가칭)  0xe33200 → 0xeba1c0  SHIFTED(+10)
- #599 base_battle_action::collect_near_enemies_with_action (가칭)  0xe8d490 → 0xedfc60  SHIFTED(battle.rs+10, player.rs+0)
- #601 v21_defensive_cc_score::count_near_enemies (가칭)  0xf5c700 → 0xfa92e0  SHIFTED(+23)
- #610 build_game_finish_check_state::{closure} FINISH_AGG_CACHE 조회·집계 (가칭) — `LocalKey::with` 단형화  0xdaea40 → 0xdee7e0  SHIFTED(local.rs+0, lib.rs+256, simulation.rs+0, game.rs+2)
- #612 LegacyPlanHandler::passive_plan::ally_claims_line (가칭) — `(0..5).any(closure)` 단형화  0xd3d980 → 0xd377e0  SHIFTED(+280)
- #619 DeathMatchBattle 본체(0xdfda40) — 다이브 near_allies collect_in (가칭)  0xe81580 → 0xed38f0  SHIFTED(death_battle.rs+0, team_plan.rs+17)
- #620 DeathMatchBattle 본체(0xdfda40) — 교전권 아군 collect_in (가칭)  0xe84020 → 0xed6390  SHIFTED(death_battle.rs+0, team_plan.rs+17)
- #622 resolve_fight_uncached — soak 사망 시 soaker 재선정 max_by_key fold (가칭)  0xe36fe0 → 0xebe020  SHIFTED(+32)
- #623 tower_dive_is_viable — near_allies collect_in (가칭)  0xe81280 → 0xed35f0  SHIFTED(fight_model.rs+135, team_plan.rs+17)
- #625 tower_dive_is_viable — near_enemies filter 술어(version ≥ 3) (가칭)  0xf85840 → 0x1027370  SHIFTED(+135)
- #630 ally_laner_eta (가칭 — new_d3e400 이 붙인 이름)  0xd5aad0 → 0xd58930  SHIFTED(+49)
- #631 v2_obj_restore_safe::{closure} 근처 적 필터 술어(150000) (가칭)  0xd81000 → 0xd82f70  SHIFTED(+128)
- #634 pushed_line 의 `filter(pushed).min_by_key(from_mid)` fold (가칭)  0xefd310 → 0xf37200  SHIFTED(+24)
- #636 handle_battle_chat::{closure} 인지된 근처 적 수 count (가칭)  0xd81660 → 0xd84040  SHIFTED(+3)
- #638 handle_interact_battle::{closure} 아군 주변 적 필터 술어(150000) (가칭)  0xe40070 → 0xec3c70  SHIFTED(+50)
- #646 ally_arrival_ticks_sorted 반복자 next (가칭)  0xe6c890 → 0xf75fd0  SHIFTED(obj_contest.rs+0, objective_handlers.rs+46)

## SKEL (36)
- #3 defensive_crisis  0xf50560 → 0x1034ce0  골격 일치
- #4 handle_line_defense  0xf13ad0 → 0xf44a90  골격 일치
- #10 should_end_object_finish_kill_priority_battle  0xf83b00 → 0x1020630  골격 일치
- #12 handle_chat  0xd63af0 → 0xd63450  골격 일치
- #16 max_range_nearly_can_use  0xfb6630 → 0xe29180  골격 일치
- #35 resolve_fight_stake  0xf7c5b0 → 0x10196e0  골격 일치
- #39 is_wave_priority_start_line  0x1043580 → 0xf3d700  골격 일치
- #44 LegacyPlanHandler::take_misunderstood_received_chat  0xd61930 → 0xd5f950  골격 일치
- #88 v2_apply_assign_commit  0xd5fb50 → 0xd5db50  골격 일치
- #249 base_battle_action  0xe1fd50 → 0x1020b00  골격 일치
- #251 battle_action  0xf29e30 → 0xf8eb20  골격 일치
- #252 v16_knight_ult_zone_bonus  0xf58700 → 0xfa2470  골격 일치
- #253 LineSafeSubPlan::action_candidates  0x1031730 → 0xf68810  골격 일치
- #254 noncombat_steroid_window  0xf51ca0 → 0x1036420  골격 일치
- #255 end_check  0xe97c40 → 0xe6af00  골격 일치
- #258 SmallActionLaneMinionPosition::choose_goal  0x101e210 → 0xf5afc0  골격 일치
- #259 v48_projectile_profile  0xf2dcd0 → 0xf929c0  골격 일치
- #260 resolve_fight_stake_roster  0xf82230 → 0x101ece0  골격 일치
- #261 kite_reposition_point  0xe25610 → 0x10263c0  골격 일치
- #264 SmallActionLaneMinionPosition::push_candidate  0x101f030 → 0xf5bb20  골격 일치
- #265 v54_aoe_ally_heal_value  0xf51500 → 0x1035c80  골격 일치
- #266 TeamPlan::can_near_enemies_range  0xde3b60 → 0xdb41a0  골격 일치
- #267 expected_dps  0xf29b00 → 0xf8e7f0  골격 일치
- #294 secure_before_enemy_arrival  0xdcab20 → 0xd98eb0  골격 일치
- #295 contest_favourable  0xdce670 → 0xd9cb70  골격 일치
- #296 contest_joinable_on_engaged_epic  0xdce3e0 → 0xd9c8e0  골격 일치
- #322 open_serpen_request  0xde2e90 → 0xdb3390  골격 일치
- #325 open_morgard_request  0xde3450 → 0xdb39b0  골격 일치
- #335 lane_tower  0xde1500 → 0xdb1130  골격+호출자 일치
- #336 should_delay_serpen_for_wave_priority  0xdeb670 → 0xdbc0e0  골격 일치
- #337 should_delay_morgard_for_wave_priority  0xdeb6c0 → 0xdbc130  골격 일치
- #338 camp_contested_near  0xdc72e0 → 0xd95550  골격 일치
- #339 finish_race_window_open  0xdc73a0 → 0xd95610  골격 일치
- #340 tower_engaged_by_minions  0xdc70a0 → 0xd95310  골격 일치
- #423 can_enemy_hit_objective  0xf81560 → 0x101dcb0  골격 일치
- #424 aoe_heal_covers_low_ally  0xf51870 → 0x1035ff0  골격 일치

## IDENTICAL (317)
- #0 ult  0x10360f0 → 0x103b540  IDENTICAL
- #6 v2_response_retreat_stance  0xd743c0 → 0xd75120  IDENTICAL
- #7 sub_plan  0xf62a20 → 0x105cb70  IDENTICAL
- #8 is_end  0x1004230 → 0xf8c890  IDENTICAL
- #13 target_bush_v30  0xf641e0 → 0xe06f50  IDENTICAL
- #20 v27_active_objective_discipline  0xddf3d0 → 0xdaeef0  IDENTICAL
- #22 can_tower_focused  0xe0faf0 → 0x10630d0  IDENTICAL
- #24 v23_healthy_allies_near_point  0x10439c0 → 0xf4df20  IDENTICAL
- #26 v23_objective_setup_pressure_line  0x1044940 → 0xf4ef10  IDENTICAL
- #29 v23_recent_visible_enemies_near_point  0x1044c60 → 0xf4f230  IDENTICAL
- #30 objective_is_damaged  0x10426b0 → 0xf4cea0  IDENTICAL
- #38 can_tower_focused_when_battle  0xe11160 → 0x1064740  IDENTICAL
- #45 can_recall  0xe12e10 → 0xe226f0  IDENTICAL
- #50 check_epic_giveup  0xe1abc0 → 0xe910e0  IDENTICAL
- #52 v25_objective_far_split_pressure  0x1044410 → 0xf4e9a0  IDENTICAL
- #53 check_epic_setup  0xe19780 → 0xe8fd80  IDENTICAL
- #55 EntityPositioningCache::new  0xf60ca0 → 0xf830f0  IDENTICAL
- #57 handle_press_epic  0xdc7450 → 0xd956c0  IDENTICAL
- #60 can_trace_without_tower  0xe10a10 → 0x1063ff0  IDENTICAL
- #61 bush_distance_sq  0xf538d0 → 0xf3f7b0  IDENTICAL
- #67 v24_objective_setup_lane_pressure_ready  0xde0c80 → 0xdb0800  IDENTICAL
- #68 base_sub_goal  0xfb2d10 → 0xe21ba0  IDENTICAL
- #72 SerpenHuntAndPokePlan::is_end  0xf62c90 → 0x1031490  IDENTICAL
- #73 wave_priority_clearer_position  0x1043f60 → 0xf4e4c0  IDENTICAL
- #81 check_epic_hunt  0xe17e60 → 0xe8e410  IDENTICAL
- #82 epic_passive_plan  0xe1c1b0 → 0xe92720  IDENTICAL
- #83 EpicHuntAndPokePlan::sub_plan  0x1004620 → 0xf8ccc0  IDENTICAL
- #84 battle_check_with_list  0xf2ca70 → 0xf91760  IDENTICAL
- #86 FightSituation::build  0xf66880 → 0x1004cc0  IDENTICAL
- #92 v46_flee_gate_check  0xfb3860 → 0xe61660  IDENTICAL
- #94 check_serpen_hunt  0xfb7a50 → 0xe2a3f0  IDENTICAL
- #96 serpen_passive_plan  0xfbbd30 → 0xe2e780  IDENTICAL
- #97 SerpenHuntAndPokePlan::sub_plan  0xf631a0 → 0x1031a00  IDENTICAL
- #98 steal::evaluate_steal_for_target  0xf54e60 → 0xf40d50  IDENTICAL
- #99 steal::should_steal_now  0xf53a60 → 0xf3f940  IDENTICAL
- #101 line_backfight_support_focus  0xe16f60 → 0xe26650  IDENTICAL
- #103 position_risk_all_zero_near  0xf6ef30 → 0xfe2750  IDENTICAL
- #113 v3_deadly_edge_cells  0xe0fef0 → 0x10634d0  IDENTICAL
- #114 attack_summon_action  0xf2c080 → 0xf90d70  IDENTICAL
- #116 can_tower_focused_when_attack  0xe10fd0 → 0x10645b0  IDENTICAL
- #117 camp_idx  0xdf3500 → 0xdc4590  IDENTICAL
- #119 check_nontarget  0xf79390 → 0x10148a0  IDENTICAL
- #120 line_recall_pressure_penalty  0xf0cca0 → 0xf6f410  IDENTICAL
- #121 safe_move_avoiding_enemy_well  0x1035380 → 0x103a7d0  IDENTICAL
- #122 convert_to_move_action_target  0x10350a0 → 0x103a4f0  IDENTICAL
- #123 attack_structure_skill_action  0xf32250 → 0xf96e20  IDENTICAL
- #124 v55_seal_value  0xf502f0 → 0x1034a70  IDENTICAL
- #125 SmallActionLaneMinionPosition::should_suppress_direct_minion_attack  0x1020580 → 0xf5d070  IDENTICAL
- #126 v55_banish_penalty  0xf50960 → 0x10350e0  IDENTICAL
- #127 is_safe_recall  0xf77d90 → 0x10132a0  IDENTICAL
- #128 SmallActionTrace::expected_goal_position  0xf4dc10 → 0xfda090  IDENTICAL
- #129 should_add_self_etc_buff_action  0xf32ce0 → 0xf978b0  IDENTICAL
- #130 v55_mark_value  0xf4fd70 → 0x10344f0  IDENTICAL
- #131 noncombat_steroid_value  0xf50e80 → 0x1035600  IDENTICAL
- #132 champion_hp_value_uncached  0xe15b00 → 0xe25350  IDENTICAL
- #133 buff_value_v54  0xf4e2c0 → 0x1032a40  IDENTICAL
- #134 around::check_cell  0xf10a30 → 0x10668b0  IDENTICAL
- #135 v3_lethal_tower_position  0xe10c20 → 0x1064200  IDENTICAL
- #136 v23_should_break_objective_hunt_anchor  0x10452a0 → 0xf4f870  IDENTICAL
- #138 EpicPokeSubPlan::score  0x1031450 → 0xe4c890  IDENTICAL
- #139 SerpenPokeSubPlan::score  0xf23d20 → 0xe75aa0  IDENTICAL
- #140 SmallActionAroundBush::new_with_target  0xf0a5e0 → 0x1060a70  IDENTICAL
- #141 SmallActionPlay::get_input  0x1003110 → 0xf827c0  IDENTICAL
- #142 path_needs_tower_escape  0x1018880 → 0xf990e0  IDENTICAL
- #143 LineDefenseSubPlan::score  0xea52b0 → 0xf68440  IDENTICAL
- #144 SmallActionLaneMinionPosition::has_current_explicit_minion_action  0x10202c0 → 0xf5cdb0  IDENTICAL
- #145 SmallActionPlay::evaluation_position  0x1002290 → 0xf81bc0  IDENTICAL
- #147 line_action_economy_adjustment  0xf0d050 → 0xf6f7c0  IDENTICAL
- #148 serpen_action_score  0x1037f60 → 0xf9fd60  IDENTICAL
- #149 epic_action_score  0xe69710 → 0x1072890  IDENTICAL
- #150 v22_lane_tower_pressure_attack_allowed  0xe118c0 → 0x1064ea0  IDENTICAL
- #151 SmallActionSkill::get_input  0xf660b0 → 0x1004000  IDENTICAL
- #152 line_champion_trade_allowance  0xf0ce30 → 0xf6f5a0  IDENTICAL
- #153 SmallActionSkill2::get_input  0xf662d0 → 0x1004220  IDENTICAL
- #154 SmallActionUlt::get_input  0xf66500 → 0x1004450  IDENTICAL
- #156 v27_objective_discipline_action  0xddf560 → 0xdaf080  IDENTICAL
- #157 SmallActionAroundPositionBush::get_input  0xf09e40 → 0x10604c0  IDENTICAL
- #158 line_minion_action_candidates  0x10375c0 → 0xf722a0  IDENTICAL
- #161 lane_minion_position_action  0x10370b0 → 0xf71d90  IDENTICAL
- #162 v57_summon_command_score  0xf52dc0 → 0x1037540  IDENTICAL
- #163 abstract_input::skill  0x1036560 → 0x103b9b0  IDENTICAL
- #164 abstract_input::skill2  0x1036cd0 → 0x103c120  IDENTICAL
- #165 action_eval::evaluate_action  0xf0f590 → 0xf708f0  IDENTICAL
- #166 utils::can1v1win  0xe17700 → 0xe26df0  IDENTICAL
- #167 SmallActionLaneMinionPosition::get_input  0x1020ac0 → 0xf5d5b0  IDENTICAL
- #169 calculate_serpen_action_score  0x1038480 → 0xfa02c0  IDENTICAL
- #170 calculate_epic_action_score  0xe69c30 → 0x1072df0  IDENTICAL
- #173 SmallActionAroundHide::get_input  0xdc6ec0 → 0xd94fd0  IDENTICAL
- #174 EpicPokeSubPlan::action_candidates_old  0x1030120 → 0xe4b560  IDENTICAL
- #175 SerpenPokeSubPlan::action_candidates_old  0xf22a40 → 0xe74780  IDENTICAL
- #176 SmallActionTrace::get_input  0xf4bfe0 → 0xfd4b00  IDENTICAL
- #177 SmallActionAroundRegion::get_input  0xf0b260 → 0x10616f0  IDENTICAL
- #184 SmallActionRecall::get_input  0x1007680 → 0xf218a0  IDENTICAL
- #185 get_input_target  0x1032b50 → 0x1037fa0  IDENTICAL
- #187 position_eval_at  0xf67150 → 0xfda970  IDENTICAL
- #189 DefenseNexusSubPlan::action_candidates  0xeb2fb0 → 0xe89380  IDENTICAL
- #190 AttackNexusSubPlan::action_candidates  0xe52f70 → 0xff8fa0  IDENTICAL
- #193 JungleSubPlan::action_candidates  0xeb6780 → 0xf6baf0  IDENTICAL
- #196 LineDefenseSubPlan::action_candidates  0xe9cad0 → 0xf5fc70  IDENTICAL
- #197 SerpenHuntSubPlan::action_candidates  0x10212d0 → 0xf84dd0  IDENTICAL
- #198 EpicHuntSubPlan::action_candidates  0xe54c50 → 0x1057160  IDENTICAL
- #199 EpicPokeSubPlan::action_candidates  0x102cb80 → 0xe47fc0  IDENTICAL
- #200 SerpenPokeSubPlan::action_candidates  0xf1f4b0 → 0xe711f0  IDENTICAL
- #201 abstract_input::attack  0x1036940 → 0x103bd90  IDENTICAL
- #204 calculate_score_parameter  0xf714b0 → 0xf99480  IDENTICAL
- #209 build_minion_wave_snapshot  0xe14200 → 0xe23a50  IDENTICAL
- #215 v16_gambler_ult_cc_bonus  0xf57d80 → 0xfa1af0  IDENTICAL
- #216 unsafe_v19_non_champion_walkup  0xea3f80 → 0xf67110  IDENTICAL
- #217 v17_runaway_counterattack_bonus  0xf5a5f0 → 0xfa4360  IDENTICAL
- #221 precompute_champion_powers  0xe16760 → 0xe25e50  IDENTICAL
- #223 DefenseNexusSubPlan::score  0xeb6190 → 0xe8c560  IDENTICAL
- #227 v47_tower_focus_position_dangerous  0xe11350 → 0x1064930  IDENTICAL
- #232 v30_line_champion_action_tower_aggro_risk  0xe127f0 → 0x1065dd0  IDENTICAL
- #234 JungleSubPlan::score  0xeb93c0 → 0xf6e9e0  IDENTICAL
- #235 AttackNexusSubPlan::score  0xe54970 → 0xffa9a0  IDENTICAL
- #236 v15_can_keep_support_pressure  0xf59790 → 0xfa3500  IDENTICAL
- #237 RecallSubPlan::score  0xea9460 → 0xf8c6d0  IDENTICAL
- #238 v22_current_line_non_champion_action_tower_risk  0xe12ab0 → 0x1066090  IDENTICAL
- #240 LineDefenseSubPlan::calculate_score_parameter_value  0xea4cf0 → 0xf67e80  IDENTICAL
- #241 RecallSubPlan::action_candidates  0xea9140 → 0xf8c3e0  IDENTICAL
- #242 StealSubPlan::score  0x102ca70 → 0x1057050  IDENTICAL
- #243 trace::SmallActionTrace::is_end  0xf4be90 → 0xfd49b0  IDENTICAL
- #269 losing_contest_with_lane_deficit  0xdcaab0 → 0xd98e40  IDENTICAL
- #270 estimated_objective_kill_tick  0xdce4e0 → 0xd9c9e0  IDENTICAL
- #271 call_reaction_delay_remaining  0xdcd100 → 0xd9b570  IDENTICAL
- #272 call_misunderstood_roll  0xdce7f0 → 0xd9ccf0  IDENTICAL
- #273 enemy_contesters_perceived  0xdca080 → 0xd983e0  IDENTICAL
- #274 flush_contest_stats  0xdcd600 → 0xd9bab0  IDENTICAL
- #275 slot_can_hold_objective  0xdc9560 → 0xd97840  IDENTICAL
- #276 slot_safe_near_objective  0xdca360 → 0xd986c0  IDENTICAL
- #277 healthy_ally_slot_filter  0xfc0160 → 0x1075020  IDENTICAL
- #278 healthy_ally_slot_near_point_filter  0xf19490 → 0xf50180  IDENTICAL
- #279 enemy_assigned_near_point  0xf19320 → 0xf50010  IDENTICAL
- #280 count_long_kill_contest  0xdc8d80 → 0xd96ff0  IDENTICAL
- #281 collect_healthy_allies_near_point  0xe828c0 → 0xed4c30  IDENTICAL
- #282 contest_record_memo  0xdb9360 → 0xdf9100  IDENTICAL
- #283 single_committed_slot_gate  0xdca8e0 → 0xd98c70  IDENTICAL
- #285 enemy_slot_is_contest_threat  0xf19630 → 0xf50320  IDENTICAL
- #286 enemy_eta_to_camp  0xdc9bb0 → 0xd97ec0  IDENTICAL
- #287 enough_allies_gathered  0xdcdcf0 → 0xd9c1a0  IDENTICAL
- #288 assigned_contest_slot  0xdc8670 → 0xd968e0  IDENTICAL
- #289 build_contest_record  0xf17410 → 0xf4b3d0  IDENTICAL
- #290 obj_contest_subplan_actions  0xe51c80 → 0xff7bd0  IDENTICAL
- #291 contest_tick_bookkeeping  0xdcac10 → 0xd98fa0  IDENTICAL
- #348 deep_push_line_enemies_collect  0xe867d0 → 0xed8b40  IDENTICAL
- #352 line_enemy_healthy_perceived  0xef9160 → 0xfe8f20  IDENTICAL
- #353 nearest_perceived_enemy_dist_fold  0xe339c0 → 0xeba980  IDENTICAL
- #358 uncovered_losing_line_find  0xee6ab0 → 0xfcb230  IDENTICAL
- #359 pushed_line_with_laner_find  0xee6da0 → 0xfcb520  IDENTICAL
- #360 line_gank_feasible  0xeea2d0 → 0xfce640  IDENTICAL
- #362 deep_push_gank_plan  0xee9420 → 0xfcd7a0  IDENTICAL
- #386 epic_enemies_can_reach_count  0xe27300 → 0xe99cc0  IDENTICAL
- #387 serpen_enemies_can_reach_count  0xfc17a0 → 0xe33390  IDENTICAL
- #388 epic_healthy_allies_count  0xe275e0 → 0xe9a120  IDENTICAL
- #389 serpen_healthy_allies_count  0xfc1a80 → 0xe33670  IDENTICAL
- #390 epic_perceived_enemy_near_camp_any  0xdf84e0 → 0xe693b0  IDENTICAL
- #391 epic_nearest_perceived_enemy_to_camp  0xdf8ca0 → 0xe69510  IDENTICAL
- #392 epic_nearest_perceived_enemy_fold  0xe36a30 → 0xebda70  IDENTICAL
- #393 any_line_losing_hard  0xf93f80 → 0xe01050  IDENTICAL
- #394 healthy_champs_collect  0xe8ad70 → 0xedd400  IDENTICAL
- #395 serpen_fight_favourable  0xfbce70 → 0xe2f990  IDENTICAL
- #396 serpen_enemy_can_reach_pred  0xfc15f0 → 0xe331e0  IDENTICAL
- #397 serpen_enemies_can_reach_collect  0xe82e70 → 0xed51e0  IDENTICAL
- #398 ally_serpen_join_eta  0xfc1300 → 0xe32ef0  IDENTICAL
- #399 healthy_perceived_enemy_off_top_jungle  0xfc1490 → 0xe33080  IDENTICAL
- #401 target_outside_tower_reach_skill  0xe4e360 → 0x1041e30  IDENTICAL
- #402 target_outside_tower_reach_skill2  0xe4e500 → 0x1041fd0  IDENTICAL
- #403 target_outside_tower_reach_ult  0xe4e6a0 → 0x1042170  IDENTICAL
- #404 target_outside_tower_reach_skill  0x101d0a0 → 0xf81550  IDENTICAL
- #405 target_outside_tower_reach_skill2  0x101d240 → 0xf816f0  IDENTICAL
- #406 target_outside_tower_reach_ult  0x101d3e0 → 0xf81890  IDENTICAL
- #407 target_outside_tower_reach_skill  0x101d580 → 0xe3e810  IDENTICAL
- #408 target_outside_tower_reach_skill2  0x101d720 → 0xe3e9b0  IDENTICAL
- #409 target_outside_tower_reach_ult  0x101d8c0 → 0xe3eb50  IDENTICAL
- #410 target_outside_tower_reach_skill  0xf1d4a0 → 0xe696a0  IDENTICAL
- #411 target_outside_tower_reach_skill2  0xf1d640 → 0xe69840  IDENTICAL
- #412 target_outside_tower_reach_ult  0xf1d7e0 → 0xe699e0  IDENTICAL
- #413 act_candidate_filter  0xe6cf80 → 0x1074490  IDENTICAL
- #414 act_candidate_filter  0x10454b0 → 0xfa8690  IDENTICAL
- #415 act_candidate_filter  0x1046040 → 0xe62e50  IDENTICAL
- #416 act_candidate_filter  0xf43350 → 0xe98fe0  IDENTICAL
- #417 threat_enemy_pred  0xe6d9c0 → 0x1074ed0  IDENTICAL
- #418 threat_enemy_pred  0x1045ef0 → 0xfa90d0  IDENTICAL
- #419 ally_support_skill_retain  0xe7b600 → 0xecd970  IDENTICAL
- #420 ally_support_skill_retain  0xe74690 → 0xec6a00  IDENTICAL
- #421 ally_support_skill_retain  0xe7d430 → 0xecf7a0  IDENTICAL
- #422 ally_support_skill_retain  0xe764c0 → 0xec8830  IDENTICAL
- #425 LineDefenseSubPlan::ally_support_skill_retain (가칭 · action_candidates closure#5 retain)  0xe78170 → 0xeca4e0  IDENTICAL
- #427 SingleLinePlan::update (가칭)  0xe99720 → 0xe6de30  IDENTICAL
- #428 SinglePlanLine::sub_plan (check_bot_lane_2v1 인라인)  0xe9b6a0 → 0xe6fdb0  IDENTICAL
- #430 BattleSubPlan::action_candidates — claim anchor 최근접 인지 적 min_by_key fold (가칭)  0xe32ed0 → 0xeb9e90  IDENTICAL
- #431 BattleSubPlan::base_positioning — support_target 대체 최근접 인지 적 min_by_key fold (가칭)  0xe34ae0 → 0xebbaa0  IDENTICAL
- #432 BattleSubPlan::base_positioning — Kiting 최근접 인지 적(20만 이내) min_by_key fold (가칭)  0xe34c70 → 0xebbc30  IDENTICAL
- #434 BattleSubPlan::action_candidates — ne2(20만 이내 인지 적) collect_in (가칭)  0xe87e60 → 0xeda340  IDENTICAL
- #437 JungleSubPlan::action_candidates — 디버그 nearest_vis_champ(최근접 인지 적 거리/1000) min fold (가칭)  0xe368c0 → 0xebd900  IDENTICAL
- #451 BigPlan::is_end (가칭 · 변형별 is_end 분배)  0xf038d0 → 0xf5a200  IDENTICAL
- #452 SerpenHuntAndPokePlan::is_end 의 min_by_key fold — 최근 인지된 적 중 캠프 최근접 (가칭)  0xe352c0 → 0xebc280  IDENTICAL
- #453 contest_steal_action (가칭)  0xf54b80 → 0xf40a70  IDENTICAL
- #455 BattleSubPlan::action_candidates 의 enemies.any(타워 사거리 안 적) (가칭)  0xdf8640 → 0xff7540  IDENTICAL
- #460 EpicHuntAndPokePlan::is_end — 인지된 적 챔피언 min_by_key(캠프 거리) fold (가칭)  0xe35120 → 0xebc0e0  IDENTICAL
- #461 FightSituation::build — 아군 기준 최근접 적 min_by_key fold (가칭)  0xe363d0 → 0xebd410  IDENTICAL
- #471 BigPlan::sub_plan  0xf04160 → 0xf5aaa0  IDENTICAL
- #473 base_sub_goal::{closure} nearest_enemy_fold (가칭)  0xe36620 → 0xebd660  IDENTICAL
- #475 SinglePlanBattle::update  0xf9d720 → 0xe01f20  IDENTICAL
- #482 noncombat_steroid_window::{closure} in_window (가칭 — 원장 #254 가 붙인 이름) — 0xf4b3d0 의 복제 단형화  0xf02a50 → 0xf3ce10  IDENTICAL
- #483 noncombat_steroid_window::{closure} in_window (가칭 — 원장 #254 가 붙인 이름)  0xf4b3d0 → 0x10309b0  IDENTICAL
- #484 fight_check::slot_cc_time_cached (가칭 — 원장 #180 이 붙인 이름) — `LocalKey<RefCell<SlotCcCache>>::with` 인스턴스  0xdb9ea0 → 0xdf9c40  IDENTICAL
- #485 wave_priority_clearer_position 담당자 filter+min_by_key fold (가칭)  0xe31240 → 0xeb8200  IDENTICAL
- #486 pe_cand_masks — LocalKey::with 캐시 (가칭)  0xdafe10 → 0xdefbb0  IDENTICAL
- #487 expected_attack_damage_cached — LocalKey::with 캐시 (가칭)  0xdb0340 → 0xdf00e0  IDENTICAL
- #488 tower_minion_in_range_count_cached — LocalKey::with 캐시 (가칭)  0xdb05c0 → 0xdf0360  IDENTICAL
- #489 entity_positioning_cache_cached — LocalKey::with 캐시 (가칭)  0xdb0890 → 0xdf0630  IDENTICAL
- #490 SmallActionAround::get_input — 최근접 인지 적 min_by_key fold (가칭)  0xe33390 → 0xeba350  IDENTICAL
- #491 find_hidden_path (가칭)  0xf10ea0 → 0x1066d20  IDENTICAL
- #492 build_hide_grids (가칭)  0xf110b0 → 0x1066f30  IDENTICAL
- #493 escape_cell (가칭)  0xf118f0 → 0x1067770  IDENTICAL
- #495 fight_check::slot_ready_cached (가칭) — `LocalKey<RefCell<SlotReadyCache>>::with` 인스턴스  0xdba150 → 0xdf9ef0  IDENTICAL
- #496 fight_check::estimate_camp_clear_ticks (가칭)  0xf2d5c0 → 0xf922b0  IDENTICAL
- #497 finish_race::finish_race (가칭)  0xef4f80 → 0xf30c00  IDENTICAL
- #499 action_eval::lane_anchor_gain 의 `LAG_MEMO.with` 클로저 (가칭: lag_memo_lane_minions)  0xdbbec0 → 0xdfbc60  IDENTICAL
- #504 line_defense::tower_not_cover 클로저(Skill) (가칭)  0xe961f0 → 0xf592b0  IDENTICAL
- #505 line_defense::tower_has_enemy_in_range 클로저 (가칭)  0xf01780 → 0xf3c070  IDENTICAL
- #506 v24_lane_pressure_ready::count_placed_allies (가칭)  0xdf45b0 → 0xdc5640  IDENTICAL
- #507 v24_lane_pressure_ready::count_healthy_allies (가칭)  0xdf47b0 → 0xdc5840  IDENTICAL
- #508 v24_should_check_camp::checker_candidate (가칭)  0xe40780 → 0xec4380  IDENTICAL
- #510 wave_priority_clearer_position::min_by_key 시작 (가칭)  0x101c750 → 0xf3b1e0  IDENTICAL
- #511 defer_serpen_contest (가칭)  0x1042760 → 0xf4cf50  IDENTICAL
- #512 is_object_being_taken_by_enemy  0x1043d70 → 0xf4e2d0  IDENTICAL
- #513 DeathMatchBattle::decide_deathmatch  0xdf94f0 → 0x10458e0  IDENTICAL
- #515 SmallActionRunAway::get_input — 최근접 인지 적 챔프 min_by_key fold  0xe36240 → 0xebd280  IDENTICAL
- #516 LocalKey::with — champion_hp_value 스레드 로컬 캐시 (가칭)  0xdba970 → 0xdfa710  IDENTICAL
- #517 MinionHpTrajectory::hp_at_tick  0xe5c4a0 → 0xf6b960  IDENTICAL
- #518 MinionWaveSnapshot::find  0xf078b0 → 0xf6b2e0  IDENTICAL
- #519 MinionHpTrajectory::hp_at_tick (사본 — 0xe5c4a0 과 같은 코드)  0xf0b140 → 0x1004680  IDENTICAL
- #522 defensive_crisis — 근처 적 챔프 필터 클로저 (가칭)  0xf5bea0 → 0x103ccd0  IDENTICAL
- #523 v2_response_retreat_stance::{closure} 최근접 적 필터 술어(200000) (가칭)  0xe40230 → 0xec3e30  IDENTICAL
- #524 v2_response_retreat_stance::{closure} near_enemies 필터 술어(150000) (가칭)  0xe40400 → 0xec4000  IDENTICAL
- #525 ActiveRecallPlan::is_end  0xf1f360 → 0x1031340  IDENTICAL
- #534 LineGankCoverPlan::next_plan nearest_enemy min_by_key fold (가칭)  0xe35460 → 0xebc420  IDENTICAL
- #535 LineGankCoverPlan::next_plan near_enemies_p 술어 (가칭)  0xf85350 → 0xe318e0  IDENTICAL
- #536 LineGankCoverPlan::next_plan 루프 near_allies_p 술어 (가칭)  0xf85470 → 0xe31a00  IDENTICAL
- #537 LineGankCoverPlan::next_plan 루프 near_enemies_p 술어 (가칭)  0xf85580 → 0xe31b10  IDENTICAL
- #539 SerpenHuntAndBattlePlan::sub_plan  0xfa2850 → 0x105cf40  IDENTICAL
- #540 SinglePlanBattle::update focused 최근접 적 fold (가칭)  0xe33770 → 0xeba730  IDENTICAL
- #544 single_battle::single_tower_dive_is_viable  0xfb4c20 → 0xe27550  IDENTICAL
- #545 SinglePlanBattle::update::{closure} near_enemy_pred (가칭)  0xfbfca0 → 0xe31420  IDENTICAL
- #546 SinglePlanBattle::update::{closure} near_focused_enemy_pred (가칭)  0xfbfe40 → 0xe315c0  IDENTICAL
- #547 SinglePlanBattle::update::{closure} help_near_enemy_pred (가칭)  0xfbff80 → 0xe31700  IDENTICAL
- #548 single_tower_dive_is_viable::{closure} near_enemy_pred (가칭)  0xfc1180 → 0xe32d70  IDENTICAL
- #564 DeathMatchBattle::update::{closure} near_enemies 필터 (가칭)  0xe266b0 → 0x1073fd0  IDENTICAL
- #565 DeathMatchBattle::update::{closure} 아군 anchor 주변 적 필터 (가칭)  0xe26850 → 0x1074170  IDENTICAL
- #566 DeathMatchBattle::update::{closure} 도움 콜 near_enemies 필터 (가칭)  0xe26990 → 0x10742b0  IDENTICAL
- #567 DeathMatchBattle::update::{closure} 다이브 중 near_enemies 필터 (가칭)  0xe26e90 → 0x10752a0  IDENTICAL
- #568 tower_minion_in_range_count_cached::{closure} 라인1 미니언 사거리 count 폴드 (가칭)  0xe3ea90 → 0xec24d0  IDENTICAL
- #569 tower_minion_in_range_count_cached::{closure} 라인0 미니언 사거리 count 폴드 (가칭)  0xe408a0 → 0xec44a0  IDENTICAL
- #570 position_risk_all_zero_near 근접 인지 적 small_action 수집 collect (가칭)  0xe8cdb0 → 0xedf580  IDENTICAL
- #571 tower_minion_in_range_count_cached 라인2 슬라이스 count 폴드 (가칭)  0xefdc00 → 0xf37e80  IDENTICAL
- #572 calculate_score_parameter 근접 아군 small_action 필터 Iterator::next (가칭)  0xe37f00 → 0xebefa0  IDENTICAL
- #573 calculate_score_parameter::{closure} 타워 사거리 미니언 count 폴드 :2161 (가칭)  0xe3f120 → 0xec2b60  IDENTICAL
- #574 calculate_score_parameter::{closure} 타워 사거리 미니언 count 폴드 :2176 (가칭)  0xe3f2d0 → 0xec2d10  IDENTICAL
- #575 calculate_score_parameter::{closure} 타워 사거리 미니언 count 폴드 :2218 (가칭)  0xe3f480 → 0xec2ec0  IDENTICAL
- #576 calculate_score_parameter::{closure} 타워 사거리 미니언 count 폴드 :2265 (가칭)  0xe3f630 → 0xec3070  IDENTICAL
- #577 calculate_score_parameter 미니언 사거리 count 클로저 @2161 (가칭)  0xe40f40 → 0xec4b40  IDENTICAL
- #578 calculate_score_parameter 미니언 사거리 count 클로저 @2176 (가칭)  0xe410f0 → 0xec4cf0  IDENTICAL
- #579 calculate_score_parameter 미니언 사거리 count 클로저 @2218 (가칭)  0xe412a0 → 0xec4ea0  IDENTICAL
- #580 calculate_score_parameter 미니언 사거리 count 클로저 @2265 (가칭)  0xe41450 → 0xec5050  IDENTICAL
- #581 calculate_score_parameter near_allies_with_action collect_in (가칭)  0xe8d990 → 0xee03e0  IDENTICAL
- #582 calculate_score_parameter near_enemies_with_action collect_in (가칭)  0xe8db30 → 0xee0580  IDENTICAL
- #583 Copied<slice::Iter<&Entity>>::fold — 미니언 사거리 count @2161 (가칭)  0xefe920 → 0xf38ba0  IDENTICAL
- #584 Copied<slice::Iter<&Entity>>::fold — 미니언 사거리 count @2176 (가칭)  0xefec70 → 0xf38ef0  IDENTICAL
- #585 Copied<slice::Iter<&Entity>>::fold — 미니언 사거리 count @2218 (가칭)  0xefefc0 → 0xf39240  IDENTICAL
- #586 DeathMatchBattle::update  0xdfda40 → 0x1049eb0  IDENTICAL
- #587 can_tower_focused::{closure} 미니언 count fold — top 조각 (가칭)  0xe40a50 → 0xec4650  IDENTICAL
- #588 can_tower_focused_when_attack::{closure} count fold — top 조각 (가칭)  0xe40c00 → 0xec4800  IDENTICAL
- #589 v47_siege_stance::{closure} 타워 근처 인지 적 챔프 collect (가칭)  0xe89af0 → 0xedc180  IDENTICAL
- #590 can_tower_focused 미니언 count — Copied<Iter>::fold bottom 조각 (가칭)  0xefdf50 → 0xf381d0  IDENTICAL
- #591 can_tower_focused_when_attack count — Copied<Iter>::fold bottom 조각 (가칭)  0xefe2a0 → 0xf38520  IDENTICAL
- #592 can_tower_focused_when_attack any — Copied<Iter>::try_fold bottom 조각 (가칭)  0xf00000 → 0xf3a280  IDENTICAL
- #593 can_tower_focused_when_attack::{closure} any 검사 — mid 조각 (가칭)  0xf5b8d0 → 0x103c700  IDENTICAL
- #594 can_tower_focused_when_attack::{closure} any 검사 — top 조각 (가칭)  0xf5c060 → 0x103ce90  IDENTICAL
- #595 LocalKey::with<precompute_champion_powers::{closure#0}>  0xdb2240 → 0xdf1fe0  IDENTICAL
- #596 bush_distance_sq::fold_min (가칭)  0xe374c0 → 0xebe560  IDENTICAL
- #597 Battle::base_positioning::enemy_in_tower_reach_any (가칭)  0xdf8830 → 0xff7730  IDENTICAL
- #600 v15_can_keep_support_pressure::enemy_near_ally_any (가칭)  0xf4af10 → 0xf81090  IDENTICAL
- #602 death_battle::effect_base_value (가칭)  0x101db50 → 0x1042c00  IDENTICAL
- #603 death_battle::effect_target_value (가칭)  0x101dd00 → 0x1042db0  IDENTICAL
- #604 deathmatch_incoming_threat::projectile_threat (가칭)  0x101df60 → 0x1043010  IDENTICAL
- #605 check_kill_die_tick::{closure} TLS 캐시 조회 (가칭) — `LocalKey<RefCell<DieTickCache>>::with` 단형화  0xdaf3c0 → 0xdef160  IDENTICAL
- #606 v48_projectile_profile::{closure} TLS 조회 (가칭) — `LocalKey<RefCell<V48ProjCache>>::with` 단형화  0xdaf7f0 → 0xdef590  IDENTICAL
- #607 v48_projectile_profile::{closure} TLS 저장 (가칭) — `LocalKey<RefCell<V48ProjCache>>::with` 단형화  0xdafb70 → 0xdef910  IDENTICAL
- #608 battle_action::near_enemies_with_action Filter::next (가칭)  0xe37cb0 → 0xebed50  IDENTICAL
- #609 battle_action::near_enemies_with_action collect_in (가칭) — `FromIteratorIn::from_iter_in` 단형화  0xe8cc10 → 0xedf3e0  IDENTICAL
- #614 LocalKey::with — precompute_champion_powers 메모 저장 closure#4 (가칭)  0xdb2420 → 0xdf21c0  IDENTICAL
- #615 line_backfight_support_focus::{closure#1} — 적 후보 filter_map  0xe26260 → 0xe30fd0  IDENTICAL
- #616 line_backfight_support_focus 적 순회 min_by_key fold (가칭)  0xe304b0 → 0xeb7470  IDENTICAL
- #617 line_backfight_support_focus 아군 순회 min_by_key fold (가칭)  0xe30ae0 → 0xeb7aa0  IDENTICAL
- #618 DeathMatchBattle 본체(0xdfda40) — 250000 안 최근접 인지·비무시 적 min_by_key fold (가칭)  0xe33520 → 0xeba4e0  IDENTICAL
- #627 DeathBattleSubPlan::calculate_score_parameter_value  0x1029930 → 0x10538f0  IDENTICAL
- #629 dm_flee_survival  0x1039de0 → 0x1069fc0  IDENTICAL
- #637 v2_response_retreat_stance 의 `filter(..).min_by_key(dist²)` fold (가칭)  0xe34830 → 0xebb7f0  IDENTICAL
- #639 death_battle::deathmatch_lean_bias (가칭)  0x1041600 → 0x10717e0  IDENTICAL
- #640 death_battle::max_dodgeable_projectile_damage (가칭)  0x1042350 → 0x1072530  IDENTICAL
- #641 death_battle::collect_perceived_enemy_actions (가칭)  0xe8d0e0 → 0xedf8b0  IDENTICAL
- #642 death_battle::ally_structure_covers_enemy 클로저 (가칭)  0xf010b0 → 0xf3b9a0  IDENTICAL
- #643 line_defense::tower_not_cover 클로저(Skill2) (가칭)  0xe96390 → 0xf59450  IDENTICAL
- #644 line_defense::tower_not_cover 클로저(Ult) (가칭)  0xe96530 → 0xf595f0  IDENTICAL
- #645 line_defense::action_candidates closure#3 (가칭)  0xec62b0 → 0xf76d20  IDENTICAL
- #647 position_eval_at 캐시 조회 클로저 (가칭)  0xdb00d0 → 0xdefe70  IDENTICAL
- #648 calculate_score_parameter 미니언 count — Copied<Iter>::fold bottom 조각 (가칭)  0xeff310 → 0xf39590  IDENTICAL
- #649 ChampionScoreParameter::possible_risk_window (가칭)  0xf65e40 → 0xf8e310  IDENTICAL
- #650 SmallActionAroundBush::new_with_target 후보 셀 collect (가칭)  0xe6aea0 → 0xf74350  IDENTICAL
- #651 SmallActionAroundBush::new_with_out_line 후보 셀 collect (가칭)  0xe6b180 → 0xf74630  IDENTICAL
- #652 SmallActionLaneMinionPosition::is_end  0x1020910 → 0xf5d400  IDENTICAL
- #653 v47_siege_stance 메모 조회 — LocalKey::with 클로저 (가칭)  0xdb11e0 → 0xdf0f80  IDENTICAL
- #654 v22_lane_tower_pressure_attack_allowed has_enemy_threat any 클로저 (가칭)  0xdf8310 → 0x10412f0  IDENTICAL
- #655 can_tower_focused::{closure} 미니언 count fold — mid 조각 (가칭)  0xe3ec40 → 0xec2680  IDENTICAL
- #656 can_tower_focused_when_attack::{closure} count fold — mid 조각 (가칭)  0xe3edf0 → 0xec2830  IDENTICAL

## NOADDR (2)
- #2 sub_plan  0xNone → -  
- #17 new  0xNone → -  
