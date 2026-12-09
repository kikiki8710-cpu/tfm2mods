# AI 판단함수 버전 대조

| | 구 | 신 |
|---|---|---|
| exe | `TeamfightManager2.exe` | `TeamfightManager2.exe` |
| sha256[:16] | `2eac6113c30d17c0` | `7aa5b1308f7527b7` |
| AI 계층 함수 | 1024 | 1059 |

## 요약

- ★**소스가 바뀐 함수(EDITED) = 289개** ← 이번 버전에서 실제로 볼 곳
- 행만 밀림(SHIFTED) = 357개 · 소스 무변경(IDENTICAL) = 136개
- 인라인 병합(MERGED) = 0개 · 사라짐 = 242개 · 새로 생김 = 277개

> 판정은 **Rust 패닉 Location**(모듈·행·열) 기준이다. 유사도는 자매쌍에서 원리적으로
> 오답을 내므로 쓰지 않는다(2026-09-05 실측: serpen_hunt 의 유사도 1위가 epic_hunt).

## 사라진 함수

- `0xf221d0` game-ai\src\rl.rs (1033 B) — Location 1개
- `0xf22660` game-ai\src\rl.rs (1501 B) — Location 1개
- `0xf22e00` game-ai\src\plan\big_plan\battle.rs (303 B) — Location 2개
- `0xf23a00` game-ai\src\plan\big_plan\battle.rs (357 B) — Location 1개
- `0xf23b70` game-ai\src\plan\big_plan\battle.rs (2229 B) — Location 3개
- `0xf24ed0` game-ai\src\plan\big_plan\battle.rs (368 B) — Location 1개
- `0xf25050` game-ai\src\plan\big_plan\single_battle.rs (772 B) — Location 1개
- `0xf267f0` game-ai\src\plan\big_plan\single_battle.rs (12740 B) — Location 7개
- `0xf2a0c0` game-ai\src\plan\big_plan\serpen\hunt_and_poke.rs (4215 B) — Location 4개
- `0xf2b2d0` game-ai\src\plan\big_plan\battle.rs (8880 B) — Location 1개
- `0xf39b70` game-ai\src\plan\big_plan\battle.rs (1172 B) — Location 1개
- `0xf3b040` game-ai\src\plan\big_plan\battle.rs (2208 B) — Location 1개
- `0xf42100` game-ai\src\plan\big_plan\battle.rs (17139 B) — Location 5개
- `0xf475e0` game-ai\src\plan\big_plan\battle.rs (1247 B) — Location 1개
- `0xf48440` game-ai\src\plan\big_plan\battle.rs (3021 B) — Location 3개
- `0xf4a260` game-ai\src\plan_skip.rs (1071 B) — Location 1개
- `0xf4b5e0` game-ai\src\plan\big_plan\single_battle.rs (926 B) — Location 1개
- `0xf4be00` game-ai\src\plan\big_plan\battle.rs (559 B) — Location 1개
- `0xf4d3c0` game-ai\src\plan\big_plan\battle.rs (2500 B) — Location 1개
- `0xf4f320` game-ai\src\plan\big_plan\battle.rs (434 B) — Location 1개
- `0xf53f80` game-ai\src\finish_race.rs (207 B) — Location 2개
- `0xf54130` game-ai\src\plan\big_plan\single_battle.rs (379 B) — Location 1개
- `0xf542b0` game-ai\src\plan\big_plan\single_battle.rs (318 B) — Location 1개
- `0xf543f0` game-ai\src\plan\big_plan\single_battle.rs (484 B) — Location 1개
- `0xf545e0` game-ai\src\plan\big_plan\battle.rs (639 B) — Location 1개
- `0xf54860` game-ai\src\plan\big_plan\battle.rs (496 B) — Location 1개
- `0xf54b80` game-ai\src\plan\big_plan\single_battle.rs (613 B) — Location 2개
- `0xf54df0` game-ai\src\plan\big_plan\battle.rs (378 B) — Location 1개
- `0xf6ef90` game-ai\src\action_score.rs (1413 B) — Location 3개
- `0xf707d0` game-ai\src\action_score.rs (10136 B) — Location 15개
- `0xf7c1e0` game-ai\src\action_score.rs (973 B) — Location 1개
- `0xf9c0d0` game-ai\src\plan\team_plan\gank_gates.rs (495 B) — Location 2개
- `0xf9cc70` game-ai\src\plan\sub_plan\epic_poke.rs (3811 B) — Location 6개
- `0xf9dd20` game-ai\src\plan\sub_plan\epic_poke.rs (2819 B) — Location 3개
- `0xfa3a60` game-ai\src\plan\sub_plan\battle.rs (264 B) — Location 1개
- `0xfabeb0` game-ai\src\plan\handler.rs (1704 B) — Location 1개
- `0xfcd000` game-ai\src\plan\handler\assign.rs (15043 B) — Location 8개
- `0xfd0bc0` game-ai\src\plan\handler\assign.rs (645 B) — Location 1개
- `0xfd1310` game-ai\src\plan\handler\assign.rs (425 B) — Location 1개
- `0xfd3030` game-ai\src\plan\handler\assign.rs (195 B) — Location 1개
- `0xfd3ca0` game-ai\src\plan\handler\engage.rs (156 B) — Location 1개
- `0xfd4790` game-ai\src\plan\handler\engage.rs (698 B) — Location 1개
- `0xfd5e00` game-ai\src\plan\handler\engage.rs (1597 B) — Location 2개
- `0xfdff00` game-ai\src\plan\handler\engage.rs (941 B) — Location 1개
- `0xfedb30` game-ai\src\plan\handler\scene_feedback.rs (11089 B) — Location 1개
- `0xff8870` game-ai\src\plan\handler\signal.rs (379 B) — Location 1개
- `0x100aa80` game-ai\src\score_parameter.rs (475 B) — Location 1개
- `0x100fd70` game-ai\src\plan\sub_plan\line_defense.rs (2203 B) — Location 2개
- `0x10114d0` game-ai\src\plan\sub_plan\battle_common.rs (447 B) — Location 1개
- `0x101aa40` game-ai\src\plan\sub_plan\battle_common.rs (1353 B) — Location 2개
- `0x101eea0` game-ai\src\plan\sub_plan\battle_common.rs (4863 B) — Location 4개
- `0x1020cd0` game-ai\src\plan\sub_plan\battle_common.rs (6761 B) — Location 3개
- `0x1022e90` game-ai\src\plan\sub_plan\battle_common.rs (449 B) — Location 1개
- `0x1027e20` game-ai\src\plan\sub_plan\line_defense.rs (2029 B) — Location 2개
- `0x1028ce0` game-ai\src\plan\big_plan\fight_model.rs (1014 B) — Location 2개
- `0x10290e0` game-ai\src\plan\big_plan\fight_model.rs (1014 B) — Location 2개
- `0x1038880` game-ai\src\lane_economy.rs (3174 B) — Location 2개
- `0x103b5b0` game-ai\src\item_purchase.rs (1585 B) — Location 1개
- `0x1040140` game-ai\src\abstract_input.rs (940 B) — Location 1개
- `0x10404f0` game-ai\src\abstract_input.rs (2074 B) — Location 1개
- `0x1040d10` game-ai\src\abstract_input.rs (502 B) — Location 1개
- `0x1040f10` game-ai\src\abstract_input.rs (952 B) — Location 1개
- `0x1042280` game-ai\src\score_parameter.rs (13337 B) — Location 4개
- `0x1045c90` game-ai\src\rx.rs (642 B) — Location 1개
- `0x1077ec0` game-ai\src\plan\big_plan\passive_jungle.rs (837 B) — Location 3개
- `0x1078890` game-ai\src\plan\big_plan\passive_jungle.rs (1596 B) — Location 2개
- `0x107ace0` game-ai\src\plan\big_plan\passive_jungle.rs (9912 B) — Location 11개
- `0x1097bc0` game-ai\src\plan\big_plan\passive_jungle.rs (1270 B) — Location 4개
- `0x1098160` game-ai\src\plan\big_plan\passive_jungle.rs (567 B) — Location 1개
- `0x1098520` game-ai\src\plan\big_plan\passive_jungle.rs (296 B) — Location 1개
- `0x1099d90` game-ai\src\plan\team_plan\objective_handlers.rs (1815 B) — Location 2개
- `0x109a5b0` game-ai\src\plan\team_plan\objective_handlers.rs (875 B) — Location 3개
- `0x10a1a40` game-ai\src\small_action.rs (690 B) — Location 2개
- `0x10a46a0` game-ai\src\tick_memo.rs (183 B) — Location 1개
- `0x10ab100` game-ai\src\small_action.rs (1197 B) — Location 1개
- `0x10ab830` game-ai\src\small_action\cast.rs (1656 B) — Location 17개
- `0x10b3fd0` game-ai\src\lib.rs (10274 B) — Location 4개
- `0x10bd980` game-ai\src\lib.rs (2201 B) — Location 1개
- `0x10c24a0` game-ai\src\plan\sub_plan\serpen_poke.rs (1308 B) — Location 5개
- `0x10d5840` game-ai\src\plan\sub_plan\serpen_poke.rs (3601 B) — Location 5개
- `0x10d7f60` game-ai\src\lib.rs (285 B) — Location 1개
- `0x10da350` game-ai\src\plan\sub_plan\epic_poke.rs (2931 B) — Location 3개
- `0x10dafd0` game-ai\src\plan\sub_plan\serpen_poke.rs (791 B) — Location 3개
- `0x10de870` game-ai\src\buff_value.rs (463 B) — Location 1개
- `0x10fbc60` game-ai\src\plan\sub_plan\line_safe.rs (1056 B) — Location 3개
- `0x1100900` game-ai\src\finish_race.rs (824 B) — Location 1개
- `0x1100c80` game-ai\src\finish_race.rs (824 B) — Location 1개
- `0x1101000` game-ai\src\rl.rs (586 B) — Location 1개
- `0x1101290` game-ai\src\rl.rs (759 B) — Location 1개
- `0x1104030` game-ai\src\plan\sub_plan\hide.rs (476 B) — Location 1개
- `0x1104970` game-ai\src\plan\big_plan\battle.rs (394 B) — Location 1개
- `0x11060e0` game-ai\src\plan\handler\engage.rs (680 B) — Location 1개
- `0x1106390` game-ai\src\plan\big_plan\single_battle.rs (595 B) — Location 1개
- `0x1106900` game-ai\src\plan\big_plan\line_gank\ganker.rs (561 B) — Location 2개
- `0x1106b40` game-ai\src\plan\big_plan\line_gank\ganker.rs (573 B) — Location 1개
- `0x1106d80` game-ai\src\plan\big_plan\line_gank\ganker.rs (638 B) — Location 2개
- `0x1107320` game-ai\src\plan\big_plan\fight_model.rs (585 B) — Location 1개
- `0x1107570` game-ai\src\plan\big_plan\death_battle.rs (595 B) — Location 1개
- `0x11077d0` game-ai\src\plan\big_plan\battle.rs (670 B) — Location 1개
- `0x1107ef0` game-ai\src\plan\big_plan\battle.rs (394 B) — Location 1개
- `0x1109030` game-ai\src\plan\big_plan\fight_model.rs (486 B) — Location 5개
- `0x1109220` game-ai\src\plan\big_plan\fight_model.rs (758 B) — Location 2개
- `0x1109520` game-ai\src\plan\big_plan\fight_model.rs (758 B) — Location 2개
- `0x1109820` game-ai\src\plan\handler\lane_ops.rs (659 B) — Location 1개
- `0x1109dd0` game-ai\src\finish_race.rs (714 B) — Location 6개
- `0x110a0a0` game-ai\src\finish_race.rs (661 B) — Location 7개
- `0x110a340` game-ai\src\finish_race.rs (525 B) — Location 1개
- `0x110a6b0` game-ai\src\plan\big_plan\fight_model.rs (487 B) — Location 2개
- `0x110a8a0` game-ai\src\plan\team_plan\objective_handlers.rs (503 B) — Location 3개
- `0x110c240` game-ai\src\plan\big_plan\fight_model.rs (351 B) — Location 2개
- `0x110c3a0` game-ai\src\plan\big_plan\fight_model.rs (351 B) — Location 2개
- `0x1113490` game-ai\src\plan\team_plan\objective_handlers.rs (9147 B) — Location 12개
- `0x111adc0` game-ai\src\plan\team_plan\obj_contest.rs (117 B) — Location 1개
- `0x111dbe0` game-ai\src\plan\team_plan\objective_handlers.rs (6098 B) — Location 9개
- `0x1120780` game-ai\src\plan\team_plan\objective_handlers.rs (459 B) — Location 2개
- `0x1121f80` game-ai\src\plan\team_plan\objective_handlers.rs (1444 B) — Location 2개
- `0x1122c50` game-ai\src\plan\team_plan\objective_handlers.rs (337 B) — Location 1개
- `0x1122db0` game-ai\src\plan\team_plan\objective_handlers.rs (6809 B) — Location 12개
- `0x1125560` game-ai\src\plan\team_plan\objective_handlers.rs (275 B) — Location 1개
- `0x1127f70` game-ai\src\plan\team_plan\objective_discipline.rs (1906 B) — Location 2개
- `0x112e420` game-ai\src\plan\team_plan\objective_handlers.rs (18353 B) — Location 28개
- `0x1133080` game-ai\src\plan\team_plan\objective_handlers.rs (24201 B) — Location 122개
- `0x1146060` game-ai\src\plan\big_plan\death_battle.rs (16754 B) — Location 9개
- `0x114f240` game-ai\src\plan\big_plan\death_battle.rs (382 B) — Location 1개
- `0x114f3c0` game-ai\src\plan\big_plan\death_battle.rs (318 B) — Location 1개
- `0x114f500` game-ai\src\plan\big_plan\death_battle.rs (484 B) — Location 1개
- `0x114f6f0` game-ai\src\plan\big_plan\death_battle.rs (610 B) — Location 2개
- `0x114fac0` game-ai\src\plan\team_plan\objective_handlers.rs (340 B) — Location 1개
- `0x114fc20` game-ai\src\plan\team_plan\objective_handlers.rs (327 B) — Location 1개
- `0x114fd70` game-ai\src\plan\team_plan\objective_discipline.rs (653 B) — Location 1개
- `0x1150000` game-ai\src\plan\team_plan\objective_discipline.rs (126 B) — Location 1개
- `0x1150100` game-ai\src\plan\team_plan\objective_handlers.rs (302 B) — Location 2개
- `0x1150230` game-ai\src\plan\team_plan\objective_handlers.rs (322 B) — Location 2개
- `0x1150380` game-ai\src\plan\team_plan\objective_handlers.rs (648 B) — Location 2개
- `0x1150610` game-ai\src\plan\team_plan\objective_handlers.rs (322 B) — Location 2개
- `0x1158970` game-ai\src\finish_race.rs (795 B) — Location 3개
- `0x115b6b0` game-ai\src\plan\handler\engage.rs (2110 B) — Location 7개
- `0x115c3c0` game-ai\src\finish_race.rs (320 B) — Location 4개
- `0x115c7f0` game-ai\src\finish_race.rs (940 B) — Location 2개
- `0x11678a0` game-ai\src\finish_race.rs (38988 B) — Location 121개
- `0x117cd40` game-ai\src\tower_discipline.rs (334 B) — Location 1개
- `0x117d680` game-ai\src\tower_discipline.rs (139 B) — Location 1개
- `0x117dbf0` game-ai\src\tower_discipline.rs (3286 B) — Location 6개
- `0x117f0e0` game-ai\src\tower_discipline.rs (1775 B) — Location 1개
- `0x117f7d0` game-ai\src\tower_discipline.rs (533 B) — Location 1개
- `0x118bb80` game-ai\src\plan\handler\assign.rs (666 B) — Location 1개
- `0x118f390` game-ai\src\plan\big_plan\serpen.rs (6974 B) — Location 5개
- `0x1190ed0` game-ai\src\plan\big_plan\serpen.rs (3389 B) — Location 5개
- `0x11929d0` game-ai\src\plan\handler\assign.rs (445 B) — Location 1개
- `0x1193930` game-ai\src\plan\handler\engage.rs (449 B) — Location 1개
- `0x1193b00` game-ai\src\plan\handler\engage.rs (449 B) — Location 1개
- `0x1194640` game-ai\src\plan\big_plan\serpen.rs (400 B) — Location 2개
- `0x119c5d0` game-ai\src\plan\big_plan\single_line.rs (721 B) — Location 2개
- `0x119d080` game-ai\src\plan\team_plan\objective_handlers.rs (311 B) — Location 1개
- `0x119d210` game-ai\src\plan\team_plan\objective_handlers.rs (311 B) — Location 1개
- `0x119dd60` game-ai\src\plan\big_plan\death_battle.rs (672 B) — Location 3개
- `0x119e050` game-ai\src\plan\big_plan\single_battle.rs (672 B) — Location 3개
- `0x119e740` game-ai\src\plan\big_plan\battle.rs (640 B) — Location 2개
- `0x119ec40` game-ai\src\plan\team_plan\objective_handlers.rs (370 B) — Location 1개
- `0x119ee10` game-ai\src\plan\team_plan\objective_handlers.rs (370 B) — Location 1개
- `0x119efe0` game-ai\src\plan\team_plan\objective_handlers.rs (415 B) — Location 1개
- `0x119f1d0` game-ai\src\plan\big_plan\serpen.rs (403 B) — Location 1개
- `0x11a0e10` game-ai\src\plan\big_plan\fight_model.rs (561 B) — Location 1개
- `0x11a13b0` game-ai\src\plan\big_plan\single_battle.rs (730 B) — Location 2개
- `0x11a20e0` game-ai\src\plan\big_plan\death_battle.rs (730 B) — Location 2개
- `0x11a2910` game-ai\src\plan\big_plan\battle.rs (418 B) — Location 1개
- `0x11a2b10` game-ai\src\plan\big_plan\battle.rs (418 B) — Location 1개
- `0x11a31f0` game-ai\src\action_score.rs (449 B) — Location 1개
- `0x11a3700` game-ai\src\plan\handler\engage.rs (450 B) — Location 1개
- `0x11a4020` game-ai\src\plan\big_plan\passive_jungle.rs (420 B) — Location 1개
- `0x11a4220` game-ai\src\plan\big_plan\passive_jungle.rs (420 B) — Location 1개
- `0x11a6120` game-ai\src\action_score.rs (449 B) — Location 1개
- `0x11a73d0` game-ai\src\plan\big_plan\passive_jungle.rs (420 B) — Location 1개
- `0x11a75d0` game-ai\src\plan\big_plan\battle.rs (880 B) — Location 1개
- `0x11a7990` game-ai\src\plan\big_plan\battle.rs (391 B) — Location 1개
- `0x11aef70` game-ai\src\plan\team_plan\objective_handlers.rs (952 B) — Location 1개
- `0x11af770` game-ai\src\finish_race.rs (512 B) — Location 2개
- `0x11b4fc0` game-ai\src\small_action\trace.rs (682 B) — Location 2개
- `0x11b6e40` game-ai\src\plan\team_plan\objective_discipline.rs (408 B) — Location 1개
- `0x11bf140` game-ai\src\plan\sub_plan\line_defense.rs (3729 B) — Location 2개
- `0x11c12b0` game-ai\src\plan\sub_plan\line_defense.rs (632 B) — Location 1개
- `0x11daa00` game-ai\src\action_score.rs (991 B) — Location 2개
- `0x11daee0` game-ai\src\plan\sub_plan\line_defense.rs (920 B) — Location 1개
- `0x11db310` game-ai\src\plan\sub_plan\line_defense.rs (1024 B) — Location 4개
- `0x11dbe00` game-ai\src\plan\sub_plan\line_defense.rs (8480 B) — Location 13개
- `0x11f7400` game-ai\src\plan\big_plan\fight_model.rs (59 B) — Location 1개
- `0x11f7440` game-ai\src\plan\big_plan\fight_model.rs (104 B) — Location 1개
- `0x11f74b0` game-ai\src\plan\big_plan\fight_model.rs (773 B) — Location 2개
- `0x11f77c0` game-ai\src\plan\big_plan\fight_model.rs (59 B) — Location 1개
- `0x11f7800` game-ai\src\plan\big_plan\fight_model.rs (104 B) — Location 1개
- `0x11f9350` game-ai\src\plan\big_plan\single_line.rs (3047 B) — Location 5개
- `0x11fd290` game-ai\src\plan\big_plan\passive_line.rs (153 B) — Location 1개
- `0x11fd440` game-ai\src\plan\big_plan\passive_line.rs (129 B) — Location 1개
- `0x1204b00` game-ai\src\plan\big_plan\fight_model.rs (4078 B) — Location 1개
- `0x1205e40` game-ai\src\plan\big_plan\fight_model.rs (37480 B) — Location 78개
- `0x120f4a0` game-ai\src\plan\big_plan\fight_model.rs (17818 B) — Location 23개
- `0x12184d0` game-ai\src\plan\big_plan\fight_model.rs (27388 B) — Location 67개
- `0x12242a0` game-ai\src\plan\big_plan\fight_model.rs (538 B) — Location 1개
- `0x1225e90` game-ai\src\plan\big_plan\fight_model.rs (527 B) — Location 1개
- `0x1227310` game-ai\src\plan\big_plan\fight_model.rs (484 B) — Location 1개
- `0x12283d0` game-ai\src\plan\big_plan\fight_model.rs (1580 B) — Location 4개
- `0x122ca10` game-ai\src\plan\big_plan\epic.rs (7291 B) — Location 5개
- `0x122e9f0` game-ai\src\plan\big_plan\epic.rs (3128 B) — Location 5개
- `0x12360a0` game-ai\src\plan\big_plan\fight_model.rs (606 B) — Location 2개
- `0x1236440` game-ai\src\plan\big_plan\fight_model.rs (263 B) — Location 1개
- `0x1245020` game-ai\src\plan\big_plan\line_gank\ganker.rs (115 B) — Location 1개
- `0x12450a0` game-ai\src\plan\big_plan\line_gank\ganker.rs (95 B) — Location 1개
- `0x1245cb0` game-ai\src\plan\big_plan\line_gank\ganker.rs (140 B) — Location 1개
- `0x1246ca0` game-ai\src\plan\big_plan\line_gank\ganker.rs (3157 B) — Location 3개
- `0x125ff00` game-ai\src\plan\big_plan\battle.rs (699 B) — Location 1개
- `0x1263860` game-ai\src\plan\team_plan\objective_handlers.rs (784 B) — Location 3개
- `0x1264b30` game-ai\src\plan\big_plan\line_gank\ganker.rs (288 B) — Location 1개
- `0x126ddf0` game-ai\src\position_eval.rs (1836 B) — Location 7개
- `0x1271790` game-ai\src\plan\sub_plan\line_defense.rs (354 B) — Location 2개
- `0x1271b70` game-ai\src\plan\sub_plan\line_defense.rs (395 B) — Location 2개
- `0x1271d00` game-ai\src\plan\sub_plan\line_defense.rs (375 B) — Location 2개
- `0x1271e80` game-ai\src\plan\sub_plan\line_defense.rs (457 B) — Location 2개
- `0x1272090` game-ai\src\plan\sub_plan\line_defense.rs (416 B) — Location 2개
- `0x1272260` game-ai\src\plan\sub_plan\line_defense.rs (375 B) — Location 2개
- `0x12723e0` game-ai\src\plan\sub_plan\line_defense.rs (499 B) — Location 2개
- `0x1272610` game-ai\src\plan\sub_plan\line_defense.rs (244 B) — Location 2개
- `0x1275d10` game-ai\src\plan\sub_plan\line_defense.rs (235 B) — Location 2개
- `0x1275e00` game-ai\src\plan\sub_plan\line_defense.rs (280 B) — Location 2개
- `0x1275f80` game-ai\src\plan\sub_plan\line_defense.rs (237 B) — Location 2개
- `0x1276070` game-ai\src\plan\sub_plan\line_defense.rs (285 B) — Location 2개
- `0x1287430` game-ai\src\plan\sub_plan\line_defense.rs (226 B) — Location 2개
- `0x1289690` game-ai\src\game_finish.rs (1183 B) — Location 6개
- `0x128b550` game-ai\src\plan\big_plan\battle.rs (1415 B) — Location 3개
- `0x128bb00` game-ai\src\plan\big_plan\battle.rs (1441 B) — Location 3개
- `0x128c0d0` game-ai\src\plan\big_plan\battle.rs (1535 B) — Location 3개
- `0x1293350` game-ai\src\plan\big_plan\fight_model.rs (214 B) — Location 2개
- `0x129d220` game-ai\src\small_action\lane_minion.rs (937 B) — Location 2개
- `0x129d5d0` game-ai\src\small_action\lane_minion.rs (503 B) — Location 2개
- `0x129d9b0` game-ai\src\small_action\lane_minion.rs (410 B) — Location 2개
- `0x129db50` game-ai\src\small_action\lane_minion.rs (1787 B) — Location 2개
- `0x129e4b0` game-ai\src\plan\big_plan\epic\hunt_and_poke.rs (4252 B) — Location 4개
- `0x12b7d80` game-ai\src\game_finish.rs (514 B) — Location 2개
- `0x12b7f90` game-ai\src\game_finish.rs (1180 B) — Location 2개
- `0x12b84e0` game-ai\src\game_finish.rs (6565 B) — Location 13개
- `0x12cd360` game-ai\src\shadow.rs (2775 B) — Location 1개
- `0x12cec80` game-ai\src\geometry.rs (2580 B) — Location 5개
- `0x12cfb50` game-ai\src\small_action\lane_minion.rs (844 B) — Location 1개

## 새로 생긴 함수

- `0xf3bf50` game-ai\src\free_dist.rs (1223 B)
- `0xf3c460` game-ai\src\free_dist.rs (1524 B)
- `0xf3d1d0` game-ai\src\free_dist.rs (1577 B)
- `0xf3d850` game-ai\src\free_dist.rs (1488 B)
- `0xf3de70` game-ai\src\free_dist.rs (1223 B)
- `0xf3e380` game-ai\src\free_dist.rs (1223 B)
- `0xf3e890` game-ai\src\free_dist.rs (1223 B)
- `0xf3eda0` game-ai\src\free_dist.rs (1223 B)
- `0xf3f2b0` game-ai\src\free_dist.rs (1223 B)
- `0xf3f7c0` game-ai\src\free_dist.rs (1461 B)
- `0xf3fdd0` game-ai\src\free_dist.rs (1427 B)
- `0xf403c0` game-ai\src\free_dist.rs (1223 B)
- `0xf408d0` game-ai\src\free_dist.rs (818 B)
- `0xf40c50` game-ai\src\free_dist.rs (818 B)
- `0xf40fd0` game-ai\src\free_dist.rs (1043 B)
- `0xf418f0` game-ai\src\free_dist.rs (1127 B)
- `0xf41da0` game-ai\src\free_dist.rs (956 B)
- `0xf421a0` game-ai\src\free_dist.rs (820 B)
- `0xf42520` game-ai\src\free_dist.rs (820 B)
- `0xf428a0` game-ai\src\free_dist.rs (820 B)
- `0xf42c20` game-ai\src\free_dist.rs (820 B)
- `0xf42fa0` game-ai\src\free_dist.rs (820 B)
- `0xf43320` game-ai\src\free_dist.rs (967 B)
- `0xf43730` game-ai\src\free_dist.rs (925 B)
- `0xf43b10` game-ai\src\free_dist.rs (820 B)
- `0xf45d30` game-ai\src\path_finder.rs (659 B)
- `0xf45fd0` game-ai\src\path_finder.rs (659 B)
- `0xf4b0b0` game-ai\src\ai_utils.rs (943 B)
- `0xf4b460` game-ai\src\ai_utils.rs (503 B)
- `0xf4b840` game-ai\src\ai_utils.rs (404 B)
- `0xf4b9e0` game-ai\src\ai_utils.rs (1766 B)
- `0xf5dd00` game-ai\src\path_finder.rs (487 B)
- `0xf5ef90` game-ai\src\ai_utils.rs (1554 B)
- `0xf79920` game-ai\src\ai_utils.rs (549 B)
- `0xf7c5a0` game-ai\src\ai_utils.rs (334 B)
- `0xf7d0a0` game-ai\src\ai_utils.rs (139 B)
- `0xf7e860` game-ai\src\ai_utils.rs (747 B)
- `0xf7eb50` game-ai\src\ai_utils.rs (1890 B)
- `0xf7f610` game-ai\src\ai_utils.rs (2769 B)
- `0xf80480` game-ai\src\ai_utils.rs (826 B)
- `0xf8b7e0` game-ai\src\ai_utils.rs (1698 B)
- `0xf943f0` game-ai\src\ai_utils.rs (402 B)
- `0xfab320` game-ai\src\ai_utils.rs (14708 B)
- `0xfaed90` game-ai\src\ai_utils.rs (493 B)
- `0xfaf440` game-ai\src\ai_utils.rs (425 B)
- `0xfb1080` game-ai\src\ai_utils.rs (189 B)
- `0xfb1cc0` game-ai\src\ai_utils.rs (156 B)
- `0xfb2400` game-ai\src\ai_utils.rs (698 B)
- `0xfbd7f0` game-ai\src\ai_utils.rs (847 B)
- `0xfc05e0` game-ai\src\ai_utils.rs (358 B)
- `0xfc2630` game-ai\src\ai_utils.rs (1581 B)
- `0xfcb760` game-ai\src\ai_utils.rs (8102 B)
- `0xfd5890` game-ai\src\ai_utils.rs (382 B)
- `0xfe0150` game-ai\src\relocation.rs (222 B)
- `0xfe0250` game-ai\src\relocation.rs (277 B)
- `0xfe33a0` game-ai\src\plan\sub_plan\line_defense\lane_value.rs (354 B)
- `0xfe3780` game-ai\src\plan\sub_plan\line_defense\lane_value.rs (395 B)
- `0xfe3910` game-ai\src\plan\sub_plan\line_defense\lane_value.rs (375 B)
- `0xfe3a90` game-ai\src\plan\sub_plan\line_defense\lane_value.rs (457 B)
- `0xfe3ca0` game-ai\src\plan\sub_plan\line_defense\lane_value.rs (416 B)
- `0xfe3e70` game-ai\src\plan\sub_plan\line_defense\lane_value.rs (375 B)
- `0xfe3ff0` game-ai\src\plan\sub_plan\line_defense\lane_value.rs (499 B)
- `0xfe4220` game-ai\src\plan\sub_plan\line_defense\lane_value.rs (244 B)
- `0xfe7920` game-ai\src\plan\sub_plan\line_defense\lane_value.rs (237 B)
- `0xfe7a10` game-ai\src\plan\sub_plan\line_defense\lane_value.rs (285 B)
- `0xfeca70` game-ai\src\plan\sub_plan\line_defense\lane_value.rs (219 B)
- `0xff1210` game-ai\src\plan\big_plan\battle\reach.rs (1415 B)
- `0xff17c0` game-ai\src\plan\big_plan\battle\reach.rs (1441 B)
- `0xff1d90` game-ai\src\plan\big_plan\battle\reach.rs (1535 B)
- `0x10032e0` game-ai\src\small_action\around.rs (4943 B)
- `0x10048c0` game-ai\src\ai_utils.rs (3867 B)
- `0x100b250` game-ai\src\path_finder.rs (5686 B)
- `0x100d360` game-ai\src\ai_utils.rs (626 B)
- `0x100f200` game-ai\src\small_action\around.rs (741 B)
- `0x102af10` game-ai\src\path_finder.rs (639 B)
- `0x1030080` game-ai\src\ai_utils.rs (348 B)
- `0x10461b0` game-ai\src\plan\big_plan\battle\canon.rs (356 B)
- `0x1046870` game-ai\src\ai_utils.rs (1767 B)
- `0x1053db0` game-ai\src\ai_utils.rs (538 B)
- `0x1055980` game-ai\src\ai_utils.rs (517 B)
- `0x1056dd0` game-ai\src\ai_utils.rs (478 B)
- `0x1059350` game-ai\src\ai_utils.rs (350 B)
- `0x105e770` game-ai\src\ai_utils.rs (426 B)
- `0x1063620` game-ai\src\plan\big_plan\battle\continuation.rs (179 B)
- `0x1063d60` game-ai\src\ai_utils.rs (424 B)
- `0x1065040` game-ai\src\plan\big_plan\battle\canon.rs (383 B)
- `0x1065e50` game-ai\src\plan\team_plan\objective_handlers\nexus.rs (596 B)
- `0x10660b0` game-ai\src\plan\team_plan\objective_handlers\nexus.rs (1793 B)
- `0x10667c0` game-ai\src\plan\team_plan\objective_handlers\nexus.rs (875 B)
- `0x1067040` game-ai\src\ai_utils.rs (486 B)
- `0x1067490` game-ai\src\ai_utils.rs (596 B)
- `0x10676f0` game-ai\src\ai_utils.rs (308 B)
- `0x1067830` game-ai\src\ai_utils.rs (277 B)
- `0x1067ab0` game-ai\src\plan\big_plan\battle\canon.rs (404 B)
- `0x106c9c0` game-ai\src\plan\big_plan\fight_model\cascade.rs (1021 B)
- `0x106ddf0` game-ai\src\ai_utils.rs (1931 B)
- `0x1071480` game-ai\src\finish_race\focus.rs (1003 B)
- `0x1076bf0` game-ai\src\ai_utils.rs (934 B)
- `0x1076fa0` game-ai\src\ai_utils.rs (2026 B)
- `0x1077790` game-ai\src\ai_utils.rs (496 B)
- `0x1077980` game-ai\src\ai_utils.rs (928 B)
- `0x1077d20` game-ai\src\finish_race\focus.rs (1994 B)
- `0x10784f0` game-ai\src\finish_race\focus.rs (42995 B)
- `0x108d1d0` game-ai\src\finish_race\focus.rs (415 B)
- `0x108e660` game-ai\src\plan\sub_plan\defense_nexus.rs (326 B)
- `0x108ecc0` game-ai\src\finish_race\focus.rs (907 B)
- `0x108f050` game-ai\src\finish_race\focus.rs (646 B)
- `0x108fcc0` game-ai\src\ai_utils.rs (490 B)
- `0x10906f0` game-ai\src\ai_utils.rs (393 B)
- `0x1090fb0` game-ai\src\ai_utils.rs (677 B)
- `0x1091260` game-ai\src\ai_utils.rs (589 B)
- `0x10915e0` game-ai\src\ai_utils.rs (477 B)
- `0x10917c0` game-ai\src\ai_utils.rs (586 B)
- `0x1091a10` game-ai\src\ai_utils.rs (585 B)
- `0x1091c60` game-ai\src\ai_utils.rs (669 B)
- `0x1092810` game-ai\src\ai_utils.rs (599 B)
- `0x10934b0` game-ai\src\plan\big_plan\fight_model\cascade.rs (758 B)
- `0x10939a0` game-ai\src\plan\team_plan\objective_handlers\open_power.rs (1239 B)
- `0x1093e80` game-ai\src\finish_race\focus.rs (657 B)
- `0x1094120` game-ai\src\finish_race\focus.rs (689 B)
- `0x10943e0` game-ai\src\finish_race\focus.rs (381 B)
- `0x1094830` game-ai\src\plan\team_plan\objective_handlers\nexus.rs (497 B)
- `0x10951e0` game-ai\src\ai_utils.rs (448 B)
- `0x10953a0` game-ai\src\ai_utils.rs (677 B)
- `0x10965a0` game-ai\src\plan\big_plan\fight_model\cascade.rs (363 B)
- `0x1096c70` game-ai\src\plan\team_plan\objective_handlers\open_power.rs (214 B)
- `0x1096d50` game-ai\src\plan\team_plan\objective_handlers\open_power.rs (277 B)
- `0x1096e70` game-ai\src\plan\team_plan\objective_handlers\open_power.rs (244 B)
- `0x109aa00` game-ai\src\plan\big_plan\battle\focus.rs (357 B)
- `0x109adb0` game-ai\src\plan\big_plan\battle\focus.rs (2223 B)
- `0x109b660` game-ai\src\ai_utils.rs (282 B)
- `0x109b780` game-ai\src\fight_check.rs (287 B)
- `0x109bb10` game-ai\src\ai_utils.rs (364 B)
- `0x109d090` game-ai\src\ai_utils.rs (2298 B)
- `0x109e1d0` game-ai\src\ai_utils.rs (495 B)
- `0x109f0c0` game-ai\src\ai_utils.rs (459 B)
- `0x109f290` game-ai\src\ai_utils.rs (489 B)
- `0x10a52e0` game-ai\src\ai_utils.rs (445 B)
- `0x10a9460` game-ai\src\plan\big_plan\battle\dive.rs (1172 B)
- `0x10ace70` game-ai\src\plan\big_plan\battle\stake.rs (5588 B)
- `0x10be1b0` game-ai\src\ai_utils.rs (1919 B)
- `0x10bfaf0` game-ai\src\plan\big_plan\battle\continuation.rs (16362 B)
- `0x10c4cc0` game-ai\src\ai_utils.rs (1231 B)
- `0x10c5940` game-ai\src\ai_utils.rs (2383 B)
- `0x10c6290` game-ai\src\ai_utils.rs (798 B)
- `0x10c65b0` game-ai\src\ai_utils.rs (3055 B)
- `0x10c8980` game-ai\src\fight_check.rs (287 B)
- `0x10d4350` game-ai\src\ai_utils.rs (315 B)
- `0x10d7f80` game-ai\src\ai_utils.rs (575 B)
- `0x10db9d0` game-ai\src\ai_utils.rs (2464 B)
- `0x10dd980` game-ai\src\ai_utils.rs (439 B)
- `0x10ec7b0` game-ai\src\ai_utils.rs (786 B)
- `0x10ed2c0` game-ai\src\plan\team_plan\objective_handlers\take.rs (311 B)
- `0x10ed450` game-ai\src\plan\team_plan\objective_handlers\threat.rs (311 B)
- `0x10edf90` game-ai\src\plan\big_plan\lite_battle.rs (672 B)
- `0x10ee530` game-ai\src\plan\big_plan\battle\canon.rs (640 B)
- `0x10eea30` game-ai\src\plan\team_plan\objective_handlers\take.rs (370 B)
- `0x10eec00` game-ai\src\plan\team_plan\objective_handlers\take.rs (415 B)
- `0x10f0290` game-ai\src\ai_utils.rs (568 B)
- `0x10f0830` game-ai\src\plan\big_plan\lite_battle.rs (714 B)
- `0x10f1b90` game-ai\src\ai_utils.rs (420 B)
- `0x10f28f0` game-ai\src\ai_utils.rs (408 B)
- `0x10f6140` game-ai\src\plan\big_plan\battle\canon.rs (391 B)
- `0x10fc1d0` game-ai\src\finish_race\focus.rs (249 B)
- `0x10fc5d0` game-ai\src\plan\team_plan\objective_handlers\nexus.rs (952 B)
- `0x10fcdd0` game-ai\src\finish_race\focus.rs (512 B)
- `0x1100e50` game-ai\src\ai_utils.rs (1071 B)
- `0x110f880` game-ai\src\ai_utils.rs (1133 B)
- `0x11101a0` game-ai\src\plan\big_plan\passive_line\recall_rules.rs (724 B)
- `0x11104d0` game-ai\src\plan\big_plan\passive_line\recall_rules.rs (716 B)
- `0x1112410` game-ai\src\plan\big_plan\passive_line\recall_rules.rs (1481 B)
- `0x11129e0` game-ai\src\plan\big_plan\passive_line\recall_rules.rs (1645 B)
- `0x1114730` game-ai\src\plan\big_plan\fight_model\cascade.rs (783 B)
- `0x1114b60` game-ai\src\plan\big_plan\fight_model\cascade.rs (59 B)
- `0x1114ba0` game-ai\src\plan\big_plan\fight_model\cascade.rs (103 B)
- `0x11155f0` game-ai\src\ai_utils.rs (1210 B)
- `0x1115d70` game-ai\src\ai_utils.rs (1086 B)
- `0x1119ae0` game-ai\src\plan\big_plan\fight_model\cascade.rs (3566 B)
- `0x112c090` game-ai\src\fight_check.rs (287 B)
- `0x11314f0` game-ai\src\ai_utils.rs (603 B)
- `0x113e990` game-ai\src\plan\big_plan\fight_model\cascade.rs (2345 B)
- `0x113f2c0` game-ai\src\plan\big_plan\fight_model\cascade.rs (7681 B)
- `0x1141290` game-ai\src\plan\big_plan\fight_model\cascade.rs (9256 B)
- `0x11436c0` game-ai\src\plan\big_plan\fight_model\cascade.rs (6121 B)
- `0x1144eb0` game-ai\src\plan\big_plan\fight_model\cascade.rs (2667 B)
- `0x1145960` game-ai\src\plan\big_plan\fight_model\cascade.rs (4123 B)
- `0x1146980` game-ai\src\plan\big_plan\fight_model\cascade.rs (1093 B)
- `0x1146dd0` game-ai\src\plan\big_plan\fight_model\cascade.rs (1416 B)
- `0x11473a0` game-ai\src\plan\big_plan\fight_model\cascade.rs (3247 B)
- `0x1148090` game-ai\src\plan\big_plan\fight_model\cascade.rs (4802 B)
- `0x1149360` game-ai\src\plan\big_plan\fight_model\cascade.rs (4864 B)
- `0x114a700` game-ai\src\plan\big_plan\fight_model\cascade.rs (1580 B)
- `0x114aec0` game-ai\src\plan\big_plan\passive_line\recall_rules.rs (1514 B)
- `0x114b5b0` game-ai\src\plan\big_plan\passive_line\recall_rules.rs (706 B)
- `0x114b880` game-ai\src\plan\big_plan\passive_line\recall_rules.rs (1166 B)
- `0x114d550` game-ai\src\finish_race\focus.rs (246 B)
- `0x114da50` game-ai\src\ai_utils.rs (457 B)
- `0x1193300` game-ai\src\ai_utils.rs (3891 B)
- `0x11943a0` game-ai\src\ai_utils.rs (1900 B)
- `0x1194cd0` game-ai\src\ai_utils.rs (888 B)
- `0x1195360` game-ai\src\free_dist.rs (254 B)
- `0x119db30` game-ai\src\ai_utils.rs (474 B)
- `0x119de60` game-ai\src\ai_utils.rs (630 B)
- `0x119e0e0` game-ai\src\ai_utils.rs (2304 B)
- `0x119ef30` game-ai\src\ai_utils.rs (477 B)
- `0x11b6b50` game-ai\src\fight_check.rs (287 B)
- `0x11b71e0` game-ai\src\ai_utils.rs (2164 B)
- `0x11c7f50` game-ai\src\ai_utils.rs (964 B)
- `0x11d6530` game-ai\src\ai_utils.rs (875 B)
- `0x11dc0f0` game-ai\src\ai_utils.rs (1815 B)
- `0x11dd5d0` game-ai\src\ai_utils.rs (590 B)
- `0x11ddd10` game-ai\src\ai_utils.rs (598 B)
- `0x11e00c0` game-ai\src\ai_utils.rs (263 B)
- `0x11e01d0` game-ai\src\ai_utils.rs (273 B)
- `0x11e5ac0` game-ai\src\plan\sub_plan\death_battle.rs (10633 B)
- `0x11e8910` game-ai\src\plan\sub_plan\death_battle.rs (2855 B)
- `0x11eb600` game-ai\src\ai_utils.rs (258 B)
- `0x11f0480` game-ai\src\ai_utils.rs (2094 B)
- `0x11f7e20` game-ai\src\plan\team_plan\objective_handlers\nexus.rs (272 B)
- `0x11f8650` game-ai\src\plan\team_plan\objective_helpers.rs (1900 B)
- `0x1204aa0` game-ai\src\plan\team_plan\objective_handlers\line_objectives.rs (16262 B)
- `0x1209580` game-ai\src\plan\team_plan\objective_handlers\line_objectives.rs (124 B)
- `0x1209a50` game-ai\src\plan\team_plan\objective_handlers\slot_objectives.rs (598 B)
- `0x1209cb0` game-ai\src\plan\team_plan\objective_handlers\slot_objectives.rs (632 B)
- `0x120a9a0` game-ai\src\plan\team_plan\objective_handlers\open_power.rs (13123 B)
- `0x120f0f0` game-ai\src\ai_utils.rs (1182 B)
- `0x120f590` game-ai\src\plan\team_plan\objective_handlers\take.rs (1444 B)
- `0x1210420` game-ai\src\plan\team_plan\objective_handlers\nexus.rs (459 B)
- `0x12105f0` game-ai\src\plan\team_plan\objective_handlers\nexus.rs (325 B)
- `0x1211630` game-ai\src\plan\team_plan\objective_handlers\commit.rs (8380 B)
- `0x1213990` game-ai\src\plan\team_plan\objective_handlers\commit.rs (275 B)
- `0x1214ee0` game-ai\src\plan\team_plan\objective_handlers\acquire.rs (1367 B)
- `0x1218150` game-ai\src\plan\team_plan\audit.rs (15984 B)
- `0x121c7d0` game-ai\src\fight_check.rs (287 B)
- `0x121e5e0` game-ai\src\plan\team_plan.rs (1140 B)
- `0x12279d0` game-ai\src\plan\big_plan\obj_scene.rs (614 B)
- `0x1228120` game-ai\src\plan\big_plan\obj_scene.rs (7730 B)
- `0x122a1d0` game-ai\src\plan\big_plan\obj_scene.rs (5816 B)
- `0x122bc50` game-ai\src\plan\big_plan\obj_scene.rs (1338 B)
- `0x122c190` game-ai\src\plan\sub_plan\line_defense\lane_value.rs (1218 B)
- `0x122c660` game-ai\src\plan\sub_plan\line_defense\lane_value.rs (1333 B)
- `0x122cba0` game-ai\src\plan\sub_plan\line_defense\lane_value.rs (1077 B)
- `0x122dc70` game-ai\src\plan\sub_plan\line_defense\lane_value.rs (514 B)
- `0x122e5c0` game-ai\src\plan\sub_plan\line_defense\lane_value.rs (8936 B)
- `0x12315d0` game-ai\src\ai_utils.rs (273 B)
- `0x1231900` game-ai\src\ai_utils.rs (456 B)
- `0x1231ad0` game-ai\src\ai_utils.rs (456 B)
- `0x1232490` game-ai\src\ai_utils.rs (336 B)
- `0x12325e0` game-ai\src\plan\team_plan\objective_handlers\line_objectives.rs (302 B)
- `0x1232710` game-ai\src\plan\team_plan\objective_handlers\line_objectives.rs (322 B)
- `0x1241d90` game-ai\src\ai_utils.rs (140 B)
- `0x124a490` game-ai\src\ai_utils.rs (129 B)
- `0x1257fd0` game-ai\src\ai_utils.rs (708 B)
- `0x125aea0` game-ai\src\plan\team_plan\objective_handlers\commit.rs (768 B)
- `0x125c5f0` game-ai\src\ai_utils.rs (285 B)
- `0x126b650` game-ai\src\plan\sub_plan\act_gates.rs (989 B)
- `0x126ba70` game-ai\src\plan\sub_plan\act_gates.rs (858 B)
- `0x126be10` game-ai\src\plan\sub_plan\act_gates.rs (342 B)
- `0x126bf70` game-ai\src\plan\sub_plan\act_gates.rs (310 B)
- `0x126c0b0` game-ai\src\plan\sub_plan\act_gates.rs (378 B)
- `0x126e960` game-ai\src\ai_utils.rs (697 B)
- `0x1276870` game-ai\src\plan\big_plan\lite_battle.rs (3335 B)
- `0x1277620` game-ai\src\plan\big_plan\lite_battle.rs (12809 B)
- `0x127ac20` game-ai\src\plan\big_plan\lite_battle.rs (3311 B)
- `0x127d6c0` game-ai\src\ai_utils.rs (544 B)
- `0x1283810` game-ai\src\ai_utils.rs (10150 B)
- `0x128d000` game-ai\src\ai_utils.rs (2189 B)
- `0x1295ee0` game-ai\src\ai_utils.rs (1255 B)
- `0x1299700` game-ai\src\ai_utils.rs (953 B)
- `0x129b7f0` game-ai\src\ai_utils.rs (567 B)
- `0x129bbb0` game-ai\src\ai_utils.rs (290 B)
- `0x129e640` game-ai\src\plan\sub_plan\act_gates.rs (805 B)
- `0x12a2a20` game-ai\src\ai_utils.rs (279 B)
- `0x12ab7e0` game-ai\src\ai_utils.rs (373 B)
- `0x12ab960` game-ai\src\ai_utils.rs (478 B)
- `0x12abb40` game-ai\src\ai_utils.rs (308 B)
- `0x12ac6f0` game-ai\src\ai_utils.rs (652 B)

## 함수별

### game-ai\src\action_score.rs — `0xf81080` → `0x11cd380`   **EDITED**

- 크기 889 → 889 B · 명령 221 → 221
- ★**사라진 소스 행**: action_score.rs:632:15, action_score.rs:632:93
- ★**생긴 소스 행**: action_score.rs:628:41, ai_utils.rs:22:3
- 상수 변화 42종:
    - `0x140f8113a`(5384966458) 1 → 0회
    - `0x140f8113c`(5384966460) 1 → 0회
    - `0x140f81205`(5384966661) 1 → 0회
    - `0x140f81236`(5384966710) 1 → 0회
    - `0x140f8123b`(5384966715) 1 → 0회
    - `0x140f812fb`(5384966907) 1 → 0회
    - `0x140f81300`(5384966912) 2 → 0회
    - `0x140f81358`(5384967000) 4 → 0회
    - `0x140f8136f`(5384967023) 1 → 0회
    - `0x140f8138d`(5384967053) 1 → 0회
    - `0x140f81394`(5384967060) 1 → 0회
    - `0x140f813ae`(5384967086) 1 → 0회
    - `0x140f813bc`(5384967100) 1 → 0회
    - `0x140f813cf`(5384967119) 1 → 0회
    - `0x140f813dd`(5384967133) 1 → 0회
    - `0x140f813eb`(5384967147) 1 → 0회
    - `0x1411cd43a`(5387375674) 0 → 1회
    - `0x1411cd43c`(5387375676) 0 → 1회

### game-ai\src\action_score.rs — `0xf73280` → `0x11bf4f0`   **EDITED**

- 크기 12851 → 12567 B · 명령 2696 → 2647
- ★**사라진 소스 행**: action_score.rs:2544:9, action_score.rs:2544:16, action_score.rs:2661:20, action_score.rs:2665:23, action_score.rs:2674:35
- ★**생긴 소스 행**: action_score.rs:2524:9, action_score.rs:2524:16, action_score.rs:2558:18, action_score.rs:2562:21, action_score.rs:2571:33
- 상수 변화 531종:
    - `0x63`(99) 2 → 0회
    - `0xd4`(212) 0 → 2회
    - `0x120`(288) 6 → 5회
    - `0x210`(528) 3 → 0회
    - `0x2d8`(728) 0 → 3회
    - `0x638`(1592) 2 → 0회
    - `0x658`(1624) 0 → 2회
    - `0x940`(2368) 0 → 1회
    - `0x1401f9a00`(5370780160) 1 → 0회
    - `0x1401ff190`(5370802576) 0 → 1회
    - `0x140f482d0`(5384733392) 4 → 0회
    - `0x140f50650`(5384767056) 0 → 1회
    - `0x140f53990`(5384780176) 1 → 0회
    - `0x140f6e960`(5384890720) 2 → 0회
    - `0x140f73455`(5384909909) 1 → 0회
    - `0x140f7352d`(5384910125) 1 → 0회
    - `0x140f7354b`(5384910155) 2 → 0회
    - `0x140f73560`(5384910176) 3 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x80` 1 → 0회
    - `+0xf0` 2 → 0회
    - `+0x128` 1 → 0회
    - `+0x4d0` 2 → 0회
    - `+0x508` 0 → 2회

### game-ai\src\action_score.rs — `0xf7d530` → `0x11c9190`   **EDITED**

- 크기 12104 → 13549 B · 명령 2541 → 2863
- ★**사라진 소스 행**: action_score.rs:17:15, action_score.rs:17:93, action_score.rs:29:22, action_score.rs:54:95, action_score.rs:196:26, action_score.rs:212:28, action_score.rs:304:85, action_score.rs:319:64, action_score.rs:330:85, action_score.rs:343:85, action_score.rs:356:85, action_score.rs:369:85, action_score.rs:395:31
- ★**생긴 소스 행**: action_score.rs:17:41, action_score.rs:29:22, action_score.rs:54:43, action_score.rs:242:18, action_score.rs:258:20, action_score.rs:342:62, action_score.rs:378:31, action_score.rs:413:77, ai_utils.rs:22:3
- 상수 변화 542종:
    - `0x94d049bb133111eb`(-7723592293110705685) 3 → 6회
    - `0xbf58476d1ce4e5b9`(-4658895280553007687) 6 → 7회
    - `0x20`(32) 27 → 33회
    - `0x64`(100) 30 → 39회
    - `0x1f8`(504) 2 → 0회
    - `0x210`(528) 1 → 0회
    - `0x238`(568) 0 → 2회
    - `0x2d8`(728) 0 → 1회
    - `0x140f50650`(5384767056) 0 → 2회
    - `0x140f65be0`(5384854496) 1 → 0회
    - `0x140f6d4e0`(5384885472) 2 → 0회
    - `0x140f6d600`(5384885760) 9 → 0회
    - `0x140f6ee70`(5384892016) 1 → 0회
    - `0x140f7d682`(5384951426) 1 → 0회
    - `0x140f7d687`(5384951431) 1 → 0회
    - `0x140f7d841`(5384951873) 1 → 0회
    - `0x140f7d848`(5384951880) 1 → 0회
    - `0x140f7d8ea`(5384952042) 1 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x80` 4 → 6회
    - `+0x90` 5 → 7회

### game-ai\src\action_score.rs — `0xf81400` → `0x11b7cb0`   **EDITED**

- 크기 13760 → 9104 B · 명령 2849 → 1940
- ★**사라진 소스 행**: action_score.rs:1401:15, action_score.rs:1401:93, action_score.rs:2374:9, action_score.rs:2374:35
- ★**생긴 소스 행**: action_score.rs:981:101, action_score.rs:1368:41, ai_utils.rs:22:3
- 상수 변화 444종:
    - `0xa3d70a3d70a3d70b`(-6640827866535438581) 4 → 3회
    - `0xe38e38e38e38e38f`(-2049638230412172401) 1 → 0회
    - `0xfffffffffffe7961`(-99999) 2 → 3회
    - `0xfffffffffffffee0`(-288) 1 → 0회
    - `0xffffffffffffff70`(-144) 6 → 7회
    - `0xffffffffffffffea`(-22) 6 → 4회
    - `0x1e`(30) 8 → 5회
    - `0x20`(32) 14 → 7회
    - `0x24`(36) 4 → 0회
    - `0x3f`(63) 4 → 3회
    - `0x48`(72) 1 → 0회
    - `0x64`(100) 9 → 7회
    - `0x90`(144) 2 → 0회
    - `0xa0`(160) 2 → 0회
    - `0x120`(288) 2 → 0회
    - `0x210`(528) 1 → 0회
    - `0x268`(616) 0 → 2회
    - `0x2d8`(728) 0 → 1회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x58` 0 → 1회
    - `+0x78` 2 → 0회
    - `+0x80` 1 → 0회
    - `+0x90` 3 → 0회
    - `+0xf0` 1 → 0회
    - `+0x128` 1 → 0회
    - `+0x1a0` 1 → 0회
    - `+0x1f0` 1 → 0회
    - `+0x428` 3 → 0회

### game-ai\src\action_score.rs — `0xf76cb0` → `0x11c2df0`   **EDITED**

- 크기 4659 → 5059 B · 명령 1125 → 1214
- ★**사라진 소스 행**: action_score.rs:2113:24, action_score.rs:2121:47, action_score.rs:2140:27
- ★**생긴 소스 행**: action_score.rs:2098:41, action_score.rs:2117:21, action_score.rs:2133:29, action_score.rs:2137:18
- 상수 변화 266종:
    - `0xffffffffffffffea`(-22) 1 → 2회
    - `0x20`(32) 9 → 10회
    - `0x40`(64) 1 → 2회
    - `0xff`(255) 4 → 0회
    - `0x108`(264) 2 → 0회
    - `0x118`(280) 1 → 3회
    - `0x328`(808) 1 → 2회
    - `0x1000`(4096) 1 → 2회
    - `0x1018`(4120) 1 → 2회
    - `0xffffff`(16777215) 1 → 2회
    - `0x1000000`(16777216) 1 → 2회
    - `0xfffffffe`(4294967294) 1 → 2회
    - `0x140f482d0`(5384733392) 2 → 0회
    - `0x140f53990`(5384780176) 1 → 0회
    - `0x140f59240`(5384802880) 0 → 1회
    - `0x140f6df30`(5384888112) 1 → 0회
    - `0x140f76a90`(5384923792) 1 → 0회
    - `0x140f76d53`(5384924499) 1 → 0회

### game-ai\src\action_score.rs — `0xf6f590` → `0x11bab30`   **EDITED**

- 크기 2185 → 1319 B · 명령 499 → 325
- ★**사라진 소스 행**: action_score.rs:745:15
- ★**생긴 소스 행**: ai_utils.rs:22:3
- 상수 변화 97종:
    - `0x2d`(45) 5 → 2회
    - `0x64`(100) 16 → 7회
    - `0x68`(104) 0 → 2회
    - `0x78`(120) 2 → 0회
    - `0x4e8`(1256) 4 → 1회
    - `0x4f0`(1264) 4 → 1회
    - `0x140f50870`(5384767600) 0 → 2회
    - `0x140f663c0`(5384856512) 1 → 0회
    - `0x140f6f5ca`(5384893898) 4 → 0회
    - `0x140f6f5cd`(5384893901) 3 → 0회
    - `0x140f6f642`(5384894018) 3 → 0회
    - `0x140f6f647`(5384894023) 1 → 0회
    - `0x140f6f6d4`(5384894164) 1 → 0회
    - `0x140f6f710`(5384894224) 1 → 0회
    - `0x140f6f7cf`(5384894415) 1 → 0회
    - `0x140f6f7da`(5384894426) 1 → 0회
    - `0x140f6f843`(5384894531) 1 → 0회
    - `0x140f6f899`(5384894617) 1 → 0회

### game-ai\src\action_score.rs — `0x11a2fd0` → `0x11bce20`   **EDITED**

- 크기 449 → 8928 B · 명령 118 → 1902
- ★**생긴 소스 행**: action_score.rs:920:41, action_score.rs:1021:127, action_score.rs:1041:20, action_score.rs:1143:6, action_score.rs:1144:6, action_score.rs:1153:55, action_score.rs:1160:24, action_score.rs:1169:28, action_score.rs:1227:20, ai_utils.rs:22:3, utils.rs:69:17, utils.rs:71:14
- 상수 변화 234종:
    - `0x8000000000000000`(-9223372036854775808) 0 → 1회
    - `0xa3d70a3d70a3d70b`(-6640827866535438581) 0 → 7회
    - `0xffffffffff676981`(-9999999) 0 → 1회
    - `0xfffffffffffe7961`(-99999) 0 → 6회
    - `0xffffffffffffff70`(-144) 0 → 2회
    - `0xffffffffffffffea`(-22) 0 → 1회
    - `0x10`(16) 0 → 6회
    - `0x11`(17) 0 → 1회
    - `0x12`(18) 0 → 4회
    - `0x13`(19) 0 → 4회
    - `0x1c`(28) 0 → 2회
    - `0x1d`(29) 0 → 4회
    - `0x1e`(30) 0 → 1회
    - `0x20`(32) 0 → 10회
    - `0x23`(35) 0 → 7회
    - `0x26`(38) 0 → 8회
    - `0x28`(40) 0 → 3회
    - `0x29`(41) 0 → 8회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x28` 1 → 0회
    - `+0x40` 0 → 1회
    - `+0x168` 1 → 0회
    - `+0x208` 0 → 4회

### game-ai\src\action_score.rs — `0xf64ba0` → `0x11cd270`   **EDITED**

- 크기 89 → 262 B · 명령 18 → 70
- ★**사라진 소스 행**: action_score.rs:936:131
- ★**생긴 소스 행**: action_score.rs:1110:62, action_score.rs:1111:25
- 상수 변화 15종:
    - `0x20`(32) 0 → 2회
    - `0x48`(72) 2 → 0회
    - `0x64`(100) 0 → 1회
    - `0x1018`(4120) 0 → 1회
    - `0x140f59240`(5384802880) 0 → 1회
    - `0x140f64beb`(5384850411) 1 → 0회
    - `0x1411a3950`(5387204944) 0 → 1회
    - `0x1411cd348`(5387375432) 0 → 2회
    - `0x1411cd34a`(5387375434) 0 → 1회
    - `0x1411cd355`(5387375445) 0 → 1회
    - `0x1411cd363`(5387375459) 0 → 1회
    - `0x141fe3e50`(5402148432) 1 → 0회
    - `0x144495800`(5440624640) 1 → 0회
    - `0x1446286b0`(5442274992) 0 → 1회
    - `0x144628753`(5442275155) 0 → 1회

### game-ai\src\action_score.rs — `0xf6e080` → `0x11bb310`   **EDITED**

- 크기 2176 → 4255 B · 명령 473 → 870
- ★**사라진 소스 행**: action_score.rs:2764:21
- ★**생긴 소스 행**: action_score.rs:2349:9, action_score.rs:2349:35, utils.rs:69:17, utils.rs:71:14
- 상수 변화 136종:
    - `0xa3d70a3d70a3d70b`(-6640827866535438581) 0 → 1회
    - `0xffffffffffffffea`(-22) 0 → 1회
    - `0xfffffffffffffff0`(-16) 0 → 2회
    - `0x10`(16) 3 → 2회
    - `0x1e`(30) 0 → 4회
    - `0x20`(32) 3 → 5회
    - `0x24`(36) 0 → 4회
    - `0x3f`(63) 0 → 1회
    - `0x64`(100) 5 → 3회
    - `0x90`(144) 0 → 2회
    - `0xa0`(160) 0 → 2회
    - `0xb8`(184) 1 → 0회
    - `0xd4`(212) 0 → 2회
    - `0x1f8`(504) 2 → 0회
    - `0x4e8`(1256) 0 → 1회
    - `0x4f0`(1264) 0 → 1회
    - `0x528`(1320) 0 → 2회
    - `0x640`(1600) 1 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x40` 1 → 0회
    - `+0x78` 0 → 2회
    - `+0x80` 4 → 0회
    - `+0x90` 0 → 3회
    - `+0x1a0` 0 → 1회
    - `+0x1f0` 0 → 1회
    - `+0x3b0` 0 → 1회

### game-ai\src\ai_utils.rs — `0x1184f70` → `0x10cdef0`   **EDITED**

- 크기 10035 → 10595 B · 명령 2014 → 2029
- ★**사라진 소스 행**: ai_utils.rs:1088:16, ai_utils.rs:1111:15, ai_utils.rs:1111:93, ai_utils.rs:1152:15, ai_utils.rs:1179:78, ai_utils.rs:1181:71, ai_utils.rs:1185:57, ai_utils.rs:1193:32, ai_utils.rs:1205:24, ai_utils.rs:1236:32, ai_utils.rs:1246:28, ai_utils.rs:1249:18, ai_utils.rs:1262:21
- ★**생긴 소스 행**: ai_utils.rs:22:3, ai_utils.rs:1140:41, ai_utils.rs:1161:31, ai_utils.rs:1202:25, ai_utils.rs:1252:7, ai_utils.rs:1265:20, ai_utils.rs:1270:5, ai_utils.rs:1358:17, ai_utils.rs:1386:25, simulation.rs:1965:7, simulation.rs:2001:5
- 상수 변화 404종:
    - `0xffffffffffffffb0`(-80) 1 → 0회
    - `0xffffffffffffffc0`(-64) 0 → 2회
    - `0xffffffffffffffea`(-22) 2 → 1회
    - `0xfffffffffffffff0`(-16) 8 → 3회
    - `0x10`(16) 12 → 7회
    - `0x15`(21) 0 → 2회
    - `0x1f`(31) 3 → 2회
    - `0x20`(32) 20 → 10회
    - `0x3e`(62) 0 → 1회
    - `0x64`(100) 12 → 1회
    - `0xb0`(176) 3 → 4회
    - `0xd0`(208) 1 → 2회
    - `0xd8`(216) 2 → 1회
    - `0xe0`(224) 1 → 0회
    - `0xe8`(232) 1 → 2회
    - `0x110`(272) 1 → 0회
    - `0x118`(280) 2 → 0회
    - `0x120`(288) 1 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x18` 3 → 1회
    - `+0x40` 2 → 1회
    - `+0x80` 3 → 0회
    - `+0x90` 3 → 0회
    - `+0xf8` 1 → 2회
    - `+0x200` 0 → 2회
    - `+0x258` 6 → 2회

### game-ai\src\ai_utils.rs — `0x126d7d0` → `0xff4180`   **EDITED**

- 크기 237 → 226 B · 명령 63 → 65
- ★**사라진 소스 행**: ai_utils.rs:966:29, ai_utils.rs:966:31
- ★**생긴 소스 행**: ai_utils.rs:982:15, ai_utils.rs:983:21
- 상수 변화 21종:
    - `0x38`(56) 0 → 2회
    - `0x48`(72) 2 → 0회
    - `0x140ff4207`(5385437703) 0 → 3회
    - `0x140ff4209`(5385437705) 0 → 1회
    - `0x140ff4213`(5385437715) 0 → 1회
    - `0x140ff4221`(5385437729) 0 → 1회
    - `0x140ff422f`(5385437743) 0 → 1회
    - `0x140ff4247`(5385437767) 0 → 1회
    - `0x140ff4260`(5385437792) 0 → 1회
    - `0x14126d86e`(5388032110) 1 → 0회
    - `0x14126d87c`(5388032124) 1 → 0회
    - `0x14126d88a`(5388032138) 1 → 0회
    - `0x14126d8a5`(5388032165) 1 → 0회
    - `0x14126d8bb`(5388032187) 1 → 0회
    - `0x144495740`(5440624448) 1 → 0회
    - `0x1444958a3`(5440624803) 2 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회
    - `0x144628630`(5442274864) 0 → 1회

### game-ai\src\ai_utils.rs — `0x126d6a0` → `0xff4290`   **EDITED**

- 크기 264 → 283 B · 명령 75 → 75
- ★**사라진 소스 행**: ai_utils.rs:962:46, ai_utils.rs:962:48
- ★**생긴 소스 행**: ai_utils.rs:990:19, ai_utils.rs:994:5
- 상수 변화 22종:
    - `0x140ff42e7`(5385437927) 0 → 2회
    - `0x140ff431e`(5385437982) 0 → 1회
    - `0x140ff435c`(5385438044) 0 → 1회
    - `0x140ff436a`(5385438058) 0 → 1회
    - `0x140ff4378`(5385438072) 0 → 1회
    - `0x140ff4390`(5385438096) 0 → 1회
    - `0x140ff43a9`(5385438121) 0 → 1회
    - `0x14126d722`(5388031778) 4 → 0회
    - `0x14126d726`(5388031782) 1 → 0회
    - `0x14126d74f`(5388031823) 1 → 0회
    - `0x14126d759`(5388031833) 1 → 0회
    - `0x14126d767`(5388031847) 1 → 0회
    - `0x14126d775`(5388031861) 1 → 0회
    - `0x14126d790`(5388031888) 1 → 0회
    - `0x14126d7a6`(5388031910) 1 → 0회
    - `0x144495780`(5440624512) 1 → 0회
    - `0x1444958a3`(5440624803) 2 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회

### game-ai\src\ai_utils.rs — `0x1121b30` → `0x12956d0`   **EDITED**

- 크기 1095 → 1129 B · 명령 265 → 263
- ★**생긴 소스 행**: ai_utils.rs:85:19, ai_utils.rs:86:19, ai_utils.rs:111:10
- 상수 변화 95종:
    - `0xcccccccccccccccd`(-3689348814741910323) 0 → 1회
    - `0xfffffffffffffff0`(-16) 0 → 1회
    - `0x10`(16) 0 → 1회
    - `0x11`(17) 0 → 1회
    - `0x12`(18) 0 → 4회
    - `0x16`(22) 0 → 1회
    - `0x1e`(30) 0 → 1회
    - `0x20`(32) 5 → 1회
    - `0x28`(40) 0 → 1회
    - `0x30`(48) 0 → 2회
    - `0x3f`(63) 0 → 2회
    - `0x5a`(90) 0 → 1회
    - `0x64`(100) 5 → 3회
    - `0x68`(104) 2 → 0회
    - `0xb0`(176) 0 → 1회
    - `0xc8`(200) 3 → 0회
    - `0x160`(352) 0 → 1회
    - `0x1a1`(417) 1 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x70` 0 → 1회
    - `+0xe8` 1 → 0회
    - `+0x108` 1 → 0회

### game-ai\src\ai_utils.rs — `0x10d45e0` → `0x10d5250`   **EDITED**

- 크기 997 → 1341 B · 명령 232 → 314
- ★**사라진 소스 행**: ai_utils.rs:433:16
- ★**생긴 소스 행**: ai_utils.rs:28:3
- 상수 변화 79종:
    - `0x94d049bb133111eb`(-7723592293110705685) 1 → 0회
    - `0x9e3779b97f4a7c15`(-7046029254386353131) 1 → 0회
    - `0xbf58476d1ce4e5b9`(-4658895280553007687) 1 → 0회
    - `0xfffffffffffffff0`(-16) 0 → 1회
    - `0x10`(16) 0 → 1회
    - `0x13`(19) 1 → 0회
    - `0x14`(20) 2 → 0회
    - `0x18`(24) 0 → 3회
    - `0x1b`(27) 1 → 0회
    - `0x1e`(30) 1 → 0회
    - `0x1f`(31) 1 → 0회
    - `0x23`(35) 0 → 2회
    - `0x28`(40) 3 → 2회
    - `0x2d`(45) 0 → 5회
    - `0x32`(50) 2 → 0회
    - `0x39`(57) 0 → 1회
    - `0x3f`(63) 0 → 3회
    - `0x41`(65) 0 → 1회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x28` 2 → 0회
    - `+0xa0` 0 → 1회
    - `+0xa8` 0 → 1회
    - `+0xb0` 0 → 1회
    - `+0xf8` 1 → 0회
    - `+0x168` 1 → 0회

### game-ai\src\ai_utils.rs — `0x102f7c0` → `0x1025040`   **EDITED**

- 크기 379 → 1417 B · 명령 94 → 312
- ★**생긴 소스 행**: ai_utils.rs:22:3, entity.rs:1710:7
- 상수 변화 69종:
    - `0xfffffffffffffff0`(-16) 0 → 1회
    - `0x10`(16) 0 → 1회
    - `0x20`(32) 0 → 1회
    - `0x28`(40) 13 → 0회
    - `0x64`(100) 0 → 4회
    - `0xb0`(176) 1 → 0회
    - `0xb8`(184) 0 → 2회
    - `0x160`(352) 1 → 0회
    - `0x210`(528) 1 → 0회
    - `0x2c0`(704) 1 → 0회
    - `0x370`(880) 1 → 0회
    - `0x420`(1056) 1 → 0회
    - `0x4d0`(1232) 1 → 0회
    - `0x580`(1408) 1 → 0회
    - `0x630`(1584) 1 → 0회
    - `0x6e0`(1760) 1 → 0회
    - `0x790`(1936) 1 → 0회
    - `0x1410102b0`(5385552560) 0 → 2회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x70` 0 → 1회

### game-ai\src\ai_utils.rs — `0x11ca1e0` → `0x106d040`   **EDITED**

- 크기 379 → 1848 B · 명령 94 → 472
- ★**생긴 소스 행**: ai_utils.rs:74:14, ai_utils.rs:85:19, ai_utils.rs:86:19, lane_positioning.rs:195:21, entity.rs:1710:7, utils.rs:69:17, utils.rs:71:14
- 상수 변화 90종:
    - `0xcccccccccccccccd`(-3689348814741910323) 0 → 1회
    - `0xffffffffffffffea`(-22) 0 → 2회
    - `0xfffffffffffffff0`(-16) 0 → 1회
    - `0x10`(16) 0 → 1회
    - `0x11`(17) 0 → 1회
    - `0x12`(18) 0 → 4회
    - `0x19`(25) 0 → 1회
    - `0x20`(32) 0 → 4회
    - `0x28`(40) 13 → 0회
    - `0x38`(56) 0 → 2회
    - `0x3f`(63) 0 → 2회
    - `0x46`(70) 0 → 1회
    - `0x50`(80) 0 → 1회
    - `0x5a`(90) 0 → 1회
    - `0x8c`(140) 0 → 1회
    - `0x1000`(4096) 0 → 1회
    - `0xffffff`(16777215) 0 → 2회
    - `0x1000000`(16777216) 0 → 2회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x208` 0 → 1회
    - `+0x260` 0 → 1회

### game-ai\src\buff_value.rs — `0x10c3c00` → `0x111c1a0`   **EDITED**

- 크기 17591 → 17958 B · 명령 3961 → 4025
- ★**사라진 소스 행**: buff_value.rs:89:11, buff_value.rs:153:14, buff_value.rs:206:18, buff_value.rs:209:27, buff_value.rs:252:16, buff_value.rs:260:19, buff_value.rs:263:19, buff_value.rs:331:32, buff_value.rs:504:18, buff_value.rs:549:43, buff_value.rs:560:42, simulation.rs:1970:5
- ★**생긴 소스 행**: buff_value.rs:89:11, buff_value.rs:185:14, buff_value.rs:247:18, buff_value.rs:250:27, buff_value.rs:301:3, buff_value.rs:310:19, buff_value.rs:313:19, buff_value.rs:401:32, buff_value.rs:563:18, buff_value.rs:590:42, buff_value.rs:645:41, simulation.rs:2056:5
- 상수 변화 846종:
    - `0xa3d70a3d70a3d70b`(-6640827866535438581) 16 → 24회
    - `0x20`(32) 41 → 42회
    - `0x1c8`(456) 1 → 0회
    - `0x258`(600) 2 → 0회
    - `0x268`(616) 0 → 2회
    - `0x610`(1552) 0 → 1회
    - `0x620`(1568) 0 → 1회
    - `0x630`(1584) 0 → 1회
    - `0x140f482d0`(5384733392) 4 → 0회
    - `0x14100ae00`(5385530880) 1 → 0회
    - `0x14100b610`(5385532944) 1 → 0회
    - `0x141040a10`(5385751056) 0 → 1회
    - `0x141041220`(5385753120) 0 → 1회
    - `0x14108e930`(5386070320) 0 → 1회
    - `0x141092a70`(5386087024) 0 → 1회
    - `0x1410a8780`(5386176384) 1 → 0회
    - `0x1410a9a50`(5386181200) 1 → 0회
    - `0x1410a9ca0`(5386181792) 6 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x40` 3 → 2회
    - `+0xa8` 0 → 1회

### game-ai\src\decision_trace.rs — `0x10acce0` → `0x126f000`   **EDITED**

- 크기 11573 → 10735 B · 명령 2238 → 2054
- ★**사라진 소스 행**: decision_trace.rs:158:26
- ★**생긴 소스 행**: decision_trace.rs:70:26
- 상수 변화 422종:
    - `0xfffffffffffffff0`(-16) 1 → 0회
    - `0x10`(16) 2 → 1회
    - `0x20`(32) 3 → 4회
    - `0x46`(70) 2 → 3회
    - `0xff`(255) 3 → 2회
    - `0x120`(288) 1 → 0회
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x388`(904) 2 → 0회
    - `0x410`(1040) 2 → 1회
    - `0xd88`(3464) 0 → 2회
    - `0xdf8`(3576) 2 → 0회
    - `0x3520`(13600) 1 → 0회
    - `0x3788`(14216) 0 → 1회
    - `0x72656469`(1919247465) 1 → 0회
    - `0x140171890`(5370222736) 0 → 1회
    - `0x14017ec90`(5370277008) 1 → 0회
    - `0x140294f70`(5371416432) 4 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x208` 2 → 1회
    - `+0x2b8` 1 → 0회

### game-ai\src\fight_check.rs — `0x12acbb0` → `0x11331d0`   **EDITED**

- 크기 1002 → 1002 B · 명령 226 → 226
- ★**사라진 소스 행**: fight_check.rs:1005:27
- ★**생긴 소스 행**: fight_check.rs:1006:27
- 상수 변화 66종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140fece60`(5385408096) 0 → 1회
    - `0x14113322c`(5386744364) 0 → 1회
    - `0x141133245`(5386744389) 0 → 1회
    - `0x141133279`(5386744441) 0 → 1회
    - `0x141133283`(5386744451) 0 → 1회
    - `0x1411332c8`(5386744520) 0 → 4회
    - `0x1411333ca`(5386744778) 0 → 1회
    - `0x1411333d2`(5386744786) 0 → 1회
    - `0x1411333df`(5386744799) 0 → 3회
    - `0x141133400`(5386744832) 0 → 1회
    - `0x14113340d`(5386744845) 0 → 3회
    - `0x14113340f`(5386744847) 0 → 1회
    - `0x141133437`(5386744887) 0 → 1회
    - `0x141133460`(5386744928) 0 → 1회
    - `0x1411334cc`(5386745036) 0 → 1회
    - `0x1411334f5`(5386745077) 0 → 1회

### game-ai\src\fight_check.rs — `0x12b0e30` → `0x1137000`   **EDITED**

- 크기 16395 → 13326 B · 명령 3517 → 2831
- ★**사라진 소스 행**: fight_check.rs:1876:7, fight_check.rs:1930:15, fight_check.rs:1935:38, fight_check.rs:2002:59, fight_check.rs:2037:57, fight_check.rs:2046:19, fight_check.rs:2166:86, fight_check.rs:2184:13, rx.rs:161:6, game.rs:251:58
- ★**생긴 소스 행**: raw_vec.rs:99:73, fight_check.rs:2058:7, fight_check.rs:2101:7, fight_check.rs:2128:19, fight_check.rs:2256:86, fight_check.rs:2278:15
- 상수 변화 744종:
    - `0x94d049bb133111eb`(-7723592293110705685) 9 → 2회
    - `0x9e3779b97f4a7c15`(-7046029254386353131) 11 → 2회
    - `0xbf58476d1ce4e5b9`(-4658895280553007687) 9 → 2회
    - `0xfffffffffffffc19`(-999) 0 → 1회
    - `0xfffffffffffffff0`(-16) 3 → 1회
    - `0x10`(16) 7 → 4회
    - `0x1b`(27) 9 → 2회
    - `0x1e`(30) 9 → 2회
    - `0x1f`(31) 9 → 2회
    - `0x2b`(43) 0 → 1회
    - `0x30`(48) 4 → 6회
    - `0x3d`(61) 2 → 0회
    - `0x7c`(124) 6 → 0회
    - `0x7f`(127) 9 → 0회
    - `0x80`(128) 9 → 7회
    - `0x100`(256) 3 → 2회
    - `0x110`(272) 1 → 0회
    - `0x118`(280) 1 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x18` 1 → 0회
    - `+0x38` 1 → 0회
    - `+0x80` 1 → 0회
    - `+0x90` 1 → 0회
    - `+0x2b8` 1 → 0회
    - `+0x338` 2 → 0회

### game-ai\src\fight_check.rs — `0x12a1c30` → `0x1127f80`   **EDITED**

- 크기 1736 → 1768 B · 명령 415 → 422
- ★**생긴 소스 행**: fight_check.rs:232:20
- 상수 변화 99종:
    - `0x210`(528) 2 → 0회
    - `0x2d8`(728) 0 → 2회
    - `0x1410726f0`(5385955056) 0 → 4회
    - `0x141127880`(5386696832) 0 → 1회
    - `0x141127fe9`(5386698729) 0 → 1회
    - `0x141128000`(5386698752) 0 → 1회
    - `0x141128036`(5386698806) 0 → 1회
    - `0x141128040`(5386698816) 0 → 1회
    - `0x14112808b`(5386698891) 0 → 1회
    - `0x141128095`(5386698901) 0 → 5회
    - `0x1411280a3`(5386698915) 0 → 1회
    - `0x1411280b0`(5386698928) 0 → 5회
    - `0x1411280c9`(5386698953) 0 → 1회
    - `0x1411280fd`(5386699005) 0 → 1회
    - `0x141128107`(5386699015) 0 → 1회
    - `0x14112814c`(5386699084) 0 → 7회
    - `0x141128232`(5386699314) 0 → 1회
    - `0x141128236`(5386699318) 0 → 1회

### game-ai\src\fight_check.rs — `0x12aeba0` → `0x1134c00`   **EDITED**

- 크기 3606 → 3996 B · 명령 829 → 879
- ★**사라진 소스 행**: fight_check.rs:1112:13, fight_check.rs:1116:51, fight_check.rs:1124:26, fight_check.rs:1136:50, fight_check.rs:1144:26, fight_check.rs:1173:13
- ★**생긴 소스 행**: fight_check.rs:1044:13, fight_check.rs:1048:43, fight_check.rs:1056:26, fight_check.rs:1170:13
- 상수 변화 215종:
    - `0x100`(256) 1 → 0회
    - `0x190`(400) 0 → 1회
    - `0x1410a9a50`(5386181200) 2 → 0회
    - `0x1410c94e0`(5386310880) 0 → 2회
    - `0x141127f80`(5386698624) 0 → 4회
    - `0x141134d32`(5386751282) 0 → 1회
    - `0x141134d40`(5386751296) 0 → 1회
    - `0x141134da0`(5386751392) 0 → 2회
    - `0x141134e5f`(5386751583) 0 → 1회
    - `0x141134eaf`(5386751663) 0 → 1회
    - `0x141134ecc`(5386751692) 0 → 1회
    - `0x141134ece`(5386751694) 0 → 1회
    - `0x141134ee2`(5386751714) 0 → 2회
    - `0x141134f3b`(5386751803) 0 → 1회
    - `0x141134f5e`(5386751838) 0 → 1회
    - `0x141134f60`(5386751840) 0 → 1회
    - `0x141134f80`(5386751872) 0 → 1회
    - `0x141134f85`(5386751877) 0 → 1회

### game-ai\src\fight_check.rs — `0x12a0cb0` → `0x1127000`   **EDITED**

- 크기 1562 → 1559 B · 명령 336 → 335
- ★**사라진 소스 행**: fight_check.rs:306:17, fight_check.rs:310:20
- ★**생긴 소스 행**: fight_check.rs:297:17, fight_check.rs:301:20
- 상수 변화 82종:
    - `0x210`(528) 2 → 0회
    - `0x2d8`(728) 0 → 2회
    - `0x140fe03d0`(5385356240) 0 → 1회
    - `0x141029c90`(5385657488) 2 → 0회
    - `0x141113910`(5386615056) 0 → 2회
    - `0x1411140b0`(5386617008) 0 → 2회
    - `0x14112704a`(5386694730) 0 → 1회
    - `0x14112708b`(5386694795) 0 → 1회
    - `0x14112708e`(5386694798) 0 → 5회
    - `0x1411270ce`(5386694862) 0 → 1회
    - `0x1411270e5`(5386694885) 0 → 1회
    - `0x14112711a`(5386694938) 0 → 1회
    - `0x141127124`(5386694948) 0 → 1회
    - `0x141127165`(5386695013) 0 → 2회
    - `0x141127179`(5386695033) 0 → 1회
    - `0x141127180`(5386695040) 0 → 1회
    - `0x141127197`(5386695063) 0 → 1회
    - `0x1411271d0`(5386695120) 0 → 1회

### game-ai\src\fight_check.rs — `0x12b71e0` → `0x113c510`   **EDITED**

- 크기 772 → 769 B · 명령 166 → 165
- ★**사라진 소스 행**: fight_check.rs:458:28
- ★**생긴 소스 행**: fight_check.rs:459:28
- 상수 변화 46종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140fdef30`(5385350960) 0 → 1회
    - `0x14112f020`(5386727456) 0 → 2회
    - `0x14113c55a`(5386782042) 0 → 1회
    - `0x14113c57f`(5386782079) 0 → 1회
    - `0x14113c5bd`(5386782141) 0 → 1회
    - `0x14113c5c7`(5386782151) 0 → 1회
    - `0x14113c5fe`(5386782206) 0 → 2회
    - `0x14113c623`(5386782243) 0 → 2회
    - `0x14113c63c`(5386782268) 0 → 1회
    - `0x14113c641`(5386782273) 0 → 1회
    - `0x14113c649`(5386782281) 0 → 1회
    - `0x14113c651`(5386782289) 0 → 1회
    - `0x14113c659`(5386782297) 0 → 1회
    - `0x14113c65f`(5386782303) 0 → 4회
    - `0x14113c665`(5386782309) 0 → 1회
    - `0x14113c70c`(5386782476) 0 → 1회

### game-ai\src\fight_check.rs — `0x12acfa0` → `0x11335c0`   **EDITED**

- 크기 775 → 769 B · 명령 181 → 181
- ★**사라진 소스 행**: fight_check.rs:1478:15, fight_check.rs:1478:93
- ★**생긴 소스 행**: ai_utils.rs:22:3, fight_check.rs:1475:41
- 상수 변화 24종:
    - `0x141133677`(5386745463) 0 → 4회
    - `0x1411336a0`(5386745504) 0 → 11회
    - `0x14113370b`(5386745611) 0 → 1회
    - `0x141133755`(5386745685) 0 → 1회
    - `0x141133817`(5386745879) 0 → 1회
    - `0x141133862`(5386745954) 0 → 1회
    - `0x141133889`(5386745993) 0 → 1회
    - `0x141133897`(5386746007) 0 → 1회
    - `0x1411338ab`(5386746027) 0 → 1회
    - `0x141134170`(5386748272) 0 → 1회
    - `0x1412ad057`(5388292183) 4 → 0회
    - `0x1412ad080`(5388292224) 11 → 0회
    - `0x1412ad0f1`(5388292337) 1 → 0회
    - `0x1412ad13b`(5388292411) 1 → 0회
    - `0x1412ad1fd`(5388292605) 1 → 0회
    - `0x1412ad248`(5388292680) 1 → 0회
    - `0x1412ad26f`(5388292719) 1 → 0회
    - `0x1412ad27d`(5388292733) 1 → 0회

### game-ai\src\fight_check.rs — `0x12a06a0` → `0x111a970`   **EDITED**

- 크기 870 → 832 B · 명령 227 → 222
- ★**사라진 소스 행**: fight_check.rs:1953:44
- 상수 변화 73종:
    - `0x7f`(127) 1 → 0회
    - `0x80`(128) 5 → 0회
    - `0x14111aa00`(5386643968) 0 → 1회
    - `0x14111aa28`(5386644008) 0 → 1회
    - `0x14111aa30`(5386644016) 0 → 2회
    - `0x14111aa37`(5386644023) 0 → 1회
    - `0x14111aa40`(5386644032) 0 → 1회
    - `0x14111aa59`(5386644057) 0 → 1회
    - `0x14111aa70`(5386644080) 0 → 2회
    - `0x14111aa97`(5386644119) 0 → 1회
    - `0x14111aaaf`(5386644143) 0 → 1회
    - `0x14111aae0`(5386644192) 0 → 3회
    - `0x14111aae3`(5386644195) 0 → 3회
    - `0x14111aaf0`(5386644208) 0 → 1회
    - `0x14111ab11`(5386644241) 0 → 1회
    - `0x14111ab14`(5386644244) 0 → 1회
    - `0x14111ab40`(5386644288) 0 → 1회
    - `0x14111ab53`(5386644307) 0 → 1회

### game-ai\src\fight_check.rs — `0x12b6530` → `0x113bbc0`   **EDITED**

- 크기 3242 → 2370 B · 명령 781 → 576
- ★**사라진 소스 행**: fight_check.rs:2379:15, fight_check.rs:2379:93
- ★**생긴 소스 행**: ai_utils.rs:22:3, fight_check.rs:2470:41
- 상수 변화 80종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140ffbf60`(5385469792) 0 → 1회
    - `0x14113bc4d`(5386779725) 0 → 1회
    - `0x14113bc4f`(5386779727) 0 → 5회
    - `0x14113bc63`(5386779747) 0 → 1회
    - `0x14113bdc0`(5386780096) 0 → 1회
    - `0x14113be16`(5386780182) 0 → 1회
    - `0x14113be21`(5386780193) 0 → 1회
    - `0x14113be70`(5386780272) 0 → 4회
    - `0x14113bed1`(5386780369) 0 → 1회
    - `0x14113bedc`(5386780380) 0 → 1회
    - `0x14113bf20`(5386780448) 0 → 4회
    - `0x14113bf81`(5386780545) 0 → 1회
    - `0x14113bf8c`(5386780556) 0 → 1회
    - `0x14113bfd0`(5386780624) 0 → 4회
    - `0x14113c034`(5386780724) 0 → 1회
    - `0x14113c03f`(5386780735) 0 → 1회

### game-ai\src\fight_check.rs — `0x12b52b0` → `0x113a970`   **EDITED**

- 크기 2029 → 2001 B · 명령 403 → 403
- ★**사라진 소스 행**: fight_check.rs:1436:15, fight_check.rs:1436:93
- ★**생긴 소스 행**: ai_utils.rs:22:3, fight_check.rs:1433:41
- 상수 변화 62종:
    - `0x140ff91c0`(5385458112) 0 → 2회
    - `0x141030be0`(5385685984) 2 → 0회
    - `0x141114c10`(5386619920) 0 → 2회
    - `0x14113aa5e`(5386775134) 0 → 1회
    - `0x14113aa60`(5386775136) 0 → 1회
    - `0x14113aad2`(5386775250) 0 → 1회
    - `0x14113aadd`(5386775261) 0 → 6회
    - `0x14113ab0d`(5386775309) 0 → 2회
    - `0x14113ac80`(5386775680) 0 → 6회
    - `0x14113acb0`(5386775728) 0 → 1회
    - `0x14113ace0`(5386775776) 0 → 3회
    - `0x14113ace9`(5386775785) 0 → 1회
    - `0x14113ad2a`(5386775850) 0 → 1회
    - `0x14113ad2f`(5386775855) 0 → 1회
    - `0x14113ad40`(5386775872) 0 → 2회
    - `0x14113ad4e`(5386775886) 0 → 1회
    - `0x14113ad70`(5386775920) 0 → 2회
    - `0x14113ad79`(5386775929) 0 → 1회

### game-ai\src\fight_check.rs — `0x12ab0a0` → `0xfd1190`   **EDITED**

- 크기 603 → 287 B · 명령 153 → 72
- ★**사라진 소스 행**: fight_check.rs:2267:15, fight_check.rs:2267:93
- ★**생긴 소스 행**: fight_check.rs:297:17, fight_check.rs:301:20
- 상수 변화 41종:
    - `0x10`(16) 1 → 0회
    - `0x28`(40) 1 → 3회
    - `0x58`(88) 1 → 0회
    - `0xb8`(184) 2 → 0회
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x3b9aca00`(1000000000) 1 → 0회
    - `0xffffffff`(4294967295) 1 → 0회
    - `0x140f59240`(5384802880) 0 → 1회
    - `0x140fd11a7`(5385294247) 0 → 1회
    - `0x140fd11bc`(5385294268) 0 → 1회
    - `0x140fd11ed`(5385294317) 0 → 1회
    - `0x140fd11f7`(5385294327) 0 → 1회
    - `0x140fd1228`(5385294376) 0 → 2회
    - `0x140fd1238`(5385294392) 0 → 1회
    - `0x140fd123d`(5385294397) 0 → 1회
    - `0x140fd1245`(5385294405) 0 → 1회
    - `0x140fd124d`(5385294413) 0 → 1회

### game-ai\src\fight_check.rs — `0x12a2910` → `0x1047240`   **EDITED**

- 크기 3125 → 287 B · 명령 668 → 72
- ★**사라진 소스 행**: fight_check.rs:1265:15, fight_check.rs:1265:93, entity.rs:1657:7
- ★**생긴 소스 행**: fight_check.rs:297:17, fight_check.rs:301:20
- 상수 변화 106종:
    - `0xfffffffffffffee0`(-288) 3 → 0회
    - `0xfffffffffffffff0`(-16) 1 → 0회
    - `0x10`(16) 2 → 0회
    - `0x13`(19) 3 → 0회
    - `0x20`(32) 1 → 0회
    - `0x28`(40) 5 → 3회
    - `0x47`(71) 1 → 0회
    - `0x64`(100) 1 → 0회
    - `0xf0`(240) 4 → 0회
    - `0x120`(288) 3 → 0회
    - `0x201`(513) 1 → 0회
    - `0x210`(528) 2 → 0회
    - `0x248`(584) 2 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x3b8`(952) 3 → 0회
    - `0xffff`(65535) 3 → 0회
    - `0x3b9aca00`(1000000000) 1 → 0회
    - `0xffffffff`(4294967295) 1 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x338` 1 → 0회

### game-ai\src\finish_race.rs — `0x1108e40` → `0x10937b0`   **EDITED**

- 크기 488 → 488 B · 명령 121 → 121
- ★**사라진 소스 행**: finish_race.rs:1151:93
- ★**생긴 소스 행**: focus.rs:36:63
- 상수 변화 20종:
    - `0x141093810`(5386090512) 0 → 2회
    - `0x141093824`(5386090532) 0 → 1회
    - `0x141093844`(5386090564) 0 → 1회
    - `0x14109385d`(5386090589) 0 → 1회
    - `0x141093920`(5386090784) 0 → 1회
    - `0x141093930`(5386090800) 0 → 1회
    - `0x141093949`(5386090825) 0 → 2회
    - `0x141093973`(5386090867) 0 → 1회
    - `0x141093984`(5386090884) 0 → 1회
    - `0x141108ea0`(5386571424) 2 → 0회
    - `0x141108eb4`(5386571444) 1 → 0회
    - `0x141108ed4`(5386571476) 1 → 0회
    - `0x141108eed`(5386571501) 1 → 0회
    - `0x141108fb0`(5386571696) 1 → 0회
    - `0x141108fc0`(5386571712) 1 → 0회
    - `0x141108fd9`(5386571737) 2 → 0회
    - `0x141109003`(5386571779) 1 → 0회
    - `0x141109014`(5386571796) 1 → 0회

### game-ai\src\finish_race.rs — `0x1165570` → `0x1197730`   **EDITED**

- 크기 1606 → 1606 B · 명령 355 → 355
- ★**사라진 소스 행**: finish_race.rs:1729:52
- ★**생긴 소스 행**: finish_race.rs:1205:46
- 상수 변화 84종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x14013c300`(5370004224) 1 → 0회
    - `0x140155480`(5370107008) 0 → 1회
    - `0x1411650f0`(5386948848) 1 → 0회
    - `0x141165614`(5386950164) 4 → 0회
    - `0x141165750`(5386950480) 2 → 0회
    - `0x141165757`(5386950487) 5 → 0회
    - `0x141165760`(5386950496) 3 → 0회
    - `0x14116576c`(5386950508) 1 → 0회
    - `0x141165780`(5386950528) 1 → 0회
    - `0x14116579d`(5386950557) 1 → 0회
    - `0x1411657ae`(5386950574) 1 → 0회
    - `0x1411657c1`(5386950593) 1 → 0회
    - `0x1411657e0`(5386950624) 1 → 0회
    - `0x1411657e8`(5386950632) 1 → 0회
    - `0x141165816`(5386950678) 1 → 0회
    - `0x141165821`(5386950689) 1 → 0회

### game-ai\src\finish_race.rs — `0x1173180` → `0x119bc90`   **EDITED**

- 크기 5862 → 5396 B · 명령 1324 → 1145
- ★**사라진 소스 행**: finish_race.rs:475:27, finish_race.rs:499:7
- ★**생긴 소스 행**: local.rs:428:25, finish_race.rs:283:40, finish_race.rs:287:23, finish_race.rs:520:7, finish_race.rs:527:7, finish_race.rs:544:25
- 상수 변화 310종:
    - `0x9e3779b97f4a7c15`(-7046029254386353131) 0 → 1회
    - `0xfffffffffffffff0`(-16) 4 → 1회
    - `0x10`(16) 4 → 1회
    - `0x18`(24) 2 → 3회
    - `0x1d`(29) 22 → 31회
    - `0x20`(32) 12 → 7회
    - `0x38`(56) 0 → 1회
    - `0x3d`(61) 0 → 1회
    - `0x64`(100) 10 → 2회
    - `0x78`(120) 0 → 1회
    - `0x7f`(127) 0 → 1회
    - `0xee`(238) 3 → 1회
    - `0xf0`(240) 1 → 0회
    - `0x188`(392) 2 → 0회
    - `0x1c8`(456) 0 → 2회
    - `0x384`(900) 4 → 6회
    - `0x3e8`(1000) 6 → 2회
    - `0x1900`(6400) 4 → 6회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x70` 4 → 1회
    - `+0x90` 5 → 1회

### game-ai\src\finish_race.rs — `0x115d7b0` → `0x118fdb0`   **EDITED**

- 크기 3906 → 5224 B · 명령 879 → 1146
- ★**사라진 소스 행**: finish_race.rs:572:29, finish_race.rs:574:9, finish_race.rs:574:28, finish_race.rs:575:31, finish_race.rs:582:31, finish_race.rs:585:29
- ★**생긴 소스 행**: local.rs:428:25, finish_race.rs:283:40, finish_race.rs:287:23, finish_race.rs:544:25, finish_race.rs:613:35, finish_race.rs:614:56, finish_race.rs:614:131, finish_race.rs:624:29, finish_race.rs:626:9, finish_race.rs:626:28, finish_race.rs:626:102
- 상수 변화 245종:
    - `0x9e3779b97f4a7c15`(-7046029254386353131) 0 → 2회
    - `0xfffffffffffffff0`(-16) 1 → 2회
    - `0x10`(16) 2 → 3회
    - `0x1d`(29) 17 → 19회
    - `0x20`(32) 4 → 9회
    - `0x38`(56) 0 → 2회
    - `0x3d`(61) 0 → 2회
    - `0x64`(100) 2 → 4회
    - `0x7f`(127) 0 → 2회
    - `0xee`(238) 5 → 1회
    - `0xf0`(240) 1 → 0회
    - `0x1a8`(424) 2 → 0회
    - `0x1b8`(440) 0 → 2회
    - `0x3e8`(1000) 2 → 4회
    - `0x140f1b430`(5384549424) 1 → 0회
    - `0x1410d0bb0`(5386341296) 1 → 0회
    - `0x141156ec0`(5386890944) 0 → 1회
    - `0x141158970`(5386897776) 1 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x70` 1 → 2회
    - `+0x90` 1 → 2회

### game-ai\src\finish_race.rs — `0x1174af0` → `0x119a510`   **EDITED**

- 크기 5037 → 4834 B · 명령 1109 → 1035
- ★**사라진 소스 행**: finish_race.rs:757:21, finish_race.rs:764:5, finish_race.rs:787:53, simulation.rs:1970:5
- ★**생긴 소스 행**: finish_race.rs:777:21, finish_race.rs:793:53, finish_race.rs:836:41, finish_race.rs:865:5
- 상수 변화 236종:
    - `0x20`(32) 5 → 2회
    - `0x28`(40) 0 → 1회
    - `0x210`(528) 1 → 0회
    - `0x218`(536) 0 → 2회
    - `0x258`(600) 2 → 0회
    - `0x348`(840) 0 → 1회
    - `0x4b0`(1200) 5 → 2회
    - `0x2198`(8600) 5 → 2회
    - `0x6d60`(28000) 2 → 1회
    - `0x14013c300`(5370004224) 1 → 0회
    - `0x140155480`(5370107008) 0 → 1회
    - `0x140f17440`(5384533056) 1 → 0회
    - `0x140f482d0`(5384733392) 3 → 0회
    - `0x140f59240`(5384802880) 0 → 2회
    - `0x140f5abb0`(5384809392) 1 → 0회
    - `0x140ffa090`(5385461904) 0 → 3회
    - `0x141094560`(5386093920) 0 → 1회
    - `0x1410c94e0`(5386310880) 0 → 2회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x220` 1 → 0회

### game-ai\src\finish_race.rs — `0x1163a90` → `0x1195a80`   **EDITED**

- 크기 4848 → 4929 B · 명령 1028 → 1040
- ★**사라진 소스 행**: finish_race.rs:512:15
- ★**생긴 소스 행**: finish_race.rs:568:15
- 상수 변화 225종:
    - `0x21`(33) 0 → 1회
    - `0xa0`(160) 0 → 2회
    - `0xb0`(176) 2 → 0회
    - `0x2b8`(696) 2 → 0회
    - `0x2c8`(712) 0 → 2회
    - `0x2d8`(728) 0 → 1회
    - `0x14013c300`(5370004224) 1 → 0회
    - `0x140155480`(5370107008) 0 → 1회
    - `0x140ffa090`(5385461904) 0 → 6회
    - `0x1410e9750`(5386442576) 0 → 1회
    - `0x1410ef600`(5386466816) 0 → 1회
    - `0x1410fcc90`(5386521744) 0 → 1회
    - `0x14110b400`(5386580992) 0 → 3회
    - `0x141110ac0`(5386603200) 1 → 0회
    - `0x14115d7b0`(5386917808) 4 → 0회
    - `0x141163b0f`(5386943247) 1 → 0회
    - `0x141163b1b`(5386943259) 3 → 0회
    - `0x141163b31`(5386943281) 1 → 0회

### game-ai\src\finish_race.rs — `0x1166d30` → `0x1199130`   **EDITED**

- 크기 2784 → 2703 B · 명령 595 → 572
- ★**사라진 소스 행**: finish_race.rs:934:11, finish_race.rs:948:22
- ★**생긴 소스 행**: finish_race.rs:982:11, finish_race.rs:992:22
- 상수 변화 140종:
    - `0x210`(528) 2 → 0회
    - `0x140f482d0`(5384733392) 2 → 0회
    - `0x140f59240`(5384802880) 0 → 1회
    - `0x140fdfef0`(5385354992) 0 → 1회
    - `0x140fef330`(5385417520) 0 → 1회
    - `0x140fef610`(5385418256) 0 → 1회
    - `0x140ffa090`(5385461904) 0 → 3회
    - `0x1410aa300`(5386183424) 1 → 0회
    - `0x1410c94e0`(5386310880) 0 → 6회
    - `0x1410ca930`(5386316080) 0 → 1회
    - `0x141165c10`(5386951696) 2 → 0회
    - `0x141166d6d`(5386956141) 1 → 0회
    - `0x141166e30`(5386956336) 1 → 0회
    - `0x141166e90`(5386956432) 1 → 0회
    - `0x141166e95`(5386956437) 1 → 0회
    - `0x141166ecd`(5386956493) 1 → 0회
    - `0x141166eee`(5386956526) 1 → 0회
    - `0x141166f0f`(5386956559) 1 → 0회

### game-ai\src\finish_race.rs — `0x11762c0` → `0x119d1b0`   **EDITED**

- 크기 2800 → 2417 B · 명령 644 → 491
- ★**사라진 소스 행**: finish_race.rs:1784:47, finish_race.rs:1800:21
- ★**생긴 소스 행**: local.rs:428:25, finish_race.rs:283:40, finish_race.rs:287:23, finish_race.rs:1205:46, finish_race.rs:1263:21
- 상수 변화 150종:
    - `0x9e3779b97f4a7c15`(-7046029254386353131) 0 → 1회
    - `0xfffffffffffffff0`(-16) 5 → 1회
    - `0x10`(16) 5 → 1회
    - `0x1d`(29) 0 → 1회
    - `0x20`(32) 11 → 4회
    - `0x38`(56) 0 → 1회
    - `0x3d`(61) 0 → 1회
    - `0x64`(100) 10 → 2회
    - `0x7f`(127) 0 → 1회
    - `0x128`(296) 2 → 0회
    - `0x188`(392) 0 → 2회
    - `0x3e8`(1000) 6 → 2회
    - `0x141165570`(5386950000) 1 → 0회
    - `0x141176355`(5387019093) 4 → 0회
    - `0x1411764c0`(5387019456) 1 → 0회
    - `0x1411764c5`(5387019461) 1 → 0회
    - `0x1411764e8`(5387019496) 1 → 0회
    - `0x141176530`(5387019568) 3 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x70` 5 → 1회
    - `+0x90` 5 → 1회

### game-ai\src\finish_race.rs — `0x115c240` → `0x1071870`   **EDITED**

- 크기 382 → 366 B · 명령 92 → 89
- ★**사라진 소스 행**: finish_race.rs:1151:93
- ★**생긴 소스 행**: focus.rs:36:63
- 상수 변화 20종:
    - `0x1410718e0`(5385951456) 0 → 2회
    - `0x1410718e9`(5385951465) 0 → 1회
    - `0x141071910`(5385951504) 0 → 1회
    - `0x141071922`(5385951522) 0 → 2회
    - `0x1410719aa`(5385951658) 0 → 2회
    - `0x1410719ac`(5385951660) 0 → 1회
    - `0x1410719b9`(5385951673) 0 → 1회
    - `0x1410719cd`(5385951693) 0 → 1회
    - `0x1410937b0`(5386090416) 0 → 1회
    - `0x141108e40`(5386571328) 1 → 0회
    - `0x14115c2c0`(5386912448) 2 → 0회
    - `0x14115c2cc`(5386912460) 1 → 0회
    - `0x14115c2f0`(5386912496) 1 → 0회
    - `0x14115c302`(5386912514) 2 → 0회
    - `0x14115c38a`(5386912650) 2 → 0회
    - `0x14115c38c`(5386912652) 1 → 0회
    - `0x14115c399`(5386912665) 1 → 0회
    - `0x14115c3ad`(5386912685) 1 → 0회

### game-ai\src\finish_race.rs — `0x1193cd0` → `0xfb4800`   **EDITED**

- 크기 645 → 713 B · 명령 141 → 178
- ★**사라진 소스 행**: simulation.rs:1890:7
- 상수 변화 34종:
    - `0xa8`(168) 0 → 2회
    - `0xb8`(184) 2 → 0회
    - `0xfe`(254) 0 → 1회
    - `0x140fb4870`(5385177200) 0 → 1회
    - `0x140fb4882`(5385177218) 0 → 1회
    - `0x140fb489c`(5385177244) 0 → 1회
    - `0x140fb48c4`(5385177284) 0 → 1회
    - `0x140fb48ca`(5385177290) 0 → 1회
    - `0x140fb48cc`(5385177292) 0 → 2회
    - `0x140fb495c`(5385177436) 0 → 1회
    - `0x140fb4966`(5385177446) 0 → 1회
    - `0x140fb4986`(5385177478) 0 → 3회
    - `0x140fb49a2`(5385177506) 0 → 1회
    - `0x140fb4a2f`(5385177647) 0 → 1회
    - `0x140fb4a50`(5385177680) 0 → 1회
    - `0x140fb4aa0`(5385177760) 0 → 3회
    - `0x140fb4aa2`(5385177762) 0 → 5회
    - `0x140fb4ab6`(5385177782) 0 → 1회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0xe8` 0 → 1회
    - `+0x108` 0 → 1회

### game-ai\src\finish_race.rs — `0x1109ac0` → `0xfec970`   **EDITED**

- 크기 770 → 241 B · 명령 191 → 74
- ★**사라진 소스 행**: finish_race.rs:1521:35, finish_race.rs:1521:50, finish_race.rs:1535:48, finish_race.rs:1562:33, finish_race.rs:1562:37, finish_race.rs:1562:69
- ★**생긴 소스 행**: local.rs:428:25
- 상수 변화 33종:
    - `0x20`(32) 1 → 0회
    - `0x28`(40) 0 → 3회
    - `0x3f`(63) 0 → 1회
    - `0x68`(104) 0 → 1회
    - `0xb8`(184) 2 → 0회
    - `0x140feca12`(5385406994) 0 → 1회
    - `0x140feca33`(5385407027) 0 → 7회
    - `0x140feca35`(5385407029) 0 → 2회
    - `0x140feca45`(5385407045) 0 → 1회
    - `0x140feca53`(5385407059) 0 → 1회
    - `0x141109b40`(5386574656) 4 → 0회
    - `0x141109b54`(5386574676) 1 → 0회
    - `0x141109b78`(5386574712) 1 → 0회
    - `0x141109c74`(5386574964) 1 → 0회
    - `0x141109c7b`(5386574971) 1 → 0회
    - `0x141109cf0`(5386575088) 1 → 0회
    - `0x141109cf2`(5386575090) 1 → 0회
    - `0x141109d0c`(5386575116) 1 → 0회

### game-ai\src\finish_race.rs — `0x11015d0` → `0x11975a0`   **EDITED**

- 크기 415 → 396 B · 명령 102 → 89
- ★**사라진 소스 행**: finish_race.rs:1440:47
- ★**생긴 소스 행**: finish_race.rs:887:18
- 상수 변화 23종:
    - `0x28`(40) 0 → 3회
    - `0x90`(144) 2 → 0회
    - `0x328`(808) 0 → 1회
    - `0x4b0`(1200) 0 → 5회
    - `0x2198`(8600) 0 → 5회
    - `0x141101630`(5386540592) 2 → 0회
    - `0x141101641`(5386540609) 1 → 0회
    - `0x141101662`(5386540642) 1 → 0회
    - `0x141101710`(5386540816) 1 → 0회
    - `0x141101729`(5386540841) 1 → 0회
    - `0x141101739`(5386540857) 1 → 0회
    - `0x141101745`(5386540869) 1 → 0회
    - `0x14110175e`(5386540894) 1 → 0회
    - `0x141197605`(5387154949) 0 → 1회
    - `0x141197634`(5387154996) 0 → 2회
    - `0x14119766c`(5387155052) 0 → 1회
    - `0x1411976a4`(5387155108) 0 → 1회
    - `0x1411976dc`(5387155164) 0 → 1회

### game-ai\src\finish_race.rs — `0x11aeb80` → `0x11a5fe0`   **EDITED**

- 크기 235 → 253 B · 명령 74 → 63
- ★**사라진 소스 행**: finish_race.rs:1496:85
- ★**생긴 소스 행**: finish_race.rs:871:13
- 상수 변화 16종:
    - `0x20`(32) 1 → 0회
    - `0x28`(40) 0 → 4회
    - `0x50`(80) 2 → 0회
    - `0x1411a603f`(5387214911) 0 → 3회
    - `0x1411a6044`(5387214916) 0 → 1회
    - `0x1411a604b`(5387214923) 0 → 1회
    - `0x1411a60b4`(5387215028) 0 → 1회
    - `0x1411a60c7`(5387215047) 0 → 1회
    - `0x1411aebe0`(5387250656) 2 → 0회
    - `0x1411aebf5`(5387250677) 1 → 0회
    - `0x1411aec33`(5387250739) 2 → 0회
    - `0x1411aec5c`(5387250780) 1 → 0회
    - `0x141b37fa0`(5397249952) 2 → 0회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x144628753`(5442275155) 0 → 2회
    - `0x53d1be5f81`(360001200001) 0 → 1회

### game-ai\src\finish_race.rs — `0x1110400` → `0x1094560`   **EDITED**

- 크기 320 → 367 B · 명령 88 → 96
- ★**사라진 소스 행**: finish_race.rs:1556:22, finish_race.rs:1556:27, finish_race.rs:1557:7, finish_race.rs:1557:67
- ★**생긴 소스 행**: finish_race.rs:802:65
- 상수 변화 26종:
    - `0x18`(24) 1 → 0회
    - `0x20`(32) 1 → 0회
    - `0x28`(40) 3 → 0회
    - `0x38`(56) 1 → 0회
    - `0x88`(136) 0 → 2회
    - `0xfd`(253) 0 → 1회
    - `0xf4240`(1000000) 1 → 0회
    - `0x1410945d0`(5386094032) 0 → 4회
    - `0x1410945dc`(5386094044) 0 → 1회
    - `0x1410946a4`(5386094244) 0 → 2회
    - `0x1410946be`(5386094270) 0 → 1회
    - `0x141110480`(5386601600) 1 → 0회
    - `0x141110485`(5386601605) 2 → 0회
    - `0x14111048e`(5386601614) 1 → 0회
    - `0x1411104b7`(5386601655) 1 → 0회
    - `0x1411104c7`(5386601671) 1 → 0회
    - `0x1411104dd`(5386601693) 1 → 0회
    - `0x1411104e8`(5386601704) 1 → 0회

### game-ai\src\free_dist.rs — `0x115d4d0` → `0xf3ba40`   **EDITED**

- 크기 736 → 1223 B · 명령 173 → 298
- ★**생긴 소스 행**: free_dist.rs:121:12
- 상수 변화 61종:
    - `0xfffffffffffffff0`(-16) 1 → 0회
    - `0x10`(16) 1 → 3회
    - `0x1d`(29) 5 → 2회
    - `0x1e`(30) 0 → 8회
    - `0x20`(32) 3 → 0회
    - `0x78`(120) 0 → 1회
    - `0x108`(264) 0 → 2회
    - `0x120`(288) 1 → 0회
    - `0x384`(900) 1 → 4회
    - `0x385`(901) 0 → 1회
    - `0x1900`(6400) 1 → 0회
    - `0x6978`(27000) 0 → 1회
    - `0xffff`(65535) 1 → 0회
    - `0x72656469`(1919247465) 1 → 0회
    - `0x140f3bac9`(5384682185) 0 → 1회
    - `0x140f3bada`(5384682202) 0 → 1회
    - `0x140f3bbf0`(5384682480) 0 → 2회
    - `0x140f3bc2e`(5384682542) 0 → 1회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x2b8` 1 → 0회

### game-ai\src\free_dist.rs — `0x1096190` → `0xf3cab0`   **EDITED**

- 크기 2876 → 1730 B · 명령 684 → 393
- ★**사라진 소스 행**: passive_jungle.rs:1408:21, entity.rs:1657:7, jungle.rs:593:12
- ★**생긴 소스 행**: free_dist.rs:121:12, path_finder.rs:1245:16
- 상수 변화 138종:
    - `0xfffffffffffffff0`(-16) 1 → 0회
    - `0x10`(16) 1 → 5회
    - `0x1d`(29) 14 → 4회
    - `0x1e`(30) 0 → 8회
    - `0x20`(32) 2 → 0회
    - `0x48`(72) 1 → 0회
    - `0x64`(100) 0 → 2회
    - `0x87`(135) 1 → 0회
    - `0xa8`(168) 1 → 0회
    - `0xd8`(216) 1 → 0회
    - `0x108`(264) 1 → 0회
    - `0x128`(296) 2 → 0회
    - `0x12c`(300) 2 → 0회
    - `0x138`(312) 1 → 0회
    - `0x158`(344) 0 → 2회
    - `0x168`(360) 1 → 0회
    - `0x198`(408) 1 → 0회
    - `0x210`(528) 1 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x30` 1 → 0회
    - `+0x40` 1 → 0회

### game-ai\src\geometry.rs — `0x12ce600` → `0x10d2a30`   **EDITED**

- 크기 1061 → 1061 B · 명령 243 → 243
- ★**사라진 소스 행**: geometry.rs:261:6
- ★**생긴 소스 행**: ai_utils.rs:22:3
- 상수 변화 42종:
    - `0x140fe0f50`(5385359184) 0 → 1회
    - `0x140fe7b90`(5385386896) 0 → 1회
    - `0x1410d2ba6`(5386349478) 0 → 1회
    - `0x1410d2be8`(5386349544) 0 → 1회
    - `0x1410d2bee`(5386349550) 0 → 1회
    - `0x1410d2cbc`(5386349756) 0 → 1회
    - `0x1410d2d0c`(5386349836) 0 → 2회
    - `0x1410d2d33`(5386349875) 0 → 1회
    - `0x1410d2dc9`(5386350025) 0 → 1회
    - `0x1410d2ddd`(5386350045) 0 → 2회
    - `0x1410d2dee`(5386350062) 0 → 1회
    - `0x1410d2e18`(5386350104) 0 → 1회
    - `0x1410d2e26`(5386350118) 0 → 1회
    - `0x1410d2e41`(5386350145) 0 → 1회
    - `0x1410d2e53`(5386350163) 0 → 1회
    - `0x14126f340`(5388038976) 1 → 0회
    - `0x1412761f0`(5388067312) 1 → 0회
    - `0x1412ce776`(5388429174) 1 → 0회

### game-ai\src\goal_data.rs — `0x102dbe0` → `0x1273750`   **EDITED**

- 크기 5690 → 5660 B · 명령 1246 → 1253
- ★**사라진 소스 행**: goal_data.rs:48:23
- ★**생긴 소스 행**: ai_utils.rs:22:3
- 상수 변화 261종:
    - `0x24`(36) 1 → 3회
    - `0x28`(40) 1 → 4회
    - `0xa0`(160) 0 → 1회
    - `0xa8`(168) 0 → 1회
    - `0xb0`(176) 0 → 1회
    - `0x188`(392) 2 → 0회
    - `0x198`(408) 0 → 2회
    - `0x2d8`(728) 0 → 1회
    - `0x328`(808) 0 → 1회
    - `0x140f4a840`(5384742976) 1 → 0회
    - `0x141015280`(5385572992) 2 → 0회
    - `0x141015d80`(5385575808) 1 → 0회
    - `0x1410160e0`(5385576672) 1 → 0회
    - `0x141017f80`(5385584512) 1 → 0회
    - `0x141019d10`(5385592080) 1 → 0회
    - `0x14102dca0`(5385673888) 1 → 0회
    - `0x14102dce1`(5385673953) 2 → 0회
    - `0x14102dce5`(5385673957) 1 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x220` 1 → 0회

### game-ai\src\item_purchase.rs — `0x103a610` → `0xf5e0e0`   **EDITED**

- 크기 1199 → 1012 B · 명령 308 → 266
- ★**사라진 소스 행**: local.rs:428:25, item.rs:443:19
- 상수 변화 61종:
    - `0x18`(24) 1 → 0회
    - `0xa8`(168) 2 → 0회
    - `0xc8`(200) 0 → 2회
    - `0x140a5be40`(5379571264) 1 → 0회
    - `0x140f5e150`(5384823120) 0 → 1회
    - `0x140f5e190`(5384823184) 0 → 1회
    - `0x140f5e1d0`(5384823248) 0 → 2회
    - `0x140f5e1d9`(5384823257) 0 → 1회
    - `0x140f5e209`(5384823305) 0 → 4회
    - `0x140f5e240`(5384823360) 0 → 1회
    - `0x140f5e248`(5384823368) 0 → 1회
    - `0x140f5e290`(5384823440) 0 → 1회
    - `0x140f5e293`(5384823443) 0 → 6회
    - `0x140f5e35a`(5384823642) 0 → 1회
    - `0x140f5e37b`(5384823675) 0 → 1회
    - `0x140f5e3b0`(5384823728) 0 → 1회
    - `0x140f5e3c2`(5384823746) 0 → 2회
    - `0x140f5e3ca`(5384823754) 0 → 1회

### game-ai\src\lane_economy.rs — `0x1039f30` → `0xff23c0`   **EDITED**

- 크기 1261 → 1003 B · 명령 306 → 240
- ★**사라진 소스 행**: lane_economy.rs:63:20
- ★**생긴 소스 행**: local.rs:428:25, lane_economy.rs:261:19, lane_economy.rs:273:13, lane_economy.rs:275:26, simulation.rs:2056:5
- 상수 변화 66종:
    - `0x1e`(30) 1 → 0회
    - `0x1f`(31) 1 → 0회
    - `0x20`(32) 5 → 0회
    - `0x28`(40) 0 → 1회
    - `0x2d`(45) 1 → 0회
    - `0x40`(64) 0 → 1회
    - `0x64`(100) 8 → 0회
    - `0x88`(136) 2 → 0회
    - `0x98`(152) 0 → 5회
    - `0x138`(312) 0 → 2회
    - `0x140ff244e`(5385430094) 0 → 6회
    - `0x140ff2476`(5385430134) 0 → 1회
    - `0x140ff24f0`(5385430256) 0 → 3회
    - `0x140ff2563`(5385430371) 0 → 1회
    - `0x140ff25a4`(5385430436) 0 → 1회
    - `0x140ff2641`(5385430593) 0 → 1회
    - `0x140ff264f`(5385430607) 0 → 1회
    - `0x140ff26ff`(5385430783) 0 → 2회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x80` 3 → 0회
    - `+0x208` 1 → 0회

### game-ai\src\lib.rs — `0x10bb7f0` → `0x128b410`   **EDITED**

- 크기 6577 → 5330 B · 명령 1303 → 1052
- ★**사라진 소스 행**: lib.rs:910:121, lib.rs:917:97, lib.rs:927:95
- ★**생긴 소스 행**: ai_utils.rs:22:3, lib.rs:862:69, lib.rs:869:45
- 상수 변화 237종:
    - `0xffffffffffffffe0`(-32) 1 → 0회
    - `0x10`(16) 5 → 4회
    - `0x18`(24) 6 → 5회
    - `0x20`(32) 9 → 4회
    - `0x77`(119) 1 → 0회
    - `0x78`(120) 0 → 1회
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x3d4`(980) 1 → 0회
    - `0xfffffffc`(4294967292) 1 → 0회
    - `0x140f44170`(5384716656) 0 → 1회
    - `0x140f50650`(5384767056) 0 → 1회
    - `0x140f7f610`(5384959504) 0 → 1회
    - `0x140f86090`(5384986768) 0 → 1회
    - `0x140fa5ed0`(5385117392) 1 → 0회
    - `0x140fa6430`(5385118768) 1 → 0회
    - `0x140fc2440`(5385233472) 0 → 1회
    - `0x140fe4390`(5385372560) 1 → 0회

### game-ai\src\minion_wave_risk.rs — `0x12cbed0` → `0xffab30`   **EDITED**

- 크기 634 → 674 B · 명령 142 → 172
- ★**사라진 소스 행**: minion_wave_risk.rs:243:21
- ★**생긴 소스 행**: ai_utils.rs:22:3, minion_wave_risk.rs:299:48
- 상수 변화 36종:
    - `0x48`(72) 0 → 2회
    - `0xb0`(176) 2 → 0회
    - `0x140ffabc2`(5385464770) 0 → 1회
    - `0x140ffac92`(5385464978) 0 → 8회
    - `0x140ffacd3`(5385465043) 0 → 1회
    - `0x140ffad04`(5385465092) 0 → 1회
    - `0x140ffad08`(5385465096) 0 → 1회
    - `0x140ffad45`(5385465157) 0 → 1회
    - `0x140ffad48`(5385465160) 0 → 2회
    - `0x140ffad5b`(5385465179) 0 → 1회
    - `0x140ffad79`(5385465209) 0 → 1회
    - `0x140ffad87`(5385465223) 0 → 1회
    - `0x140ffada3`(5385465251) 0 → 1회
    - `0x140ffadb1`(5385465265) 0 → 1회
    - `0x140ffadbf`(5385465279) 0 → 1회
    - `0x140ffb210`(5385466384) 0 → 1회
    - `0x141287110`(5388136720) 1 → 0회
    - `0x1412cc05a`(5388419162) 1 → 0회

### game-ai\src\minion_wave_risk.rs — `0x1287110` → `0xffb210`   **EDITED**

- 크기 212 → 1010 B · 명령 61 → 233
- ★**사라진 소스 행**: minion_wave_risk.rs:249:48
- ★**생긴 소스 행**: minion_wave_risk.rs:39:33, minion_wave_risk.rs:39:35, minion_wave_risk.rs:47:21, minion_wave_risk.rs:53:24, minion_wave_risk.rs:53:26
- 상수 변화 38종:
    - `0x28`(40) 2 → 0회
    - `0x128`(296) 0 → 2회
    - `0x140ff8840`(5385455680) 0 → 2회
    - `0x140ffa7f0`(5385463792) 0 → 2회
    - `0x140ffb24b`(5385466443) 0 → 1회
    - `0x140ffb340`(5385466688) 0 → 1회
    - `0x140ffb392`(5385466770) 0 → 2회
    - `0x140ffb395`(5385466773) 0 → 1회
    - `0x140ffb40c`(5385466892) 0 → 1회
    - `0x140ffb41a`(5385466906) 0 → 1회
    - `0x140ffb458`(5385466968) 0 → 1회
    - `0x140ffb496`(5385467030) 0 → 1회
    - `0x140ffb4e8`(5385467112) 0 → 2회
    - `0x140ffb4fe`(5385467134) 0 → 1회
    - `0x140ffb50d`(5385467149) 0 → 1회
    - `0x140ffb521`(5385467169) 0 → 1회
    - `0x140ffb542`(5385467202) 0 → 1회
    - `0x140ffb550`(5385467216) 0 → 1회

### game-ai\src\observe.rs — `0x10b6df0` → `0x1286500`   **EDITED**

- 크기 17774 → 19282 B · 명령 3580 → 3916
- ★**사라진 소스 행**: lib.rs:1145:24, lib.rs:1175:8, observe.rs:359:105, observe.rs:411:23
- ★**생긴 소스 행**: ai_utils.rs:22:3, observe.rs:387:103, observe.rs:466:20
- 상수 변화 703종:
    - `0x12`(18) 3 → 2회
    - `0x1f`(31) 1 → 0회
    - `0x20`(32) 6 → 5회
    - `0x2b`(43) 0 → 2회
    - `0x3f`(63) 3 → 0회
    - `0x78`(120) 2 → 5회
    - `0xdf`(223) 1 → 0회
    - `0xf0`(240) 2 → 3회
    - `0x210`(528) 2 → 0회
    - `0x2d8`(728) 0 → 2회
    - `0x3f8`(1016) 0 → 2회
    - `0x478`(1144) 2 → 0회
    - `0x1018`(4120) 5 → 6회
    - `0x2610`(9744) 0 → 1회
    - `0x2b00`(11008) 0 → 1회
    - `0x2b50`(11088) 1 → 0회
    - `0x2b88`(11144) 0 → 2회
    - `0x2b98`(11160) 0 → 2회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x28` 1 → 5회
    - `+0x40` 3 → 4회
    - `+0xf8` 1 → 5회
    - `+0x148` 0 → 1회
    - `+0x168` 1 → 5회

### game-ai\src\path_field.rs — `0x127ef80` → `0xfe8180`   **EDITED**

- 크기 3509 → 1215 B · 명령 755 → 277
- ★**사라진 소스 행**: path_field.rs:149:29, path_field.rs:149:52, path_field.rs:428:31, path_field.rs:467:11, path_field.rs:472:38, path_field.rs:475:14
- ★**생긴 소스 행**: path_field.rs:545:31
- 상수 변화 110종:
    - `0xffffffffffffffe0`(-32) 1 → 0회
    - `0x10`(16) 2 → 0회
    - `0x1d`(29) 16 → 4회
    - `0x1e`(30) 4 → 0회
    - `0x40`(64) 1 → 0회
    - `0x48`(72) 3 → 0회
    - `0x64`(100) 2 → 0회
    - `0xf0`(240) 4 → 0회
    - `0x138`(312) 0 → 2회
    - `0x268`(616) 2 → 0회
    - `0x280`(640) 3 → 0회
    - `0x380`(896) 1 → 0회
    - `0x383`(899) 2 → 1회
    - `0x384`(900) 9 → 5회
    - `0x501`(1281) 1 → 0회
    - `0x6978`(27000) 1 → 0회
    - `0xffff`(65535) 2 → 1회
    - `0xffffffff`(4294967295) 3 → 0회

### game-ai\src\path_field.rs — `0x127fde0` → `0xfe8680`   **EDITED**

- 크기 3509 → 1215 B · 명령 755 → 277
- ★**사라진 소스 행**: path_field.rs:149:29, path_field.rs:149:52, path_field.rs:428:31, path_field.rs:467:11, path_field.rs:472:38, path_field.rs:475:14
- ★**생긴 소스 행**: path_field.rs:545:31
- 상수 변화 110종:
    - `0xffffffffffffffe0`(-32) 1 → 0회
    - `0x10`(16) 2 → 0회
    - `0x1d`(29) 16 → 4회
    - `0x1e`(30) 4 → 0회
    - `0x40`(64) 1 → 0회
    - `0x48`(72) 3 → 0회
    - `0x64`(100) 2 → 0회
    - `0xf0`(240) 4 → 0회
    - `0x138`(312) 0 → 2회
    - `0x268`(616) 2 → 0회
    - `0x280`(640) 3 → 0회
    - `0x380`(896) 1 → 0회
    - `0x383`(899) 2 → 1회
    - `0x384`(900) 9 → 5회
    - `0x501`(1281) 1 → 0회
    - `0x6978`(27000) 1 → 0회
    - `0xffff`(65535) 2 → 1회
    - `0xffffffff`(4294967295) 3 → 0회

### game-ai\src\path_field.rs — `0x1280c40` → `0xfe8b80`   **EDITED**

- 크기 3509 → 1215 B · 명령 755 → 277
- ★**사라진 소스 행**: path_field.rs:149:29, path_field.rs:149:52, path_field.rs:428:31, path_field.rs:467:11, path_field.rs:472:38, path_field.rs:475:14
- ★**생긴 소스 행**: path_field.rs:545:31
- 상수 변화 110종:
    - `0xffffffffffffffe0`(-32) 1 → 0회
    - `0x10`(16) 2 → 0회
    - `0x1d`(29) 16 → 4회
    - `0x1e`(30) 4 → 0회
    - `0x40`(64) 1 → 0회
    - `0x48`(72) 3 → 0회
    - `0x64`(100) 2 → 0회
    - `0xf0`(240) 4 → 0회
    - `0x138`(312) 0 → 2회
    - `0x268`(616) 2 → 0회
    - `0x280`(640) 3 → 0회
    - `0x380`(896) 1 → 0회
    - `0x383`(899) 2 → 1회
    - `0x384`(900) 9 → 5회
    - `0x501`(1281) 1 → 0회
    - `0x6978`(27000) 1 → 0회
    - `0xffff`(65535) 2 → 1회
    - `0xffffffff`(4294967295) 3 → 0회

### game-ai\src\path_field.rs — `0x1281aa0` → `0xfe9080`   **EDITED**

- 크기 3509 → 1215 B · 명령 755 → 277
- ★**사라진 소스 행**: path_field.rs:149:29, path_field.rs:149:52, path_field.rs:428:31, path_field.rs:467:11, path_field.rs:472:38, path_field.rs:475:14
- ★**생긴 소스 행**: path_field.rs:545:31
- 상수 변화 110종:
    - `0xffffffffffffffe0`(-32) 1 → 0회
    - `0x10`(16) 2 → 0회
    - `0x1d`(29) 16 → 4회
    - `0x1e`(30) 4 → 0회
    - `0x40`(64) 1 → 0회
    - `0x48`(72) 3 → 0회
    - `0x64`(100) 2 → 0회
    - `0xf0`(240) 4 → 0회
    - `0x138`(312) 0 → 2회
    - `0x268`(616) 2 → 0회
    - `0x280`(640) 3 → 0회
    - `0x380`(896) 1 → 0회
    - `0x383`(899) 2 → 1회
    - `0x384`(900) 9 → 5회
    - `0x501`(1281) 1 → 0회
    - `0x6978`(27000) 1 → 0회
    - `0xffff`(65535) 2 → 1회
    - `0xffffffff`(4294967295) 3 → 0회

### game-ai\src\path_field.rs — `0x1282900` → `0xfe9580`   **EDITED**

- 크기 3509 → 1215 B · 명령 755 → 277
- ★**사라진 소스 행**: path_field.rs:149:29, path_field.rs:149:52, path_field.rs:428:31, path_field.rs:467:11, path_field.rs:472:38, path_field.rs:475:14
- ★**생긴 소스 행**: path_field.rs:545:31
- 상수 변화 110종:
    - `0xffffffffffffffe0`(-32) 1 → 0회
    - `0x10`(16) 2 → 0회
    - `0x1d`(29) 16 → 4회
    - `0x1e`(30) 4 → 0회
    - `0x40`(64) 1 → 0회
    - `0x48`(72) 3 → 0회
    - `0x64`(100) 2 → 0회
    - `0xf0`(240) 4 → 0회
    - `0x138`(312) 0 → 2회
    - `0x268`(616) 2 → 0회
    - `0x280`(640) 3 → 0회
    - `0x380`(896) 1 → 0회
    - `0x383`(899) 2 → 1회
    - `0x384`(900) 9 → 5회
    - `0x501`(1281) 1 → 0회
    - `0x6978`(27000) 1 → 0회
    - `0xffff`(65535) 2 → 1회
    - `0xffffffff`(4294967295) 3 → 0회

### game-ai\src\path_field.rs — `0x1285700` → `0xfe9a80`   **EDITED**

- 크기 3509 → 1215 B · 명령 755 → 277
- ★**사라진 소스 행**: path_field.rs:149:29, path_field.rs:149:52, path_field.rs:428:31, path_field.rs:467:11, path_field.rs:472:38, path_field.rs:475:14
- ★**생긴 소스 행**: path_field.rs:545:31
- 상수 변화 110종:
    - `0xffffffffffffffe0`(-32) 1 → 0회
    - `0x10`(16) 2 → 0회
    - `0x1d`(29) 16 → 4회
    - `0x1e`(30) 4 → 0회
    - `0x40`(64) 1 → 0회
    - `0x48`(72) 3 → 0회
    - `0x64`(100) 2 → 0회
    - `0xf0`(240) 4 → 0회
    - `0x138`(312) 0 → 2회
    - `0x268`(616) 2 → 0회
    - `0x280`(640) 3 → 0회
    - `0x380`(896) 1 → 0회
    - `0x383`(899) 2 → 1회
    - `0x384`(900) 9 → 5회
    - `0x501`(1281) 1 → 0회
    - `0x6978`(27000) 1 → 0회
    - `0xffff`(65535) 2 → 1회
    - `0xffffffff`(4294967295) 3 → 0회

### game-ai\src\path_field.rs — `0x127e000` → `0xfe9f80`   **EDITED**

- 크기 3797 → 1215 B · 명령 804 → 277
- ★**사라진 소스 행**: path_field.rs:149:29, path_field.rs:149:52, path_field.rs:428:31, path_field.rs:467:11, path_field.rs:472:38, path_field.rs:475:14
- ★**생긴 소스 행**: path_field.rs:545:31
- 상수 변화 114종:
    - `0xffffffffffffffe0`(-32) 1 → 0회
    - `0x10`(16) 2 → 0회
    - `0x1d`(29) 16 → 4회
    - `0x1e`(30) 4 → 0회
    - `0x40`(64) 1 → 0회
    - `0x48`(72) 3 → 0회
    - `0xf0`(240) 4 → 0회
    - `0x138`(312) 0 → 2회
    - `0x280`(640) 3 → 0회
    - `0x288`(648) 2 → 0회
    - `0x380`(896) 1 → 0회
    - `0x383`(899) 2 → 1회
    - `0x384`(900) 9 → 5회
    - `0x501`(1281) 1 → 0회
    - `0x3e80`(16000) 4 → 0회
    - `0x6978`(27000) 1 → 0회
    - `0x7d00`(32000) 4 → 0회
    - `0xffff`(65535) 2 → 1회

### game-ai\src\path_field.rs — `0x1284740` → `0xfea480`   **EDITED**

- 크기 3869 → 1215 B · 명령 821 → 277
- ★**사라진 소스 행**: path_field.rs:149:29, path_field.rs:149:52, path_field.rs:428:31, path_field.rs:467:11, path_field.rs:472:38, path_field.rs:475:14
- ★**생긴 소스 행**: path_field.rs:545:31
- 상수 변화 112종:
    - `0xffffffffffffffe0`(-32) 1 → 0회
    - `0x10`(16) 2 → 0회
    - `0x1d`(29) 16 → 4회
    - `0x1e`(30) 4 → 0회
    - `0x40`(64) 1 → 0회
    - `0x48`(72) 3 → 0회
    - `0x64`(100) 2 → 0회
    - `0xf0`(240) 4 → 0회
    - `0x138`(312) 0 → 2회
    - `0x278`(632) 2 → 0회
    - `0x280`(640) 3 → 0회
    - `0x380`(896) 1 → 0회
    - `0x383`(899) 2 → 1회
    - `0x384`(900) 9 → 5회
    - `0x501`(1281) 1 → 0회
    - `0x6978`(27000) 1 → 0회
    - `0xffff`(65535) 2 → 1회
    - `0xffffffff`(4294967295) 3 → 0회

### game-ai\src\path_field.rs — `0x1278e80` → `0xfea980`   **EDITED**

- 크기 3914 → 1215 B · 명령 824 → 277
- ★**사라진 소스 행**: path_field.rs:149:29, path_field.rs:149:52, path_field.rs:428:31, path_field.rs:467:11, path_field.rs:472:38, path_field.rs:475:14
- ★**생긴 소스 행**: path_field.rs:545:31
- 상수 변화 113종:
    - `0xffffffffffffffe0`(-32) 1 → 0회
    - `0x10`(16) 2 → 0회
    - `0x1d`(29) 16 → 4회
    - `0x1e`(30) 4 → 0회
    - `0x40`(64) 1 → 0회
    - `0x48`(72) 3 → 0회
    - `0x64`(100) 2 → 0회
    - `0xf0`(240) 4 → 0회
    - `0x138`(312) 0 → 2회
    - `0x280`(640) 3 → 0회
    - `0x2c8`(712) 2 → 0회
    - `0x380`(896) 1 → 0회
    - `0x383`(899) 2 → 1회
    - `0x384`(900) 9 → 5회
    - `0x501`(1281) 1 → 0회
    - `0x808`(2056) 2 → 0회
    - `0x6978`(27000) 1 → 0회
    - `0xffff`(65535) 2 → 1회

### game-ai\src\path_field.rs — `0x1279e70` → `0xfeae80`   **EDITED**

- 크기 3914 → 1215 B · 명령 824 → 277
- ★**사라진 소스 행**: path_field.rs:149:29, path_field.rs:149:52, path_field.rs:428:31, path_field.rs:467:11, path_field.rs:472:38, path_field.rs:475:14
- ★**생긴 소스 행**: path_field.rs:545:31
- 상수 변화 113종:
    - `0xffffffffffffffe0`(-32) 1 → 0회
    - `0x10`(16) 2 → 0회
    - `0x1d`(29) 16 → 4회
    - `0x1e`(30) 4 → 0회
    - `0x40`(64) 1 → 0회
    - `0x48`(72) 3 → 0회
    - `0x64`(100) 2 → 0회
    - `0xf0`(240) 4 → 0회
    - `0x138`(312) 0 → 2회
    - `0x280`(640) 3 → 0회
    - `0x2c8`(712) 2 → 0회
    - `0x380`(896) 1 → 0회
    - `0x383`(899) 2 → 1회
    - `0x384`(900) 9 → 5회
    - `0x501`(1281) 1 → 0회
    - `0x808`(2056) 2 → 0회
    - `0x6978`(27000) 1 → 0회
    - `0xffff`(65535) 2 → 1회

### game-ai\src\path_field.rs — `0x127ae60` → `0xfeb380`   **EDITED**

- 크기 3914 → 1215 B · 명령 824 → 277
- ★**사라진 소스 행**: path_field.rs:149:29, path_field.rs:149:52, path_field.rs:428:31, path_field.rs:467:11, path_field.rs:472:38, path_field.rs:475:14
- ★**생긴 소스 행**: path_field.rs:545:31
- 상수 변화 113종:
    - `0xffffffffffffffe0`(-32) 1 → 0회
    - `0x10`(16) 2 → 0회
    - `0x1d`(29) 16 → 4회
    - `0x1e`(30) 4 → 0회
    - `0x40`(64) 1 → 0회
    - `0x48`(72) 3 → 0회
    - `0x64`(100) 2 → 0회
    - `0xf0`(240) 4 → 0회
    - `0x138`(312) 0 → 2회
    - `0x280`(640) 3 → 0회
    - `0x2c8`(712) 2 → 0회
    - `0x380`(896) 1 → 0회
    - `0x383`(899) 2 → 1회
    - `0x384`(900) 9 → 5회
    - `0x501`(1281) 1 → 0회
    - `0x808`(2056) 2 → 0회
    - `0x6978`(27000) 1 → 0회
    - `0xffff`(65535) 2 → 1회

### game-ai\src\path_field.rs — `0x1283760` → `0xfeb880`   **EDITED**

- 크기 3904 → 1215 B · 명령 832 → 277
- ★**사라진 소스 행**: path_field.rs:149:29, path_field.rs:149:52, path_field.rs:428:31, path_field.rs:467:11, path_field.rs:472:38, path_field.rs:475:14
- ★**생긴 소스 행**: path_field.rs:545:31
- 상수 변화 112종:
    - `0x10`(16) 2 → 0회
    - `0x1d`(29) 16 → 4회
    - `0x1e`(30) 4 → 0회
    - `0x1f`(31) 4 → 0회
    - `0x40`(64) 1 → 0회
    - `0x48`(72) 3 → 0회
    - `0x64`(100) 2 → 0회
    - `0xf0`(240) 4 → 0회
    - `0x138`(312) 0 → 2회
    - `0x280`(640) 3 → 0회
    - `0x2b8`(696) 2 → 0회
    - `0x380`(896) 1 → 0회
    - `0x383`(899) 2 → 1회
    - `0x384`(900) 9 → 5회
    - `0x501`(1281) 1 → 0회
    - `0x6978`(27000) 1 → 0회
    - `0xffff`(65535) 2 → 1회
    - `0xffffffff`(4294967295) 3 → 0회

### game-ai\src\path_field.rs — `0x127cf30` → `0xfebd80`   **EDITED**

- 크기 4134 → 1215 B · 명령 877 → 277
- ★**사라진 소스 행**: path_field.rs:149:29, path_field.rs:149:52, path_field.rs:428:31, path_field.rs:467:11, path_field.rs:472:38, path_field.rs:475:14
- ★**생긴 소스 행**: path_field.rs:545:31
- 상수 변화 129종:
    - `0xffffffffffffffe0`(-32) 1 → 0회
    - `0x10`(16) 2 → 0회
    - `0x11`(17) 1 → 0회
    - `0x18`(24) 2 → 0회
    - `0x1a`(26) 1 → 0회
    - `0x1d`(29) 20 → 4회
    - `0x1e`(30) 4 → 0회
    - `0x40`(64) 1 → 0회
    - `0x48`(72) 3 → 0회
    - `0xc4`(196) 2 → 0회
    - `0xf0`(240) 6 → 0회
    - `0x138`(312) 0 → 2회
    - `0x268`(616) 2 → 0회
    - `0x280`(640) 3 → 0회
    - `0x380`(896) 1 → 0회
    - `0x383`(899) 2 → 1회
    - `0x384`(900) 9 → 5회
    - `0x501`(1281) 2 → 0회

### game-ai\src\path_field.rs — `0x127be50` → `0xfec280`   **EDITED**

- 크기 4152 → 1215 B · 명령 888 → 277
- ★**사라진 소스 행**: path_field.rs:149:29, path_field.rs:149:52, path_field.rs:428:31, path_field.rs:467:11, path_field.rs:472:38, path_field.rs:475:14, path_finder.rs:1176:16
- ★**생긴 소스 행**: path_field.rs:545:31
- 상수 변화 125종:
    - `0xffffffffffffffe0`(-32) 1 → 0회
    - `0x10`(16) 6 → 0회
    - `0x18`(24) 2 → 0회
    - `0x1d`(29) 18 → 4회
    - `0x1e`(30) 4 → 0회
    - `0x40`(64) 1 → 0회
    - `0x48`(72) 3 → 0회
    - `0xf0`(240) 4 → 0회
    - `0x138`(312) 0 → 2회
    - `0x280`(640) 3 → 0회
    - `0x298`(664) 2 → 0회
    - `0x380`(896) 1 → 0회
    - `0x383`(899) 2 → 1회
    - `0x384`(900) 9 → 5회
    - `0x501`(1281) 1 → 0회
    - `0x3e80`(16000) 4 → 0회
    - `0x6978`(27000) 1 → 0회
    - `0x7d00`(32000) 4 → 0회

### game-ai\src\path_field.rs — `0x12767e0` → `0xf30b30`   **EDITED**

- 크기 4775 → 3499 B · 명령 1027 → 750
- ★**사라진 소스 행**: local.rs:428:25, free_dist.rs:121:12, path_field.rs:386:28, path_field.rs:403:5, path_field.rs:428:31, path_field.rs:467:11, path_field.rs:472:38, path_field.rs:475:14
- ★**생긴 소스 행**: path_field.rs:201:12, path_field.rs:321:5, path_field.rs:415:9, path_field.rs:420:38
- 상수 변화 185종:
    - `0xffffffffffffffd0`(-48) 0 → 1회
    - `0xffffffffffffffe0`(-32) 1 → 0회
    - `0x11`(17) 1 → 0회
    - `0x18`(24) 4 → 2회
    - `0x1a`(26) 1 → 0회
    - `0x1d`(29) 27 → 10회
    - `0x1e`(30) 4 → 8회
    - `0x20`(32) 0 → 1회
    - `0x7f`(127) 1 → 0회
    - `0xc4`(196) 2 → 0회
    - `0xf0`(240) 6 → 4회
    - `0x268`(616) 0 → 2회
    - `0x298`(664) 2 → 0회
    - `0x383`(899) 2 → 1회
    - `0x384`(900) 9 → 3회
    - `0x501`(1281) 2 → 1회
    - `0x1c20`(7200) 1 → 0회
    - `0x1486300`(21521152) 1 → 0회

### game-ai\src\path_field.rs — `0x1069b10` → `0xf5d780`   **EDITED**

- 크기 1547 → 1400 B · 명령 402 → 359
- ★**사라진 소스 행**: free_dist.rs:121:12
- ★**생긴 소스 행**: path_field.rs:234:13
- 상수 변화 105종:
    - `0x10`(16) 2 → 0회
    - `0x1d`(29) 12 → 1회
    - `0x1e`(30) 8 → 11회
    - `0x3c`(60) 3 → 0회
    - `0x40`(64) 3 → 4회
    - `0x48`(72) 3 → 4회
    - `0x78`(120) 0 → 2회
    - `0xb8`(184) 2 → 0회
    - `0x384`(900) 2 → 0회
    - `0x385`(901) 1 → 0회
    - `0x6978`(27000) 1 → 0회
    - `0xffff`(65535) 3 → 4회
    - `0x140f5d7f2`(5384820722) 0 → 1회
    - `0x140f5d800`(5384820736) 0 → 1회
    - `0x140f5d810`(5384820752) 0 → 4회
    - `0x140f5d821`(5384820769) 0 → 1회
    - `0x140f5d871`(5384820849) 0 → 1회
    - `0x140f5d89e`(5384820894) 0 → 1회

### game-ai\src\path_field.rs — `0x106a7b0` → `0xf2e740`   **EDITED**

- 크기 1932 → 2796 B · 명령 447 → 616
- ★**사라진 소스 행**: free_dist.rs:121:12
- ★**생긴 소스 행**: path_field.rs:201:12, path_field.rs:321:5, path_field.rs:415:9, path_field.rs:420:38
- 상수 변화 126종:
    - `0xffffffffffffffb0`(-80) 0 → 1회
    - `0x1d`(29) 12 → 8회
    - `0x20`(32) 0 → 1회
    - `0x3c`(60) 3 → 0회
    - `0x40`(64) 3 → 1회
    - `0xf0`(240) 5 → 4회
    - `0x168`(360) 2 → 0회
    - `0x238`(568) 0 → 2회
    - `0x280`(640) 0 → 3회
    - `0x380`(896) 0 → 1회
    - `0x383`(899) 0 → 1회
    - `0x384`(900) 2 → 3회
    - `0x385`(901) 1 → 0회
    - `0x501`(1281) 0 → 1회
    - `0xffff`(65535) 3 → 2회
    - `0xffffffff`(4294967295) 0 → 4회
    - `0x140f2e800`(5384628224) 0 → 2회
    - `0x140f2e828`(5384628264) 0 → 1회

### game-ai\src\path_field.rs — `0x106af80` → `0xf2f290`   **EDITED**

- 크기 1811 → 2796 B · 명령 458 → 616
- ★**사라진 소스 행**: free_dist.rs:121:12, path_finder.rs:1176:16
- ★**생긴 소스 행**: path_field.rs:201:12, path_field.rs:321:5, path_field.rs:415:9, path_field.rs:420:38
- 상수 변화 133종:
    - `0xffffffffffffffb0`(-80) 0 → 1회
    - `0x10`(16) 4 → 2회
    - `0x18`(24) 1 → 0회
    - `0x1d`(29) 12 → 8회
    - `0x20`(32) 0 → 1회
    - `0x3c`(60) 3 → 0회
    - `0x40`(64) 3 → 1회
    - `0xe8`(232) 2 → 0회
    - `0xf0`(240) 5 → 4회
    - `0x238`(568) 0 → 2회
    - `0x280`(640) 0 → 3회
    - `0x380`(896) 0 → 1회
    - `0x383`(899) 0 → 1회
    - `0x384`(900) 2 → 3회
    - `0x385`(901) 1 → 0회
    - `0x501`(1281) 0 → 1회
    - `0x3e80`(16000) 2 → 0회
    - `0x7d00`(32000) 2 → 0회

### game-ai\src\path_field.rs — `0x106b6e0` → `0xf33360`   **EDITED**

- 크기 1817 → 2915 B · 명령 454 → 633
- ★**사라진 소스 행**: free_dist.rs:121:12
- ★**생긴 소스 행**: path_field.rs:201:12, path_field.rs:321:5, path_field.rs:415:9, path_field.rs:420:38
- 상수 변화 134종:
    - `0xffffffffffffffb0`(-80) 0 → 1회
    - `0x18`(24) 1 → 0회
    - `0x1a`(26) 1 → 0회
    - `0x1d`(29) 16 → 8회
    - `0x20`(32) 0 → 1회
    - `0x3c`(60) 3 → 0회
    - `0x40`(64) 3 → 1회
    - `0x64`(100) 0 → 2회
    - `0xc4`(196) 1 → 0회
    - `0xf0`(240) 6 → 4회
    - `0x108`(264) 2 → 0회
    - `0x228`(552) 0 → 2회
    - `0x280`(640) 0 → 3회
    - `0x380`(896) 0 → 1회
    - `0x383`(899) 0 → 1회
    - `0x384`(900) 2 → 3회
    - `0x385`(901) 1 → 0회
    - `0x501`(1281) 0 → 1회

### game-ai\src\path_field.rs — `0x106e500` → `0xf33f30`   **EDITED**

- 크기 1802 → 2915 B · 명령 445 → 633
- ★**사라진 소스 행**: free_dist.rs:121:12
- ★**생긴 소스 행**: path_field.rs:201:12, path_field.rs:321:5, path_field.rs:415:9, path_field.rs:420:38
- 상수 변화 128종:
    - `0xffffffffffffffb0`(-80) 0 → 1회
    - `0x1d`(29) 12 → 8회
    - `0x1f`(31) 2 → 0회
    - `0x20`(32) 0 → 1회
    - `0x3c`(60) 3 → 0회
    - `0x40`(64) 3 → 1회
    - `0x64`(100) 0 → 2회
    - `0xf0`(240) 5 → 4회
    - `0x128`(296) 2 → 0회
    - `0x228`(552) 0 → 2회
    - `0x280`(640) 0 → 3회
    - `0x380`(896) 0 → 1회
    - `0x383`(899) 0 → 1회
    - `0x384`(900) 2 → 3회
    - `0x385`(901) 1 → 0회
    - `0x501`(1281) 0 → 1회
    - `0xffff`(65535) 3 → 2회
    - `0xffffffff`(4294967295) 0 → 4회

### game-ai\src\path_field.rs — `0x106be40` → `0xf34b00`   **EDITED**

- 크기 1681 → 2915 B · 명령 425 → 633
- ★**사라진 소스 행**: free_dist.rs:121:12
- ★**생긴 소스 행**: path_field.rs:201:12, path_field.rs:321:5, path_field.rs:415:9, path_field.rs:420:38
- 상수 변화 126종:
    - `0xffffffffffffffb0`(-80) 0 → 1회
    - `0x1d`(29) 12 → 8회
    - `0x20`(32) 0 → 1회
    - `0x3c`(60) 3 → 0회
    - `0x40`(64) 3 → 1회
    - `0x64`(100) 0 → 2회
    - `0xe8`(232) 2 → 0회
    - `0xf0`(240) 5 → 4회
    - `0x228`(552) 0 → 2회
    - `0x280`(640) 0 → 3회
    - `0x380`(896) 0 → 1회
    - `0x383`(899) 0 → 1회
    - `0x384`(900) 2 → 3회
    - `0x385`(901) 1 → 0회
    - `0x501`(1281) 0 → 1회
    - `0x3e80`(16000) 2 → 0회
    - `0x7d00`(32000) 2 → 0회
    - `0xffff`(65535) 3 → 2회

### game-ai\src\path_field.rs — `0x106ec50` → `0xf356d0`   **EDITED**

- 크기 1626 → 2915 B · 명령 422 → 633
- ★**사라진 소스 행**: free_dist.rs:121:12
- ★**생긴 소스 행**: path_field.rs:201:12, path_field.rs:321:5, path_field.rs:415:9, path_field.rs:420:38
- 상수 변화 127종:
    - `0xffffffffffffffb0`(-80) 0 → 1회
    - `0x1d`(29) 12 → 8회
    - `0x20`(32) 0 → 1회
    - `0x3c`(60) 3 → 0회
    - `0x40`(64) 3 → 1회
    - `0x64`(100) 0 → 2회
    - `0xf0`(240) 5 → 4회
    - `0xf8`(248) 2 → 0회
    - `0x228`(552) 0 → 2회
    - `0x280`(640) 0 → 3회
    - `0x380`(896) 0 → 1회
    - `0x383`(899) 0 → 1회
    - `0x384`(900) 2 → 3회
    - `0x385`(901) 1 → 0회
    - `0x501`(1281) 0 → 1회
    - `0xffff`(65535) 3 → 2회
    - `0xffffffff`(4294967295) 0 → 4회
    - `0x140f35790`(5384656784) 0 → 2회

### game-ai\src\path_field.rs — `0x106c520` → `0xf362a0`   **EDITED**

- 크기 1568 → 2915 B · 명령 407 → 633
- ★**사라진 소스 행**: free_dist.rs:121:12
- ★**생긴 소스 행**: path_field.rs:201:12, path_field.rs:321:5, path_field.rs:415:9, path_field.rs:420:38
- 상수 변화 125종:
    - `0xffffffffffffffb0`(-80) 0 → 1회
    - `0x1d`(29) 12 → 8회
    - `0x20`(32) 0 → 1회
    - `0x3c`(60) 3 → 0회
    - `0x40`(64) 3 → 1회
    - `0x64`(100) 0 → 2회
    - `0xb8`(184) 2 → 0회
    - `0xf0`(240) 5 → 4회
    - `0x228`(552) 0 → 2회
    - `0x280`(640) 0 → 3회
    - `0x380`(896) 0 → 1회
    - `0x383`(899) 0 → 1회
    - `0x384`(900) 2 → 3회
    - `0x385`(901) 1 → 0회
    - `0x501`(1281) 0 → 1회
    - `0xffff`(65535) 3 → 2회
    - `0xffffffff`(4294967295) 0 → 4회
    - `0x140f36360`(5384659808) 0 → 2회

### game-ai\src\path_field.rs — `0x106cb80` → `0xf387d0`   **EDITED**

- 크기 1568 → 2915 B · 명령 407 → 633
- ★**사라진 소스 행**: free_dist.rs:121:12
- ★**생긴 소스 행**: path_field.rs:201:12, path_field.rs:321:5, path_field.rs:415:9, path_field.rs:420:38
- 상수 변화 125종:
    - `0xffffffffffffffb0`(-80) 0 → 1회
    - `0x1d`(29) 12 → 8회
    - `0x20`(32) 0 → 1회
    - `0x3c`(60) 3 → 0회
    - `0x40`(64) 3 → 1회
    - `0x64`(100) 0 → 2회
    - `0xb8`(184) 2 → 0회
    - `0xf0`(240) 5 → 4회
    - `0x228`(552) 0 → 2회
    - `0x280`(640) 0 → 3회
    - `0x380`(896) 0 → 1회
    - `0x383`(899) 0 → 1회
    - `0x384`(900) 2 → 3회
    - `0x385`(901) 1 → 0회
    - `0x501`(1281) 0 → 1회
    - `0xffff`(65535) 3 → 2회
    - `0xffffffff`(4294967295) 0 → 4회
    - `0x140f38890`(5384669328) 0 → 2회

### game-ai\src\path_field.rs — `0x1277b30` → `0xf31940`   **EDITED**

- 크기 4775 → 3397 B · 명령 1027 → 720
- ★**사라진 소스 행**: local.rs:428:25, free_dist.rs:121:12, path_field.rs:386:28, path_field.rs:403:5, path_field.rs:428:31, path_field.rs:467:11, path_field.rs:472:38, path_field.rs:475:14, path_finder.rs:1176:16
- ★**생긴 소스 행**: path_field.rs:201:12, path_field.rs:321:5, path_field.rs:415:9, path_field.rs:420:38
- 상수 변화 183종:
    - `0xffffffffffffffd0`(-48) 0 → 1회
    - `0xffffffffffffffe0`(-32) 1 → 0회
    - `0x10`(16) 6 → 2회
    - `0x11`(17) 1 → 2회
    - `0x18`(24) 4 → 2회
    - `0x1a`(26) 1 → 0회
    - `0x1d`(29) 27 → 12회
    - `0x1e`(30) 4 → 8회
    - `0x20`(32) 0 → 1회
    - `0x7f`(127) 1 → 0회
    - `0x248`(584) 0 → 2회
    - `0x298`(664) 2 → 0회
    - `0x383`(899) 2 → 1회
    - `0x384`(900) 9 → 3회
    - `0x1c20`(7200) 1 → 0회
    - `0x3e80`(16000) 4 → 0회
    - `0x7d00`(32000) 4 → 0회
    - `0x1486300`(21521152) 1 → 0회

### game-ai\src\path_field.rs — `0x106d1e0` → `0xf37b90`   **EDITED**

- 크기 1568 → 3032 B · 명령 407 → 651
- ★**사라진 소스 행**: free_dist.rs:121:12
- ★**생긴 소스 행**: path_field.rs:201:12, path_field.rs:321:5, path_field.rs:415:9, path_field.rs:420:38
- 상수 변화 124종:
    - `0xffffffffffffffe0`(-32) 0 → 1회
    - `0x1d`(29) 12 → 8회
    - `0x20`(32) 0 → 1회
    - `0x3c`(60) 3 → 0회
    - `0x40`(64) 3 → 1회
    - `0x64`(100) 0 → 2회
    - `0xb8`(184) 2 → 0회
    - `0xf0`(240) 5 → 4회
    - `0x258`(600) 0 → 2회
    - `0x280`(640) 0 → 3회
    - `0x380`(896) 0 → 1회
    - `0x383`(899) 0 → 1회
    - `0x384`(900) 2 → 3회
    - `0x385`(901) 1 → 0회
    - `0x501`(1281) 0 → 1회
    - `0xffff`(65535) 3 → 2회
    - `0xffffffff`(4294967295) 0 → 4회
    - `0x140f37c50`(5384666192) 0 → 2회

### game-ai\src\path_field.rs — `0x106d840` → `0xf326f0`   **EDITED**

- 크기 1568 → 3073 B · 명령 407 → 653
- ★**사라진 소스 행**: free_dist.rs:121:12
- ★**생긴 소스 행**: path_field.rs:201:12, path_field.rs:321:5, path_field.rs:415:9, path_field.rs:420:38
- 상수 변화 126종:
    - `0xffffffffffffffd0`(-48) 0 → 1회
    - `0x1d`(29) 12 → 8회
    - `0x20`(32) 0 → 1회
    - `0x3c`(60) 3 → 0회
    - `0x40`(64) 3 → 1회
    - `0xb8`(184) 2 → 0회
    - `0xf0`(240) 5 → 4회
    - `0x268`(616) 0 → 2회
    - `0x280`(640) 0 → 3회
    - `0x380`(896) 0 → 1회
    - `0x383`(899) 0 → 1회
    - `0x384`(900) 2 → 3회
    - `0x385`(901) 1 → 0회
    - `0x501`(1281) 0 → 2회
    - `0x3e80`(16000) 0 → 4회
    - `0x7d00`(32000) 0 → 4회
    - `0xffff`(65535) 3 → 2회
    - `0xffffffff`(4294967295) 0 → 4회

### game-ai\src\path_field.rs — `0x106dea0` → `0xf36e70`   **EDITED**

- 크기 1568 → 3255 B · 명령 407 → 708
- ★**사라진 소스 행**: free_dist.rs:121:12
- ★**생긴 소스 행**: path_field.rs:201:12, path_field.rs:321:5, path_field.rs:415:9, path_field.rs:420:38
- 상수 변화 128종:
    - `0xffffffffffffffd0`(-48) 0 → 1회
    - `0x1d`(29) 12 → 8회
    - `0x1f`(31) 0 → 4회
    - `0x20`(32) 0 → 1회
    - `0x3c`(60) 3 → 0회
    - `0x40`(64) 3 → 1회
    - `0x64`(100) 0 → 2회
    - `0xb8`(184) 2 → 0회
    - `0xf0`(240) 5 → 4회
    - `0x280`(640) 0 → 3회
    - `0x298`(664) 0 → 2회
    - `0x380`(896) 0 → 1회
    - `0x383`(899) 0 → 1회
    - `0x384`(900) 2 → 3회
    - `0x385`(901) 1 → 0회
    - `0x501`(1281) 0 → 1회
    - `0xffff`(65535) 3 → 2회
    - `0xffffffff`(4294967295) 0 → 4회

### game-ai\src\path_field.rs — `0x106f2f0` → `0xf2fde0`   **EDITED**

- 크기 1568 → 3298 B · 명령 407 → 696
- ★**사라진 소스 행**: free_dist.rs:121:12
- ★**생긴 소스 행**: path_field.rs:201:12, path_field.rs:321:5, path_field.rs:415:9, path_field.rs:420:38
- 상수 변화 124종:
    - `0xffffffffffffffd0`(-48) 0 → 1회
    - `0x1d`(29) 12 → 8회
    - `0x20`(32) 0 → 1회
    - `0x3c`(60) 3 → 0회
    - `0x40`(64) 3 → 1회
    - `0x64`(100) 0 → 2회
    - `0xb8`(184) 2 → 0회
    - `0xf0`(240) 5 → 4회
    - `0x280`(640) 0 → 3회
    - `0x2a8`(680) 0 → 2회
    - `0x380`(896) 0 → 1회
    - `0x383`(899) 0 → 1회
    - `0x384`(900) 2 → 3회
    - `0x385`(901) 1 → 0회
    - `0x501`(1281) 0 → 1회
    - `0x808`(2056) 0 → 2회
    - `0xffff`(65535) 3 → 2회
    - `0xffffffff`(4294967295) 0 → 4회

### game-ai\src\path_field.rs — `0x1066900` → `0xf4cec0`   **EDITED**

- 크기 1448 → 1488 B · 명령 325 → 333
- ★**사라진 소스 행**: path_field.rs:206:8, path_field.rs:242:18
- ★**생긴 소스 행**: path_field.rs:201:12, path_field.rs:331:10
- 상수 변화 66종:
    - `0x128`(296) 2 → 0회
    - `0x148`(328) 0 → 2회
    - `0x140f4cf10`(5384752912) 0 → 1회
    - `0x140f4cf43`(5384752963) 0 → 1회
    - `0x140f4cf45`(5384752965) 0 → 3회
    - `0x140f4cf5f`(5384752991) 0 → 1회
    - `0x140f4d097`(5384753303) 0 → 1회
    - `0x140f4d09c`(5384753308) 0 → 2회
    - `0x140f4d0b0`(5384753328) 0 → 6회
    - `0x140f4d0bd`(5384753341) 0 → 1회
    - `0x140f4d10f`(5384753423) 0 → 1회
    - `0x140f4d14a`(5384753482) 0 → 1회
    - `0x140f4d1cc`(5384753612) 0 → 1회
    - `0x140f4d1ef`(5384753647) 0 → 1회
    - `0x140f4d220`(5384753696) 0 → 2회
    - `0x140f4d229`(5384753705) 0 → 1회
    - `0x140f4d29e`(5384753822) 0 → 3회
    - `0x140f4d2f1`(5384753905) 0 → 2회

### game-ai\src\path_field.rs — `0x1091890` → `0xf39e90`   **EDITED**

- 크기 2523 → 2238 B · 명령 553 → 494
- ★**사라진 소스 행**: path_field.rs:627:9, around.rs:1334:13
- ★**생긴 소스 행**: path_field.rs:674:9
- 상수 변화 116종:
    - `0xffffffffffffffa4`(-92) 0 → 1회
    - `0xffffffffffffffac`(-84) 1 → 0회
    - `0x10`(16) 6 → 4회
    - `0x20`(32) 1 → 0회
    - `0x12a8`(4776) 0 → 2회
    - `0x12c8`(4808) 2 → 0회
    - `0x140f39edd`(5384675037) 0 → 1회
    - `0x140f39f54`(5384675156) 0 → 1회
    - `0x140f39fc0`(5384675264) 0 → 1회
    - `0x140f39fd6`(5384675286) 0 → 1회
    - `0x140f39fed`(5384675309) 0 → 1회
    - `0x140f3a000`(5384675328) 0 → 2회
    - `0x140f3a005`(5384675333) 0 → 1회
    - `0x140f3a04a`(5384675402) 0 → 1회
    - `0x140f3a0b0`(5384675504) 0 → 2회
    - `0x140f3a0b5`(5384675509) 0 → 1회
    - `0x140f3a0d1`(5384675537) 0 → 1회
    - `0x140f3a100`(5384675584) 0 → 2회

### game-ai\src\path_field.rs — `0x1093f00` → `0xf3a7f0`   **EDITED**

- 크기 2542 → 2202 B · 명령 562 → 485
- ★**사라진 소스 행**: path_field.rs:627:9, around.rs:1356:13
- ★**생긴 소스 행**: path_field.rs:674:9
- 상수 변화 116종:
    - `0xffffffffffffffa4`(-92) 0 → 1회
    - `0xffffffffffffffa8`(-88) 1 → 0회
    - `0xffffffffffffffe2`(-30) 0 → 1회
    - `0x10`(16) 6 → 4회
    - `0x1e`(30) 4 → 5회
    - `0x20`(32) 1 → 0회
    - `0x78`(120) 1 → 2회
    - `0x12a8`(4776) 0 → 2회
    - `0x12b8`(4792) 2 → 0회
    - `0x140f3a83d`(5384677437) 0 → 1회
    - `0x140f3a8a6`(5384677542) 0 → 2회
    - `0x140f3a920`(5384677664) 0 → 3회
    - `0x140f3a93a`(5384677690) 0 → 1회
    - `0x140f3a970`(5384677744) 0 → 3회
    - `0x140f3a979`(5384677753) 0 → 2회
    - `0x140f3a9b7`(5384677815) 0 → 1회
    - `0x140f3aa30`(5384677936) 0 → 2회
    - `0x140f3aa35`(5384677941) 0 → 1회

### game-ai\src\path_field.rs — `0x1066340` → `0xf3b130`   **EDITED**

- 크기 1472 → 2158 B · 명령 309 → 477
- ★**사라진 소스 행**: path_field.rs:242:18
- ★**생긴 소스 행**: path_field.rs:674:9
- 상수 변화 96종:
    - `0xffffffffffffffa4`(-92) 0 → 1회
    - `0xffffffffffffffe2`(-30) 0 → 1회
    - `0x10`(16) 0 → 4회
    - `0x1d`(29) 2 → 7회
    - `0x1e`(30) 0 → 6회
    - `0x40`(64) 0 → 1회
    - `0x48`(72) 0 → 1회
    - `0x64`(100) 2 → 0회
    - `0x78`(120) 0 → 2회
    - `0xf0`(240) 2 → 5회
    - `0xff`(255) 0 → 1회
    - `0x198`(408) 2 → 0회
    - `0x280`(640) 1 → 0회
    - `0x384`(900) 1 → 5회
    - `0x501`(1281) 1 → 0회
    - `0x808`(2056) 1 → 0회
    - `0xe10`(3600) 0 → 1회
    - `0x1298`(4760) 0 → 2회

### game-ai\src\path_field.rs — `0x1065b00` → `0xf4c110`   **EDITED**

- 크기 1046 → 1048 B · 명령 249 → 258
- ★**사라진 소스 행**: path_field.rs:206:8, path_field.rs:242:18
- ★**생긴 소스 행**: path_field.rs:201:12, path_field.rs:331:10
- 상수 변화 59종:
    - `0xd8`(216) 2 → 0회
    - `0xe8`(232) 0 → 2회
    - `0x140f45d30`(5384723760) 0 → 1회
    - `0x140f4c150`(5384749392) 0 → 1회
    - `0x140f4c180`(5384749440) 0 → 1회
    - `0x140f4c187`(5384749447) 0 → 1회
    - `0x140f4c263`(5384749667) 0 → 1회
    - `0x140f4c268`(5384749672) 0 → 3회
    - `0x140f4c270`(5384749680) 0 → 4회
    - `0x140f4c27d`(5384749693) 0 → 1회
    - `0x140f4c2c8`(5384749768) 0 → 1회
    - `0x140f4c2f9`(5384749817) 0 → 1회
    - `0x140f4c351`(5384749905) 0 → 1회
    - `0x140f4c374`(5384749940) 0 → 1회
    - `0x140f4c382`(5384749954) 0 → 2회
    - `0x140f4c406`(5384750086) 0 → 1회
    - `0x140f4c460`(5384750176) 0 → 2회
    - `0x140f4c465`(5384750181) 0 → 1회

### game-ai\src\path_field.rs — `0x1065f20` → `0xf4c530`   **EDITED**

- 크기 1046 → 1048 B · 명령 249 → 258
- ★**사라진 소스 행**: path_field.rs:206:8, path_field.rs:242:18
- ★**생긴 소스 행**: path_field.rs:201:12, path_field.rs:331:10
- 상수 변화 59종:
    - `0xd8`(216) 2 → 0회
    - `0xe8`(232) 0 → 2회
    - `0x140f45fd0`(5384724432) 0 → 1회
    - `0x140f4c570`(5384750448) 0 → 1회
    - `0x140f4c5a0`(5384750496) 0 → 1회
    - `0x140f4c5a7`(5384750503) 0 → 1회
    - `0x140f4c683`(5384750723) 0 → 1회
    - `0x140f4c688`(5384750728) 0 → 3회
    - `0x140f4c690`(5384750736) 0 → 4회
    - `0x140f4c69d`(5384750749) 0 → 1회
    - `0x140f4c6e8`(5384750824) 0 → 1회
    - `0x140f4c719`(5384750873) 0 → 1회
    - `0x140f4c771`(5384750961) 0 → 1회
    - `0x140f4c794`(5384750996) 0 → 1회
    - `0x140f4c7a2`(5384751010) 0 → 2회
    - `0x140f4c826`(5384751142) 0 → 1회
    - `0x140f4c880`(5384751232) 0 → 2회
    - `0x140f4c885`(5384751237) 0 → 1회

### game-ai\src\path_field.rs — `0x1066eb0` → `0xf4f4c0`   **EDITED**

- 크기 1347 → 1342 B · 명령 304 → 306
- ★**사라진 소스 행**: path_field.rs:206:8, path_field.rs:242:18
- ★**생긴 소스 행**: path_field.rs:201:12, path_field.rs:331:10
- 상수 변화 65종:
    - `0x11`(17) 1 → 0회
    - `0x18`(24) 1 → 0회
    - `0x1f`(31) 0 → 2회
    - `0x64`(100) 0 → 2회
    - `0xc4`(196) 1 → 0회
    - `0x128`(296) 2 → 0회
    - `0x168`(360) 0 → 2회
    - `0x501`(1281) 2 → 1회
    - `0x140f4f510`(5384762640) 0 → 1회
    - `0x140f4f543`(5384762691) 0 → 1회
    - `0x140f4f545`(5384762693) 0 → 3회
    - `0x140f4f55f`(5384762719) 0 → 1회
    - `0x140f4f646`(5384762950) 0 → 2회
    - `0x140f4f64b`(5384762955) 0 → 2회
    - `0x140f4f650`(5384762960) 0 → 5회
    - `0x140f4f65d`(5384762973) 0 → 1회
    - `0x140f4f6aa`(5384763050) 0 → 1회
    - `0x140f4f6e1`(5384763105) 0 → 1회

### game-ai\src\path_field.rs — `0x1067400` → `0xf4d9f0`   **EDITED**

- 크기 1220 → 1258 B · 명령 275 → 285
- ★**사라진 소스 행**: path_field.rs:206:8, path_field.rs:242:18
- ★**생긴 소스 행**: path_field.rs:201:12, path_field.rs:331:10
- 상수 변화 59종:
    - `0x118`(280) 2 → 0회
    - `0x138`(312) 0 → 2회
    - `0x501`(1281) 1 → 2회
    - `0x140f49930`(5384739120) 0 → 1회
    - `0x140f4da40`(5384755776) 0 → 1회
    - `0x140f4da73`(5384755827) 0 → 1회
    - `0x140f4da75`(5384755829) 0 → 3회
    - `0x140f4da8f`(5384755855) 0 → 1회
    - `0x140f4db95`(5384756117) 0 → 1회
    - `0x140f4db9f`(5384756127) 0 → 2회
    - `0x140f4dbb0`(5384756144) 0 → 6회
    - `0x140f4dbbd`(5384756157) 0 → 1회
    - `0x140f4dc08`(5384756232) 0 → 1회
    - `0x140f4dc39`(5384756281) 0 → 1회
    - `0x140f4dd2c`(5384756524) 0 → 1회
    - `0x140f4ddbb`(5384756667) 0 → 1회
    - `0x140f4de10`(5384756752) 0 → 2회
    - `0x140f4de15`(5384756757) 0 → 1회

### game-ai\src\path_field.rs — `0x10678d0` → `0xf4dee0`   **EDITED**

- 크기 1062 → 1105 B · 명령 254 → 272
- ★**사라진 소스 행**: path_field.rs:206:8, path_field.rs:242:18
- ★**생긴 소스 행**: path_field.rs:201:12, path_field.rs:331:10
- 상수 변화 58종:
    - `0xd8`(216) 2 → 0회
    - `0xe8`(232) 0 → 2회
    - `0x140f4df20`(5384757024) 0 → 1회
    - `0x140f4df50`(5384757072) 0 → 1회
    - `0x140f4df57`(5384757079) 0 → 1회
    - `0x140f4e033`(5384757299) 0 → 1회
    - `0x140f4e038`(5384757304) 0 → 3회
    - `0x140f4e040`(5384757312) 0 → 4회
    - `0x140f4e04d`(5384757325) 0 → 1회
    - `0x140f4e098`(5384757400) 0 → 1회
    - `0x140f4e0c9`(5384757449) 0 → 1회
    - `0x140f4e137`(5384757559) 0 → 2회
    - `0x140f4e141`(5384757569) 0 → 1회
    - `0x140f4e185`(5384757637) 0 → 2회
    - `0x140f4e1f9`(5384757753) 0 → 1회
    - `0x140f4e250`(5384757840) 0 → 2회
    - `0x140f4e255`(5384757845) 0 → 1회
    - `0x140f4e271`(5384757873) 0 → 1회

### game-ai\src\path_field.rs — `0x1067d00` → `0xf4e340`   **EDITED**

- 크기 1062 → 1105 B · 명령 254 → 272
- ★**사라진 소스 행**: path_field.rs:206:8, path_field.rs:242:18
- ★**생긴 소스 행**: path_field.rs:201:12, path_field.rs:331:10
- 상수 변화 58종:
    - `0xd8`(216) 2 → 0회
    - `0xe8`(232) 0 → 2회
    - `0x140f4e380`(5384758144) 0 → 1회
    - `0x140f4e3b0`(5384758192) 0 → 1회
    - `0x140f4e3b7`(5384758199) 0 → 1회
    - `0x140f4e493`(5384758419) 0 → 1회
    - `0x140f4e498`(5384758424) 0 → 3회
    - `0x140f4e4a0`(5384758432) 0 → 4회
    - `0x140f4e4ad`(5384758445) 0 → 1회
    - `0x140f4e4f8`(5384758520) 0 → 1회
    - `0x140f4e529`(5384758569) 0 → 1회
    - `0x140f4e597`(5384758679) 0 → 2회
    - `0x140f4e5a1`(5384758689) 0 → 1회
    - `0x140f4e5e5`(5384758757) 0 → 2회
    - `0x140f4e659`(5384758873) 0 → 1회
    - `0x140f4e6b0`(5384758960) 0 → 2회
    - `0x140f4e6b5`(5384758965) 0 → 1회
    - `0x140f4e6d1`(5384758993) 0 → 1회

### game-ai\src\path_field.rs — `0x1068130` → `0xf4e7a0`   **EDITED**

- 크기 1062 → 1105 B · 명령 254 → 272
- ★**사라진 소스 행**: path_field.rs:206:8, path_field.rs:242:18
- ★**생긴 소스 행**: path_field.rs:201:12, path_field.rs:331:10
- 상수 변화 58종:
    - `0xd8`(216) 2 → 0회
    - `0xe8`(232) 0 → 2회
    - `0x140f4e7e0`(5384759264) 0 → 1회
    - `0x140f4e810`(5384759312) 0 → 1회
    - `0x140f4e817`(5384759319) 0 → 1회
    - `0x140f4e8f3`(5384759539) 0 → 1회
    - `0x140f4e8f8`(5384759544) 0 → 3회
    - `0x140f4e900`(5384759552) 0 → 4회
    - `0x140f4e90d`(5384759565) 0 → 1회
    - `0x140f4e958`(5384759640) 0 → 1회
    - `0x140f4e989`(5384759689) 0 → 1회
    - `0x140f4e9f7`(5384759799) 0 → 2회
    - `0x140f4ea01`(5384759809) 0 → 1회
    - `0x140f4ea45`(5384759877) 0 → 2회
    - `0x140f4eab9`(5384759993) 0 → 1회
    - `0x140f4eb10`(5384760080) 0 → 2회
    - `0x140f4eb15`(5384760085) 0 → 1회
    - `0x140f4eb31`(5384760113) 0 → 1회

### game-ai\src\path_field.rs — `0x1068560` → `0xf4ec00`   **EDITED**

- 크기 1046 → 1105 B · 명령 249 → 272
- ★**사라진 소스 행**: path_field.rs:206:8, path_field.rs:242:18
- ★**생긴 소스 행**: path_field.rs:201:12, path_field.rs:331:10
- 상수 변화 60종:
    - `0x64`(100) 0 → 2회
    - `0xd8`(216) 2 → 0회
    - `0xe8`(232) 0 → 2회
    - `0x140f4ec40`(5384760384) 0 → 1회
    - `0x140f4ec70`(5384760432) 0 → 1회
    - `0x140f4ec77`(5384760439) 0 → 1회
    - `0x140f4ed53`(5384760659) 0 → 1회
    - `0x140f4ed58`(5384760664) 0 → 3회
    - `0x140f4ed60`(5384760672) 0 → 4회
    - `0x140f4ed6d`(5384760685) 0 → 1회
    - `0x140f4edb8`(5384760760) 0 → 1회
    - `0x140f4ede9`(5384760809) 0 → 1회
    - `0x140f4ee57`(5384760919) 0 → 2회
    - `0x140f4ee61`(5384760929) 0 → 1회
    - `0x140f4eea5`(5384760997) 0 → 2회
    - `0x140f4ef19`(5384761113) 0 → 1회
    - `0x140f4ef70`(5384761200) 0 → 2회
    - `0x140f4ef75`(5384761205) 0 → 1회

### game-ai\src\path_field.rs — `0x1068d70` → `0xf4fa00`   **EDITED**

- 크기 1291 → 1354 B · 명령 296 → 305
- ★**사라진 소스 행**: path_field.rs:206:8, path_field.rs:242:18
- ★**생긴 소스 행**: path_field.rs:201:12, path_field.rs:331:10
- 상수 변화 54종:
    - `0x1f`(31) 2 → 0회
    - `0x140f4fa50`(5384763984) 0 → 1회
    - `0x140f4fa83`(5384764035) 0 → 1회
    - `0x140f4fa85`(5384764037) 0 → 3회
    - `0x140f4fa9f`(5384764063) 0 → 1회
    - `0x140f4fb8a`(5384764298) 0 → 1회
    - `0x140f4fb8f`(5384764303) 0 → 1회
    - `0x140f4fb97`(5384764311) 0 → 2회
    - `0x140f4fba0`(5384764320) 0 → 5회
    - `0x140f4fbad`(5384764333) 0 → 1회
    - `0x140f4fbfa`(5384764410) 0 → 1회
    - `0x140f4fc35`(5384764469) 0 → 1회
    - `0x140f4fd3d`(5384764733) 0 → 2회
    - `0x140f4fd54`(5384764756) 0 → 1회
    - `0x140f4fd97`(5384764823) 0 → 2회
    - `0x140f4fe1f`(5384764959) 0 → 1회
    - `0x140f4fe80`(5384765056) 0 → 2회
    - `0x140f4fe85`(5384765061) 0 → 1회

### game-ai\src\path_field.rs — `0x1069280` → `0xf4f060`   **EDITED**

- 크기 1172 → 1105 B · 명령 269 → 272
- ★**사라진 소스 행**: path_field.rs:206:8, path_field.rs:242:18
- ★**생긴 소스 행**: path_field.rs:201:12, path_field.rs:331:10
- 상수 변화 60종:
    - `0x64`(100) 0 → 2회
    - `0xe8`(232) 0 → 2회
    - `0x108`(264) 2 → 0회
    - `0x140f4f0a0`(5384761504) 0 → 1회
    - `0x140f4f0d0`(5384761552) 0 → 1회
    - `0x140f4f0d7`(5384761559) 0 → 1회
    - `0x140f4f1b3`(5384761779) 0 → 1회
    - `0x140f4f1b8`(5384761784) 0 → 3회
    - `0x140f4f1c0`(5384761792) 0 → 4회
    - `0x140f4f1cd`(5384761805) 0 → 1회
    - `0x140f4f218`(5384761880) 0 → 1회
    - `0x140f4f249`(5384761929) 0 → 1회
    - `0x140f4f2b7`(5384762039) 0 → 2회
    - `0x140f4f2c1`(5384762049) 0 → 1회
    - `0x140f4f305`(5384762117) 0 → 2회
    - `0x140f4f379`(5384762233) 0 → 1회
    - `0x140f4f3d0`(5384762320) 0 → 2회
    - `0x140f4f3d5`(5384762325) 0 → 1회

### game-ai\src\path_field.rs — `0x1068980` → `0xf4ff50`   **EDITED**

- 크기 996 → 1105 B · 명령 238 → 272
- ★**사라진 소스 행**: path_field.rs:206:8, path_field.rs:242:18
- ★**생긴 소스 행**: path_field.rs:201:12, path_field.rs:331:10
- 상수 변화 56종:
    - `0x64`(100) 0 → 2회
    - `0xd8`(216) 2 → 0회
    - `0xe8`(232) 0 → 2회
    - `0x140f4ff90`(5384765328) 0 → 1회
    - `0x140f4ffc0`(5384765376) 0 → 1회
    - `0x140f4ffc7`(5384765383) 0 → 1회
    - `0x140f500a3`(5384765603) 0 → 1회
    - `0x140f500a8`(5384765608) 0 → 3회
    - `0x140f500b0`(5384765616) 0 → 4회
    - `0x140f500bd`(5384765629) 0 → 1회
    - `0x140f50108`(5384765704) 0 → 1회
    - `0x140f50139`(5384765753) 0 → 1회
    - `0x140f501a7`(5384765863) 0 → 2회
    - `0x140f501b1`(5384765873) 0 → 1회
    - `0x140f501f5`(5384765941) 0 → 2회
    - `0x140f50269`(5384766057) 0 → 1회
    - `0x140f502c0`(5384766144) 0 → 2회
    - `0x140f502c5`(5384766149) 0 → 1회

### game-ai\src\path_field.rs — `0x106a160` → `0xf4c950`   **EDITED**

- 크기 1547 → 1387 B · 명령 402 → 309
- ★**사라진 소스 행**: free_dist.rs:121:12, path_field.rs:149:29, path_field.rs:149:52
- ★**생긴 소스 행**: path_field.rs:201:12, path_field.rs:331:10
- 상수 변화 98종:
    - `0x10`(16) 2 → 0회
    - `0x14`(20) 0 → 1회
    - `0x1d`(29) 12 → 2회
    - `0x1e`(30) 8 → 0회
    - `0x3c`(60) 3 → 0회
    - `0x40`(64) 3 → 0회
    - `0x48`(72) 3 → 0회
    - `0x64`(100) 0 → 2회
    - `0xb8`(184) 2 → 0회
    - `0xf0`(240) 5 → 2회
    - `0x178`(376) 0 → 2회
    - `0x280`(640) 0 → 1회
    - `0x383`(899) 0 → 1회
    - `0x384`(900) 2 → 1회
    - `0x385`(901) 1 → 0회
    - `0x501`(1281) 0 → 1회
    - `0x808`(2056) 0 → 1회
    - `0x6978`(27000) 1 → 0회

### game-ai\src\path_field.rs — `0x1069720` → `0xf4d490`   **EDITED**

- 크기 996 → 1372 B · 명령 238 → 313
- ★**사라진 소스 행**: path_field.rs:206:8, path_field.rs:242:18
- ★**생긴 소스 행**: path_field.rs:201:12, path_field.rs:331:10
- 상수 변화 60종:
    - `0x11`(17) 0 → 1회
    - `0x18`(24) 0 → 1회
    - `0xc4`(196) 0 → 1회
    - `0xd8`(216) 2 → 0회
    - `0x118`(280) 0 → 2회
    - `0x501`(1281) 1 → 2회
    - `0x140f4d4e0`(5384754400) 0 → 1회
    - `0x140f4d513`(5384754451) 0 → 1회
    - `0x140f4d515`(5384754453) 0 → 3회
    - `0x140f4d52f`(5384754479) 0 → 1회
    - `0x140f4d612`(5384754706) 0 → 1회
    - `0x140f4d617`(5384754711) 0 → 2회
    - `0x140f4d620`(5384754720) 0 → 4회
    - `0x140f4d62d`(5384754733) 0 → 1회
    - `0x140f4d67a`(5384754810) 0 → 1회
    - `0x140f4d6b1`(5384754865) 0 → 1회
    - `0x140f4d775`(5384755061) 0 → 1회
    - `0x140f4d7ce`(5384755150) 0 → 9회

### game-ai\src\path_finder.rs — `0x1071c50` → `0x1191220`   **EDITED**

- 크기 413 → 413 B · 명령 107 → 107
- ★**사라진 소스 행**: path_finder.rs:354:17, path_finder.rs:354:95
- ★**생긴 소스 행**: ai_utils.rs:22:3, path_finder.rs:356:43
- 상수 변화 22종:
    - `0x141071ce5`(5385952485) 1 → 0회
    - `0x141071d30`(5385952560) 2 → 0회
    - `0x141071d5c`(5385952604) 1 → 0회
    - `0x141071d7f`(5385952639) 2 → 0회
    - `0x141071da0`(5385952672) 1 → 0회
    - `0x141071dae`(5385952686) 1 → 0회
    - `0x141071dc4`(5385952708) 1 → 0회
    - `0x141071dd7`(5385952727) 1 → 0회
    - `0x1411912b5`(5387129525) 0 → 1회
    - `0x141191300`(5387129600) 0 → 2회
    - `0x14119132c`(5387129644) 0 → 1회
    - `0x14119134f`(5387129679) 0 → 2회
    - `0x141191370`(5387129712) 0 → 1회
    - `0x14119137e`(5387129726) 0 → 1회
    - `0x141191394`(5387129748) 0 → 1회
    - `0x1411913a7`(5387129767) 0 → 1회
    - `0x144495800`(5440624640) 1 → 0회
    - `0x1444958a3`(5440624803) 3 → 0회

### game-ai\src\path_finder.rs — `0x107d4a0` → `0x1191790`   **EDITED**

- 크기 6743 → 6645 B · 명령 1258 → 1230
- ★**사라진 소스 행**: path_finder.rs:990:18, path_finder.rs:1086:11, path_finder.rs:1092:19
- ★**생긴 소스 행**: ai_utils.rs:22:3, path_finder.rs:1160:11, path_finder.rs:1165:69
- 상수 변화 239종:
    - `0x10`(16) 16 → 15회
    - `0x18`(24) 6 → 5회
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0xc98`(3224) 2 → 0회
    - `0xd38`(3384) 0 → 2회
    - `0x140f794a0`(5384934560) 0 → 1회
    - `0x140f7a820`(5384939552) 0 → 1회
    - `0x140f7bcc0`(5384944832) 0 → 1회
    - `0x140f7e860`(5384956000) 0 → 1회
    - `0x140fdf330`(5385351984) 0 → 1회
    - `0x140fe6130`(5385380144) 0 → 1회
    - `0x140fe7060`(5385384032) 0 → 1회
    - `0x140ff2fa0`(5385432992) 0 → 1회
    - `0x14100de00`(5385543168) 1 → 0회
    - `0x14100ecc0`(5385546944) 1 → 0회
    - `0x141043a00`(5385763328) 0 → 1회
    - `0x141044440`(5385765952) 0 → 1회

### game-ai\src\path_finder.rs — `0x104ce20` → `0x1171dc0`   **EDITED**

- 크기 4310 → 4400 B · 명령 1014 → 1065
- ★**사라진 소스 행**: path_finder.rs:480:17, path_finder.rs:480:95, path_finder.rs:499:27, path_finder.rs:509:14, path_finder.rs:529:12, path_finder.rs:557:26, path_finder.rs:574:26
- ★**생긴 소스 행**: ai_utils.rs:22:3, path_finder.rs:482:43, path_finder.rs:515:22
- 상수 변화 194종:
    - `0xffffffffffffffea`(-22) 3 → 1회
    - `0xfffffffffffffff0`(-16) 5 → 3회
    - `0x10`(16) 6 → 3회
    - `0x45`(69) 1 → 0회
    - `0x46`(70) 6 → 2회
    - `0x158`(344) 0 → 2회
    - `0x238`(568) 2 → 0회
    - `0x1000`(4096) 3 → 1회
    - `0x3d0900`(4000000) 1 → 0회
    - `0xffffff`(16777215) 3 → 1회
    - `0x1000000`(16777216) 3 → 1회
    - `0xfffffffe`(4294967294) 3 → 1회
    - `0x140ffa2a0`(5385462432) 0 → 10회
    - `0x1410307a0`(5385684896) 2 → 0회
    - `0x14103efe0`(5385744352) 2 → 0회
    - `0x14104ce81`(5385801345) 1 → 0회
    - `0x14104ce86`(5385801350) 1 → 0회
    - `0x14104cf11`(5385801489) 1 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0xa0` 2 → 3회
    - `+0xa8` 0 → 3회
    - `+0xc8` 1 → 0회
    - `+0x288` 2 → 3회
    - `+0x2b8` 0 → 3회
    - `+0x2f8` 0 → 3회

### game-ai\src\path_finder.rs — `0x104ba30` → `0x1173000`   **EDITED**

- 크기 4834 → 4678 B · 명령 1086 → 1126
- ★**사라진 소스 행**: path_finder.rs:480:17, path_finder.rs:480:95, path_finder.rs:509:14, path_finder.rs:529:12, path_finder.rs:557:26, path_finder.rs:574:26
- ★**생긴 소스 행**: ai_utils.rs:22:3, path_finder.rs:482:43, path_finder.rs:515:22
- 상수 변화 210종:
    - `0xfffffffffffffff0`(-16) 6 → 3회
    - `0x10`(16) 7 → 3회
    - `0x20`(32) 8 → 9회
    - `0x28`(40) 3 → 1회
    - `0x45`(69) 1 → 0회
    - `0x46`(70) 6 → 2회
    - `0x158`(344) 0 → 2회
    - `0x258`(600) 2 → 0회
    - `0x538`(1336) 1 → 0회
    - `0x5a8`(1448) 1 → 0회
    - `0x3d0900`(4000000) 1 → 0회
    - `0x140ffa2a0`(5385462432) 0 → 10회
    - `0x1410307a0`(5385684896) 2 → 0회
    - `0x14103efe0`(5385744352) 3 → 0회
    - `0x14104baa3`(5385796259) 1 → 0회
    - `0x14104bb0d`(5385796365) 4 → 0회
    - `0x14104bb2c`(5385796396) 1 → 0회
    - `0x14104bb59`(5385796441) 2 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0xa0` 2 → 3회
    - `+0xa8` 2 → 3회
    - `+0xc8` 1 → 0회
    - `+0xd0` 4 → 3회
    - `+0x2b8` 2 → 3회
    - `+0x2f8` 2 → 3회

### game-ai\src\path_finder.rs — `0x1060500` → `0x11836a0`   **EDITED**

- 크기 5053 → 3773 B · 명령 1170 → 913
- ★**사라진 소스 행**: path_finder.rs:480:17, path_finder.rs:480:95, path_finder.rs:499:27, path_finder.rs:509:14, path_finder.rs:529:12, path_finder.rs:557:26, path_finder.rs:574:26
- ★**생긴 소스 행**: ai_utils.rs:22:3, path_finder.rs:482:43, path_finder.rs:515:22
- 상수 변화 194종:
    - `0xffffffffffffffea`(-22) 3 → 1회
    - `0xfffffffffffffff0`(-16) 7 → 3회
    - `0x10`(16) 8 → 3회
    - `0x20`(32) 10 → 6회
    - `0x28`(40) 3 → 1회
    - `0x45`(69) 1 → 0회
    - `0x46`(70) 6 → 2회
    - `0x148`(328) 0 → 2회
    - `0x238`(568) 2 → 0회
    - `0x538`(1336) 1 → 0회
    - `0x5a8`(1448) 1 → 0회
    - `0x1000`(4096) 3 → 1회
    - `0x3d0900`(4000000) 1 → 0회
    - `0xffffff`(16777215) 3 → 1회
    - `0x1000000`(16777216) 3 → 1회
    - `0xfffffffe`(4294967294) 3 → 1회
    - `0x140ffa2a0`(5385462432) 0 → 10회
    - `0x1410307a0`(5385684896) 2 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0xc8` 1 → 0회
    - `+0xd0` 4 → 3회

### game-ai\src\path_finder.rs — `0x128ceb0` → `0xff2fa0`   **EDITED**

- 크기 792 → 893 B · 명령 205 → 232
- ★**생긴 소스 행**: path_finder.rs:969:17
- 상수 변화 44종:
    - `0x18`(24) 1 → 2회
    - `0x30`(48) 0 → 1회
    - `0x78`(120) 0 → 2회
    - `0x90`(144) 1 → 0회
    - `0x140ff3003`(5385433091) 0 → 1회
    - `0x140ff3007`(5385433095) 0 → 1회
    - `0x140ff3021`(5385433121) 0 → 1회
    - `0x140ff3060`(5385433184) 0 → 3회
    - `0x140ff3078`(5385433208) 0 → 1회
    - `0x140ff30f2`(5385433330) 0 → 2회
    - `0x140ff3150`(5385433424) 0 → 1회
    - `0x140ff315d`(5385433437) 0 → 1회
    - `0x140ff3190`(5385433488) 0 → 2회
    - `0x140ff31aa`(5385433514) 0 → 1회
    - `0x140ff31da`(5385433562) 0 → 1회
    - `0x140ff31fd`(5385433597) 0 → 1회
    - `0x140ff3232`(5385433650) 0 → 1회
    - `0x140ff3295`(5385433749) 0 → 1회

### game-ai\src\path_finder.rs — `0x1058ea0` → `0x1181aa0`   **EDITED**

- 크기 4905 → 4210 B · 명령 1069 → 889
- ★**사라진 소스 행**: free_dist.rs:121:12, path_finder.rs:224:24, path_finder.rs:299:34, path_finder.rs:336:9
- ★**생긴 소스 행**: path_finder.rs:146:14, path_finder.rs:167:77, path_finder.rs:294:43
- 상수 변화 176종:
    - `0xffffffffffffffd8`(-40) 0 → 1회
    - `0x10`(16) 10 → 5회
    - `0x1d`(29) 34 → 20회
    - `0x1e`(30) 9 → 0회
    - `0x2b`(43) 2 → 0회
    - `0x30`(48) 0 → 1회
    - `0x3c`(60) 2 → 0회
    - `0x40`(64) 2 → 3회
    - `0x44`(68) 1 → 0회
    - `0x45`(69) 2 → 0회
    - `0x46`(70) 13 → 14회
    - `0x47`(71) 1 → 2회
    - `0x48`(72) 2 → 0회
    - `0x64`(100) 2 → 8회
    - `0x78`(120) 1 → 0회
    - `0xf0`(240) 4 → 0회
    - `0x101`(257) 1 → 0회
    - `0x384`(900) 6 → 1회

### game-ai\src\path_finder.rs — `0x105d000` → `0x1186350`   **EDITED**

- 크기 4905 → 3847 B · 명령 1069 → 785
- ★**사라진 소스 행**: free_dist.rs:121:12, path_finder.rs:224:24, path_finder.rs:299:34, path_finder.rs:336:9
- ★**생긴 소스 행**: path_finder.rs:146:14, path_finder.rs:294:43
- 상수 변화 177종:
    - `0xffffffffffffffd8`(-40) 0 → 1회
    - `0x10`(16) 10 → 4회
    - `0x18`(24) 1 → 0회
    - `0x1d`(29) 34 → 17회
    - `0x1e`(30) 9 → 0회
    - `0x2b`(43) 2 → 0회
    - `0x3c`(60) 2 → 0회
    - `0x44`(68) 1 → 0회
    - `0x45`(69) 2 → 0회
    - `0x46`(70) 13 → 12회
    - `0x47`(71) 1 → 2회
    - `0x48`(72) 2 → 0회
    - `0x64`(100) 2 → 4회
    - `0x78`(120) 1 → 0회
    - `0x90`(144) 0 → 1회
    - `0xf0`(240) 4 → 0회
    - `0x101`(257) 1 → 0회
    - `0x118`(280) 0 → 2회

### game-ai\src\path_finder.rs — `0x10579b0` → `0x1187490`   **EDITED**

- 크기 4982 → 3783 B · 명령 1094 → 805
- ★**사라진 소스 행**: free_dist.rs:121:12, path_finder.rs:224:24, path_finder.rs:299:34, path_finder.rs:336:9
- ★**생긴 소스 행**: path_finder.rs:146:14, path_finder.rs:294:43, path_finder.rs:1245:16
- 상수 변화 189종:
    - `0xffffffffffffffe0`(-32) 0 → 1회
    - `0x10`(16) 10 → 8회
    - `0x18`(24) 1 → 2회
    - `0x1d`(29) 34 → 17회
    - `0x1e`(30) 9 → 0회
    - `0x2b`(43) 2 → 0회
    - `0x3c`(60) 2 → 0회
    - `0x40`(64) 3 → 2회
    - `0x44`(68) 1 → 0회
    - `0x45`(69) 2 → 0회
    - `0x46`(70) 13 → 12회
    - `0x47`(71) 1 → 2회
    - `0x48`(72) 2 → 0회
    - `0x64`(100) 4 → 2회
    - `0x78`(120) 1 → 0회
    - `0x90`(144) 0 → 1회
    - `0xf0`(240) 4 → 0회
    - `0x101`(257) 1 → 0회

### game-ai\src\path_finder.rs — `0x1053ab0` → `0x1188590`   **EDITED**

- 크기 4998 → 3584 B · 명령 1097 → 754
- ★**사라진 소스 행**: free_dist.rs:121:12, path_finder.rs:224:24, path_finder.rs:299:34, path_finder.rs:336:9
- ★**생긴 소스 행**: path_finder.rs:146:14, path_finder.rs:294:43
- 상수 변화 198종:
    - `0xffffffffffffffe0`(-32) 0 → 1회
    - `0x10`(16) 10 → 4회
    - `0x11`(17) 0 → 1회
    - `0x18`(24) 1 → 2회
    - `0x1a`(26) 0 → 1회
    - `0x1d`(29) 34 → 18회
    - `0x1e`(30) 9 → 0회
    - `0x2b`(43) 2 → 0회
    - `0x3c`(60) 2 → 0회
    - `0x40`(64) 3 → 1회
    - `0x44`(68) 1 → 0회
    - `0x45`(69) 2 → 0회
    - `0x46`(70) 13 → 12회
    - `0x47`(71) 1 → 2회
    - `0x48`(72) 2 → 0회
    - `0x64`(100) 6 → 0회
    - `0x78`(120) 1 → 0회
    - `0x90`(144) 0 → 1회

### game-ai\src\path_finder.rs — `0x1054fb0` → `0x11797b0`   **EDITED**

- 크기 4998 → 3471 B · 명령 1097 → 729
- ★**사라진 소스 행**: free_dist.rs:121:12, path_finder.rs:224:24, path_finder.rs:299:34, path_finder.rs:336:9
- ★**생긴 소스 행**: path_finder.rs:146:14, path_finder.rs:294:43
- 상수 변화 172종:
    - `0xffffffffffffffd8`(-40) 0 → 1회
    - `0x10`(16) 10 → 5회
    - `0x1d`(29) 34 → 15회
    - `0x1e`(30) 9 → 0회
    - `0x2b`(43) 2 → 0회
    - `0x3c`(60) 2 → 0회
    - `0x40`(64) 3 → 2회
    - `0x44`(68) 1 → 0회
    - `0x45`(69) 2 → 0회
    - `0x46`(70) 13 → 10회
    - `0x47`(71) 1 → 2회
    - `0x48`(72) 2 → 0회
    - `0x64`(100) 6 → 4회
    - `0x78`(120) 1 → 0회
    - `0xf0`(240) 4 → 0회
    - `0x101`(257) 1 → 0회
    - `0x384`(900) 6 → 1회
    - `0x618`(1560) 0 → 2회

### game-ai\src\path_finder.rs — `0x10564b0` → `0x117f1b0`   **EDITED**

- 크기 4998 → 3448 B · 명령 1097 → 736
- ★**사라진 소스 행**: free_dist.rs:121:12, path_finder.rs:224:24, path_finder.rs:299:34, path_finder.rs:336:9
- ★**생긴 소스 행**: path_finder.rs:146:14, path_finder.rs:294:43
- 상수 변화 174종:
    - `0xffffffffffffffe0`(-32) 0 → 1회
    - `0x10`(16) 10 → 5회
    - `0x1d`(29) 34 → 15회
    - `0x1e`(30) 9 → 0회
    - `0x1f`(31) 0 → 4회
    - `0x2b`(43) 2 → 0회
    - `0x30`(48) 0 → 1회
    - `0x3c`(60) 2 → 0회
    - `0x40`(64) 3 → 2회
    - `0x44`(68) 1 → 0회
    - `0x45`(69) 2 → 0회
    - `0x46`(70) 13 → 10회
    - `0x47`(71) 1 → 2회
    - `0x48`(72) 2 → 0회
    - `0x64`(100) 6 → 4회
    - `0x78`(120) 1 → 0회
    - `0xf0`(240) 4 → 0회
    - `0x101`(257) 1 → 0회

### game-ai\src\path_finder.rs — `0x105ba70` → `0x11800a0`   **EDITED**

- 크기 5143 → 3181 B · 명령 1122 → 692
- ★**사라진 소스 행**: free_dist.rs:121:12, path_finder.rs:224:24, path_finder.rs:299:34, path_finder.rs:336:9
- ★**생긴 소스 행**: path_finder.rs:146:14, path_finder.rs:294:43
- 상수 변화 164종:
    - `0xffffffffffffffe0`(-32) 0 → 1회
    - `0x10`(16) 10 → 5회
    - `0x1d`(29) 32 → 15회
    - `0x1e`(30) 9 → 0회
    - `0x2b`(43) 2 → 0회
    - `0x3c`(60) 2 → 0회
    - `0x44`(68) 1 → 0회
    - `0x45`(69) 2 → 0회
    - `0x46`(70) 13 → 10회
    - `0x47`(71) 1 → 2회
    - `0x48`(72) 2 → 0회
    - `0x64`(100) 2 → 4회
    - `0x78`(120) 1 → 0회
    - `0xf0`(240) 4 → 0회
    - `0x101`(257) 1 → 0회
    - `0x384`(900) 6 → 1회
    - `0x5c8`(1480) 0 → 2회
    - `0x688`(1672) 2 → 0회

### game-ai\src\path_finder.rs — `0x1052430` → `0x1184670`   **EDITED**

- 크기 5380 → 3133 B · 명령 1151 → 673
- ★**사라진 소스 행**: free_dist.rs:121:12, path_finder.rs:224:24, path_finder.rs:299:34, path_finder.rs:336:9
- ★**생긴 소스 행**: path_finder.rs:146:14, path_finder.rs:294:43
- 상수 변화 178종:
    - `0xffffffffffffffe0`(-32) 0 → 1회
    - `0x10`(16) 10 → 4회
    - `0x18`(24) 1 → 0회
    - `0x1d`(29) 32 → 17회
    - `0x1e`(30) 9 → 0회
    - `0x2b`(43) 2 → 0회
    - `0x3c`(60) 2 → 0회
    - `0x44`(68) 1 → 0회
    - `0x45`(69) 2 → 0회
    - `0x46`(70) 13 → 12회
    - `0x47`(71) 1 → 2회
    - `0x48`(72) 2 → 0회
    - `0x78`(120) 1 → 0회
    - `0x90`(144) 0 → 1회
    - `0xf0`(240) 4 → 0회
    - `0x101`(257) 1 → 0회
    - `0x118`(280) 0 → 2회
    - `0x384`(900) 6 → 1회

### game-ai\src\path_finder.rs — `0x105a340` → `0x11854e0`   **EDITED**

- 크기 5556 → 3133 B · 명령 1205 → 673
- ★**사라진 소스 행**: free_dist.rs:121:12, path_finder.rs:224:24, path_finder.rs:299:34, path_finder.rs:336:9
- ★**생긴 소스 행**: path_finder.rs:146:14, path_finder.rs:294:43
- 상수 변화 180종:
    - `0xffffffffffffffe0`(-32) 0 → 1회
    - `0x10`(16) 10 → 4회
    - `0x18`(24) 1 → 0회
    - `0x1d`(29) 33 → 17회
    - `0x1e`(30) 9 → 0회
    - `0x1f`(31) 6 → 0회
    - `0x2b`(43) 2 → 0회
    - `0x3c`(60) 2 → 0회
    - `0x40`(64) 3 → 2회
    - `0x44`(68) 1 → 0회
    - `0x45`(69) 2 → 0회
    - `0x46`(70) 13 → 12회
    - `0x47`(71) 1 → 2회
    - `0x48`(72) 2 → 0회
    - `0x64`(100) 6 → 2회
    - `0x78`(120) 1 → 0회
    - `0x90`(144) 0 → 1회
    - `0xf0`(240) 4 → 0회

### game-ai\src\path_finder.rs — `0x1050b40` → `0x117a670`   **EDITED**

- 크기 6006 → 3108 B · 명령 1253 → 664
- ★**사라진 소스 행**: free_dist.rs:121:12, path_finder.rs:224:24, path_finder.rs:299:34, path_finder.rs:336:9
- ★**생긴 소스 행**: path_finder.rs:146:14, path_finder.rs:294:43
- 상수 변화 177종:
    - `0xffffffffffffffd8`(-40) 0 → 1회
    - `0x10`(16) 10 → 4회
    - `0x18`(24) 1 → 0회
    - `0x1d`(29) 31 → 17회
    - `0x1e`(30) 9 → 0회
    - `0x2b`(43) 2 → 0회
    - `0x30`(48) 0 → 1회
    - `0x3c`(60) 2 → 0회
    - `0x40`(64) 3 → 1회
    - `0x44`(68) 1 → 0회
    - `0x45`(69) 2 → 0회
    - `0x46`(70) 13 → 10회
    - `0x47`(71) 1 → 2회
    - `0x48`(72) 2 → 0회
    - `0x64`(100) 6 → 0회
    - `0x78`(120) 1 → 0회
    - `0xf0`(240) 4 → 0회
    - `0x101`(257) 1 → 0회

### game-ai\src\path_finder.rs — `0x10619c0` → `0x117b3d0`   **EDITED**

- 크기 6346 → 2850 B · 명령 1296 → 628
- ★**사라진 소스 행**: free_dist.rs:121:12, path_finder.rs:224:24, path_finder.rs:299:34, path_finder.rs:336:9
- ★**생긴 소스 행**: path_finder.rs:146:14, path_finder.rs:294:43
- 상수 변화 181종:
    - `0xffffffffffffffd8`(-40) 0 → 1회
    - `0x10`(16) 9 → 5회
    - `0x18`(24) 0 → 1회
    - `0x1d`(29) 31 → 17회
    - `0x1e`(30) 9 → 0회
    - `0x2b`(43) 2 → 0회
    - `0x30`(48) 0 → 1회
    - `0x3c`(60) 2 → 0회
    - `0x40`(64) 3 → 2회
    - `0x44`(68) 1 → 0회
    - `0x45`(69) 2 → 0회
    - `0x46`(70) 15 → 10회
    - `0x47`(71) 1 → 2회
    - `0x48`(72) 2 → 0회
    - `0x64`(100) 6 → 4회
    - `0x78`(120) 1 → 0회
    - `0x90`(144) 1 → 0회
    - `0xf0`(240) 4 → 0회

### game-ai\src\path_finder.rs — `0x1063510` → `0x117c030`   **EDITED**

- 크기 6340 → 2850 B · 명령 1339 → 628
- ★**사라진 소스 행**: free_dist.rs:121:12, path_finder.rs:224:24, path_finder.rs:299:34, path_finder.rs:336:9, path_finder.rs:1176:16
- ★**생긴 소스 행**: path_finder.rs:146:14, path_finder.rs:294:43
- 상수 변화 195종:
    - `0xffffffffffffffd8`(-40) 0 → 1회
    - `0x10`(16) 15 → 5회
    - `0x18`(24) 3 → 1회
    - `0x1d`(29) 34 → 17회
    - `0x1e`(30) 9 → 0회
    - `0x2b`(43) 2 → 0회
    - `0x30`(48) 0 → 1회
    - `0x3c`(60) 2 → 0회
    - `0x40`(64) 3 → 2회
    - `0x44`(68) 1 → 0회
    - `0x45`(69) 2 → 0회
    - `0x46`(70) 15 → 10회
    - `0x47`(71) 1 → 2회
    - `0x48`(72) 2 → 0회
    - `0x78`(120) 1 → 0회
    - `0x90`(144) 1 → 0회
    - `0xf0`(240) 4 → 0회
    - `0x101`(257) 1 → 0회

### game-ai\src\path_finder.rs — `0x105e4a0` → `0x117cc90`   **EDITED**

- 크기 6528 → 2850 B · 명령 1391 → 628
- ★**사라진 소스 행**: free_dist.rs:121:12, path_finder.rs:175:77, path_finder.rs:224:24, path_finder.rs:299:34, path_finder.rs:336:9
- ★**생긴 소스 행**: path_finder.rs:146:14, path_finder.rs:294:43
- 상수 변화 185종:
    - `0xffffffffffffffd8`(-40) 0 → 1회
    - `0x10`(16) 10 → 5회
    - `0x1d`(29) 38 → 17회
    - `0x1e`(30) 9 → 0회
    - `0x2b`(43) 2 → 0회
    - `0x30`(48) 0 → 1회
    - `0x3c`(60) 2 → 0회
    - `0x40`(64) 4 → 2회
    - `0x44`(68) 1 → 0회
    - `0x45`(69) 2 → 0회
    - `0x46`(70) 17 → 10회
    - `0x47`(71) 1 → 2회
    - `0x48`(72) 2 → 0회
    - `0x64`(100) 10 → 4회
    - `0x78`(120) 1 → 0회
    - `0xf0`(240) 4 → 0회
    - `0x101`(257) 1 → 0회
    - `0x384`(900) 6 → 1회

### game-ai\src\path_finder.rs — `0x1089000` → `0x117d8f0`   **EDITED**

- 크기 17336 → 2850 B · 명령 3675 → 628
- ★**사라진 소스 행**: free_dist.rs:121:12, path_field.rs:149:29, path_field.rs:149:52, path_finder.rs:224:24, path_finder.rs:237:21, path_finder.rs:299:34, path_finder.rs:336:9, path_finder.rs:377:20, path_finder.rs:378:40, path_finder.rs:480:95, path_finder.rs:499:27, path_finder.rs:509:14, path_finder.rs:529:12, path_finder.rs:557:26, path_finder.rs:574:26, around.rs:520:17, map_def.rs:353:5, utils.rs:69:17, utils.rs:71:14
- ★**생긴 소스 행**: path_finder.rs:235:21, path_finder.rs:294:43
- 상수 변화 435종:
    - `0xcccccccccccccccd`(-3689348814741910323) 1 → 0회
    - `0xffffffffffffffd8`(-40) 0 → 1회
    - `0xffffffffffffffea`(-22) 3 → 0회
    - `0xfffffffffffffff0`(-16) 5 → 0회
    - `0x10`(16) 15 → 5회
    - `0x11`(17) 2 → 0회
    - `0x12`(18) 6 → 0회
    - `0x15`(21) 1 → 0회
    - `0x18`(24) 4 → 1회
    - `0x19`(25) 3 → 0회
    - `0x1a`(26) 2 → 0회
    - `0x1b`(27) 2 → 0회
    - `0x1d`(29) 64 → 17회
    - `0x1e`(30) 26 → 0회
    - `0x20`(32) 10 → 1회
    - `0x28`(40) 2 → 0회
    - `0x2b`(43) 4 → 0회
    - `0x30`(48) 0 → 1회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0xa0` 2 → 0회
    - `+0xc8` 1 → 0회
    - `+0xd0` 3 → 0회
    - `+0x288` 2 → 0회

### game-ai\src\path_finder.rs — `0x1071f40` → `0x117e550`   **EDITED**

- 크기 18265 → 2850 B · 명령 3849 → 628
- ★**사라진 소스 행**: free_dist.rs:121:12, path_finder.rs:224:24, path_finder.rs:237:21, path_finder.rs:299:34, path_finder.rs:336:9, path_finder.rs:377:20, path_finder.rs:378:40, path_finder.rs:480:95, path_finder.rs:499:27, path_finder.rs:509:14, path_finder.rs:529:12, path_finder.rs:557:26, path_finder.rs:574:26, around.rs:219:19, around.rs:269:44, around.rs:442:17, utils.rs:69:17, utils.rs:71:14
- ★**생긴 소스 행**: path_finder.rs:235:21, path_finder.rs:294:43
- 상수 변화 425종:
    - `0xcccccccccccccccd`(-3689348814741910323) 1 → 0회
    - `0xffffffffffffd8f1`(-9999) 1 → 0회
    - `0xffffffffffffffd8`(-40) 0 → 1회
    - `0xffffffffffffffea`(-22) 3 → 0회
    - `0xfffffffffffffff0`(-16) 9 → 0회
    - `0x10`(16) 19 → 5회
    - `0x11`(17) 2 → 0회
    - `0x12`(18) 6 → 0회
    - `0x13`(19) 2 → 0회
    - `0x18`(24) 3 → 1회
    - `0x19`(25) 3 → 0회
    - `0x1c`(28) 1 → 0회
    - `0x1d`(29) 52 → 17회
    - `0x1e`(30) 9 → 0회
    - `0x20`(32) 13 → 1회
    - `0x28`(40) 4 → 0회
    - `0x2b`(43) 6 → 0회
    - `0x30`(48) 0 → 1회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x28` 5 → 0회
    - `+0xa0` 2 → 0회
    - `+0xc8` 1 → 0회
    - `+0xd0` 3 → 0회
    - `+0xf8` 5 → 0회
    - `+0x168` 5 → 0회
    - `+0x208` 2 → 0회
    - `+0x288` 2 → 0회

### game-ai\src\path_finder.rs — `0x107f1b0` → `0x11765c0`   **EDITED**

- 크기 21632 → 2013 B · 명령 4674 → 506
- ★**사라진 소스 행**: free_dist.rs:113:11, free_dist.rs:121:12, path_finder.rs:224:24, path_finder.rs:237:21, path_finder.rs:299:34, path_finder.rs:336:9, path_finder.rs:480:95, path_finder.rs:483:14, path_finder.rs:499:27, path_finder.rs:509:14, path_finder.rs:529:12, path_finder.rs:557:26, path_finder.rs:574:26, path_finder.rs:834:15, around.rs:935:17, utils.rs:69:17, utils.rs:71:14
- ★**생긴 소스 행**: path_finder.rs:411:18, path_finder.rs:436:42, path_finder.rs:456:29
- 상수 변화 479종:
    - `0xcccccccccccccccd`(-3689348814741910323) 2 → 0회
    - `0xffffff296c5c0000`(-921600000000) 1 → 0회
    - `0xffffff296dd97841`(-921574999999) 1 → 0회
    - `0xffffffffffffffe8`(-24) 1 → 0회
    - `0xffffffffffffffea`(-22) 6 → 0회
    - `0xfffffffffffffff0`(-16) 12 → 0회
    - `0x10`(16) 22 → 0회
    - `0x12`(18) 7 → 4회
    - `0x14`(20) 2 → 0회
    - `0x15`(21) 1 → 0회
    - `0x18`(24) 2 → 0회
    - `0x19`(25) 3 → 0회
    - `0x1d`(29) 54 → 12회
    - `0x1e`(30) 10 → 0회
    - `0x20`(32) 20 → 0회
    - `0x21`(33) 1 → 0회
    - `0x22`(34) 1 → 0회
    - `0x25`(37) 2 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0xa0` 4 → 0회
    - `+0xc8` 2 → 0회
    - `+0xd0` 6 → 0회
    - `+0x288` 4 → 0회

### game-ai\src\path_finder.rs — `0x109a970` → `0xf41430`   **EDITED**

- 크기 1200 → 1148 B · 명령 312 → 286
- ★**생긴 소스 행**: free_dist.rs:121:12
- 상수 변화 73종:
    - `0x10`(16) 2 → 4회
    - `0x11`(17) 1 → 0회
    - `0x18`(24) 2 → 1회
    - `0x1d`(29) 5 → 8회
    - `0x1e`(30) 0 → 4회
    - `0x58`(88) 2 → 0회
    - `0xc4`(196) 1 → 0회
    - `0xf0`(240) 1 → 0회
    - `0x108`(264) 0 → 2회
    - `0x384`(900) 0 → 4회
    - `0x6978`(27000) 0 → 1회
    - `0x140f41580`(5384705408) 0 → 1회
    - `0x140f41610`(5384705552) 0 → 4회
    - `0x140f41612`(5384705554) 0 → 2회
    - `0x140f416b0`(5384705712) 0 → 3회
    - `0x140f416f0`(5384705776) 0 → 2회
    - `0x140f416f9`(5384705785) 0 → 1회
    - `0x140f41750`(5384705872) 0 → 3회

### game-ai\src\path_finder.rs — `0x1085bd0` → `0x1176de0`   **EDITED**

- 크기 1906 → 2013 B · 명령 394 → 506
- ★**생긴 소스 행**: path_finder.rs:379:20, path_finder.rs:380:40, path_finder.rs:436:42, path_finder.rs:456:29
- 상수 변화 112종:
    - `0xffffffffffffec00`(-5120) 1 → 0회
    - `0xfffffffffffffec8`(-312) 1 → 0회
    - `0x10`(16) 1 → 0회
    - `0x12`(18) 0 → 4회
    - `0x1d`(29) 0 → 12회
    - `0x1e`(30) 2 → 0회
    - `0x20`(32) 4 → 0회
    - `0x3c`(60) 2 → 0회
    - `0x3f`(63) 0 → 1회
    - `0x45`(69) 0 → 4회
    - `0x46`(70) 0 → 8회
    - `0x47`(71) 0 → 2회
    - `0x64`(100) 1 → 0회
    - `0xc8`(200) 0 → 2회
    - `0x138`(312) 1 → 0회
    - `0x188`(392) 2 → 0회
    - `0x210`(528) 1 → 0회
    - `0x278`(632) 2 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x40` 1 → 0회
    - `+0x100` 1 → 0회
    - `+0x208` 1 → 0회
    - `+0x228` 1 → 0회

### game-ai\src\path_finder.rs — `0x108da70` → `0x11913c0`   **EDITED**

- 크기 472 → 361 B · 명령 110 → 101
- ★**생긴 소스 행**: path_finder.rs:550:14, path_finder.rs:570:12
- 상수 변화 26종:
    - `0x10`(16) 0 → 1회
    - `0x28`(40) 0 → 2회
    - `0x45`(69) 0 → 2회
    - `0x46`(70) 0 → 5회
    - `0x47`(71) 0 → 1회
    - `0x88`(136) 2 → 0회
    - `0x210`(528) 1 → 0회
    - `0x3d0900`(4000000) 0 → 1회
    - `0x14108db16`(5386066710) 1 → 0회
    - `0x14108db1d`(5386066717) 1 → 0회
    - `0x14108db69`(5386066793) 1 → 0회
    - `0x14108dbcd`(5386066893) 1 → 0회
    - `0x14108dbd4`(5386066900) 1 → 0회
    - `0x14108dc21`(5386066977) 1 → 0회
    - `0x14108dc35`(5386066997) 1 → 0회
    - `0x141179dc0`(5387034048) 1 → 0회
    - `0x141191473`(5387129971) 0 → 1회
    - `0x141191477`(5387129975) 0 → 1회

### game-ai\src\path_finder.rs — `0x108e020` → `0x1178700`   **EDITED**

- 크기 2304 → 2116 B · 명령 401 → 529
- ★**생긴 소스 행**: path_finder.rs:379:20, path_finder.rs:380:40, path_finder.rs:436:42, path_finder.rs:456:29
- 상수 변화 103종:
    - `0xfffffffffffffff0`(-16) 1 → 0회
    - `0x10`(16) 1 → 0회
    - `0x12`(18) 0 → 4회
    - `0x1d`(29) 0 → 12회
    - `0x2b`(43) 2 → 0회
    - `0x3f`(63) 0 → 1회
    - `0x45`(69) 0 → 4회
    - `0x46`(70) 0 → 8회
    - `0x47`(71) 0 → 2회
    - `0x64`(100) 1 → 0회
    - `0xf8`(248) 0 → 2회
    - `0x120`(288) 1 → 0회
    - `0x210`(528) 1 → 0회
    - `0x2a8`(680) 3 → 0회
    - `0x3d08`(15624) 0 → 4회
    - `0x3d09`(15625) 0 → 1회
    - `0x3e80`(16000) 2 → 0회
    - `0x4e20`(20000) 2 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x2b8` 1 → 0회

### game-ai\src\path_finder.rs — `0x1088a40` → `0x1177600`   **EDITED**

- 크기 894 → 2013 B · 명령 176 → 506
- ★**생긴 소스 행**: path_finder.rs:379:20, path_finder.rs:380:40, path_finder.rs:436:42, path_finder.rs:456:29
- 상수 변화 79종:
    - `0x12`(18) 0 → 4회
    - `0x1d`(29) 0 → 12회
    - `0x3f`(63) 0 → 1회
    - `0x45`(69) 0 → 4회
    - `0x46`(70) 0 → 8회
    - `0x47`(71) 0 → 2회
    - `0xc8`(200) 0 → 2회
    - `0x210`(528) 1 → 0회
    - `0x238`(568) 1 → 0회
    - `0x239`(569) 1 → 0회
    - `0x240`(576) 3 → 0회
    - `0x508`(1288) 2 → 0회
    - `0x3d08`(15624) 0 → 4회
    - `0x3d09`(15625) 0 → 1회
    - `0x7d00`(32000) 2 → 0회
    - `0x35a4e9`(3515625) 0 → 1회
    - `0x8954401`(144000001) 0 → 1회
    - `0x3b9aca00`(1000000000) 0 → 1회

### game-ai\src\path_finder.rs — `0x108dda0` → `0x1178f90`   **EDITED**

- 크기 630 → 2013 B · 명령 130 → 506
- ★**생긴 소스 행**: path_finder.rs:379:20, path_finder.rs:380:40, path_finder.rs:436:42, path_finder.rs:456:29
- 상수 변화 68종:
    - `0x12`(18) 0 → 4회
    - `0x1d`(29) 0 → 12회
    - `0x3f`(63) 0 → 1회
    - `0x45`(69) 0 → 4회
    - `0x46`(70) 0 → 8회
    - `0x47`(71) 0 → 2회
    - `0xc8`(200) 0 → 2회
    - `0xe8`(232) 2 → 0회
    - `0x3d08`(15624) 0 → 4회
    - `0x3d09`(15625) 0 → 1회
    - `0x35a4e9`(3515625) 0 → 1회
    - `0x8954401`(144000001) 0 → 1회
    - `0x3b9aca00`(1000000000) 0 → 1회
    - `0xf4240000`(4096000000) 0 → 1회
    - `0xffffffff`(4294967295) 0 → 1회
    - `0x14102b7d0`(5385664464) 0 → 1회
    - `0x14108de55`(5386067541) 1 → 0회
    - `0x14108de5c`(5386067548) 1 → 0회

### game-ai\src\path_finder.rs — `0x108ef60` → `0x1180e40`   **EDITED**

- 크기 493 → 2850 B · 명령 122 → 628
- ★**생긴 소스 행**: free_dist.rs:113:11, path_finder.rs:146:14, path_finder.rs:294:43
- 상수 변화 93종:
    - `0xffffffffffffffd8`(-40) 0 → 1회
    - `0x10`(16) 0 → 5회
    - `0x18`(24) 0 → 1회
    - `0x1d`(29) 0 → 17회
    - `0x28`(40) 2 → 0회
    - `0x2b`(43) 1 → 0회
    - `0x30`(48) 0 → 1회
    - `0x40`(64) 0 → 2회
    - `0x46`(70) 0 → 10회
    - `0x47`(71) 0 → 2회
    - `0x64`(100) 5 → 4회
    - `0x384`(900) 0 → 1회
    - `0x460`(1120) 0 → 1회
    - `0x598`(1432) 0 → 2회
    - `0xbb8`(3000) 1 → 0회
    - `0x1018`(4120) 1 → 0회
    - `0x3e80`(16000) 0 → 2회
    - `0x7d00`(32000) 0 → 2회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0xf8` 1 → 0회
    - `+0x220` 1 → 0회

### game-ai\src\path_finder.rs — `0x1084c80` → `0xfdf330`   **EDITED**

- 크기 3907 → 2669 B · 명령 793 → 555
- ★**사라진 소스 행**: path_finder.rs:990:18
- ★**생긴 소스 행**: local.rs:428:25, path_finder.rs:1003:20, path_finder.rs:1009:19, path_finder.rs:1013:31, path_finder.rs:1023:7
- 상수 변화 144종:
    - `0x94d049bb133111eb`(-7723592293110705685) 1 → 0회
    - `0x9e3779b97f4a7c15`(-7046029254386353131) 1 → 0회
    - `0xbf58476d1ce4e5b9`(-4658895280553007687) 1 → 0회
    - `0xdaa66d2c7ddf743f`(-2691343689449507777) 1 → 0회
    - `0xfffffffffffb6c1f`(-300001) 2 → 0회
    - `0xfffffffffffffc18`(-1000) 2 → 0회
    - `0xfffffffffffffff0`(-16) 6 → 0회
    - `0x10`(16) 6 → 10회
    - `0x18`(24) 0 → 5회
    - `0x1b`(27) 3 → 0회
    - `0x1e`(30) 3 → 0회
    - `0x1f`(31) 3 → 0회
    - `0x20`(32) 5 → 0회
    - `0x28`(40) 2 → 0회
    - `0x2b`(43) 1 → 0회
    - `0x3c`(60) 2 → 0회
    - `0x64`(100) 3 → 0회
    - `0x78`(120) 1 → 3회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x28` 1 → 0회
    - `+0xf8` 1 → 0회
    - `+0x168` 1 → 0회
    - `+0x2b0` 3 → 0회
    - `+0x2b8` 3 → 0회

### game-ai\src\plan\big_plan\active_recall.rs — `0x11bed70` → `0x1241aa0`   **EDITED**

- 크기 545 → 746 B · 명령 127 → 171
- ★**사라진 소스 행**: active_recall.rs:26:17, active_recall.rs:26:95
- ★**생긴 소스 행**: ai_utils.rs:22:3, active_recall.rs:26:43
- 상수 변화 42종:
    - `0xa8`(168) 0 → 2회
    - `0xb8`(184) 2 → 0회
    - `0xfe`(254) 0 → 1회
    - `0x141120780`(5386667904) 1 → 0회
    - `0x141124b00`(5386685184) 1 → 0회
    - `0x141166d30`(5386956080) 1 → 0회
    - `0x141195a80`(5387147904) 0 → 1회
    - `0x141197730`(5387155248) 0 → 1회
    - `0x141199130`(5387161904) 0 → 1회
    - `0x14119d1b0`(5387178416) 0 → 1회
    - `0x1411beddc`(5387316700) 4 → 0회
    - `0x1411bee63`(5387316835) 1 → 0회
    - `0x1411beec9`(5387316937) 1 → 0회
    - `0x1411beedb`(5387316955) 1 → 0회
    - `0x1411bef06`(5387316998) 1 → 0회
    - `0x1411bef0c`(5387317004) 1 → 0회
    - `0x1411bef0e`(5387317006) 2 → 0회
    - `0x1411bef38`(5387317048) 2 → 0회

### game-ai\src\plan\big_plan\attack_nexus.rs — `0x10b2ba0` → `0x10a88e0`   **EDITED**

- 크기 388 → 388 B · 명령 93 → 93
- ★**사라진 소스 행**: attack_nexus.rs:33:17, attack_nexus.rs:33:95
- ★**생긴 소스 행**: ai_utils.rs:22:3, attack_nexus.rs:33:43
- 상수 변화 20종:
    - `0x1410a89a4`(5386176932) 0 → 5회
    - `0x1410a89c6`(5386176966) 0 → 1회
    - `0x1410a89f7`(5386177015) 0 → 2회
    - `0x1410a8a26`(5386177062) 0 → 3회
    - `0x1410a8a3a`(5386177082) 0 → 1회
    - `0x1410a8a40`(5386177088) 0 → 1회
    - `0x1410a8a4e`(5386177102) 0 → 1회
    - `0x1410b2c64`(5386218596) 5 → 0회
    - `0x1410b2c86`(5386218630) 1 → 0회
    - `0x1410b2cb7`(5386218679) 2 → 0회
    - `0x1410b2ce6`(5386218726) 3 → 0회
    - `0x1410b2cfa`(5386218746) 1 → 0회
    - `0x1410b2d00`(5386218752) 1 → 0회
    - `0x1410b2d0e`(5386218766) 1 → 0회
    - `0x14111f5f0`(5386663408) 1 → 0회
    - `0x1412101a0`(5387649440) 0 → 1회
    - `0x144495800`(5440624640) 1 → 0회
    - `0x1444958a3`(5440624803) 1 → 0회

### game-ai\src\plan\big_plan\death_battle.rs — `0x1140e80` → `0x11b62a0`   **EDITED**

- 크기 954 → 887 B · 명령 217 → 219
- ★**사라진 소스 행**: death_battle.rs:1340:57
- ★**생긴 소스 행**: ai_utils.rs:22:3, death_battle.rs:570:43, death_battle.rs:583:56
- 상수 변화 62종:
    - `0xfffffffffffffff0`(-16) 1 → 0회
    - `0x17`(23) 1 → 0회
    - `0x64`(100) 2 → 0회
    - `0xff`(255) 0 → 1회
    - `0x120`(288) 1 → 0회
    - `0x9502f8`(9765624) 0 → 1회
    - `0x9502f9`(9765625) 0 → 1회
    - `0x53d1ac0`(87890624) 0 → 1회
    - `0x72656469`(1919247465) 1 → 0회
    - `0x1410579f0`(5385845232) 0 → 1회
    - `0x141140f50`(5386800976) 2 → 0회
    - `0x141140f5c`(5386800988) 1 → 0회
    - `0x141140f8c`(5386801036) 1 → 0회
    - `0x141140f8e`(5386801038) 4 → 0회
    - `0x141141023`(5386801187) 1 → 0회
    - `0x14114102a`(5386801194) 1 → 0회
    - `0x14114105d`(5386801245) 1 → 0회
    - `0x141141064`(5386801252) 1 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x2b8` 1 → 0회

### game-ai\src\plan\big_plan\defense_nexus.rs — `0x1011da0` → `0x1046350`   **EDITED**

- 크기 836 → 836 B · 명령 216 → 216
- ★**사라진 소스 행**: defense_nexus.rs:35:17, defense_nexus.rs:35:95
- ★**생긴 소스 행**: ai_utils.rs:22:3, defense_nexus.rs:35:43
- 상수 변화 50종:
    - `0x141011e46`(5385559622) 3 → 0회
    - `0x141011f1c`(5385559836) 2 → 0회
    - `0x141011f50`(5385559888) 1 → 0회
    - `0x141011f5b`(5385559899) 1 → 0회
    - `0x141011f77`(5385559927) 1 → 0회
    - `0x141011f99`(5385559961) 1 → 0회
    - `0x141011fa3`(5385559971) 1 → 0회
    - `0x141011fbc`(5385559996) 1 → 0회
    - `0x14101200f`(5385560079) 1 → 0회
    - `0x141012019`(5385560089) 1 → 0회
    - `0x141012028`(5385560104) 3 → 0회
    - `0x141012064`(5385560164) 3 → 0회
    - `0x14101207a`(5385560186) 4 → 0회
    - `0x141012091`(5385560209) 1 → 0회
    - `0x14101209f`(5385560223) 1 → 0회
    - `0x1410120ad`(5385560237) 1 → 0회
    - `0x1410120bb`(5385560251) 1 → 0회
    - `0x1410120d1`(5385560273) 1 → 0회

### game-ai\src\plan\big_plan\defense_nexus.rs — `0x1015d80` → `0x105b1c0`   **EDITED**

- 크기 367 → 367 B · 명령 103 → 103
- ★**사라진 소스 행**: defense_nexus.rs:107:21
- ★**생긴 소스 행**: defense_nexus.rs:106:21
- 상수 변화 28종:
    - `0x141015280`(5385572992) 1 → 0회
    - `0x141015de5`(5385575909) 1 → 0회
    - `0x141015def`(5385575919) 1 → 0회
    - `0x141015dfe`(5385575934) 3 → 0회
    - `0x141015e42`(5385576002) 2 → 0회
    - `0x141015e46`(5385576006) 1 → 0회
    - `0x141015e4d`(5385576013) 1 → 0회
    - `0x141015eb8`(5385576120) 1 → 0회
    - `0x141015ebf`(5385576127) 2 → 0회
    - `0x141015ecb`(5385576139) 1 → 0회
    - `0x141015ee1`(5385576161) 1 → 0회
    - `0x141019d10`(5385592080) 2 → 0회
    - `0x14105ac00`(5385858048) 0 → 1회
    - `0x14105b225`(5385859621) 0 → 1회
    - `0x14105b22f`(5385859631) 0 → 1회
    - `0x14105b23e`(5385859646) 0 → 3회
    - `0x14105b282`(5385859714) 0 → 2회
    - `0x14105b286`(5385859718) 0 → 1회

### game-ai\src\plan\big_plan\defense_nexus.rs — `0x10137d0` → `0x10594b0`   **EDITED**

- 크기 2468 → 2304 B · 명령 570 → 558
- ★**사라진 소스 행**: defense_nexus.rs:856:50
- ★**생긴 소스 행**: defense_nexus.rs:889:50
- 상수 변화 102종:
    - `0x30`(48) 1 → 0회
    - `0x70`(112) 0 → 1회
    - `0x80`(128) 1 → 0회
    - `0xc0`(192) 1 → 0회
    - `0xf0`(240) 0 → 1회
    - `0x128`(296) 0 → 2회
    - `0x130`(304) 0 → 1회
    - `0x138`(312) 2 → 0회
    - `0x140`(320) 1 → 0회
    - `0x1d0`(464) 0 → 1회
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140ffa090`(5385461904) 0 → 1회
    - `0x1410138c5`(5385566405) 1 → 0회
    - `0x1410138c8`(5385566408) 3 → 0회
    - `0x141013973`(5385566579) 4 → 0회
    - `0x141013a20`(5385566752) 4 → 0회
    - `0x141013a2c`(5385566764) 1 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0xf8` 0 → 1회

### game-ai\src\plan\big_plan\defense_nexus.rs — `0x1015280` → `0x105ac00`   **EDITED**

- 크기 2732 → 1380 B · 명령 598 → 320
- ★**사라진 소스 행**: defense_nexus.rs:139:12, defense_nexus.rs:156:35, defense_nexus.rs:161:21
- ★**생긴 소스 행**: ai_utils.rs:22:3
- 상수 변화 81종:
    - `0x10`(16) 4 → 3회
    - `0x98`(152) 0 → 2회
    - `0xb8`(184) 2 → 0회
    - `0x140`(320) 1 → 0회
    - `0x210`(528) 3 → 0회
    - `0x2d8`(728) 0 → 2회
    - `0x1410152e7`(5385573095) 1 → 0회
    - `0x141015376`(5385573238) 5 → 0회
    - `0x1410154c0`(5385573568) 1 → 0회
    - `0x141015503`(5385573635) 3 → 0회
    - `0x141015590`(5385573776) 1 → 0회
    - `0x1410155d3`(5385573843) 1 → 0회
    - `0x1410155df`(5385573855) 3 → 0회
    - `0x141015660`(5385573984) 1 → 0회
    - `0x1410156a3`(5385574051) 3 → 0회
    - `0x141015720`(5385574176) 1 → 0회
    - `0x141015763`(5385574243) 3 → 0회
    - `0x1410157f0`(5385574384) 1 → 0회

### game-ai\src\plan\big_plan\defense_nexus.rs — `0x1019590` → `0x105aa20`   **EDITED**

- 크기 1176 → 471 B · 명령 256 → 130
- ★**생긴 소스 행**: defense_nexus.rs:182:35
- 상수 변화 36종:
    - `0x10`(16) 0 → 1회
    - `0x28`(40) 0 → 2회
    - `0x58`(88) 2 → 0회
    - `0x140`(320) 1 → 0회
    - `0x1d0`(464) 0 → 1회
    - `0x2d8`(728) 0 → 1회
    - `0x140fe0040`(5385355328) 0 → 1회
    - `0x141019670`(5385590384) 1 → 0회
    - `0x1410196b3`(5385590451) 4 → 0회
    - `0x141019750`(5385590608) 1 → 0회
    - `0x14101978f`(5385590671) 4 → 0회
    - `0x141019820`(5385590816) 1 → 0회
    - `0x14101985f`(5385590879) 4 → 0회
    - `0x1410198f0`(5385591024) 1 → 0회
    - `0x14101992a`(5385591082) 3 → 0회
    - `0x141019932`(5385591090) 4 → 0회
    - `0x1410199c0`(5385591232) 1 → 0회
    - `0x141019a00`(5385591296) 4 → 0회

### game-ai\src\plan\big_plan\defense_nexus.rs — `0x1013670` → `0x105ef30`   **EDITED**

- 크기 350 → 330 B · 명령 102 → 95
- ★**사라진 소스 행**: defense_nexus.rs:409:18
- ★**생긴 소스 행**: defense_nexus.rs:335:21
- 상수 변화 29종:
    - `0x10`(16) 1 → 0회
    - `0x18`(24) 1 → 0회
    - `0x20`(32) 1 → 0회
    - `0x28`(40) 1 → 2회
    - `0x30`(48) 1 → 0회
    - `0x38`(56) 2 → 0회
    - `0x40`(64) 3 → 0회
    - `0x1d0`(464) 0 → 1회
    - `0x2d8`(728) 0 → 1회
    - `0x141012470`(5385561200) 1 → 0회
    - `0x1410136e0`(5385565920) 1 → 0회
    - `0x141013724`(5385565988) 1 → 0회
    - `0x141013726`(5385565990) 2 → 0회
    - `0x14101372e`(5385565998) 1 → 0회
    - `0x141013743`(5385566019) 6 → 0회
    - `0x141013745`(5385566021) 16 → 0회
    - `0x14101376e`(5385566062) 1 → 0회
    - `0x1410137bb`(5385566139) 1 → 0회

### game-ai\src\plan\big_plan\epic.rs — `0x1117f70` → `0x11ceba0`   **EDITED**

- 크기 799 → 903 B · 명령 192 → 200
- ★**사라진 소스 행**: epic.rs:222:9
- ★**생긴 소스 행**: ai_utils.rs:22:3, epic.rs:31:41
- 상수 변화 61종:
    - `0x10`(16) 1 → 0회
    - `0x50`(80) 2 → 0회
    - `0xf9`(249) 0 → 1회
    - `0xfa`(250) 0 → 1회
    - `0xff`(255) 2 → 0회
    - `0x101`(257) 1 → 0회
    - `0x1a1`(417) 1 → 0회
    - `0x210`(528) 1 → 0회
    - `0x518`(1304) 0 → 1회
    - `0x588`(1416) 0 → 2회
    - `0x249f0`(150000) 0 → 3회
    - `0x140012920`(5368785184) 0 → 1회
    - `0x141118000`(5386633216) 1 → 0회
    - `0x141118025`(5386633253) 1 → 0회
    - `0x141118067`(5386633319) 1 → 0회
    - `0x14111808e`(5386633358) 4 → 0회
    - `0x1411180c8`(5386633416) 1 → 0회
    - `0x1411180df`(5386633439) 1 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0xe8` 1 → 0회
    - `+0x108` 1 → 0회

### game-ai\src\plan\big_plan\epic\hunt_and_poke.rs — `0x129e290` → `0x1208b50`   **EDITED**

- 크기 543 → 1279 B · 명령 134 → 278
- ★**사라진 소스 행**: hunt_and_poke.rs:235:65
- ★**생긴 소스 행**: ai_utils.rs:22:3, hunt_and_poke.rs:32:43
- 상수 변화 65종:
    - `0x8000000000000000`(-9223372036854775808) 0 → 1회
    - `0x8000000000000003`(-9223372036854775805) 0 → 2회
    - `0x8000000000000008`(-9223372036854775800) 0 → 1회
    - `0x8000000000000009`(-9223372036854775799) 0 → 1회
    - `0x800000000000000a`(-9223372036854775798) 0 → 1회
    - `0x8000000000000010`(-9223372036854775792) 0 → 2회
    - `0x18`(24) 0 → 1회
    - `0x28`(40) 1 → 0회
    - `0x30`(48) 2 → 0회
    - `0x78`(120) 0 → 2회
    - `0x1eb`(491) 0 → 1회
    - `0x2bf20`(180000) 1 → 0회
    - `0x140f5f8c0`(5384829120) 0 → 1회
    - `0x1410297e0`(5385656288) 0 → 1회
    - `0x1411286f0`(5386700528) 1 → 0회
    - `0x1411dd820`(5387442208) 0 → 1회
    - `0x1411f4b10`(5387537168) 0 → 1회
    - `0x1411f7f30`(5387550512) 0 → 2회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x40` 2 → 1회
    - `+0xe8` 0 → 1회
    - `+0x100` 1 → 0회
    - `+0x108` 0 → 1회

### game-ai\src\plan\big_plan\fight_model.rs — `0x1222c10` → `0x1052700`   **EDITED**

- 크기 1470 → 1448 B · 명령 309 → 310
- ★**사라진 소스 행**: fight_model.rs:2576:6
- ★**생긴 소스 행**: ai_utils.rs:22:3
- 상수 변화 42종:
    - `0x14104cff0`(5385801712) 0 → 1회
    - `0x14105280e`(5385824270) 0 → 3회
    - `0x14105281c`(5385824284) 0 → 3회
    - `0x141052830`(5385824304) 0 → 7회
    - `0x141052841`(5385824321) 0 → 1회
    - `0x141052870`(5385824368) 0 → 1회
    - `0x1410528c0`(5385824448) 0 → 3회
    - `0x141052940`(5385824576) 0 → 5회
    - `0x141052970`(5385824624) 0 → 1회
    - `0x1410529c0`(5385824704) 0 → 3회
    - `0x141052a30`(5385824816) 0 → 5회
    - `0x141052aa3`(5385824931) 0 → 1회
    - `0x141052b12`(5385825042) 0 → 1회
    - `0x141052b58`(5385825112) 0 → 3회
    - `0x141052c22`(5385825314) 0 → 1회
    - `0x141052c3a`(5385825338) 0 → 1회
    - `0x141052c50`(5385825360) 0 → 2회
    - `0x141052c66`(5385825382) 0 → 1회

### game-ai\src\plan\big_plan\fight_model.rs — `0x1227500` → `0x1056fb0`   **EDITED**

- 크기 2506 → 2616 B · 명령 615 → 648
- ★**사라진 소스 행**: fight_model.rs:2225:21
- ★**생긴 소스 행**: ai_utils.rs:22:3
- 상수 변화 108종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140f4e9d0`(5384759760) 1 → 0회
    - `0x140f7d130`(5384950064) 0 → 1회
    - `0x140f7e410`(5384954896) 0 → 1회
    - `0x14104d590`(5385803152) 0 → 1회
    - `0x141057099`(5385842841) 0 → 1회
    - `0x14105716c`(5385843052) 0 → 4회
    - `0x14105716e`(5385843054) 0 → 2회
    - `0x141057182`(5385843074) 0 → 7회
    - `0x141057254`(5385843284) 0 → 1회
    - `0x141057260`(5385843296) 0 → 1회
    - `0x14105726c`(5385843308) 0 → 1회
    - `0x14105732c`(5385843500) 0 → 1회
    - `0x14105733c`(5385843516) 0 → 1회
    - `0x14105738a`(5385843594) 0 → 1회
    - `0x1410573d3`(5385843667) 0 → 1회
    - `0x14105741c`(5385843740) 0 → 1회

### game-ai\src\plan\big_plan\fight_model.rs — `0x12206a0` → `0x104fd50`   **EDITED**

- 크기 4302 → 5361 B · 명령 802 → 1059
- ★**사라진 소스 행**: fight_model.rs:237:14, fight_model.rs:242:14
- ★**생긴 소스 행**: fight_model.rs:240:14, fight_model.rs:245:14
- 상수 변화 211종:
    - `0x3f`(63) 0 → 9회
    - `0xff`(255) 0 → 6회
    - `0x202`(514) 0 → 1회
    - `0x3c8`(968) 2 → 0회
    - `0x3e8`(1000) 1 → 3회
    - `0x140f482d0`(5384733392) 1 → 0회
    - `0x140fec780`(5385406336) 0 → 1회
    - `0x141047240`(5385777728) 0 → 1회
    - `0x14104fe04`(5385813508) 0 → 1회
    - `0x14104fe09`(5385813513) 0 → 1회
    - `0x14104ff0b`(5385813771) 0 → 1회
    - `0x14104ff2a`(5385813802) 0 → 1회
    - `0x14104ff4e`(5385813838) 0 → 1회
    - `0x14104ffd0`(5385813968) 0 → 2회
    - `0x14104ffd4`(5385813972) 0 → 1회
    - `0x14105003a`(5385814074) 0 → 3회
    - `0x14105004b`(5385814091) 0 → 2회
    - `0x141050071`(5385814129) 0 → 1회

### game-ai\src\plan\big_plan\fight_model.rs — `0x126c0e0` → `0xfdd990`   **EDITED**

- 크기 578 → 575 B · 명령 134 → 133
- ★**사라진 소스 행**: fight_model.rs:1595:23, fight_model.rs:1596:24, fight_model.rs:1600:9
- ★**생긴 소스 행**: fight_model.rs:610:19, fight_model.rs:611:20, fight_model.rs:615:5
- 상수 변화 40종:
    - `0x1748`(5960) 5 → 0회
    - `0x1780`(6016) 2 → 0회
    - `0x1898`(6296) 0 → 5회
    - `0x18d0`(6352) 0 → 2회
    - `0x5d20`(23840) 1 → 0회
    - `0x6260`(25184) 0 → 1회
    - `0x140fdda10`(5385345552) 0 → 2회
    - `0x140fdda19`(5385345561) 0 → 1회
    - `0x140fdda5f`(5385345631) 0 → 1회
    - `0x140fddb3e`(5385345854) 0 → 2회
    - `0x140fddb45`(5385345861) 0 → 11회
    - `0x140fddb58`(5385345880) 0 → 1회
    - `0x140fddb88`(5385345928) 0 → 1회
    - `0x140fddb96`(5385345942) 0 → 1회
    - `0x140fddba4`(5385345956) 0 → 1회
    - `0x140fddbb8`(5385345976) 0 → 1회
    - `0x140fddbcd`(5385345997) 0 → 1회
    - `0x1410466a0`(5385774752) 0 → 1회

### game-ai\src\plan\big_plan\fight_model.rs — `0x11fa8e0` → `0x10466a0`   **EDITED**

- 크기 1835 → 456 B · 명령 441 → 106
- ★**사라진 소스 행**: fight_model.rs:95:95
- ★**생긴 소스 행**: fight_model.rs:574:51
- 상수 변화 62종:
    - `0xfffffffffff25400`(-896000) 4 → 0회
    - `0xfffffffffffffff0`(-16) 1 → 0회
    - `0x18`(24) 0 → 1회
    - `0x20`(32) 0 → 1회
    - `0x30`(48) 0 → 1회
    - `0x31`(49) 1 → 0회
    - `0x38`(56) 0 → 2회
    - `0x78`(120) 2 → 0회
    - `0x108`(264) 2 → 0회
    - `0x210`(528) 1 → 0회
    - `0x3b6`(950) 1 → 0회
    - `0x4b0`(1200) 1 → 0회
    - `0x1018`(4120) 1 → 0회
    - `0xfa01`(64001) 8 → 0회
    - `0x27101`(160001) 8 → 0회
    - `0x3b9aca00`(1000000000) 1 → 0회
    - `0xffffffff`(4294967295) 1 → 0회
    - `0x141046714`(5385774868) 0 → 10회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x20` 1 → 0회
    - `+0x28` 3 → 0회
    - `+0x30` 2 → 0회
    - `+0xf8` 2 → 0회
    - `+0x168` 2 → 0회

### game-ai\src\plan\big_plan\fight_model.rs — `0x11f7870` → `0x10489c0`   **EDITED**

- 크기 821 → 4043 B · 명령 201 → 753
- ★**사라진 소스 행**: fight_model.rs:1273:77
- ★**생긴 소스 행**: fight_model.rs:608:84
- 상수 변화 107종:
    - `0xfffffffffffffff0`(-16) 1 → 0회
    - `0x10`(16) 2 → 1회
    - `0x18`(24) 0 → 3회
    - `0x20`(32) 0 → 1회
    - `0x32`(50) 0 → 1회
    - `0x40`(64) 0 → 1회
    - `0x64`(100) 0 → 2회
    - `0x78`(120) 2 → 0회
    - `0x80`(128) 0 → 1회
    - `0x3e0`(992) 0 → 1회
    - `0x3e8`(1000) 0 → 1회
    - `0x1c70`(7280) 0 → 1회
    - `0x1e88`(7816) 0 → 2회
    - `0x3b9aca00`(1000000000) 0 → 1회
    - `0xffffffff`(4294967295) 0 → 1회
    - `0x140fdd7a0`(5385344928) 0 → 1회
    - `0x140fdd990`(5385345424) 0 → 1회
    - `0x140fddc00`(5385346048) 0 → 1회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x40` 0 → 1회
    - `+0xf8` 2 → 0회

### game-ai\src\plan\big_plan\fight_model.rs — `0x1236300` → `0x1047360`   **EDITED**

- 크기 308 → 302 B · 명령 76 → 70
- ★**사라진 소스 행**: fight_model.rs:2576:6
- ★**생긴 소스 행**: fight_model.rs:1317:8
- 상수 변화 24종:
    - `0xfffffffffff25400`(-896000) 2 → 0회
    - `0x28`(40) 0 → 3회
    - `0x30`(48) 2 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x1018`(4120) 0 → 1회
    - `0xfa01`(64001) 4 → 0회
    - `0x27101`(160001) 4 → 0회
    - `0x1410473c4`(5385778116) 0 → 4회
    - `0x1410473ed`(5385778157) 0 → 3회
    - `0x141047416`(5385778198) 0 → 3회
    - `0x14104743f`(5385778239) 0 → 3회
    - `0x14104746a`(5385778282) 0 → 4회
    - `0x14104746f`(5385778287) 0 → 2회
    - `0x141047474`(5385778292) 0 → 2회
    - `0x14104747b`(5385778299) 0 → 1회
    - `0x141216a60`(5387676256) 1 → 0회
    - `0x141236362`(5387805538) 2 → 0회
    - `0x1412363d4`(5387805652) 1 → 0회

### game-ai\src\plan\big_plan\line_gank\ganker.rs — `0x1079340` → `0x127e390`   **EDITED**

- 크기 1837 → 1837 B · 명령 383 → 383
- ★**사라진 소스 행**: ganker.rs:103:23
- ★**생긴 소스 행**: ai_utils.rs:22:3
- 상수 변화 64종:
    - `0x140f9c0d0`(5385076944) 1 → 0회
    - `0x140f9c410`(5385077776) 1 → 0회
    - `0x141079420`(5385983008) 2 → 0회
    - `0x141079489`(5385983113) 1 → 0회
    - `0x14107949e`(5385983134) 1 → 0회
    - `0x1410794af`(5385983151) 1 → 0회
    - `0x141079630`(5385983536) 1 → 0회
    - `0x1410796d0`(5385983696) 1 → 0회
    - `0x141079740`(5385983808) 1 → 0회
    - `0x141079806`(5385984006) 4 → 0회
    - `0x14107982c`(5385984044) 1 → 0회
    - `0x14107984f`(5385984079) 1 → 0회
    - `0x141079872`(5385984114) 1 → 0회
    - `0x1410798d5`(5385984213) 10 → 0회
    - `0x1410798dc`(5385984220) 1 → 0회
    - `0x1410798f0`(5385984240) 1 → 0회
    - `0x1410798fe`(5385984254) 1 → 0회
    - `0x141079984`(5385984388) 3 → 0회

### game-ai\src\plan\big_plan\line_gank\ganker.rs — `0x125d330` → `0x12551f0`   **EDITED**

- 크기 624 → 624 B · 명령 107 → 107
- ★**사라진 소스 행**: ganker.rs:841:19, ganker.rs:841:97
- ★**생긴 소스 행**: ai_utils.rs:22:3, ganker.rs:875:45
- 상수 변화 22종:
    - `0x1412552b8`(5387932344) 0 → 1회
    - `0x141255324`(5387932452) 0 → 1회
    - `0x141255390`(5387932560) 0 → 1회
    - `0x1412553cf`(5387932623) 0 → 1회
    - `0x1412553dc`(5387932636) 0 → 1회
    - `0x14125541b`(5387932699) 0 → 1회
    - `0x141255426`(5387932710) 0 → 2회
    - `0x14125543f`(5387932735) 0 → 1회
    - `0x14125544d`(5387932749) 0 → 1회
    - `0x14125d3f8`(5387965432) 1 → 0회
    - `0x14125d464`(5387965540) 1 → 0회
    - `0x14125d4d0`(5387965648) 1 → 0회
    - `0x14125d50f`(5387965711) 1 → 0회
    - `0x14125d51c`(5387965724) 1 → 0회
    - `0x14125d55b`(5387965787) 1 → 0회
    - `0x14125d566`(5387965798) 2 → 0회
    - `0x14125d57f`(5387965823) 1 → 0회
    - `0x14125d58d`(5387965837) 1 → 0회

### game-ai\src\plan\big_plan\line_gank\ganker.rs — `0x1264c50` → `0x125c710`   **EDITED**

- 크기 265 → 265 B · 명령 63 → 63
- ★**사라진 소스 행**: ganker.rs:384:45, ganker.rs:384:98
- ★**생긴 소스 행**: ganker.rs:437:43, ganker.rs:437:95
- 상수 변화 14종:
    - `0x14125c7d6`(5387962326) 0 → 1회
    - `0x14125c7db`(5387962331) 0 → 1회
    - `0x14125c7e2`(5387962338) 0 → 1회
    - `0x14125c7f0`(5387962352) 0 → 1회
    - `0x14125c803`(5387962371) 0 → 1회
    - `0x141264d16`(5387996438) 1 → 0회
    - `0x141264d1b`(5387996443) 1 → 0회
    - `0x141264d22`(5387996450) 1 → 0회
    - `0x141264d30`(5387996464) 1 → 0회
    - `0x141264d43`(5387996483) 1 → 0회
    - `0x144495800`(5440624640) 1 → 0회
    - `0x1444958a3`(5440624803) 2 → 0회
    - `0x1446286b0`(5442274992) 0 → 1회
    - `0x144628753`(5442275155) 0 → 2회

### game-ai\src\plan\big_plan\line_gank\ganker.rs — `0x1247a00` → `0x1243b30`   **EDITED**

- 크기 17577 → 14695 B · 명령 3603 → 3008
- ★**사라진 소스 행**: ganker.rs:268:19, ganker.rs:268:97, ganker.rs:289:13, ganker.rs:296:13, ganker.rs:318:18, ganker.rs:348:95, ganker.rs:398:15, ganker.rs:398:68, ganker.rs:404:9, ganker.rs:449:57, ganker.rs:567:7, ganker.rs:573:17, ganker.rs:573:95, ganker.rs:612:14
- ★**생긴 소스 행**: ai_utils.rs:22:3, ganker.rs:279:43, ganker.rs:300:9, ganker.rs:307:9, ganker.rs:365:43, ganker.rs:415:57, ganker.rs:451:13, ganker.rs:451:65, ganker.rs:457:7, ganker.rs:595:43
- 상수 변화 538종:
    - `0x10`(16) 11 → 9회
    - `0x18`(24) 4 → 2회
    - `0x20`(32) 23 → 15회
    - `0x27`(39) 5 → 2회
    - `0x28`(40) 25 → 17회
    - `0x64`(100) 18 → 12회
    - `0x78`(120) 18 → 12회
    - `0xb3`(179) 2 → 0회
    - `0xbf`(191) 9 → 0회
    - `0xc0`(192) 9 → 0회
    - `0xff`(255) 20 → 15회
    - `0x140`(320) 1 → 0회
    - `0x1d0`(464) 0 → 1회
    - `0x210`(528) 1 → 0회
    - `0x258`(600) 0 → 1회
    - `0x2d8`(728) 0 → 1회
    - `0x390`(912) 1 → 0회
    - `0x510`(1296) 0 → 5회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x20` 0 → 10회
    - `+0x28` 17 → 11회
    - `+0xf8` 20 → 14회
    - `+0x168` 17 → 11회
    - `+0xc20` 8 → 0회

### game-ai\src\plan\big_plan\line_gank\ganker.rs — `0x1264d60` → `0x1242d70`   **EDITED**

- 크기 361 → 3252 B · 명령 93 → 686
- ★**사라진 소스 행**: ganker.rs:391:96
- ★**생긴 소스 행**: ai_utils.rs:22:3
- 상수 변화 102종:
    - `0x18`(24) 0 → 1회
    - `0x1d`(29) 0 → 6회
    - `0x20`(32) 2 → 4회
    - `0x29`(41) 0 → 4회
    - `0x5f`(95) 0 → 1회
    - `0x64`(100) 0 → 2회
    - `0x78`(120) 1 → 0회
    - `0xf0`(240) 0 → 2회
    - `0x1c8`(456) 0 → 2회
    - `0x1d0`(464) 0 → 1회
    - `0x20b`(523) 0 → 1회
    - `0x278`(632) 0 → 1회
    - `0x288`(648) 0 → 1회
    - `0x298`(664) 0 → 1회
    - `0x2a8`(680) 0 → 1회
    - `0x2b8`(696) 0 → 1회
    - `0x2c8`(712) 0 → 1회
    - `0x2d8`(728) 0 → 1회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x20` 0 → 8회
    - `+0x28` 1 → 0회
    - `+0x168` 1 → 0회
    - `+0x208` 0 → 1회

### game-ai\src\plan\big_plan\line_gank\ganker.rs — `0x1107000` → `0x125c820`   **EDITED**

- 크기 394 → 348 B · 명령 101 → 91
- ★**사라진 소스 행**: ganker.rs:444:19
- ★**생긴 소스 행**: ganker.rs:444:41, ganker.rs:444:93
- 상수 변화 16종:
    - `0x28`(40) 0 → 2회
    - `0x48`(72) 2 → 0회
    - `0x141107060`(5386563680) 2 → 0회
    - `0x1411070c7`(5386563783) 3 → 0회
    - `0x1411070d3`(5386563795) 1 → 0회
    - `0x141107159`(5386563929) 2 → 0회
    - `0x141107174`(5386563956) 1 → 0회
    - `0x14125c8da`(5387962586) 0 → 2회
    - `0x14125c8dc`(5387962588) 0 → 2회
    - `0x14125c8e6`(5387962598) 0 → 1회
    - `0x14125c945`(5387962693) 0 → 1회
    - `0x14125c953`(5387962707) 0 → 1회
    - `0x14125c966`(5387962726) 0 → 1회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x1446286b0`(5442274992) 0 → 1회
    - `0x144628753`(5442275155) 0 → 2회

### game-ai\src\plan\big_plan\passive_jungle.rs — `0x1097000` → `0x129a8f0`   **EDITED**

- 크기 498 → 498 B · 명령 120 → 120
- ★**사라진 소스 행**: passive_jungle.rs:1390:18
- ★**생긴 소스 행**: ai_utils.rs:22:3
- 상수 변화 20종:
    - `0x14109706a`(5386104938) 4 → 0회
    - `0x14109706c`(5386104940) 2 → 0회
    - `0x14109707d`(5386104957) 1 → 0회
    - `0x141097117`(5386105111) 1 → 0회
    - `0x1410971a0`(5386105248) 1 → 0회
    - `0x1410971c2`(5386105282) 1 → 0회
    - `0x1410971c9`(5386105289) 1 → 0회
    - `0x1410971df`(5386105311) 1 → 0회
    - `0x14129a95a`(5388216666) 0 → 4회
    - `0x14129a95c`(5388216668) 0 → 2회
    - `0x14129a96d`(5388216685) 0 → 1회
    - `0x14129aa01`(5388216833) 0 → 1회
    - `0x14129aa90`(5388216976) 0 → 1회
    - `0x14129aab2`(5388217010) 0 → 1회
    - `0x14129aab9`(5388217017) 0 → 1회
    - `0x14129aacf`(5388217039) 0 → 1회
    - `0x14190bce0`(5394971872) 0 → 1회
    - `0x14213bb40`(5403556672) 1 → 0회

### game-ai\src\plan\big_plan\passive_jungle.rs — `0x1079ab0` → `0x127eb00`   **EDITED**

- 크기 3928 → 3809 B · 명령 943 → 928
- ★**사라진 소스 행**: passive_jungle.rs:246:17, passive_jungle.rs:246:95
- ★**생긴 소스 행**: ai_utils.rs:22:3, passive_jungle.rs:246:43
- 상수 변화 211종:
    - `0xe8`(232) 2 → 0회
    - `0xf8`(248) 0 → 2회
    - `0x210`(528) 2 → 0회
    - `0x2d8`(728) 0 → 2회
    - `0x14013c300`(5370004224) 1 → 0회
    - `0x141079ba3`(5385984931) 4 → 0회
    - `0x141079be0`(5385984992) 1 → 0회
    - `0x141079c2a`(5385985066) 2 → 0회
    - `0x141079c41`(5385985089) 1 → 0회
    - `0x141079cd6`(5385985238) 5 → 0회
    - `0x141079d3e`(5385985342) 1 → 0회
    - `0x141079d5c`(5385985372) 1 → 0회
    - `0x141079d81`(5385985409) 1 → 0회
    - `0x141079e10`(5385985552) 1 → 0회
    - `0x141079e12`(5385985554) 2 → 0회
    - `0x141079e16`(5385985558) 1 → 0회
    - `0x141079e26`(5385985574) 1 → 0회
    - `0x141079ec4`(5385985732) 1 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x-18` 1 → 0회
    - `+0x-8` 0 → 1회

### game-ai\src\plan\big_plan\passive_jungle.rs — `0x1076d20` → `0x127c0e0`   **EDITED**

- 크기 4343 → 4299 B · 명령 888 → 881
- ★**사라진 소스 행**: passive_jungle.rs:727:17
- ★**생긴 소스 행**: ai_utils.rs:22:3
- 상수 변화 178종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140f9c300`(5385077504) 1 → 0회
    - `0x141076e3a`(5385973306) 4 → 0회
    - `0x141076e83`(5385973379) 5 → 0회
    - `0x141076e8b`(5385973387) 2 → 0회
    - `0x141076e9f`(5385973407) 1 → 0회
    - `0x141076ea9`(5385973417) 1 → 0회
    - `0x141076f43`(5385973571) 2 → 0회
    - `0x141076f89`(5385973641) 1 → 0회
    - `0x141076f8d`(5385973645) 1 → 0회
    - `0x141076fc0`(5385973696) 1 → 0회
    - `0x141077026`(5385973798) 5 → 0회
    - `0x141077069`(5385973865) 1 → 0회
    - `0x14107707e`(5385973886) 1 → 0회
    - `0x1410770e5`(5385973989) 2 → 0회
    - `0x141077127`(5385974055) 1 → 0회
    - `0x141077163`(5385974115) 1 → 0회

### game-ai\src\plan\big_plan\passive_jungle.rs — `0x1097480` → `0x129ad60`   **EDITED**

- 크기 1663 → 1631 B · 명령 421 → 421
- ★**사라진 소스 행**: passive_jungle.rs:1634:17
- ★**생긴 소스 행**: ai_utils.rs:22:3
- 상수 변화 110종:
    - `0x140ff8c20`(5385456672) 0 → 1회
    - `0x141030420`(5385684000) 1 → 0회
    - `0x1410974d6`(5386106070) 6 → 0회
    - `0x1410974ed`(5386106093) 1 → 0회
    - `0x14109753c`(5386106172) 2 → 0회
    - `0x141097589`(5386106249) 1 → 0회
    - `0x14109759f`(5386106271) 4 → 0회
    - `0x1410975ac`(5386106284) 1 → 0회
    - `0x1410975e7`(5386106343) 1 → 0회
    - `0x1410975f7`(5386106359) 1 → 0회
    - `0x14109762b`(5386106411) 1 → 0회
    - `0x141097658`(5386106456) 1 → 0회
    - `0x141097672`(5386106482) 1 → 0회
    - `0x1410976ad`(5386106541) 8 → 0회
    - `0x14109777d`(5386106749) 1 → 0회
    - `0x1410977d7`(5386106839) 1 → 0회
    - `0x141097800`(5386106880) 1 → 0회
    - `0x141097802`(5386106882) 1 → 0회

### game-ai\src\plan\big_plan\passive_jungle.rs — `0x1095cd0` → `0x127fc60`   **EDITED**

- 크기 1213 → 10704 B · 명령 303 → 2172
- ★**사라진 소스 행**: passive_jungle.rs:1668:15, passive_jungle.rs:1684:25, passive_jungle.rs:1689:21, team_plan.rs:46:10
- ★**생긴 소스 행**: ai_utils.rs:22:3, passive_jungle.rs:408:43, passive_jungle.rs:409:20, passive_jungle.rs:451:30, passive_jungle.rs:527:11, passive_jungle.rs:1587:33, entity.rs:1710:7, jungle.rs:569:12
- 상수 변화 298종:
    - `0x10`(16) 0 → 1회
    - `0x14`(20) 0 → 1회
    - `0x18`(24) 0 → 4회
    - `0x1d`(29) 0 → 6회
    - `0x1e`(30) 0 → 1회
    - `0x20`(32) 2 → 8회
    - `0x30`(48) 1 → 0회
    - `0x31`(49) 0 → 3회
    - `0x32`(50) 0 → 2회
    - `0x38`(56) 2 → 1회
    - `0x3d`(61) 1 → 0회
    - `0x48`(72) 0 → 2회
    - `0x60`(96) 1 → 0회
    - `0x64`(100) 0 → 3회
    - `0x78`(120) 0 → 3회
    - `0x87`(135) 0 → 1회
    - `0x90`(144) 1 → 0회
    - `0xa8`(168) 0 → 3회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x28` 0 → 1회
    - `+0x40` 1 → 4회
    - `+0x70` 0 → 1회
    - `+0xe8` 0 → 1회
    - `+0xf8` 0 → 2회
    - `+0x108` 0 → 2회
    - `+0x168` 0 → 1회

### game-ai\src\plan\big_plan\passive_jungle.rs — `0x1078250` → `0x127d8e0`   **EDITED**

- 크기 1439 → 1396 B · 명령 358 → 347
- ★**사라진 소스 행**: passive_jungle.rs:669:17, passive_jungle.rs:669:95
- ★**생긴 소스 행**: ai_utils.rs:22:3, passive_jungle.rs:674:43
- 상수 변화 68종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x14100d5b0`(5385541040) 1 → 0회
    - `0x1410431b0`(5385761200) 0 → 1회
    - `0x1410783c0`(5385978816) 1 → 0회
    - `0x141078413`(5385978899) 1 → 0회
    - `0x141078472`(5385978994) 1 → 0회
    - `0x141078481`(5385979009) 1 → 0회
    - `0x141078496`(5385979030) 1 → 0회
    - `0x141078507`(5385979143) 1 → 0회
    - `0x141078524`(5385979172) 1 → 0회
    - `0x141078541`(5385979201) 1 → 0회
    - `0x141078556`(5385979222) 1 → 0회
    - `0x14107855e`(5385979230) 1 → 0회
    - `0x14107857a`(5385979258) 5 → 0회
    - `0x141078689`(5385979529) 1 → 0회
    - `0x1410786a1`(5385979553) 1 → 0회
    - `0x1410786c9`(5385979593) 2 → 0회

### game-ai\src\plan\big_plan\passive_jungle.rs — `0x1078ed0` → `0x127df00`   **EDITED**

- 크기 1129 → 1163 B · 명령 280 → 287
- ★**사라진 소스 행**: passive_jungle.rs:204:29
- ★**생긴 소스 행**: ai_utils.rs:22:3
- 상수 변화 48종:
    - `0x58`(88) 0 → 2회
    - `0x68`(104) 2 → 0회
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x141077ec0`(5385977536) 1 → 0회
    - `0x141078f69`(5385981801) 1 → 0회
    - `0x141078fa8`(5385981864) 1 → 0회
    - `0x141078fe1`(5385981921) 1 → 0회
    - `0x14107907e`(5385982078) 1 → 0회
    - `0x141079089`(5385982089) 1 → 0회
    - `0x1410790cb`(5385982155) 2 → 0회
    - `0x141079116`(5385982230) 1 → 0회
    - `0x14107915d`(5385982301) 1 → 0회
    - `0x1410791b5`(5385982389) 3 → 0회
    - `0x1410791bc`(5385982396) 2 → 0회
    - `0x141079243`(5385982531) 1 → 0회
    - `0x141079247`(5385982535) 2 → 0회
    - `0x14107929b`(5385982619) 4 → 0회

### game-ai\src\plan\big_plan\passive_line.rs — `0x11ff5b0` → `0x124c400`   **EDITED**

- 크기 12041 → 11118 B · 명령 2474 → 2283
- ★**사라진 소스 행**: passive_line.rs:597:11, passive_line.rs:638:101, passive_line.rs:639:26, passive_line.rs:655:101, passive_line.rs:656:26, passive_line.rs:956:8, passive_line.rs:1049:58
- ★**생긴 소스 행**: passive_line.rs:633:5, passive_line.rs:648:45, passive_line.rs:649:22, passive_line.rs:665:45, passive_line.rs:666:22, passive_line.rs:979:8
- 상수 변화 487종:
    - `0xaaaaaaaaaaaaaaab`(-6148914691236517205) 2 → 0회
    - `0xffffffffffffffe8`(-24) 2 → 0회
    - `0xfffffffffffffff0`(-16) 1 → 2회
    - `0x10`(16) 1 → 2회
    - `0x20`(32) 12 → 9회
    - `0x30`(48) 2 → 0회
    - `0x3c`(60) 1 → 0회
    - `0x40`(64) 3 → 2회
    - `0x50`(80) 3 → 2회
    - `0x68`(104) 1 → 0회
    - `0x78`(120) 9 → 8회
    - `0xe8`(232) 0 → 1회
    - `0xf8`(248) 0 → 1회
    - `0x100`(256) 0 → 1회
    - `0x180`(384) 1 → 0회
    - `0x210`(528) 1 → 0회
    - `0x258`(600) 0 → 1회
    - `0x2d8`(728) 0 → 1회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x2b8` 1 → 2회

### game-ai\src\plan\big_plan\passive_line.rs — `0x1202930` → `0x124f3d0`   **EDITED**

- 크기 3240 → 4523 B · 명령 699 → 1040
- ★**사라진 소스 행**: passive_line.rs:1222:10, passive_line.rs:1265:11, passive_line.rs:1283:99, passive_line.rs:1325:99, passive_line.rs:1351:101, passive_line.rs:1358:14, passive_line.rs:1363:58
- ★**생긴 소스 행**: ai_utils.rs:22:3, passive_line.rs:413:41, passive_line.rs:414:18, passive_line.rs:1288:9, passive_line.rs:1358:45, passive_line.rs:1391:43
- 상수 변화 223종:
    - `0x8000000000000000`(-9223372036854775808) 1 → 2회
    - `0x8000000000000001`(-9223372036854775807) 1 → 2회
    - `0x8000000000000003`(-9223372036854775805) 2 → 3회
    - `0x10`(16) 3 → 0회
    - `0x1d`(29) 0 → 3회
    - `0x20`(32) 0 → 1회
    - `0x28`(40) 2 → 0회
    - `0x33`(51) 0 → 1회
    - `0x3f`(63) 1 → 0회
    - `0x64`(100) 0 → 1회
    - `0x78`(120) 3 → 1회
    - `0xf0`(240) 3 → 2회
    - `0xf8`(248) 0 → 2회
    - `0x101`(257) 2 → 0회
    - `0x160`(352) 1 → 0회
    - `0x1a1`(417) 0 → 1회
    - `0x1ab`(427) 0 → 1회
    - `0x210`(528) 3 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x40` 2 → 3회
    - `+0xf8` 0 → 6회
    - `+0x208` 1 → 0회

### game-ai\src\plan\big_plan\passive_line.rs — `0x11fb650` → `0x12492b0`   **EDITED**

- 크기 6341 → 2392 B · 명령 1352 → 532
- ★**사라진 소스 행**: passive_line.rs:1492:17, passive_line.rs:1492:95, passive_line.rs:1528:8, passive_line.rs:1530:52, passive_line.rs:1662:91, passive_line.rs:1722:58, passive_line.rs:1723:56, passive_line.rs:1834:46
- ★**생긴 소스 행**: ai_utils.rs:22:3, passive_line.rs:1518:43
- 상수 변화 243종:
    - `0xfffffffffffffff0`(-16) 4 → 0회
    - `0x10`(16) 4 → 0회
    - `0x15`(21) 2 → 0회
    - `0x1e`(30) 1 → 0회
    - `0x1f`(31) 5 → 0회
    - `0x20`(32) 3 → 1회
    - `0x28`(40) 2 → 0회
    - `0x29`(41) 2 → 0회
    - `0x32`(50) 1 → 0회
    - `0x33`(51) 4 → 0회
    - `0x3c`(60) 4 → 0회
    - `0x3d`(61) 1 → 0회
    - `0x46`(70) 5 → 1회
    - `0x47`(71) 2 → 0회
    - `0x50`(80) 5 → 0회
    - `0x51`(81) 1 → 0회
    - `0x64`(100) 4 → 1회
    - `0x78`(120) 2 → 1회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x40` 2 → 1회
    - `+0x78` 4 → 0회
    - `+0x208` 4 → 1회

### game-ai\src\plan\big_plan\passive_line.rs — `0x11f5c80` → `0x124a520`   **EDITED**

- 크기 379 → 689 B · 명령 99 → 179
- ★**사라진 소스 행**: passive_line.rs:1326:137
- ★**생긴 소스 행**: passive_line.rs:1089:81, passive_line.rs:1093:58
- 상수 변화 45종:
    - `0xaaaaaaaaaaaaaaab`(-6148914691236517205) 0 → 1회
    - `0x18`(24) 0 → 1회
    - `0x20`(32) 0 → 1회
    - `0x26`(38) 0 → 1회
    - `0x30`(48) 0 → 1회
    - `0x38`(56) 2 → 0회
    - `0x3c`(60) 0 → 1회
    - `0x50`(80) 0 → 1회
    - `0x64`(100) 0 → 2회
    - `0x78`(120) 1 → 0회
    - `0xa8`(168) 0 → 2회
    - `0xf0`(240) 0 → 1회
    - `0x1018`(4120) 1 → 0회
    - `0x13880`(80000) 0 → 1회
    - `0x53d1ac0`(87890624) 1 → 0회
    - `0x10624dd3`(274877907) 0 → 1회
    - `0xfffffce0`(4294966496) 0 → 1회
    - `0x140f59240`(5384802880) 0 → 1회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x28` 1 → 0회
    - `+0xf8` 1 → 0회
    - `+0x168` 1 → 0회

### game-ai\src\plan\big_plan\passive_line.rs — `0x122b520` → `0x124a010`   **EDITED**

- 크기 1601 → 1145 B · 명령 384 → 258
- ★**사라진 소스 행**: passive_line.rs:398:30, passive_line.rs:410:93, passive_line.rs:411:18
- ★**생긴 소스 행**: passive_line.rs:1107:20, passive_line.rs:1114:83
- 상수 변화 90종:
    - `0x8000000000000001`(-9223372036854775807) 1 → 0회
    - `0x8000000000000003`(-9223372036854775805) 1 → 0회
    - `0xaaaaaaaaaaaaaaab`(-6148914691236517205) 0 → 1회
    - `0xffffffffffffff80`(-128) 0 → 1회
    - `0xffffffffffffffe8`(-24) 0 → 1회
    - `0x18`(24) 0 → 2회
    - `0x30`(48) 0 → 1회
    - `0x32`(50) 1 → 0회
    - `0x48`(72) 2 → 0회
    - `0x60`(96) 0 → 1회
    - `0x68`(104) 0 → 1회
    - `0x78`(120) 5 → 1회
    - `0xf0`(240) 0 → 1회
    - `0x118`(280) 0 → 2회
    - `0x1a1`(417) 1 → 0회
    - `0x1ab`(427) 1 → 0회
    - `0x3e7`(999) 1 → 0회
    - `0x1018`(4120) 2 → 1회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x28` 5 → 0회
    - `+0x40` 1 → 0회
    - `+0xf8` 5 → 0회
    - `+0x168` 5 → 0회

### game-ai\src\plan\big_plan\serpen.rs — `0x1191d90` → `0x1104700`   **EDITED**

- 크기 691 → 1298 B · 명령 167 → 319
- ★**생긴 소스 행**: serpen.rs:36:7
- 상수 변화 63종:
    - `0xfffffffffffd1200`(-192000) 0 → 1회
    - `0x20`(32) 0 → 2회
    - `0x28`(40) 0 → 1회
    - `0x31`(49) 0 → 2회
    - `0x32`(50) 0 → 2회
    - `0x3f`(63) 0 → 1회
    - `0x64`(100) 3 → 2회
    - `0x78`(120) 0 → 2회
    - `0xc8`(200) 0 → 2회
    - `0x138`(312) 2 → 0회
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x1018`(4120) 0 → 1회
    - `0xf9ff`(63999) 0 → 1회
    - `0x249f0`(150000) 0 → 1회
    - `0x2ee01`(192001) 0 → 1회
    - `0x140f59240`(5384802880) 0 → 1회
    - `0x140ffa090`(5385461904) 0 → 2회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x28` 0 → 2회
    - `+0xf8` 0 → 2회
    - `+0x168` 0 → 2회

### game-ai\src\plan\big_plan\serpen.rs — `0x11a7ce0` → `0x1104270`   **EDITED**

- 크기 295 → 887 B · 명령 83 → 223
- ★**생긴 소스 행**: ai_utils.rs:22:3
- 상수 변화 39종:
    - `0xffffffffffffffd8`(-40) 0 → 1회
    - `0x48`(72) 2 → 0회
    - `0x64`(100) 1 → 4회
    - `0x128`(296) 0 → 2회
    - `0x2d8`(728) 0 → 1회
    - `0x140ffa090`(5385461904) 0 → 3회
    - `0x14104fd50`(5385813328) 0 → 1회
    - `0x141104330`(5386552112) 0 → 1회
    - `0x141104337`(5386552119) 0 → 1회
    - `0x14110433c`(5386552124) 0 → 1회
    - `0x141104350`(5386552144) 0 → 2회
    - `0x141104372`(5386552178) 0 → 1회
    - `0x141104399`(5386552217) 0 → 2회
    - `0x1411043d4`(5386552276) 0 → 1회
    - `0x1411043e0`(5386552288) 0 → 1회
    - `0x1411043f0`(5386552304) 0 → 2회
    - `0x141104428`(5386552360) 0 → 2회
    - `0x141104430`(5386552368) 0 → 2회

### game-ai\src\plan\big_plan\serpen.rs — `0x11947d0` → `0x1103b40`   **EDITED**

- 크기 456 → 1436 B · 명령 119 → 306
- ★**사라진 소스 행**: ai_utils.rs:1011:14, serpen.rs:28:13
- ★**생긴 소스 행**: ai_utils.rs:22:3, serpen.rs:131:41
- 상수 변화 62종:
    - `0x10`(16) 0 → 1회
    - `0x15`(21) 0 → 1회
    - `0x20`(32) 1 → 0회
    - `0x32`(50) 2 → 0회
    - `0x48`(72) 2 → 0회
    - `0x64`(100) 1 → 0회
    - `0x78`(120) 1 → 0회
    - `0x185`(389) 0 → 1회
    - `0x1a1`(417) 0 → 2회
    - `0x518`(1304) 0 → 1회
    - `0x5c8`(1480) 0 → 2회
    - `0x1018`(4120) 2 → 0회
    - `0x249f0`(150000) 1 → 0회
    - `0x140012920`(5368785184) 0 → 1회
    - `0x1401fd1b0`(5370794416) 0 → 1회
    - `0x1401ff190`(5370802576) 0 → 1회
    - `0x140f482d0`(5384733392) 1 → 0회
    - `0x1410ed450`(5386458192) 0 → 1회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x28` 1 → 0회
    - `+0xe8` 0 → 1회
    - `+0xf8` 1 → 0회
    - `+0x108` 0 → 1회
    - `+0x168` 1 → 0회

### game-ai\src\plan\big_plan\serpen\hunt_and_poke.rs — `0xf29ea0` → `0x1209050`   **EDITED**

- 크기 540 → 1324 B · 명령 133 → 289
- ★**사라진 소스 행**: hunt_and_poke.rs:223:49
- ★**생긴 소스 행**: ai_utils.rs:22:3, hunt_and_poke.rs:29:43
- 상수 변화 61종:
    - `0x8000000000000000`(-9223372036854775808) 0 → 1회
    - `0x8000000000000003`(-9223372036854775805) 0 → 2회
    - `0x800000000000000b`(-9223372036854775797) 0 → 1회
    - `0x800000000000000c`(-9223372036854775796) 0 → 2회
    - `0x800000000000000d`(-9223372036854775795) 0 → 1회
    - `0x8000000000000010`(-9223372036854775792) 0 → 2회
    - `0x18`(24) 0 → 1회
    - `0x28`(40) 1 → 0회
    - `0x30`(48) 2 → 0회
    - `0x78`(120) 0 → 2회
    - `0x2bf20`(180000) 1 → 0회
    - `0x140f29edc`(5384609500) 1 → 0회
    - `0x140f29f02`(5384609538) 1 → 0회
    - `0x140f29f51`(5384609617) 1 → 0회
    - `0x140f29f61`(5384609633) 1 → 0회
    - `0x140f29ff0`(5384609776) 5 → 0회
    - `0x140f2a00c`(5384609804) 2 → 0회
    - `0x140f2a04f`(5384609871) 5 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x40` 2 → 1회
    - `+0xe8` 0 → 1회
    - `+0x100` 1 → 0회
    - `+0x108` 0 → 1회

### game-ai\src\plan\big_plan\single_line.rs — `0x11f7c20` → `0x11f1fb0`   **EDITED**

- 크기 5737 → 1568 B · 명령 1240 → 377
- ★**사라진 소스 행**: single_line.rs:108:17, single_line.rs:108:95, single_line.rs:145:8, single_line.rs:147:52, single_line.rs:260:51, single_line.rs:305:58, single_line.rs:306:56, single_line.rs:414:46
- ★**생긴 소스 행**: ai_utils.rs:22:3, single_line.rs:62:43
- 상수 변화 216종:
    - `0xfffffffffffffff0`(-16) 4 → 0회
    - `0x10`(16) 4 → 0회
    - `0x15`(21) 2 → 0회
    - `0x1e`(30) 2 → 0회
    - `0x1f`(31) 4 → 0회
    - `0x20`(32) 3 → 1회
    - `0x28`(40) 2 → 0회
    - `0x29`(41) 2 → 0회
    - `0x32`(50) 3 → 1회
    - `0x33`(51) 2 → 0회
    - `0x3c`(60) 2 → 0회
    - `0x3d`(61) 2 → 0회
    - `0x46`(70) 5 → 0회
    - `0x47`(71) 1 → 0회
    - `0x50`(80) 4 → 0회
    - `0x51`(81) 1 → 0회
    - `0x64`(100) 4 → 1회
    - `0x78`(120) 3 → 1회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x40` 1 → 0회
    - `+0x78` 4 → 0회
    - `+0x208` 4 → 1회

### game-ai\src\plan\handler.rs — `0xfacb00` → `0xf9c330`   **EDITED**

- 크기 88803 → 31574 B · 명령 17375 → 6303
- ★**사라진 소스 행**: handler.rs:483:10, handler.rs:776:26, handler.rs:922:60, handler.rs:1049:10, handler.rs:1156:14, handler.rs:1166:12, handler.rs:1178:22, handler.rs:1183:24, handler.rs:1198:12, handler.rs:1246:24, handler.rs:1250:12, handler.rs:1638:26, handler.rs:1641:16, handler.rs:1651:14, assign.rs:1220:16, assign.rs:1222:16, gates.rs:92:14, gates.rs:121:13, gates.rs:219:14, lane_ops.rs:18:19, lane_ops.rs:22:30, lane_ops.rs:22:68, lane_ops.rs:22:107, lane_ops.rs:25:113
- ★**생긴 소스 행**: ai_utils.rs:22:3, handler.rs:481:10, obs.rs:490:45, obs.rs:602:34, obs.rs:1038:31, obs.rs:1091:43
- 상수 변화 2185종:
    - `0x9decbc9deb84b9eb`(-7067066328803919381) 1 → 0회
    - `0xcbf29ce484222325`(-3750763034362895579) 13 → 0회
    - `0xfffffffffffd1200`(-192000) 1 → 0회
    - `0xfffffffffffff830`(-2000) 1 → 0회
    - `0xffffffffffffffb0`(-80) 2 → 0회
    - `0xffffffffffffffd0`(-48) 1 → 0회
    - `0xffffffffffffffea`(-22) 2 → 1회
    - `0x10`(16) 30 → 19회
    - `0x12`(18) 10 → 0회
    - `0x14`(20) 1 → 0회
    - `0x16`(22) 2 → 0회
    - `0x17`(23) 6 → 0회
    - `0x18`(24) 11 → 1회
    - `0x1a`(26) 1 → 0회
    - `0x1d`(29) 2 → 1회
    - `0x1f`(31) 2 → 0회
    - `0x20`(32) 38 → 21회
    - `0x21`(33) 1 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x20` 1 → 0회
    - `+0x28` 1 → 0회
    - `+0x40` 10 → 3회
    - `+0xe8` 2 → 0회
    - `+0x108` 2 → 0회
    - `+0x208` 10 → 8회

### game-ai\src\plan\handler.rs — `0xfc83b0` → `0xfa65f0`   **EDITED**

- 크기 2465 → 2452 B · 명령 522 → 521
- ★**사라진 소스 행**: handler.rs:980:38
- ★**생긴 소스 행**: ai_utils.rs:22:3
- 상수 변화 116종:
    - `0x140`(320) 1 → 0회
    - `0x1d0`(464) 0 → 1회
    - `0x140fa665e`(5385119326) 0 → 1회
    - `0x140fa6664`(5385119332) 0 → 1회
    - `0x140fa66b3`(5385119411) 0 → 1회
    - `0x140fa66c7`(5385119431) 0 → 2회
    - `0x140fa673b`(5385119547) 0 → 1회
    - `0x140fa6769`(5385119593) 0 → 1회
    - `0x140fa67df`(5385119711) 0 → 1회
    - `0x140fa681d`(5385119773) 0 → 1회
    - `0x140fa68b0`(5385119920) 0 → 1회
    - `0x140fa68be`(5385119934) 0 → 1회
    - `0x140fa68d7`(5385119959) 0 → 2회
    - `0x140fa68fd`(5385119997) 0 → 1회
    - `0x140fa6926`(5385120038) 0 → 1회
    - `0x140fa693c`(5385120060) 0 → 5회
    - `0x140fa6944`(5385120068) 0 → 4회
    - `0x140fa6949`(5385120073) 0 → 1회

### game-ai\src\plan\handler.rs — `0xfc80e0` → `0xfa6350`   **EDITED**

- 크기 708 → 660 B · 명령 163 → 149
- ★**사라진 소스 행**: handler.rs:1210:8
- ★**생긴 소스 행**: ai_utils.rs:22:3
- 상수 변화 45종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x548`(1352) 0 → 2회
    - `0x550`(1360) 2 → 0회
    - `0x140f8be90`(5385010832) 0 → 1회
    - `0x140fa63c0`(5385118656) 0 → 1회
    - `0x140fa63fb`(5385118715) 0 → 1회
    - `0x140fa640d`(5385118733) 0 → 1회
    - `0x140fa6419`(5385118745) 0 → 1회
    - `0x140fa641c`(5385118748) 0 → 2회
    - `0x140fa643e`(5385118782) 0 → 1회
    - `0x140fa6441`(5385118785) 0 → 2회
    - `0x140fa6448`(5385118792) 0 → 1회
    - `0x140fa6454`(5385118804) 0 → 1회
    - `0x140fa6473`(5385118835) 0 → 2회
    - `0x140fa6488`(5385118856) 0 → 2회
    - `0x140fa64c4`(5385118916) 0 → 1회
    - `0x140fa64ce`(5385118926) 0 → 1회

### game-ai\src\plan\handler.rs — `0xfc6a70` → `0xf8c430`   **EDITED**

- 크기 402 → 27058 B · 명령 98 → 5269
- ★**생긴 소스 행**: stdio.rs:1166:9, ai_utils.rs:22:3, handler.rs:1171:14, handler.rs:1181:12, handler.rs:1197:12, handler.rs:1219:12, handler.rs:1267:24, handler.rs:1271:12, handler.rs:1672:26, handler.rs:1675:16, handler.rs:1685:14, assign.rs:1262:12, assign.rs:1264:12, gates.rs:121:13, modes.rs:21:12, modes.rs:36:12, modes.rs:174:10, modes.rs:222:14, modes.rs:252:43, modes.rs:256:54, modes.rs:269:14, obs.rs:828:28, entity.rs:1710:7
- 상수 변화 514종:
    - `0x9decbc9deb84b9eb`(-7067066328803919381) 0 → 1회
    - `0xcbf29ce484222325`(-3750763034362895579) 0 → 7회
    - `0xfffffffffffd1200`(-192000) 0 → 1회
    - `0xffffffffffffffb0`(-80) 0 → 1회
    - `0xffffffffffffffd0`(-48) 0 → 1회
    - `0x10`(16) 0 → 11회
    - `0x14`(20) 0 → 1회
    - `0x16`(22) 0 → 1회
    - `0x17`(23) 0 → 1회
    - `0x18`(24) 0 → 5회
    - `0x1a`(26) 0 → 1회
    - `0x20`(32) 0 → 7회
    - `0x28`(40) 0 → 5회
    - `0x29`(41) 0 → 1회
    - `0x2d`(45) 0 → 3회
    - `0x3b`(59) 0 → 1회
    - `0x46`(70) 0 → 1회
    - `0x4e`(78) 0 → 1회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x40` 0 → 5회
    - `+0xe8` 0 → 1회
    - `+0x108` 0 → 1회
    - `+0x208` 0 → 2회

### game-ai\src\plan\handler\assign.rs — `0x1101890` → `0x109c530`   **EDITED**

- 크기 801 → 890 B · 명령 177 → 218
- ★**사라진 소스 행**: assign.rs:1295:18
- 상수 변화 39종:
    - `0x48`(72) 0 → 2회
    - `0x78`(120) 0 → 1회
    - `0xd8`(216) 2 → 0회
    - `0xf0`(240) 0 → 1회
    - `0x210`(528) 1 → 0회
    - `0x14109c585`(5386126725) 0 → 1회
    - `0x14109c660`(5386126944) 0 → 1회
    - `0x14109c6b8`(5386127032) 0 → 1회
    - `0x14109c6bf`(5386127039) 0 → 1회
    - `0x14109c6c2`(5386127042) 0 → 1회
    - `0x14109c6c7`(5386127047) 0 → 1회
    - `0x14109c6ca`(5386127050) 0 → 2회
    - `0x14109c6eb`(5386127083) 0 → 1회
    - `0x14109c6f4`(5386127092) 0 → 1회
    - `0x14109c796`(5386127254) 0 → 1회
    - `0x14109c7a3`(5386127267) 0 → 1회
    - `0x14109c7b1`(5386127281) 0 → 2회
    - `0x14109c7f9`(5386127353) 0 → 1회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x208` 0 → 1회

### game-ai\src\plan\handler\assign.rs — `0x118c610` → `0xfbded0`   **EDITED**

- 크기 1694 → 1513 B · 명령 375 → 315
- ★**사라진 소스 행**: assign.rs:1291:15, assign.rs:1293:21, assign.rs:1295:18
- ★**생긴 소스 행**: ai_utils.rs:22:3, assign.rs:1362:12
- 상수 변화 98종:
    - `0xfffffffffffff830`(-2000) 0 → 2회
    - `0xffffffffffffffe9`(-23) 0 → 1회
    - `0x18`(24) 0 → 1회
    - `0x1b`(27) 0 → 1회
    - `0x78`(120) 0 → 1회
    - `0xb8`(184) 2 → 0회
    - `0xf0`(240) 0 → 1회
    - `0xff`(255) 3 → 1회
    - `0x100`(256) 0 → 1회
    - `0x185`(389) 0 → 1회
    - `0x198`(408) 0 → 2회
    - `0x1ab`(427) 0 → 1회
    - `0x1b1`(433) 0 → 1회
    - `0x210`(528) 2 → 0회
    - `0x278`(632) 0 → 1회
    - `0x288`(648) 0 → 1회
    - `0x1018`(4120) 5 → 1회
    - `0x1798`(6040) 0 → 1회

### game-ai\src\plan\handler\auction.rs — `0xfe55d0` → `0xfc3420`   **EDITED**

- 크기 29154 → 29064 B · 명령 5943 → 5972
- ★**사라진 소스 행**: auction.rs:34:95, auction.rs:106:30
- ★**생긴 소스 행**: ai_utils.rs:22:3, auction.rs:34:43
- 상수 변화 1005종:
    - `0x8000000000000005`(-9223372036854775803) 1 → 2회
    - `0x210`(528) 2 → 0회
    - `0x2d8`(728) 0 → 2회
    - `0xe28`(3624) 0 → 2회
    - `0xe48`(3656) 2 → 0회
    - `0x14b8`(5304) 0 → 1회
    - `0x14c0`(5312) 0 → 1회
    - `0x1508`(5384) 1 → 0회
    - `0x1510`(5392) 1 → 0회
    - `0x1b80`(7040) 0 → 1회
    - `0x140f17160`(5384532320) 1 → 0회
    - `0x140f43f90`(5384716176) 0 → 2회
    - `0x140f482d0`(5384733392) 1 → 0회
    - `0x140f57d50`(5384797520) 2 → 0회
    - `0x140f59240`(5384802880) 0 → 1회
    - `0x140f59c70`(5384805488) 1 → 0회
    - `0x140f74400`(5384913920) 0 → 1회
    - `0x140f79e40`(5384937024) 0 → 1회

### game-ai\src\plan\handler\auction.rs — `0xfe4580` → `0x1299490`   **EDITED**

- 크기 2173 → 618 B · 명령 440 → 158
- ★**사라진 소스 행**: auction.rs:434:20, auction.rs:517:22
- ★**생긴 소스 행**: auction.rs:974:8
- 상수 변화 70종:
    - `0xfffffffffffffff0`(-16) 0 → 1회
    - `0x10`(16) 1 → 2회
    - `0x25`(37) 1 → 0회
    - `0x48`(72) 0 → 2회
    - `0xf0`(240) 1 → 0회
    - `0x100`(256) 3 → 4회
    - `0x228`(552) 2 → 0회
    - `0x1180`(4480) 1 → 0회
    - `0x3b9aca00`(1000000000) 1 → 0회
    - `0xffffffff`(4294967295) 1 → 0회
    - `0x14029b8d0`(5371443408) 1 → 0회
    - `0x140fa5ed0`(5385117392) 1 → 0회
    - `0x140fe45e1`(5385373153) 1 → 0회
    - `0x140fe45e6`(5385373158) 1 → 0회
    - `0x140fe4624`(5385373220) 2 → 0회
    - `0x140fe46b2`(5385373362) 1 → 0회
    - `0x140fe46e8`(5385373416) 1 → 0회
    - `0x140fe4745`(5385373509) 1 → 0회

### game-ai\src\plan\handler\engage.rs — `0x118ec70` → `0x12213a0`   **EDITED**

- 크기 1746 → 1746 B · 명령 434 → 434
- ★**사라진 소스 행**: engage.rs:1824:15, engage.rs:1824:93
- ★**생긴 소스 행**: ai_utils.rs:22:3, engage.rs:1763:41
- 상수 변화 92종:
    - `0x210`(528) 1 → 0회
    - `0x260`(608) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x328`(808) 0 → 1회
    - `0x140f4e9d0`(5384759760) 1 → 0회
    - `0x141053db0`(5385829808) 0 → 1회
    - `0x14118ecd8`(5387119832) 1 → 0회
    - `0x14118ede0`(5387120096) 12 → 0회
    - `0x14118ee80`(5387120256) 2 → 0회
    - `0x14118eeb0`(5387120304) 3 → 0회
    - `0x14118eed2`(5387120338) 1 → 0회
    - `0x14118eefb`(5387120379) 1 → 0회
    - `0x14118ef19`(5387120409) 4 → 0회
    - `0x14118ef50`(5387120464) 2 → 0회
    - `0x14118ef7f`(5387120511) 3 → 0회
    - `0x14118ef9d`(5387120541) 1 → 0회
    - `0x14118efb3`(5387120563) 3 → 0회
    - `0x14118efc4`(5387120580) 1 → 0회

### game-ai\src\plan\handler\engage.rs — `0xfd7970` → `0xfb6700`   **EDITED**

- 크기 33232 → 27781 B · 명령 6812 → 5607
- ★**사라진 소스 행**: engage.rs:299:95, engage.rs:465:17, engage.rs:465:95, engage.rs:950:16, engage.rs:1225:99, engage.rs:1227:14, engage.rs:1246:99, engage.rs:1280:12, engage.rs:1288:95, engage.rs:1295:95, engage.rs:1378:99, engage.rs:1396:24, engage.rs:1424:101, engage.rs:1444:26, engage.rs:1503:97, engage.rs:1504:10, engage.rs:1553:24, engage.rs:1696:12, engage.rs:1728:101, engage.rs:1743:26, engage.rs:1765:56, engage.rs:1780:16
- ★**생긴 소스 행**: ai_utils.rs:22:3, engage.rs:86:43, engage.rs:303:43, engage.rs:468:43, engage.rs:948:12, engage.rs:1231:12, engage.rs:1278:43, engage.rs:1285:43, engage.rs:1369:43, engage.rs:1451:45, engage.rs:1452:10, engage.rs:1498:24, engage.rs:1639:12, engage.rs:1663:14, engage.rs:1677:56, engage.rs:1692:16, blackboard.rs:628:5
- 상수 변화 1056종:
    - `0xfffffffffff25400`(-896000) 10 → 0회
    - `0xfffffffffffd1200`(-192000) 0 → 1회
    - `0x18`(24) 5 → 4회
    - `0x20`(32) 7 → 6회
    - `0x27`(39) 0 → 1회
    - `0x28`(40) 10 → 8회
    - `0x39`(57) 0 → 1회
    - `0x3f`(63) 0 → 1회
    - `0x44`(68) 0 → 1회
    - `0x64`(100) 3 → 6회
    - `0xfe`(254) 3 → 4회
    - `0xff`(255) 10 → 7회
    - `0x210`(528) 1 → 0회
    - `0x258`(600) 0 → 3회
    - `0x2d8`(728) 0 → 1회
    - `0x390`(912) 3 → 0회
    - `0x518`(1304) 3 → 5회
    - `0xc98`(3224) 2 → 0회

### game-ai\src\plan\handler\engage.rs — `0x118ccb0` → `0x121f070`   **EDITED**

- 크기 5847 → 6547 B · 명령 1232 → 1364
- ★**사라진 소스 행**: engage.rs:1954:15, engage.rs:1954:93, engage.rs:1982:57, engage.rs:2022:63, engage.rs:2026:59, engage.rs:2035:90, engage.rs:2081:7
- ★**생긴 소스 행**: ai_utils.rs:22:3, fight_check.rs:297:17, fight_check.rs:301:20, engage.rs:1900:63, engage.rs:1980:67, engage.rs:1984:63, engage.rs:1993:88, engage.rs:2056:5, engage.rs:2071:39
- 상수 변화 269종:
    - `0x64`(100) 10 → 9회
    - `0xd8`(216) 1 → 0회
    - `0x210`(528) 1 → 0회
    - `0x2a8`(680) 2 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x309`(777) 2 → 1회
    - `0x318`(792) 0 → 2회
    - `0x500`(1280) 0 → 1회
    - `0x140f482d0`(5384733392) 2 → 0회
    - `0x140ffa090`(5385461904) 0 → 4회
    - `0x141054d00`(5385833728) 0 → 2회
    - `0x1410a9a50`(5386181200) 1 → 0회
    - `0x1410f4520`(5386487072) 0 → 1회
    - `0x1410f46f0`(5386487536) 0 → 1회
    - `0x1410f4850`(5386487888) 0 → 1회
    - `0x1410f7590`(5386499472) 0 → 1회
    - `0x141127660`(5386696288) 0 → 2회
    - `0x14118cf90`(5387112336) 1 → 0회

### game-ai\src\plan\handler\engage.rs — `0xfd67c0` → `0xfb5200`   **EDITED**

- 크기 4349 → 5198 B · 명령 995 → 1197
- ★**사라진 소스 행**: engage.rs:1076:24
- ★**생긴 소스 행**: engage.rs:1088:24
- 상수 변화 153종:
    - `0xfffffffffff25400`(-896000) 2 → 0회
    - `0x20`(32) 1 → 0회
    - `0x78`(120) 2 → 1회
    - `0x210`(528) 2 → 0회
    - `0x2d8`(728) 0 → 2회
    - `0x300`(768) 0 → 1회
    - `0x490`(1168) 0 → 1회
    - `0x968`(2408) 1 → 0회
    - `0x980`(2432) 4 → 1회
    - `0xfa00`(64000) 1 → 0회
    - `0xfa01`(64001) 3 → 0회
    - `0x27100`(160000) 2 → 0회
    - `0x27101`(160001) 2 → 0회
    - `0x140fb52d0`(5385179856) 0 → 8회
    - `0x140fb52de`(5385179870) 0 → 1회
    - `0x140fb542f`(5385180207) 0 → 2회
    - `0x140fb545f`(5385180255) 0 → 1회
    - `0x140fb54a0`(5385180320) 0 → 1회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x28` 2 → 1회
    - `+0xf8` 2 → 1회
    - `+0x168` 2 → 1회
    - `+0x208` 2 → 6회

### game-ai\src\plan\handler\engage.rs — `0xfd4d60` → `0xfb29c0`   **EDITED**

- 크기 1503 → 1485 B · 명령 367 → 367
- ★**사라진 소스 행**: engage.rs:274:99
- ★**생긴 소스 행**: engage.rs:278:47
- 상수 변화 70종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140fb2a13`(5385169427) 0 → 1회
    - `0x140fb2a24`(5385169444) 0 → 1회
    - `0x140fb2a32`(5385169458) 0 → 2회
    - `0x140fb2b48`(5385169736) 0 → 10회
    - `0x140fb2b4a`(5385169738) 0 → 1회
    - `0x140fb2b5b`(5385169755) 0 → 1회
    - `0x140fb2b64`(5385169764) 0 → 3회
    - `0x140fb2c07`(5385169927) 0 → 1회
    - `0x140fb2c32`(5385169970) 0 → 1회
    - `0x140fb2c36`(5385169974) 0 → 1회
    - `0x140fb2c40`(5385169984) 0 → 4회
    - `0x140fb2cd6`(5385170134) 0 → 1회
    - `0x140fb2d01`(5385170177) 0 → 1회
    - `0x140fb2d05`(5385170181) 0 → 1회
    - `0x140fb2d0f`(5385170191) 0 → 4회
    - `0x140fb2d99`(5385170329) 0 → 1회

### game-ai\src\plan\handler\engage.rs — `0xfd4400` → `0xfb4ad0`   **EDITED**

- 크기 838 → 881 B · 명령 178 → 191
- ★**사라진 소스 행**: engage.rs:242:43
- ★**생긴 소스 행**: ai_utils.rs:22:3, engage.rs:1399:12
- 상수 변화 41종:
    - `0xff`(255) 0 → 1회
    - `0x510`(1296) 0 → 2회
    - `0x518`(1304) 1 → 0회
    - `0x5b8`(1464) 2 → 0회
    - `0xa88`(2696) 0 → 2회
    - `0x2850`(10320) 1 → 0회
    - `0x6e616c70`(1851878512) 0 → 1회
    - `0x140f41ce0`(5384707296) 1 → 0회
    - `0x140f4d3c0`(5384754112) 1 → 0회
    - `0x140f8be90`(5385010832) 0 → 1회
    - `0x140fb4b1e`(5385177886) 0 → 1회
    - `0x140fb4ba1`(5385178017) 0 → 2회
    - `0x140fb4c3c`(5385178172) 0 → 2회
    - `0x140fb4d56`(5385178454) 0 → 1회
    - `0x140fb4d7b`(5385178491) 0 → 1회
    - `0x140fb4da9`(5385178537) 0 → 1회
    - `0x140fb4dce`(5385178574) 0 → 1회
    - `0x140fb4df3`(5385178611) 0 → 2회

### game-ai\src\plan\handler\gates.rs — `0x114d0e0` → `0x10d3f20`   **EDITED**

- 크기 443 → 494 B · 명령 105 → 120
- ★**생긴 소스 행**: gates.rs:70:45
- 상수 변화 22종:
    - `0x78`(120) 2 → 0회
    - `0x90`(144) 0 → 2회
    - `0x230`(560) 1 → 0회
    - `0x140f49010`(5384736784) 1 → 0회
    - `0x1410d400d`(5386354701) 0 → 4회
    - `0x1410d40af`(5386354863) 0 → 1회
    - `0x1410d40c1`(5386354881) 0 → 1회
    - `0x1410d40cf`(5386354895) 0 → 1회
    - `0x1410d40dd`(5386354909) 0 → 1회
    - `0x1410d40f6`(5386354934) 0 → 1회
    - `0x1410ffc50`(5386533968) 0 → 1회
    - `0x14114d1b7`(5386850743) 4 → 0회
    - `0x14114d25b`(5386850907) 1 → 0회
    - `0x14114d26c`(5386850924) 1 → 0회
    - `0x14114d27a`(5386850938) 1 → 0회
    - `0x14114d288`(5386850952) 1 → 0회
    - `0x144495740`(5440624448) 1 → 0회
    - `0x144495780`(5440624512) 1 → 0회

### game-ai\src\plan\handler\relays.rs — `0xfe21f0` → `0xfc01e0`   **EDITED**

- 크기 866 → 1020 B · 명령 196 → 230
- ★**사라진 소스 행**: relays.rs:798:22, relays.rs:831:16
- ★**생긴 소스 행**: relays.rs:785:14, relays.rs:852:3
- 상수 변화 47종:
    - `0x100`(256) 1 → 0회
    - `0x1a1`(417) 0 → 1회
    - `0x540`(1344) 0 → 2회
    - `0x548`(1352) 2 → 0회
    - `0x140f8be90`(5385010832) 0 → 1회
    - `0x140f9c300`(5385077504) 1 → 0회
    - `0x140fac560`(5385143648) 1 → 0회
    - `0x140fb1080`(5385162880) 0 → 1회
    - `0x140fc0240`(5385224768) 0 → 2회
    - `0x140fc0249`(5385224777) 0 → 1회
    - `0x140fc0291`(5385224849) 0 → 2회
    - `0x140fc0298`(5385224856) 0 → 20회
    - `0x140fc02ab`(5385224875) 0 → 1회
    - `0x140fc02b7`(5385224887) 0 → 1회
    - `0x140fc02fd`(5385224957) 0 → 3회
    - `0x140fc031b`(5385224987) 0 → 1회
    - `0x140fc03b0`(5385225136) 0 → 1회
    - `0x140fc0424`(5385225252) 0 → 4회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x40` 0 → 1회

### game-ai\src\plan\handler\relays.rs — `0xfe0b40` → `0xfbeab0`   **EDITED**

- 크기 653 → 661 B · 명령 152 → 153
- ★**사라진 소스 행**: relays.rs:773:18, relays.rs:784:20
- ★**생긴 소스 행**: relays.rs:747:20, relays.rs:852:3
- 상수 변화 44종:
    - `0xffffffffffffffb0`(-80) 1 → 0회
    - `0x140f8be90`(5385010832) 0 → 1회
    - `0x140fac560`(5385143648) 1 → 0회
    - `0x140fbeb10`(5385218832) 0 → 2회
    - `0x140fbeb1d`(5385218845) 0 → 1회
    - `0x140fbebb8`(5385219000) 0 → 1회
    - `0x140fbec28`(5385219112) 0 → 1회
    - `0x140fbec63`(5385219171) 0 → 2회
    - `0x140fbec6a`(5385219178) 0 → 9회
    - `0x140fbec7b`(5385219195) 0 → 1회
    - `0x140fbec87`(5385219207) 0 → 1회
    - `0x140fbec8a`(5385219210) 0 → 2회
    - `0x140fbecac`(5385219244) 0 → 1회
    - `0x140fbecae`(5385219246) 0 → 2회
    - `0x140fbecb5`(5385219253) 0 → 1회
    - `0x140fbecc1`(5385219265) 0 → 1회
    - `0x140fbece0`(5385219296) 0 → 2회
    - `0x140fbece9`(5385219305) 0 → 3회

### game-ai\src\plan\handler\relays.rs — `0xfe1470` → `0xfbf3d0`   **EDITED**

- 크기 2696 → 2841 B · 명령 517 → 541
- ★**사라진 소스 행**: relays.rs:685:19, relays.rs:689:31
- ★**생긴 소스 행**: relays.rs:680:13, relays.rs:684:25
- 상수 변화 84종:
    - `0xb8`(184) 2 → 4회
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 2 → 1회
    - `0x2e8`(744) 0 → 2회
    - `0x140f482d0`(5384733392) 1 → 0회
    - `0x140f59240`(5384802880) 0 → 1회
    - `0x140fbf5fa`(5385221626) 0 → 2회
    - `0x140fbf628`(5385221672) 0 → 1회
    - `0x140fbf62d`(5385221677) 0 → 5회
    - `0x140fbf63a`(5385221690) 0 → 2회
    - `0x140fbf6d0`(5385221840) 0 → 1회
    - `0x140fbf6e2`(5385221858) 0 → 2회
    - `0x140fbf6ee`(5385221870) 0 → 1회
    - `0x140fbf71b`(5385221915) 0 → 1회
    - `0x140fbf751`(5385221969) 0 → 1회
    - `0x140fbf7fe`(5385222142) 0 → 2회
    - `0x140fbf80c`(5385222156) 0 → 1회
    - `0x140fbf817`(5385222167) 0 → 1회

### game-ai\src\plan\handler\relays.rs — `0xfe2560` → `0x10d41e0`   **EDITED**

- 크기 358 → 360 B · 명령 83 → 107
- ★**사라진 소스 행**: relays.rs:219:23
- ★**생긴 소스 행**: relays.rs:867:13
- 상수 변화 39종:
    - `0x20`(32) 0 → 2회
    - `0x38`(56) 3 → 0회
    - `0x40`(64) 0 → 1회
    - `0x50`(80) 0 → 4회
    - `0x1018`(4120) 0 → 1회
    - `0xbb80`(48000) 3 → 0회
    - `0x42680`(272000) 2 → 0회
    - `0x59d80`(368000) 3 → 0회
    - `0x90880`(592000) 2 → 0회
    - `0xa7f80`(688000) 3 → 0회
    - `0xdea80`(912000) 2 → 0회
    - `0x140fe25b6`(5385364918) 1 → 0회
    - `0x140fe25ce`(5385364942) 1 → 0회
    - `0x140fe25da`(5385364954) 1 → 0회
    - `0x140fe2611`(5385365009) 1 → 0회
    - `0x140fe263e`(5385365054) 1 → 0회
    - `0x140fe2669`(5385365097) 2 → 0회
    - `0x140fe267b`(5385365115) 1 → 0회

### game-ai\src\plan\handler\relays.rs — `0xfa9960` → `0xf95180`   **EDITED**

- 크기 1316 → 28005 B · 명령 292 → 5586
- ★**사라진 소스 행**: assign.rs:1329:12, relays.rs:219:23
- ★**생긴 소스 행**: ai_utils.rs:22:3, handler.rs:937:60, gates.rs:121:13, lane_ops.rs:18:19, lane_ops.rs:22:30, lane_ops.rs:22:68, lane_ops.rs:22:107, lane_ops.rs:25:113, lane_ops.rs:26:34, lane_ops.rs:26:73, lane_ops.rs:141:23, lane_ops.rs:162:10, lane_ops.rs:180:14, lane_ops.rs:202:43, lane_ops.rs:215:61, relays.rs:71:22, relays.rs:72:12, relays.rs:446:12, relays.rs:584:24, relays.rs:585:14, relays.rs:598:24, relays.rs:601:14, relays.rs:726:20, relays.rs:731:12
- 상수 변화 654종:
    - `0xcbf29ce484222325`(-3750763034362895579) 0 → 7회
    - `0xfffffffffffff830`(-2000) 2 → 1회
    - `0xffffffffffffffea`(-22) 0 → 1회
    - `0x10`(16) 0 → 3회
    - `0x12`(18) 0 → 10회
    - `0x16`(22) 0 → 1회
    - `0x17`(23) 0 → 5회
    - `0x18`(24) 0 → 6회
    - `0x1d`(29) 0 → 1회
    - `0x1f`(31) 0 → 1회
    - `0x20`(32) 0 → 13회
    - `0x21`(33) 0 → 1회
    - `0x27`(39) 0 → 1회
    - `0x28`(40) 0 → 6회
    - `0x29`(41) 0 → 4회
    - `0x2a`(42) 0 → 1회
    - `0x2f`(47) 0 → 1회
    - `0x30`(48) 0 → 1회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x20` 0 → 1회
    - `+0x28` 0 → 1회
    - `+0x40` 0 → 5회
    - `+0xe8` 0 → 1회
    - `+0x108` 0 → 1회

### game-ai\src\plan\handler\scene_feedback.rs — `0xff0690` → `0xfcd710`   **EDITED**

- 크기 2040 → 2028 B · 명령 446 → 446
- ★**사라진 소스 행**: scene_feedback.rs:371:20
- ★**생긴 소스 행**: ai_utils.rs:22:3
- 상수 변화 74종:
    - `0x140f482d0`(5384733392) 1 → 0회
    - `0x140f59240`(5384802880) 0 → 1회
    - `0x140fcd821`(5385279521) 0 → 2회
    - `0x140fcd91c`(5385279772) 0 → 1회
    - `0x140fcd930`(5385279792) 0 → 1회
    - `0x140fcda02`(5385280002) 0 → 1회
    - `0x140fcda41`(5385280065) 0 → 1회
    - `0x140fcda8b`(5385280139) 0 → 1회
    - `0x140fcdab6`(5385280182) 0 → 1회
    - `0x140fcdb70`(5385280368) 0 → 1회
    - `0x140fcdbac`(5385280428) 0 → 5회
    - `0x140fcdbbe`(5385280446) 0 → 4회
    - `0x140fcdc55`(5385280597) 0 → 3회
    - `0x140fcdc92`(5385280658) 0 → 2회
    - `0x140fcdcc8`(5385280712) 0 → 1회
    - `0x140fcdcce`(5385280718) 0 → 5회
    - `0x140fcdd4c`(5385280844) 0 → 1회
    - `0x140fcdd50`(5385280848) 0 → 1회

### game-ai\src\plan\handler\signal.rs — `0xfe2c10` → `0xfc0c90`   **EDITED**

- 크기 4098 → 3993 B · 명령 870 → 857
- ★**사라진 소스 행**: signal.rs:125:29, signal.rs:127:28, signal.rs:181:22, simulation.rs:1970:5
- ★**생긴 소스 행**: signal.rs:91:21, signal.rs:93:14
- 상수 변화 180종:
    - `0xfffffffffffffff0`(-16) 0 → 1회
    - `0x10`(16) 0 → 1회
    - `0x28`(40) 1 → 0회
    - `0xfd`(253) 1 → 0회
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x5a8`(1448) 0 → 1회
    - `0xbc8`(3016) 0 → 2회
    - `0xbe8`(3048) 2 → 0회
    - `0xf26`(3878) 1 → 0회
    - `0x3c98`(15512) 0 → 1회
    - `0x140f41ce0`(5384707296) 1 → 0회
    - `0x140f4d3c0`(5384754112) 1 → 0회
    - `0x140f663c0`(5384856512) 1 → 0회
    - `0x140f78830`(5384931376) 0 → 2회
    - `0x140f884a0`(5384996000) 0 → 1회
    - `0x140f8be90`(5385010832) 0 → 1회
    - `0x140fa8410`(5385126928) 1 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x2b8` 0 → 1회

### game-ai\src\plan\handler\signal.rs — `0xfe3c70` → `0xfc1cc0`   **EDITED**

- 크기 1527 → 1620 B · 명령 339 → 363
- ★**사라진 소스 행**: signal.rs:239:23, signal.rs:244:77, signal.rs:259:22, signal.rs:274:28
- ★**생긴 소스 행**: ai_utils.rs:22:3, signal.rs:264:14, signal.rs:269:16
- 상수 변화 66종:
    - `0x78`(120) 0 → 1회
    - `0xf0`(240) 0 → 1회
    - `0x588`(1416) 3 → 0회
    - `0x598`(1432) 0 → 3회
    - `0x1018`(4120) 0 → 1회
    - `0x140f8be90`(5385010832) 0 → 1회
    - `0x140fac560`(5385143648) 1 → 0회
    - `0x140fc0c90`(5385227408) 0 → 1회
    - `0x140fc1db4`(5385231796) 0 → 1회
    - `0x140fc1dbb`(5385231803) 0 → 8회
    - `0x140fc1e6f`(5385231983) 0 → 4회
    - `0x140fc1e97`(5385232023) 0 → 3회
    - `0x140fc1f95`(5385232277) 0 → 2회
    - `0x140fc1fea`(5385232362) 0 → 15회
    - `0x140fc1ffe`(5385232382) 0 → 2회
    - `0x140fc2007`(5385232391) 0 → 1회
    - `0x140fc2048`(5385232456) 0 → 3회
    - `0x140fc2052`(5385232466) 0 → 1회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x40` 6 → 7회

### game-ai\src\plan\lane_positioning.rs — `0x114aab0` → `0x121c8f0`   **EDITED**

- 크기 3317 → 3309 B · 명령 709 → 709
- ★**사라진 소스 행**: lane_positioning.rs:24:15, lane_positioning.rs:24:93
- ★**생긴 소스 행**: ai_utils.rs:22:3, lane_positioning.rs:24:41
- 상수 변화 150종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140f50650`(5384767056) 0 → 2회
    - `0x140f6e9d0`(5384890832) 0 → 1회
    - `0x140ff6330`(5385446192) 0 → 1회
    - `0x14100b520`(5385532704) 1 → 0회
    - `0x14102f320`(5385679648) 2 → 0회
    - `0x141041130`(5385752880) 0 → 1회
    - `0x1410a9a50`(5386181200) 1 → 0회
    - `0x1410ab100`(5386187008) 1 → 0회
    - `0x1410cbe20`(5386321440) 0 → 3회
    - `0x1411155f0`(5386622448) 0 → 1회
    - `0x141115e60`(5386624608) 1 → 0회
    - `0x14114ab87`(5386840967) 2 → 0회
    - `0x14114ab91`(5386840977) 1 → 0회
    - `0x14114ac58`(5386841176) 1 → 0회
    - `0x14114ac68`(5386841192) 1 → 0회
    - `0x14114acda`(5386841306) 1 → 0회

### game-ai\src\plan\sub_plan\attack_nexus.rs — `0x10f9dc0` → `0x11e3e80`   **EDITED**

- 크기 6072 → 5603 B · 명령 1155 → 1097
- ★**사라진 소스 행**: attack_nexus.rs:29:23, attack_nexus.rs:69:95, attack_nexus.rs:145:19, attack_nexus.rs:145:97, attack_nexus.rs:159:97
- ★**생긴 소스 행**: ai_utils.rs:22:3, attack_nexus.rs:69:43, attack_nexus.rs:145:45, attack_nexus.rs:159:45
- 상수 변화 206종:
    - `0x140`(320) 1 → 0회
    - `0x210`(528) 1 → 0회
    - `0x2a8`(680) 0 → 2회
    - `0x2b8`(696) 2 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x500`(1280) 1 → 0회
    - `0x140f7bcc0`(5384944832) 0 → 1회
    - `0x140f7c370`(5384946544) 0 → 1회
    - `0x140f7d0a0`(5384949920) 0 → 1회
    - `0x140ff91c0`(5385458112) 0 → 10회
    - `0x14100c850`(5385537616) 1 → 0회
    - `0x14100f650`(5385549392) 1 → 0회
    - `0x141010a80`(5385554560) 1 → 0회
    - `0x141026240`(5385642560) 1 → 0회
    - `0x141030be0`(5385685984) 10 → 0회
    - `0x141042450`(5385757776) 0 → 1회
    - `0x141044d40`(5385768256) 0 → 1회
    - `0x14106b1f0`(5385925104) 0 → 1회

### game-ai\src\plan\sub_plan\attack_nexus.rs — `0x10fb970` → `0x11e5860`   **EDITED**

- 크기 750 → 605 B · 명령 163 → 138
- ★**사라진 소스 행**: attack_nexus.rs:181:17, attack_nexus.rs:181:95, attack_nexus.rs:192:55, attack_nexus.rs:206:54, attack_nexus.rs:216:55
- ★**생긴 소스 행**: ai_utils.rs:22:3, attack_nexus.rs:181:43
- 상수 변화 29종:
    - `0xfffffffffffe7961`(-99999) 1 → 0회
    - `0x64`(100) 2 → 0회
    - `0x68`(104) 2 → 0회
    - `0xa8`(168) 0 → 2회
    - `0x5f0`(1520) 1 → 0회
    - `0x600`(1536) 1 → 0회
    - `0x610`(1552) 1 → 0회
    - `0x140f707d0`(5384898512) 1 → 0회
    - `0x140f7d530`(5384951088) 2 → 0회
    - `0x1410fbba2`(5386517410) 1 → 0회
    - `0x1410fbbf3`(5386517491) 3 → 0회
    - `0x1410fbbfa`(5386517498) 2 → 0회
    - `0x1410fbbff`(5386517503) 1 → 0회
    - `0x1410fbc13`(5386517523) 1 → 0회
    - `0x1410fbc21`(5386517537) 2 → 0회
    - `0x1410fbc2f`(5386517551) 1 → 0회
    - `0x1410fbc3d`(5386517565) 1 → 0회
    - `0x1410fbc4b`(5386517579) 1 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x208` 3 → 0회

### game-ai\src\plan\sub_plan\battle.rs — `0xf67fe0` → `0x11abd10`   **EDITED**

- 크기 19549 → 21311 B · 명령 3921 → 4409
- ★**사라진 소스 행**: battle.rs:174:97, battle.rs:200:97, battle.rs:236:99, battle.rs:243:62, battle.rs:246:65, battle.rs:253:67, battle.rs:254:63, battle.rs:255:48, battle.rs:305:99, battle.rs:319:28, battle.rs:347:69, battle.rs:382:28, battle.rs:393:97, battle.rs:397:57, battle.rs:399:66, battle.rs:408:52, battle.rs:497:97, battle.rs:516:99, battle.rs:532:99
- ★**생긴 소스 행**: ai_utils.rs:22:3, battle.rs:96:53, battle.rs:98:62, battle.rs:107:46, battle.rs:116:41, battle.rs:231:43, battle.rs:246:43, battle.rs:266:43, battle.rs:285:74, battle.rs:287:59, battle.rs:291:61, battle.rs:292:83, battle.rs:318:43, battle.rs:328:22, battle.rs:356:10, battle.rs:448:43, battle.rs:540:43, battle.rs:562:43
- 상수 변화 740종:
    - `0xfffffffffffffff0`(-16) 9 → 6회
    - `0x10`(16) 18 → 16회
    - `0x18`(24) 3 → 4회
    - `0x20`(32) 10 → 13회
    - `0x28`(40) 7 → 6회
    - `0x2b`(43) 0 → 2회
    - `0x64`(100) 11 → 13회
    - `0x78`(120) 3 → 7회
    - `0xe8`(232) 0 → 2회
    - `0xf0`(240) 23 → 28회
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x418`(1048) 2 → 0회
    - `0x488`(1160) 0 → 2회
    - `0x7530`(30000) 2 → 1회
    - `0x7d00`(32000) 18 → 16회
    - `0xe2900`(928000) 20 → 16회
    - `0xea5ff`(959999) 0 → 4회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x28` 3 → 7회
    - `+0xf8` 4 → 8회
    - `+0x168` 3 → 7회
    - `+0x2b0` 4 → 1회
    - `+0x2b8` 4 → 1회

### game-ai\src\plan\sub_plan\battle.rs — `0xfa3b70` → `0x11eb710`   **EDITED**

- 크기 6346 → 5955 B · 명령 1326 → 1232
- ★**사라진 소스 행**: battle.rs:727:17, battle.rs:727:95, battle.rs:733:62, battle.rs:760:108, battle.rs:775:109, battle.rs:779:43, battle.rs:782:96, battle.rs:790:106, battle.rs:794:40, battle.rs:797:93, battle.rs:803:56
- ★**생긴 소스 행**: ai_utils.rs:22:3, battle.rs:669:56, battle.rs:707:50, battle.rs:796:43, battle.rs:803:97, battle.rs:810:98, battle.rs:817:95
- 상수 변화 254종:
    - `0xfffffffffffe7961`(-99999) 9 → 3회
    - `0xfffffffffffffff0`(-16) 6 → 0회
    - `0x10`(16) 6 → 0회
    - `0x1a`(26) 1 → 4회
    - `0x1c`(28) 5 → 8회
    - `0x1d`(29) 2 → 8회
    - `0x1f`(31) 2 → 0회
    - `0x20`(32) 9 → 7회
    - `0x22`(34) 5 → 8회
    - `0x23`(35) 5 → 8회
    - `0x26`(38) 5 → 4회
    - `0x28`(40) 4 → 3회
    - `0x3f`(63) 2 → 0회
    - `0x40`(64) 0 → 1회
    - `0x50`(80) 2 → 0회
    - `0x64`(100) 14 → 13회
    - `0xc8`(200) 2 → 0회
    - `0x100`(256) 0 → 1회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x80` 3 → 4회
    - `+0xa8` 3 → 0회
    - `+0x188` 3 → 0회
    - `+0x208` 4 → 3회

### game-ai\src\plan\sub_plan\battle.rs — `0x1106720` → `0x11db1e0`   **EDITED**

- 크기 479 → 542 B · 명령 120 → 134
- ★**사라진 소스 행**: battle.rs:238:23
- ★**생긴 소스 행**: battle.rs:81:22
- 상수 변화 27종:
    - `0x48`(72) 0 → 2회
    - `0x58`(88) 2 → 0회
    - `0x78`(120) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x1018`(4120) 1 → 0회
    - `0x7530`(30000) 0 → 1회
    - `0x141106790`(5386561424) 5 → 0회
    - `0x14110679c`(5386561436) 1 → 0회
    - `0x141106819`(5386561561) 1 → 0회
    - `0x1411068ce`(5386561742) 2 → 0회
    - `0x1411068e9`(5386561769) 1 → 0회
    - `0x1411a9fb0`(5387231152) 0 → 1회
    - `0x1411db250`(5387432528) 0 → 2회
    - `0x1411db25f`(5387432543) 0 → 1회
    - `0x1411db280`(5387432576) 0 → 2회
    - `0x1411db2a2`(5387432610) 0 → 1회
    - `0x1411db2c7`(5387432647) 0 → 1회
    - `0x1411db2d0`(5387432656) 0 → 2회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x28` 1 → 0회
    - `+0xf8` 1 → 0회
    - `+0x168` 1 → 0회

### game-ai\src\plan\sub_plan\battle.rs — `0x11a4590` → `0x11da890`   **EDITED**

- 크기 450 → 2242 B · 명령 119 → 476
- ★**사라진 소스 행**: battle.rs:535:25
- ★**생긴 소스 행**: battle.rs:1231:20, battle.rs:1232:21, battle.rs:1233:18, entity.rs:1710:7
- 상수 변화 72종:
    - `0xfffffffffffffee0`(-288) 0 → 1회
    - `0xfffffffffffffff0`(-16) 0 → 4회
    - `0x10`(16) 0 → 4회
    - `0x13`(19) 0 → 1회
    - `0x20`(32) 0 → 1회
    - `0x28`(40) 0 → 2회
    - `0x64`(100) 0 → 3회
    - `0x68`(104) 2 → 0회
    - `0x78`(120) 1 → 0회
    - `0xf0`(240) 0 → 4회
    - `0x120`(288) 0 → 1회
    - `0x1e8`(488) 0 → 2회
    - `0x3b8`(952) 0 → 1회
    - `0x1018`(4120) 1 → 0회
    - `0xffff`(65535) 0 → 1회
    - `0x140ff91c0`(5385458112) 0 → 2회
    - `0x1410c7720`(5386303264) 0 → 1회
    - `0x1410ca720`(5386315552) 0 → 1회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x28` 1 → 0회
    - `+0xa0` 0 → 1회
    - `+0xb0` 0 → 1회
    - `+0xd0` 0 → 2회
    - `+0xd8` 0 → 1회
    - `+0xf8` 1 → 0회
    - `+0x168` 1 → 0회
    - `+0x208` 0 → 1회
    - `+0x2b0` 0 → 1회
    - `+0x2e0` 0 → 1회
    - `+0x2e8` 0 → 1회
    - `+0x338` 0 → 1회

### game-ai\src\plan\sub_plan\battle.rs — `0x1104d50` → `0x11d9690`   **EDITED**

- 크기 394 → 4325 B · 명령 101 → 910
- ★**사라진 소스 행**: battle.rs:1031:19
- ★**생긴 소스 행**: battle.rs:1342:8, battle.rs:1374:49, battle.rs:1374:73, battle.rs:1374:103, battle.rs:1374:128, simulation.rs:2056:5, entity.rs:1710:7
- 상수 변화 86종:
    - `0xfffffffffffffff0`(-16) 0 → 4회
    - `0x10`(16) 0 → 4회
    - `0x1e`(30) 0 → 1회
    - `0x20`(32) 0 → 4회
    - `0x48`(72) 2 → 0회
    - `0x4f`(79) 0 → 1회
    - `0x5a`(90) 0 → 1회
    - `0x64`(100) 0 → 2회
    - `0x78`(120) 1 → 0회
    - `0xf0`(240) 0 → 4회
    - `0x610`(1552) 0 → 1회
    - `0x618`(1560) 0 → 2회
    - `0x140ff91c0`(5385458112) 0 → 2회
    - `0x1410c94e0`(5386310880) 0 → 1회
    - `0x141104db0`(5386554800) 2 → 0회
    - `0x141104e17`(5386554903) 3 → 0회
    - `0x141104e23`(5386554915) 1 → 0회
    - `0x141104ea9`(5386555049) 2 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x28` 1 → 0회
    - `+0x78` 0 → 1회
    - `+0x80` 0 → 1회
    - `+0xd0` 0 → 1회
    - `+0xd8` 0 → 1회
    - `+0xf0` 0 → 1회
    - `+0xf8` 1 → 0회
    - `+0x100` 0 → 1회
    - `+0x108` 0 → 1회
    - `+0x110` 0 → 1회
    - `+0x168` 1 → 0회
    - `+0x1a0` 0 → 1회
    - `+0x208` 0 → 1회
    - `+0x2b0` 0 → 1회
    - `+0x2f0` 0 → 1회

### game-ai\src\plan\sub_plan\battle_common.rs — `0x101d4d0` → `0x10d4f30`   **EDITED**

- 크기 599 → 721 B · 명령 149 → 181
- ★**사라진 소스 행**: battle_common.rs:341:21
- ★**생긴 소스 행**: battle_common.rs:187:33
- 상수 변화 44종:
    - `0xfffffffffffffff0`(-16) 0 → 2회
    - `0x10`(16) 0 → 2회
    - `0x20`(32) 1 → 0회
    - `0x28`(40) 1 → 0회
    - `0x2d`(45) 2 → 0회
    - `0x64`(100) 2 → 1회
    - `0x78`(120) 2 → 0회
    - `0xf0`(240) 0 → 2회
    - `0x138`(312) 0 → 2회
    - `0x1018`(4120) 1 → 0회
    - `0x140ff91c0`(5385458112) 0 → 1회
    - `0x1410114d0`(5385557200) 1 → 0회
    - `0x14101d563`(5385606499) 1 → 0회
    - `0x14101d576`(5385606518) 1 → 0회
    - `0x14101d60e`(5385606670) 1 → 0회
    - `0x14101d679`(5385606777) 2 → 0회
    - `0x14101d6fe`(5385606910) 6 → 0회
    - `0x14101d700`(5385606912) 5 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x70` 0 → 1회
    - `+0x208` 1 → 0회
    - `+0x2b0` 0 → 1회

### game-ai\src\plan\sub_plan\battle_common.rs — `0x1027630` → `0x10d9910`   **EDITED**

- 크기 2029 → 3224 B · 명령 464 → 634
- ★**사라진 소스 행**: battle_common.rs:284:17, simulation.rs:1970:5
- ★**생긴 소스 행**: ai_utils.rs:22:3, battle_common.rs:329:41, battle_common.rs:353:43
- 상수 변화 122종:
    - `0xa3d70a3d70a3d70b`(-6640827866535438581) 0 → 4회
    - `0xe38e38e38e38e38f`(-2049638230412172401) 0 → 5회
    - `0xfffffffffffffff0`(-16) 1 → 0회
    - `0x10`(16) 1 → 0회
    - `0x13`(19) 0 → 1회
    - `0x1e`(30) 0 → 26회
    - `0x23`(35) 0 → 1회
    - `0x32`(50) 0 → 27회
    - `0x3c`(60) 0 → 3회
    - `0x3f`(63) 0 → 4회
    - `0x46`(70) 0 → 2회
    - `0x50`(80) 0 → 2회
    - `0x5a`(90) 0 → 3회
    - `0x64`(100) 6 → 26회
    - `0x6e`(110) 0 → 1회
    - `0x78`(120) 7 → 1회
    - `0x82`(130) 0 → 3회
    - `0x8c`(140) 0 → 1회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x28` 5 → 0회
    - `+0xf8` 5 → 0회
    - `+0x168` 5 → 0회
    - `+0x2b8` 1 → 0회

### game-ai\src\plan\sub_plan\death_battle.rs — `0xf8c700` → `0x11d0af0`   **EDITED**

- 크기 3483 → 3489 B · 명령 762 → 764
- ★**사라진 소스 행**: death_battle.rs:1013:14
- ★**생긴 소스 행**: death_battle.rs:970:14
- 상수 변화 182종:
    - `0x38`(56) 7 → 6회
    - `0x268`(616) 0 → 2회
    - `0x278`(632) 2 → 0회
    - `0x1f40`(8000) 2 → 3회
    - `0x140f482d0`(5384733392) 1 → 0회
    - `0x140f4e9d0`(5384759760) 1 → 0회
    - `0x140f8c7a0`(5385013152) 2 → 0회
    - `0x140f8c7d3`(5385013203) 1 → 0회
    - `0x140f8c7e0`(5385013216) 1 → 0회
    - `0x140f8c8db`(5385013467) 1 → 0회
    - `0x140f8c8f0`(5385013488) 1 → 0회
    - `0x140f8c970`(5385013616) 1 → 0회
    - `0x140f8c990`(5385013648) 1 → 0회
    - `0x140f8c9a6`(5385013670) 1 → 0회
    - `0x140f8c9b0`(5385013680) 1 → 0회
    - `0x140f8c9d0`(5385013712) 1 → 0회
    - `0x140f8c9f5`(5385013749) 1 → 0회
    - `0x140f8ca98`(5385013912) 8 → 0회

### game-ai\src\plan\sub_plan\death_battle.rs — `0xfa2c20` → `0x11d4320`   **EDITED**

- 크기 3567 → 2805 B · 명령 842 → 606
- ★**사라진 소스 행**: death_battle.rs:566:17, death_battle.rs:566:95, death_battle.rs:572:62, death_battle.rs:600:42, death_battle.rs:608:43, death_battle.rs:612:42, death_battle.rs:616:40, death_battle.rs:622:56, utils.rs:69:17, utils.rs:71:14
- ★**생긴 소스 행**: death_battle.rs:1318:8, death_battle.rs:1320:18, death_battle.rs:1346:40, entity.rs:1710:7
- 상수 변화 150종:
    - `0xa3d70a3d70a3d70b`(-6640827866535438581) 1 → 0회
    - `0xfffffffffffe7961`(-99999) 4 → 0회
    - `0xffffffffffffffe2`(-30) 1 → 0회
    - `0xffffffffffffffea`(-22) 1 → 0회
    - `0xfffffffffffffff0`(-16) 4 → 2회
    - `0x10`(16) 4 → 2회
    - `0x20`(32) 5 → 4회
    - `0x28`(40) 2 → 0회
    - `0x3f`(63) 2 → 0회
    - `0x4f`(79) 0 → 1회
    - `0x50`(80) 2 → 0회
    - `0x64`(100) 9 → 1회
    - `0xc8`(200) 2 → 0회
    - `0xf0`(240) 0 → 4회
    - `0xf8`(248) 2 → 0회
    - `0x268`(616) 0 → 2회
    - `0x500`(1280) 0 → 1회
    - `0x5a8`(1448) 1 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x18` 1 → 0회
    - `+0x48` 1 → 0회
    - `+0x68` 1 → 0회
    - `+0x78` 0 → 1회
    - `+0x80` 3 → 1회
    - `+0xa8` 3 → 0회
    - `+0xd0` 0 → 1회
    - `+0xf0` 0 → 1회
    - `+0x208` 4 → 1회
    - `+0x2f0` 0 → 1회

### game-ai\src\plan\sub_plan\death_battle.rs — `0xf9fbe0` → `0x11d4f30`   **EDITED**

- 크기 11431 → 1837 B · 명령 2423 → 403
- ★**사라진 소스 행**: death_battle.rs:310:95, death_battle.rs:509:36, utils.rs:69:17, utils.rs:71:14
- ★**생긴 소스 행**: death_battle.rs:1244:19, death_battle.rs:1245:20, entity.rs:1710:7
- 상수 변화 329종:
    - `0x9e3779b97f4a7c15`(-7046029254386353131) 1 → 0회
    - `0xd60e94ee392e1ef7`(-3022314549036572937) 1 → 0회
    - `0xdf3b645a1cac0831`(-2361183241434822607) 1 → 0회
    - `0xffffffffffffc180`(-16000) 1 → 0회
    - `0xfffffffffffffc18`(-1000) 1 → 0회
    - `0xfffffffffffffee0`(-288) 0 → 1회
    - `0xffffffffffffffea`(-22) 1 → 0회
    - `0xfffffffffffffff0`(-16) 8 → 4회
    - `0x10`(16) 13 → 4회
    - `0x13`(19) 0 → 1회
    - `0x14`(20) 2 → 0회
    - `0x1d`(29) 6 → 0회
    - `0x1e`(30) 1 → 0회
    - `0x1f`(31) 1 → 0회
    - `0x20`(32) 19 → 1회
    - `0x28`(40) 4 → 1회
    - `0x32`(50) 5 → 0회
    - `0x3c`(60) 1 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0xa0` 0 → 1회
    - `+0xb0` 0 → 1회
    - `+0xd0` 0 → 2회
    - `+0xd8` 0 → 1회
    - `+0x108` 2 → 0회
    - `+0x208` 2 → 1회
    - `+0x2b0` 4 → 0회
    - `+0x2b8` 4 → 0회
    - `+0x2e8` 0 → 1회
    - `+0x338` 0 → 1회

### game-ai\src\plan\sub_plan\death_battle.rs — `0xf94570` → `0x11d1a90`   **EDITED**

- 크기 891 → 635 B · 명령 195 → 168
- ★**사라진 소스 행**: death_battle.rs:109:21
- ★**생긴 소스 행**: death_battle.rs:1434:23
- 상수 변화 53종:
    - `0xffffffffffffec00`(-5120) 2 → 0회
    - `0xfffffffffffffec8`(-312) 2 → 0회
    - `0xffffffffffffffd8`(-40) 0 → 1회
    - `0xfffffffffffffff0`(-16) 0 → 1회
    - `0x10`(16) 2 → 1회
    - `0x48`(72) 0 → 2회
    - `0x64`(100) 2 → 0회
    - `0xd8`(216) 2 → 0회
    - `0x120`(288) 0 → 1회
    - `0x2d8`(728) 0 → 1회
    - `0xffff`(65535) 2 → 0회
    - `0x249f0`(150000) 0 → 1회
    - `0x72656469`(1919247465) 0 → 1회
    - `0x140f657e0`(5384853472) 2 → 0회
    - `0x140f94609`(5385045513) 1 → 0회
    - `0x140f9460b`(5385045515) 4 → 0회
    - `0x140f94622`(5385045538) 1 → 0회
    - `0x140f94629`(5385045545) 1 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x228` 1 → 0회
    - `+0x2b8` 0 → 1회

### game-ai\src\plan\sub_plan\defense_nexus.rs — `0x11f09e0` → `0x110dca0`   **EDITED**

- 크기 6788 → 6149 B · 명령 1366 → 1246
- ★**사라진 소스 행**: defense_nexus.rs:30:8, defense_nexus.rs:96:95, defense_nexus.rs:134:95, defense_nexus.rs:228:19, defense_nexus.rs:228:97
- ★**생긴 소스 행**: ai_utils.rs:22:3, defense_nexus.rs:96:43, defense_nexus.rs:124:43, defense_nexus.rs:218:45
- 상수 변화 270종:
    - `0x18`(24) 3 → 0회
    - `0x140`(320) 1 → 0회
    - `0x1d0`(464) 0 → 1회
    - `0x210`(528) 1 → 0회
    - `0x2c8`(712) 0 → 2회
    - `0x2d8`(728) 0 → 1회
    - `0x2e8`(744) 2 → 0회
    - `0x500`(1280) 4 → 0회
    - `0x1018`(4120) 1 → 0회
    - `0x140f7e350`(5384954704) 0 → 1회
    - `0x140ff91c0`(5385458112) 0 → 10회
    - `0x140ffb210`(5385466384) 0 → 1회
    - `0x14100b820`(5385533472) 1 → 0회
    - `0x14100bb90`(5385534352) 1 → 0회
    - `0x14100c850`(5385537616) 1 → 0회
    - `0x141015280`(5385572992) 2 → 0회
    - `0x141017f80`(5385584512) 2 → 0회
    - `0x141019d10`(5385592080) 1 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x208` 13 → 10회

### game-ai\src\plan\sub_plan\defense_nexus.rs — `0x11f28b0` → `0x110fcf0`   **EDITED**

- 크기 1133 → 999 B · 명령 213 → 219
- ★**사라진 소스 행**: defense_nexus.rs:206:10
- ★**생긴 소스 행**: ai_utils.rs:22:3, defense_nexus.rs:260:43
- 상수 변화 55종:
    - `0xe38e38e38e38e38f`(-2049638230412172401) 3 → 0회
    - `0xffffffffffffff70`(-144) 1 → 0회
    - `0x28`(40) 1 → 0회
    - `0x30`(48) 2 → 0회
    - `0x32`(50) 25 → 0회
    - `0x64`(100) 20 → 1회
    - `0x90`(144) 3 → 0회
    - `0x98`(152) 0 → 3회
    - `0xa8`(168) 0 → 1회
    - `0x1b0`(432) 1 → 0회
    - `0x240`(576) 1 → 0회
    - `0x3f0`(1008) 2 → 0회
    - `0x480`(1152) 2 → 0회
    - `0x7efb`(32507) 0 → 1회
    - `0x100010000`(4295032832) 1 → 0회
    - `0x141015280`(5385572992) 1 → 0회
    - `0x141017f80`(5385584512) 1 → 0회
    - `0x141104cf0`(5386554608) 0 → 1회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x208` 0 → 2회

### game-ai\src\plan\sub_plan\defense_nexus.rs — `0x11f2d20` → `0x1104cf0`   **EDITED**

- 크기 1399 → 360 B · 명령 301 → 88
- ★**사라진 소스 행**: defense_nexus.rs:270:17, defense_nexus.rs:270:95, defense_nexus.rs:290:55, defense_nexus.rs:298:54, defense_nexus.rs:306:55, defense_nexus.rs:322:62
- ★**생긴 소스 행**: defense_nexus.rs:298:15, defense_nexus.rs:298:50
- 상수 변화 55종:
    - `0xfffffffffffe7961`(-99999) 1 → 0회
    - `0x60`(96) 0 → 2회
    - `0x64`(100) 2 → 0회
    - `0x98`(152) 1 → 0회
    - `0xa8`(168) 1 → 0회
    - `0xb8`(184) 2 → 0회
    - `0xe8`(232) 1 → 0회
    - `0x100`(256) 0 → 1회
    - `0x5f0`(1520) 1 → 0회
    - `0x600`(1536) 1 → 0회
    - `0x610`(1552) 1 → 0회
    - `0x4317`(17175) 1 → 0회
    - `0x140f707d0`(5384898512) 1 → 0회
    - `0x140f7d530`(5384951088) 1 → 0회
    - `0x14108e660`(5386069600) 0 → 1회
    - `0x141104d88`(5386554760) 0 → 1회
    - `0x141104dac`(5386554796) 0 → 2회
    - `0x141104dd1`(5386554833) 0 → 2회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x208` 8 → 3회

### game-ai\src\plan\sub_plan\epic_poke.rs — `0xf9e930` → `0x11060e0`   **EDITED**

- 크기 714 → 846 B · 명령 174 → 212
- ★**사라진 소스 행**: epic_poke.rs:225:17, epic_poke.rs:225:95
- ★**생긴 소스 행**: ai_utils.rs:22:3, epic_poke.rs:185:41
- 상수 변화 43종:
    - `0x40`(64) 2 → 0회
    - `0x48`(72) 0 → 2회
    - `0x198`(408) 0 → 2회
    - `0x1c8`(456) 0 → 2회
    - `0x38b8`(14520) 2 → 0회
    - `0x140f707d0`(5384898512) 1 → 0회
    - `0x140f9e9d1`(5385087441) 1 → 0회
    - `0x140f9e9d5`(5385087445) 1 → 0회
    - `0x140f9e9f6`(5385087478) 1 → 0회
    - `0x140f9ea7a`(5385087610) 3 → 0회
    - `0x140f9ea7c`(5385087612) 2 → 0회
    - `0x140f9eaa4`(5385087652) 1 → 0회
    - `0x140f9ead7`(5385087703) 4 → 0회
    - `0x140f9eb1d`(5385087773) 1 → 0회
    - `0x140f9eb6d`(5385087853) 3 → 0회
    - `0x140f9ebc6`(5385087942) 1 → 0회
    - `0x140f9ebd4`(5385087956) 1 → 0회
    - `0x140f9ebe7`(5385087975) 1 → 0회

### game-ai\src\plan\sub_plan\epic_poke.rs — `0xf6d9d0` → `0x1107f50`   **EDITED**

- 크기 1302 → 539 B · 명령 298 → 134
- ★**사라진 소스 행**: epic_poke.rs:178:19, epic_poke.rs:178:97, epic_poke.rs:186:95, epic_poke.rs:191:53, entity.rs:1657:7
- ★**생긴 소스 행**: epic_poke.rs:56:50
- 상수 변화 52종:
    - `0x10`(16) 2 → 1회
    - `0x1d`(29) 3 → 0회
    - `0x38`(56) 0 → 2회
    - `0xa8`(168) 2 → 0회
    - `0xf0`(240) 1 → 0회
    - `0x210`(528) 1 → 0회
    - `0x500`(1280) 1 → 0회
    - `0x4e20`(20000) 1 → 0회
    - `0x140f64630`(5384848944) 3 → 0회
    - `0x140f6db0f`(5384887055) 3 → 0회
    - `0x140f6db12`(5384887058) 4 → 0회
    - `0x140f6db8c`(5384887180) 1 → 0회
    - `0x140f6dbfe`(5384887294) 1 → 0회
    - `0x140f6dc55`(5384887381) 2 → 0회
    - `0x140f6dc65`(5384887397) 1 → 0회
    - `0x140f6dc9b`(5384887451) 1 → 0회
    - `0x140f6dcd0`(5384887504) 2 → 0회
    - `0x140f6dcfe`(5384887550) 1 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x40` 1 → 0회
    - `+0xf8` 1 → 0회
    - `+0x208` 1 → 0회

### game-ai\src\plan\sub_plan\hide.rs — `0x12e2d90` → `0x11e9490`   **EDITED**

- 크기 7245 → 7490 B · 명령 1411 → 1487
- ★**사라진 소스 행**: hide.rs:45:95, hide.rs:48:24, hide.rs:151:17, hide.rs:151:95, hide.rs:223:69, hide.rs:223:121, hide.rs:232:67, hide.rs:232:119, hide.rs:250:67, hide.rs:250:119
- ★**생긴 소스 행**: ai_utils.rs:22:3, hide.rs:45:24, hide.rs:53:43, hide.rs:154:47, hide.rs:162:45, hide.rs:178:45, hide.rs:239:43
- 상수 변화 247종:
    - `0x10`(16) 5 → 6회
    - `0x18`(24) 0 → 1회
    - `0x20`(32) 0 → 1회
    - `0x47`(71) 3 → 0회
    - `0x78`(120) 1 → 5회
    - `0xc0`(192) 2 → 1회
    - `0xf0`(240) 27 → 25회
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x344`(836) 1 → 0회
    - `0x610`(1552) 1 → 0회
    - `0xa50`(2640) 0 → 1회
    - `0x24f8`(9464) 0 → 2회
    - `0x25a8`(9640) 2 → 0회
    - `0x140ff91c0`(5385458112) 0 → 12회
    - `0x14100f720`(5385549600) 0 → 1회
    - `0x14100f980`(5385550208) 0 → 1회
    - `0x1410222b0`(5385626288) 0 → 2회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x28` 1 → 5회
    - `+0xd0` 2 → 0회
    - `+0xf8` 2 → 6회
    - `+0x168` 1 → 5회

### game-ai\src\plan\sub_plan\jungle.rs — `0x12d1d90` → `0x102b990`   **EDITED**

- 크기 12822 → 13714 B · 명령 2487 → 2626
- ★**사라진 소스 행**: passive_jungle.rs:1390:18, jungle.rs:87:97, jungle.rs:128:27, jungle.rs:253:95, jungle.rs:254:63, jungle.rs:325:97, jungle.rs:358:95, jungle.rs:406:61
- ★**생긴 소스 행**: ai_utils.rs:22:3, jungle.rs:87:45, jungle.rs:260:43, jungle.rs:261:63, jungle.rs:355:61, jungle.rs:411:45, jungle.rs:428:43
- 상수 변화 447종:
    - `0xfffffffffffffc18`(-1000) 0 → 4회
    - `0xfffffffffffffc9e`(-866) 0 → 8회
    - `0xfffffffffffffe0c`(-500) 0 → 8회
    - `0x10`(16) 3 → 4회
    - `0x18`(24) 1 → 2회
    - `0x20`(32) 1 → 2회
    - `0x28`(40) 1 → 3회
    - `0x40`(64) 3 → 1회
    - `0x78`(120) 3 → 6회
    - `0x1f4`(500) 0 → 8회
    - `0x210`(528) 2 → 0회
    - `0x258`(600) 0 → 2회
    - `0x2d8`(728) 0 → 1회
    - `0x362`(866) 0 → 8회
    - `0x390`(912) 2 → 0회
    - `0x3e8`(1000) 0 → 4회
    - `0x600`(1536) 1 → 0회
    - `0x910`(2320) 1 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x28` 1 → 5회
    - `+0xf8` 6 → 10회
    - `+0x168` 1 → 5회

### game-ai\src\plan\sub_plan\jungle.rs — `0x12d5520` → `0x102f4b0`   **EDITED**

- 크기 1084 → 870 B · 명령 247 → 206
- ★**사라진 소스 행**: jungle.rs:442:17, jungle.rs:442:95, jungle.rs:452:138, jungle.rs:465:136, jungle.rs:477:138
- ★**생긴 소스 행**: ai_utils.rs:22:3, jungle.rs:462:43
- 상수 변화 54종:
    - `0xfffffffffffe7961`(-99999) 1 → 0회
    - `0x68`(104) 2 → 0회
    - `0x98`(152) 0 → 2회
    - `0x5f0`(1520) 1 → 0회
    - `0x600`(1536) 1 → 0회
    - `0x610`(1552) 1 → 0회
    - `0x140f707d0`(5384898512) 1 → 0회
    - `0x140f81080`(5384966272) 1 → 0회
    - `0x14102f543`(5385680195) 0 → 1회
    - `0x14102f548`(5385680200) 0 → 1회
    - `0x14102f576`(5385680246) 0 → 2회
    - `0x14102f5c7`(5385680327) 0 → 1회
    - `0x14102f5cc`(5385680332) 0 → 1회
    - `0x14102f5fa`(5385680378) 0 → 3회
    - `0x14102f741`(5385680705) 0 → 3회
    - `0x14102f774`(5385680756) 0 → 1회
    - `0x14102f77e`(5385680766) 0 → 8회
    - `0x14102f7d2`(5385680850) 0 → 1회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x208` 3 → 0회

### game-ai\src\plan\sub_plan\line_defense.rs — `0x11c0840` → `0x100c8f0`   **EDITED**

- 크기 2536 → 2536 B · 명령 545 → 545
- ★**사라진 소스 행**: line_defense.rs:920:19, line_defense.rs:920:97
- ★**생긴 소스 행**: ai_utils.rs:22:3, line_defense.rs:905:45
- 상수 변화 88종:
    - `0x140f7c1e0`(5384946144) 1 → 0회
    - `0x140fed430`(5385409584) 0 → 1회
    - `0x14100c9f6`(5385538038) 0 → 1회
    - `0x14100cb54`(5385538388) 0 → 7회
    - `0x14100cb5f`(5385538399) 0 → 6회
    - `0x14100cc2d`(5385538605) 0 → 1회
    - `0x14100cc6a`(5385538666) 0 → 1회
    - `0x14100cc9d`(5385538717) 0 → 1회
    - `0x14100cd1c`(5385538844) 0 → 1회
    - `0x14100ce00`(5385539072) 0 → 2회
    - `0x14100ce70`(5385539184) 0 → 1회
    - `0x14100ce7b`(5385539195) 0 → 1회
    - `0x14100ce9b`(5385539227) 0 → 1회
    - `0x14100cebd`(5385539261) 0 → 1회
    - `0x14100ced6`(5385539286) 0 → 1회
    - `0x14100cef7`(5385539319) 0 → 1회
    - `0x14100cf0e`(5385539342) 0 → 1회
    - `0x14100cf7a`(5385539450) 0 → 7회

### game-ai\src\plan\sub_plan\line_defense.rs — `0x11e5750` → `0x102fdb0`   **EDITED**

- 크기 345 → 345 B · 명령 99 → 99
- ★**사라진 소스 행**: line_defense.rs:621:45
- ★**생긴 소스 행**: line_defense.rs:706:41
- 상수 변화 22종:
    - `0x141002830`(5385496624) 0 → 1회
    - `0x141002ae0`(5385497312) 0 → 1회
    - `0x14102fdc5`(5385682373) 0 → 1회
    - `0x14102fdc9`(5385682377) 0 → 1회
    - `0x14102fe03`(5385682435) 0 → 2회
    - `0x14102fe1b`(5385682459) 0 → 3회
    - `0x14102fe25`(5385682469) 0 → 1회
    - `0x14102feea`(5385682666) 0 → 2회
    - `0x14102fefb`(5385682683) 0 → 1회
    - `0x1411bde30`(5387312688) 1 → 0회
    - `0x1411be0e0`(5387313376) 1 → 0회
    - `0x1411e5765`(5387474789) 1 → 0회
    - `0x1411e5769`(5387474793) 1 → 0회
    - `0x1411e57a3`(5387474851) 2 → 0회
    - `0x1411e57bb`(5387474875) 3 → 0회
    - `0x1411e57c5`(5387474885) 1 → 0회
    - `0x1411e588a`(5387475082) 2 → 0회
    - `0x1411e589b`(5387475099) 1 → 0회

### game-ai\src\plan\sub_plan\line_defense.rs — `0x11ee800` → `0x1039e30`   **EDITED**

- 크기 1391 → 1391 B · 명령 239 → 239
- ★**사라진 소스 행**: line_defense.rs:446:17, line_defense.rs:446:95
- ★**생긴 소스 행**: ai_utils.rs:22:3, line_defense.rs:450:43
- 상수 변화 48종:
    - `0x141039eac`(5385723564) 0 → 1회
    - `0x141039eb1`(5385723569) 0 → 1회
    - `0x141039f70`(5385723760) 0 → 1회
    - `0x141039f8b`(5385723787) 0 → 1회
    - `0x141039fa0`(5385723808) 0 → 1회
    - `0x14103a059`(5385723993) 0 → 2회
    - `0x14103a0d0`(5385724112) 0 → 1회
    - `0x14103a0ec`(5385724140) 0 → 1회
    - `0x14103a100`(5385724160) 0 → 1회
    - `0x14103a1bf`(5385724351) 0 → 1회
    - `0x14103a1d0`(5385724368) 0 → 1회
    - `0x14103a1ec`(5385724396) 0 → 1회
    - `0x14103a200`(5385724416) 0 → 1회
    - `0x14103a2bf`(5385724607) 0 → 1회
    - `0x14103a2d0`(5385724624) 0 → 1회
    - `0x14103a2e4`(5385724644) 0 → 1회
    - `0x14103a2f0`(5385724656) 0 → 1회
    - `0x14103a366`(5385724774) 0 → 6회

### game-ai\src\plan\sub_plan\line_defense.rs — `0x11eed70` → `0x103a3a0`   **EDITED**

- 크기 6960 → 6177 B · 명령 1475 → 1309
- ★**사라진 소스 행**: line_defense.rs:862:30, line_defense.rs:946:95, line_defense.rs:954:55, line_defense.rs:962:54, line_defense.rs:970:55, line_defense.rs:1039:17, line_defense.rs:1039:95
- ★**생긴 소스 행**: ai_utils.rs:22:3, line_defense.rs:595:30, line_defense.rs:931:43, line_defense.rs:940:63, line_defense.rs:1010:43, line_defense.rs:1184:8
- 상수 변화 245종:
    - `0x20`(32) 8 → 6회
    - `0x2c`(44) 0 → 1회
    - `0x64`(100) 16 → 8회
    - `0x208`(520) 2 → 0회
    - `0x238`(568) 0 → 2회
    - `0x538`(1336) 1 → 0회
    - `0x570`(1392) 1 → 0회
    - `0x5f0`(1520) 1 → 0회
    - `0x3b9aca00`(1000000000) 7 → 4회
    - `0xffffffff`(4294967295) 6 → 5회
    - `0x140f707d0`(5384898512) 3 → 0회
    - `0x140f7c1e0`(5384946144) 1 → 0회
    - `0x140f7d530`(5384951088) 5 → 0회
    - `0x140fed520`(5385409824) 0 → 1회
    - `0x140ffe710`(5385479952) 0 → 4회
    - `0x141001390`(5385491344) 0 → 3회
    - `0x14100d360`(5385540448) 0 → 2회
    - `0x14100dee0`(5385543392) 0 → 2회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x208` 4 → 2회

### game-ai\src\plan\sub_plan\line_defense.rs — `0x11e9220` → `0x1034130`   **EDITED**

- 크기 19599 → 21080 B · 명령 3774 → 4162
- ★**사라진 소스 행**: line_defense.rs:223:95, line_defense.rs:301:40, line_defense.rs:392:97, line_defense.rs:512:29, line_defense.rs:531:97, line_defense.rs:737:58, line_defense.rs:832:113
- ★**생긴 소스 행**: ai_utils.rs:22:3, fight_check.rs:297:17, fight_check.rs:301:20, line_defense.rs:228:43, line_defense.rs:275:40, line_defense.rs:399:45, line_defense.rs:533:43, line_defense.rs:763:52, line_defense.rs:841:109
- 상수 변화 749종:
    - `0xfffffffffffffff0`(-16) 0 → 4회
    - `0x10`(16) 21 → 30회
    - `0x64`(100) 2 → 5회
    - `0xf0`(240) 59 → 54회
    - `0x120`(288) 0 → 1회
    - `0x1a1`(417) 3 → 2회
    - `0x1d0`(464) 0 → 1회
    - `0x2d8`(728) 0 → 1회
    - `0x309`(777) 1 → 2회
    - `0x558`(1368) 0 → 2회
    - `0x758`(1880) 2 → 0회
    - `0x5f5e1`(390625) 5 → 9회
    - `0x140f482d0`(5384733392) 1 → 0회
    - `0x140f4fa10`(5384763920) 1 → 0회
    - `0x140f53a70`(5384780400) 2 → 0회
    - `0x140f59240`(5384802880) 0 → 1회
    - `0x140f780b0`(5384929456) 0 → 1회
    - `0x140f7c250`(5384946256) 0 → 1회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x2b0` 0 → 2회
    - `+0x2b8` 0 → 3회
    - `+0x328` 0 → 1회

### game-ai\src\plan\sub_plan\line_defense.rs — `0x11be0e0` → `0x1002ae0`   **EDITED**

- 크기 854 → 838 B · 명령 223 → 223
- ★**사라진 소스 행**: line_defense.rs:583:42, line_defense.rs:596:80
- ★**생긴 소스 행**: line_defense.rs:670:38, line_defense.rs:683:76
- 상수 변화 46종:
    - `0x141002830`(5385496624) 0 → 1회
    - `0x141002b94`(5385497492) 0 → 1회
    - `0x141002c75`(5385497717) 0 → 1회
    - `0x141002c7a`(5385497722) 0 → 3회
    - `0x141002c7c`(5385497724) 0 → 4회
    - `0x141002c90`(5385497744) 0 → 1회
    - `0x141002c9b`(5385497755) 0 → 1회
    - `0x141002cb7`(5385497783) 0 → 1회
    - `0x141002cd8`(5385497816) 0 → 2회
    - `0x141002d1a`(5385497882) 0 → 1회
    - `0x141002d8f`(5385497999) 0 → 3회
    - `0x141002de6`(5385498086) 0 → 1회
    - `0x141002df4`(5385498100) 0 → 1회
    - `0x141002e02`(5385498114) 0 → 1회
    - `0x141002e10`(5385498128) 0 → 1회
    - `0x1410a9a50`(5386181200) 1 → 0회
    - `0x1410c7720`(5386303264) 0 → 1회
    - `0x1410ca720`(5386315552) 0 → 1회

### game-ai\src\plan\sub_plan\line_defense.rs — `0x11db8c0` → `0x1001390`   **EDITED**

- 크기 514 → 664 B · 명령 143 → 160
- ★**사라진 소스 행**: line_defense.rs:1431:3
- 상수 변화 41종:
    - `0x20`(32) 4 → 2회
    - `0x2c`(44) 0 → 1회
    - `0x3f`(63) 1 → 0회
    - `0x48`(72) 2 → 0회
    - `0xb8`(184) 0 → 2회
    - `0x2ee`(750) 1 → 0회
    - `0x3e8`(1000) 1 → 0회
    - `0x640`(1600) 1 → 0회
    - `0xfa0`(4000) 1 → 0회
    - `0x14100140c`(5385491468) 0 → 1회
    - `0x141001439`(5385491513) 0 → 1회
    - `0x14100143d`(5385491517) 0 → 1회
    - `0x141001471`(5385491569) 0 → 1회
    - `0x141001475`(5385491573) 0 → 1회
    - `0x14100148d`(5385491597) 0 → 1회
    - `0x14100149b`(5385491611) 0 → 10회
    - `0x1410014e8`(5385491688) 0 → 1회
    - `0x1410014ea`(5385491690) 0 → 1회

### game-ai\src\plan\sub_plan\line_wait.rs — `0x10d49d0` → `0x11dbad0`   **EDITED**

- 크기 1227 → 360 B · 명령 272 → 95
- ★**사라진 소스 행**: line_wait.rs:228:93, line_wait.rs:243:53, line_wait.rs:251:52, line_wait.rs:259:53
- ★**생긴 소스 행**: line_wait.rs:159:59, line_wait.rs:160:38
- 상수 변화 53종:
    - `0xfffffffffffe7961`(-99999) 1 → 0회
    - `0x28`(40) 0 → 2회
    - `0x64`(100) 1 → 0회
    - `0x98`(152) 2 → 0회
    - `0xf0`(240) 0 → 1회
    - `0x5f0`(1520) 1 → 0회
    - `0x600`(1536) 1 → 0회
    - `0x610`(1552) 1 → 0회
    - `0x1018`(4120) 0 → 1회
    - `0x140f707d0`(5384898512) 1 → 0회
    - `0x140f7cbe0`(5384948704) 0 → 1회
    - `0x140f7d530`(5384951088) 1 → 0회
    - `0x1410394f0`(5385721072) 1 → 0회
    - `0x141039f30`(5385723696) 1 → 0회
    - `0x1410d4a2c`(5386357292) 1 → 0회
    - `0x1410d4b1c`(5386357532) 1 → 0회
    - `0x1410d4b25`(5386357541) 2 → 0회
    - `0x1410d4b3e`(5386357566) 1 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x208` 4 → 1회

### game-ai\src\plan\sub_plan\line_wait.rs — `0x10d4ea0` → `0x11dbc40`   **EDITED**

- 크기 1815 → 1191 B · 명령 369 → 271
- ★**사라진 소스 행**: line_wait.rs:179:15
- ★**생긴 소스 행**: ai_utils.rs:22:3, line_wait.rs:232:41
- 상수 변화 63종:
    - `0x78`(120) 0 → 1회
    - `0xb8`(184) 0 → 2회
    - `0xe8`(232) 1 → 0회
    - `0xf0`(240) 4 → 0회
    - `0x248`(584) 2 → 0회
    - `0x7d00`(32000) 1 → 0회
    - `0xe2900`(928000) 2 → 0회
    - `0x14100c850`(5385537616) 1 → 0회
    - `0x14100da60`(5385542240) 0 → 1회
    - `0x141030be0`(5385685984) 3 → 0회
    - `0x1410a80d0`(5386174672) 4 → 0회
    - `0x1410a9ca0`(5386181792) 1 → 0회
    - `0x1410d4f9b`(5386358683) 1 → 0회
    - `0x1410d515a`(5386359130) 3 → 0회
    - `0x1410d518a`(5386359178) 3 → 0회
    - `0x1410d51bb`(5386359227) 3 → 0회
    - `0x1410d51e0`(5386359264) 1 → 0회
    - `0x1410d51eb`(5386359275) 3 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x208` 0 → 1회

### game-ai\src\plan\sub_plan\obj_contest.rs — `0x10f8ec0` → `0x11e3670`   **EDITED**

- 크기 3317 → 1744 B · 명령 648 → 347
- ★**사라진 소스 행**: obj_contest.rs:43:17, obj_contest.rs:43:95
- ★**생긴 소스 행**: ai_utils.rs:22:3, obj_contest.rs:43:43
- 상수 변화 100종:
    - `0x28`(40) 2 → 0회
    - `0x40`(64) 2 → 1회
    - `0x78`(120) 2 → 0회
    - `0xf0`(240) 9 → 7회
    - `0x198`(408) 0 → 2회
    - `0x1a8`(424) 2 → 0회
    - `0x210`(528) 1 → 0회
    - `0x600`(1536) 2 → 1회
    - `0x1018`(4120) 2 → 0회
    - `0x7d00`(32000) 3 → 2회
    - `0x13880`(80000) 2 → 1회
    - `0xe2900`(928000) 6 → 4회
    - `0xbfffffff`(3221225471) 2 → 1회
    - `0x140ff91c0`(5385458112) 0 → 4회
    - `0x141030be0`(5385685984) 7 → 0회
    - `0x1410a80d0`(5386174672) 1 → 0회
    - `0x1410d3c10`(5386353680) 1 → 0회
    - `0x1410f9044`(5386506308) 1 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x28` 2 → 0회
    - `+0xf8` 3 → 1회
    - `+0x168` 2 → 0회

### game-ai\src\plan\sub_plan\objective_check.rs — `0xf948f0` → `0x1104e60`   **EDITED**

- 크기 2660 → 2197 B · 명령 525 → 428
- ★**사라진 소스 행**: objective_check.rs:51:15, objective_check.rs:51:93
- ★**생긴 소스 행**: ai_utils.rs:22:3, objective_check.rs:51:41
- 상수 변화 95종:
    - `0x28`(40) 1 → 0회
    - `0x78`(120) 1 → 0회
    - `0x210`(528) 1 → 0회
    - `0x1018`(4120) 1 → 0회
    - `0x140f64630`(5384848944) 2 → 0회
    - `0x140f94a26`(5385046566) 1 → 0회
    - `0x140f94a4f`(5385046607) 1 → 0회
    - `0x140f94b01`(5385046785) 1 → 0회
    - `0x140f94b2d`(5385046829) 1 → 0회
    - `0x140f94b73`(5385046899) 1 → 0회
    - `0x140f94b8c`(5385046924) 1 → 0회
    - `0x140f94c30`(5385047088) 2 → 0회
    - `0x140f94c51`(5385047121) 1 → 0회
    - `0x140f94c6c`(5385047148) 1 → 0회
    - `0x140f94c80`(5385047168) 2 → 0회
    - `0x140f94c9d`(5385047197) 1 → 0회
    - `0x140f94cb8`(5385047224) 1 → 0회
    - `0x140f94d68`(5385047400) 1 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x28` 1 → 0회
    - `+0xf8` 2 → 1회
    - `+0x168` 1 → 0회

### game-ai\src\plan\sub_plan\objective_hunt.rs — `0x11e38f0` → `0x10297e0`   **EDITED**

- 크기 931 → 907 B · 명령 216 → 216
- ★**사라진 소스 행**: objective_hunt.rs:48:15, objective_hunt.rs:48:93
- ★**생긴 소스 행**: ai_utils.rs:22:3, objective_hunt.rs:48:41
- 상수 변화 52종:
    - `0x141029863`(5385656419) 0 → 1회
    - `0x141029940`(5385656640) 0 → 1회
    - `0x141029982`(5385656706) 0 → 1회
    - `0x141029989`(5385656713) 0 → 1회
    - `0x141029a65`(5385656933) 0 → 1회
    - `0x141029aad`(5385657005) 0 → 2회
    - `0x141029ab5`(5385657013) 0 → 1회
    - `0x141029ac7`(5385657031) 0 → 1회
    - `0x141029acd`(5385657037) 0 → 1회
    - `0x141029ad4`(5385657044) 0 → 1회
    - `0x141029ae2`(5385657058) 0 → 1회
    - `0x141029af4`(5385657076) 0 → 1회
    - `0x141029afc`(5385657084) 0 → 2회
    - `0x141029b00`(5385657088) 0 → 1회
    - `0x141029b02`(5385657090) 0 → 2회
    - `0x141029b04`(5385657092) 0 → 9회
    - `0x141029b12`(5385657106) 0 → 2회
    - `0x141029b20`(5385657120) 0 → 1회

### game-ai\src\plan\sub_plan\objective_hunt.rs — `0x11e3ca0` → `0x1029b70`   **EDITED**

- 크기 4224 → 4276 B · 명령 1000 → 1020
- ★**사라진 소스 행**: objective_hunt.rs:620:15, objective_hunt.rs:620:93, objective_hunt.rs:682:16
- ★**생긴 소스 행**: ai_utils.rs:22:3, objective_hunt.rs:589:41
- 상수 변화 162종:
    - `0x83`(131) 0 → 1회
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 2회
    - `0x140f482d0`(5384733392) 15 → 0회
    - `0x140f59240`(5384802880) 0 → 15회
    - `0x141029c07`(5385657351) 0 → 1회
    - `0x141029c2b`(5385657387) 0 → 1회
    - `0x141029c31`(5385657393) 0 → 1회
    - `0x141029cd0`(5385657552) 0 → 1회
    - `0x141029cd5`(5385657557) 0 → 1회
    - `0x141029d93`(5385657747) 0 → 1회
    - `0x141029da1`(5385657761) 0 → 1회
    - `0x141029da7`(5385657767) 0 → 1회
    - `0x141029dd1`(5385657809) 0 → 7회
    - `0x141029dd3`(5385657811) 0 → 1회
    - `0x141029dfd`(5385657853) 0 → 1회
    - `0x141029ed2`(5385658066) 0 → 1회
    - `0x141029f84`(5385658244) 0 → 2회

### game-ai\src\plan\sub_plan\objective_hunt.rs — `0x11e3210` → `0x1029140`   **EDITED**

- 크기 1251 → 1186 B · 명령 278 → 267
- ★**사라진 소스 행**: objective_hunt.rs:556:15, objective_hunt.rs:556:93, objective_hunt.rs:566:129, objective_hunt.rs:573:127, objective_hunt.rs:580:129, objective_hunt.rs:588:56
- ★**생긴 소스 행**: ai_utils.rs:22:3, act_gates.rs:43:56, objective_hunt.rs:542:41, objective_hunt.rs:556:58
- 상수 변화 59종:
    - `0xfffffffffffe7961`(-99999) 1 → 2회
    - `0x88`(136) 2 → 0회
    - `0xa8`(168) 0 → 2회
    - `0x140f707d0`(5384898512) 1 → 0회
    - `0x1410292ae`(5385654958) 0 → 1회
    - `0x141029300`(5385655040) 0 → 2회
    - `0x14102930c`(5385655052) 0 → 1회
    - `0x14102933b`(5385655099) 0 → 1회
    - `0x141029342`(5385655106) 0 → 1회
    - `0x141029362`(5385655138) 0 → 1회
    - `0x141029365`(5385655141) 0 → 4회
    - `0x1410293e3`(5385655267) 0 → 1회
    - `0x1410293ea`(5385655274) 0 → 1회
    - `0x141029444`(5385655364) 0 → 1회
    - `0x141029479`(5385655417) 0 → 2회
    - `0x1410294c2`(5385655490) 0 → 1회
    - `0x1410294cb`(5385655499) 0 → 1회
    - `0x1410294f0`(5385655536) 0 → 1회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x208` 4 → 2회

### game-ai\src\plan\sub_plan\objective_hunt.rs — `0x11e55f0` → `0x1025700`   **EDITED**

- 크기 341 → 13704 B · 명령 89 → 2691
- ★**사라진 소스 행**: objective_hunt.rs:447:7
- ★**생긴 소스 행**: ai_utils.rs:22:3, objective_hunt.rs:73:58, objective_hunt.rs:118:41, objective_hunt.rs:218:9, objective_hunt.rs:225:41, objective_hunt.rs:261:41, objective_hunt.rs:529:41, utils.rs:69:17, utils.rs:71:14
- 상수 변화 311종:
    - `0xa3d70a3d70a3d70b`(-6640827866535438581) 0 → 2회
    - `0xffffffffffffd120`(-12000) 0 → 1회
    - `0xfffffffffffffc18`(-1000) 0 → 4회
    - `0xfffffffffffffc9e`(-866) 0 → 8회
    - `0xfffffffffffffe0c`(-500) 0 → 8회
    - `0xffffffffffffff10`(-240) 0 → 2회
    - `0xffffffffffffffea`(-22) 0 → 4회
    - `0xfffffffffffffff0`(-16) 0 → 1회
    - `0x10`(16) 0 → 6회
    - `0x14`(20) 0 → 2회
    - `0x15`(21) 0 → 1회
    - `0x1d`(29) 0 → 7회
    - `0x20`(32) 0 → 13회
    - `0x24`(36) 0 → 1회
    - `0x2c`(44) 0 → 1회
    - `0x32`(50) 0 → 8회
    - `0x33`(51) 0 → 1회
    - `0x3f`(63) 0 → 4회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x28` 1 → 0회
    - `+0x40` 0 → 3회
    - `+0xe8` 0 → 2회
    - `+0xf8` 1 → 0회
    - `+0x108` 0 → 2회
    - `+0x168` 1 → 0회
    - `+0x208` 0 → 5회

### game-ai\src\plan\sub_plan\recall.rs — `0x11b65e0` → `0x11df9c0`   **EDITED**

- 크기 442 → 442 B · 명령 106 → 106
- ★**사라진 소스 행**: recall.rs:54:19, recall.rs:54:97
- ★**생긴 소스 행**: ai_utils.rs:22:3, recall.rs:54:45
- 상수 변화 30종:
    - `0x140f707d0`(5384898512) 1 → 0회
    - `0x1411b663f`(5387281983) 1 → 0회
    - `0x1411b6682`(5387282050) 3 → 0회
    - `0x1411b6697`(5387282071) 1 → 0회
    - `0x1411b66a2`(5387282082) 2 → 0회
    - `0x1411b66a8`(5387282088) 1 → 0회
    - `0x1411b66ac`(5387282092) 2 → 0회
    - `0x1411b66b4`(5387282100) 1 → 0회
    - `0x1411b6709`(5387282185) 1 → 0회
    - `0x1411b675d`(5387282269) 1 → 0회
    - `0x1411b676b`(5387282283) 1 → 0회
    - `0x1411b6779`(5387282297) 1 → 0회
    - `0x1411b6787`(5387282311) 1 → 0회
    - `0x1411bce20`(5387308576) 0 → 1회
    - `0x1411dfa1f`(5387450911) 0 → 1회
    - `0x1411dfa62`(5387450978) 0 → 3회
    - `0x1411dfa77`(5387450999) 0 → 1회
    - `0x1411dfa82`(5387451010) 0 → 2회

### game-ai\src\plan\sub_plan\recall.rs — `0x11b60c0` → `0x11df680`   **EDITED**

- 크기 1080 → 607 B · 명령 238 → 129
- ★**사라진 소스 행**: vec.rs:2710:37, vec.rs:2716:44, recall.rs:35:19, recall.rs:35:97
- ★**생긴 소스 행**: ai_utils.rs:22:3, recall.rs:35:45
- 상수 변화 37종:
    - `0xe8`(232) 1 → 0회
    - `0xf0`(240) 6 → 2회
    - `0x178`(376) 0 → 2회
    - `0x198`(408) 2 → 0회
    - `0x140ff91c0`(5385458112) 0 → 1회
    - `0x141030be0`(5385685984) 1 → 0회
    - `0x1410eb3d0`(5386449872) 0 → 1회
    - `0x141128c40`(5386701888) 0 → 1회
    - `0x1411335c0`(5386745280) 0 → 1회
    - `0x1411a9160`(5387227488) 0 → 2회
    - `0x1411afc70`(5387254896) 1 → 0회
    - `0x1411b1340`(5387260736) 2 → 0회
    - `0x1411b6273`(5387281011) 1 → 0회
    - `0x1411b6280`(5387281024) 1 → 0회
    - `0x1411b6300`(5387281152) 3 → 0회
    - `0x1411b6340`(5387281216) 4 → 0회
    - `0x1411b6349`(5387281225) 1 → 0회
    - `0x1411b63b7`(5387281335) 2 → 0회

### game-ai\src\plan\team_plan.rs — `0x113a5f0` → `0x1216970`   **EDITED**

- 크기 4372 → 4373 B · 명령 834 → 830
- ★**사라진 소스 행**: team_plan.rs:516:12
- ★**생긴 소스 행**: team_plan.rs:540:12
- 상수 변화 169종:
    - `0x11`(17) 0 → 1회
    - `0x80`(128) 0 → 1회
    - `0xaa`(170) 0 → 1회
    - `0xb0`(176) 0 → 1회
    - `0xf9`(249) 1 → 2회
    - `0x185`(389) 1 → 0회
    - `0x1a1`(417) 1 → 0회
    - `0x1ab`(427) 1 → 0회
    - `0x1b1`(433) 1 → 0회
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0xb00`(2816) 0 → 1회
    - `0x1410d1610`(5386343952) 2 → 0회
    - `0x14112e420`(5386724384) 1 → 0회
    - `0x141139670`(5386770032) 1 → 0회
    - `0x14113a687`(5386774151) 2 → 0회
    - `0x14113a6af`(5386774191) 4 → 0회
    - `0x14113a6b7`(5386774199) 5 → 0회

### game-ai\src\plan\team_plan.rs — `0x1139110` → `0x1217b00`   **EDITED**

- 크기 192 → 198 B · 명령 45 → 56
- ★**사라진 소스 행**: team_plan.rs:991:5
- ★**생긴 소스 행**: team_plan.rs:827:7
- 상수 변화 11종:
    - `0x1018`(4120) 0 → 1회
    - `0x14111c1e0`(5386650080) 1 → 0회
    - `0x141139144`(5386768708) 1 → 0회
    - `0x14113916f`(5386768751) 1 → 0회
    - `0x1411391ba`(5386768826) 1 → 0회
    - `0x141217b44`(5387680580) 0 → 1회
    - `0x141217ba5`(5387680677) 0 → 2회
    - `0x141217ba7`(5387680679) 0 → 2회
    - `0x141217bb3`(5387680691) 0 → 1회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x144628753`(5442275155) 0 → 1회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x40` 0 → 1회

### game-ai\src\plan\team_plan\audit.rs — `0x1047f60` → `0x1066f30`   **EDITED**

- 크기 264 → 264 B · 명령 71 → 71
- ★**사라진 소스 행**: audit.rs:384:25
- ★**생긴 소스 행**: audit.rs:383:21
- 상수 변화 10종:
    - `0x141047fee`(5385781230) 1 → 0회
    - `0x141047ff2`(5385781234) 2 → 0회
    - `0x141048047`(5385781319) 1 → 0회
    - `0x141048055`(5385781333) 1 → 0회
    - `0x141066fbe`(5385908158) 0 → 1회
    - `0x141066fc2`(5385908162) 0 → 2회
    - `0x141067017`(5385908247) 0 → 1회
    - `0x141067025`(5385908261) 0 → 1회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x144628753`(5442275155) 0 → 1회

### game-ai\src\plan\team_plan\cascade.rs — `0x11288a0` → `0x11f9a50`   **EDITED**

- 크기 22214 → 23760 B · 명령 4717 → 5017
- ★**사라진 소스 행**: cascade.rs:402:13, cascade.rs:404:18, cascade.rs:419:18, cascade.rs:421:20, cascade.rs:425:13, cascade.rs:439:16, cascade.rs:457:61, cascade.rs:470:22, cascade.rs:476:23, cascade.rs:486:30, cascade.rs:489:20, cascade.rs:496:34, cascade.rs:503:20, cascade.rs:528:13, cascade.rs:530:20, cascade.rs:542:20, cascade.rs:564:13, cascade.rs:607:16, cascade.rs:608:15, cascade.rs:615:19, cascade.rs:616:27, cascade.rs:623:25, cascade.rs:631:14, obj_contest.rs:18:45
- ★**생긴 소스 행**: ai_utils.rs:28:3, ai_utils.rs:1040:14, cascade.rs:391:9, cascade.rs:442:12, cascade.rs:461:12, cascade.rs:476:12, cascade.rs:478:14, cascade.rs:482:7, cascade.rs:507:55, cascade.rs:520:16, cascade.rs:527:15, cascade.rs:537:27, cascade.rs:540:12, cascade.rs:547:26, cascade.rs:554:12, cascade.rs:583:5, cascade.rs:585:12, cascade.rs:597:12, cascade.rs:644:10, cascade.rs:645:9, cascade.rs:652:13, cascade.rs:653:21, cascade.rs:660:19, obj_contest.rs:18:45
- 상수 변화 876종:
    - `0x10`(16) 3 → 2회
    - `0x1b`(27) 5 → 6회
    - `0x20`(32) 21 → 25회
    - `0x64`(100) 13 → 17회
    - `0x78`(120) 11 → 12회
    - `0x80`(128) 4 → 2회
    - `0xc0`(192) 0 → 1회
    - `0xff`(255) 57 → 41회
    - `0x11c`(284) 1 → 0회
    - `0x198`(408) 0 → 6회
    - `0x1a0`(416) 3 → 0회
    - `0x1c8`(456) 1 → 6회
    - `0x1d0`(464) 3 → 0회
    - `0x210`(528) 4 → 0회
    - `0x2d8`(728) 0 → 3회
    - `0x390`(912) 12 → 0회
    - `0x3a8`(936) 0 → 1회
    - `0x3e8`(1000) 0 → 3회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x28` 10 → 11회
    - `+0x40` 4 → 6회
    - `+0xf8` 10 → 11회
    - `+0x168` 10 → 11회
    - `+0x208` 4 → 7회

### game-ai\src\plan\team_plan\cascade.rs — `0x11509c0` → `0x11ffc70`   **EDITED**

- 크기 274 → 18889 B · 명령 77 → 4045
- ★**사라진 소스 행**: cascade.rs:429:54
- ★**생긴 소스 행**: ai_utils.rs:22:3, cascade.rs:23:10, cascade.rs:116:14, cascade.rs:119:14, cascade.rs:151:52, cascade.rs:218:18, cascade.rs:251:14, cascade.rs:313:67, cascade.rs:321:14, cascade.rs:339:10, cascade.rs:694:12, cascade.rs:697:14, objective_handlers.rs:33:60, objective_handlers.rs:63:8, line_objectives.rs:239:12, line_objectives.rs:241:14, line_objectives.rs:255:25, line_objectives.rs:259:14, line_objectives.rs:267:19, line_objectives.rs:270:46, line_objectives.rs:271:22, line_objectives.rs:279:12, line_objectives.rs:282:14, line_objectives.rs:334:14
- 상수 변화 486종:
    - `0xffffffffffffffb0`(-80) 0 → 2회
    - `0x10`(16) 0 → 4회
    - `0x14`(20) 0 → 10회
    - `0x16`(22) 0 → 1회
    - `0x17`(23) 0 → 1회
    - `0x18`(24) 0 → 1회
    - `0x19`(25) 0 → 2회
    - `0x1c`(28) 0 → 1회
    - `0x1e`(30) 0 → 10회
    - `0x1f`(31) 0 → 1회
    - `0x20`(32) 0 → 13회
    - `0x24`(36) 0 → 1회
    - `0x26`(38) 0 → 1회
    - `0x27`(39) 0 → 1회
    - `0x28`(40) 0 → 1회
    - `0x30`(48) 0 → 4회
    - `0x31`(49) 0 → 1회
    - `0x38`(56) 2 → 10회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x28` 1 → 0회
    - `+0x40` 0 → 1회
    - `+0xf8` 1 → 0회
    - `+0x168` 1 → 0회
    - `+0x208` 0 → 1회

### game-ai\src\plan\team_plan\obj_contest.rs — `0x1235720` → `0x11a5a10`   **EDITED**

- 크기 823 → 823 B · 명령 205 → 205
- ★**사라진 소스 행**: obj_contest.rs:18:45
- ★**생긴 소스 행**: obj_contest.rs:18:45
- 상수 변화 32종:
    - `0x1411a5b35`(5387213621) 0 → 1회
    - `0x1411a5b4b`(5387213643) 0 → 1회
    - `0x1411a5bc0`(5387213760) 0 → 2회
    - `0x1411a5bf1`(5387213809) 0 → 3회
    - `0x1411a5c1b`(5387213851) 0 → 1회
    - `0x1411a5c26`(5387213862) 0 → 1회
    - `0x1411a5c4d`(5387213901) 0 → 5회
    - `0x1411a5c86`(5387213958) 0 → 3회
    - `0x1411a5c88`(5387213960) 0 → 7회
    - `0x1411a5cda`(5387214042) 0 → 1회
    - `0x1411a5cdd`(5387214045) 0 → 1회
    - `0x1411a5ce1`(5387214049) 0 → 1회
    - `0x1411a5d0b`(5387214091) 0 → 1회
    - `0x1411a5d1e`(5387214110) 0 → 1회
    - `0x1411a5d34`(5387214132) 0 → 1회
    - `0x14123584b`(5387802699) 1 → 0회
    - `0x141235861`(5387802721) 1 → 0회
    - `0x1412358d0`(5387802832) 2 → 0회

### game-ai\src\plan\team_plan\obj_contest.rs — `0x111d430` → `0x11f7710`   **EDITED**

- 크기 1123 → 1157 B · 명령 260 → 267
- ★**사라진 소스 행**: obj_contest.rs:589:5
- ★**생긴 소스 행**: obj_contest.rs:535:5
- 상수 변화 62종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x1401f9a00`(5370780160) 1 → 0회
    - `0x1401ff190`(5370802576) 0 → 1회
    - `0x140ff7cd0`(5385452752) 0 → 1회
    - `0x141118dc0`(5386636736) 1 → 0회
    - `0x14111d530`(5386655024) 5 → 0회
    - `0x14111d53d`(5386655037) 1 → 0회
    - `0x14111d5e0`(5386655200) 2 → 0회
    - `0x14111d5ec`(5386655212) 1 → 0회
    - `0x14111d628`(5386655272) 1 → 0회
    - `0x14111d62c`(5386655276) 1 → 0회
    - `0x14111d62f`(5386655279) 4 → 0회
    - `0x14111d67d`(5386655357) 1 → 0회
    - `0x14111d6a0`(5386655392) 1 → 0회
    - `0x14111d6c2`(5386655426) 4 → 0회
    - `0x14111d6d8`(5386655448) 1 → 0회
    - `0x14111d6fb`(5386655483) 1 → 0회

### game-ai\src\plan\team_plan\obj_contest.rs — `0x111a680` → `0x11f4b10`   **EDITED**

- 크기 1745 → 1837 B · 명령 400 → 434
- ★**사라진 소스 행**: obj_contest.rs:1087:20
- ★**생긴 소스 행**: obj_contest.rs:1047:20
- 상수 변화 90종:
    - `0x20`(32) 0 → 2회
    - `0x64`(100) 0 → 3회
    - `0x198`(408) 0 → 1회
    - `0x1a0`(416) 1 → 0회
    - `0x1c8`(456) 0 → 1회
    - `0x1d0`(464) 1 → 0회
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140f4f4e0`(5384762592) 4 → 0회
    - `0x1410461f0`(5385773552) 1 → 0회
    - `0x1410a9a50`(5386181200) 1 → 0회
    - `0x1410fc480`(5386519680) 0 → 1회
    - `0x1411164c0`(5386626240) 3 → 0회
    - `0x14111a724`(5386643236) 1 → 0회
    - `0x14111a7c0`(5386643392) 6 → 0회
    - `0x14111a7cd`(5386643405) 1 → 0회
    - `0x14111a834`(5386643508) 1 → 0회
    - `0x14111a870`(5386643568) 1 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x80` 0 → 1회
    - `+0x90` 0 → 1회

### game-ai\src\plan\team_plan\obj_contest.rs — `0x122f8e0` → `0x11a0e50`   **EDITED**

- 크기 6008 → 5419 B · 명령 1286 → 1185
- ★**사라진 소스 행**: obj_contest.rs:1364:15, obj_contest.rs:1377:15, obj_contest.rs:1389:9, obj_contest.rs:1395:9
- ★**생긴 소스 행**: obj_contest.rs:1246:49, obj_contest.rs:1352:13, obj_contest.rs:1364:7, obj_contest.rs:1370:7
- 상수 변화 228종:
    - `0xfffffffffffffff0`(-16) 1 → 0회
    - `0x10`(16) 7 → 4회
    - `0x48`(72) 1 → 0회
    - `0x88`(136) 0 → 1회
    - `0xe8`(232) 1 → 0회
    - `0x240`(576) 0 → 1회
    - `0x4f8`(1272) 0 → 1회
    - `0x580`(1408) 1 → 0회
    - `0xc80`(3200) 1 → 0회
    - `0xf23`(3875) 0 → 1회
    - `0x1218`(4632) 2 → 0회
    - `0x1438`(5176) 0 → 2회
    - `0x38c0`(14528) 1 → 0회
    - `0x1401ff190`(5370802576) 0 → 1회
    - `0x140f1bc80`(5384551552) 1 → 0회
    - `0x141157670`(5386892912) 0 → 1회
    - `0x1411a0eb1`(5387194033) 0 → 1회
    - `0x1411a0ecc`(5387194060) 0 → 1회

### game-ai\src\plan\team_plan\objective_discipline.rs — `0x1112c90` → `0x11f0cf0`   **EDITED**

- 크기 714 → 708 B · 명령 170 → 170
- ★**사라진 소스 행**: objective_discipline.rs:166:12
- ★**생긴 소스 행**: ai_utils.rs:28:3
- 상수 변화 36종:
    - `0x140f482d0`(5384733392) 1 → 0회
    - `0x140f59240`(5384802880) 0 → 1회
    - `0x1410c94e0`(5386310880) 0 → 1회
    - `0x141112ce3`(5386611939) 2 → 0회
    - `0x141112d20`(5386612000) 5 → 0회
    - `0x141112d2b`(5386612011) 1 → 0회
    - `0x141112e10`(5386612240) 3 → 0회
    - `0x141112e18`(5386612248) 2 → 0회
    - `0x141112e50`(5386612304) 1 → 0회
    - `0x141112e5e`(5386612318) 1 → 0회
    - `0x141112ef4`(5386612468) 2 → 0회
    - `0x141112ef6`(5386612470) 1 → 0회
    - `0x141112f07`(5386612487) 1 → 0회
    - `0x141112f0b`(5386612491) 1 → 0회
    - `0x141112f21`(5386612513) 1 → 0회
    - `0x141112f34`(5386612532) 1 → 0회
    - `0x141112f47`(5386612551) 1 → 0회
    - `0x1411391d0`(5386768848) 1 → 0회

### game-ai\src\plan\team_plan\objective_handlers.rs — `0x1099b30` → `0x109eb70`   **EDITED**

- 크기 596 → 123 B · 명령 157 → 38
- ★**사라진 소스 행**: simulation.rs:1970:5
- 상수 변화 34종:
    - `0x20`(32) 7 → 3회
    - `0x28`(40) 5 → 0회
    - `0x64`(100) 5 → 0회
    - `0x1a1`(417) 0 → 1회
    - `0x1c8`(456) 0 → 1회
    - `0x210`(528) 1 → 0회
    - `0x141099bab`(5386116011) 1 → 0회
    - `0x141099bb3`(5386116019) 1 → 0회
    - `0x141099bb8`(5386116024) 1 → 0회
    - `0x141099bc1`(5386116033) 1 → 0회
    - `0x141099bcf`(5386116047) 1 → 0회
    - `0x141099bd4`(5386116052) 1 → 0회
    - `0x141099be4`(5386116068) 1 → 0회
    - `0x141099c0f`(5386116111) 1 → 0회
    - `0x141099c14`(5386116116) 1 → 0회
    - `0x141099c21`(5386116129) 1 → 0회
    - `0x141099c4c`(5386116172) 1 → 0회
    - `0x141099c51`(5386116177) 1 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x40` 0 → 1회

### game-ai\src\plan\team_plan\objective_handlers.rs — `0x1126190` → `0x11f7c20`   **EDITED**

- 크기 1715 → 401 B · 명령 374 → 96
- ★**사라진 소스 행**: objective_handlers.rs:49:8, objective_handlers.rs:853:12, objective_handlers.rs:854:12, objective_handlers.rs:860:64, objective_handlers.rs:864:12, objective_handlers.rs:866:14, objective_handlers.rs:872:12, objective_handlers.rs:881:14, objective_handlers.rs:882:14, objective_handlers.rs:910:26, objective_handlers.rs:911:14, objective_handlers.rs:927:16, objective_handlers.rs:938:50, objective_handlers.rs:949:14, objective_handlers.rs:954:16
- 상수 변화 75종:
    - `0xffffffffffffffb0`(-80) 2 → 1회
    - `0x14`(20) 1 → 0회
    - `0x15`(21) 1 → 0회
    - `0x23`(35) 1 → 0회
    - `0x24`(36) 1 → 0회
    - `0x50`(80) 2 → 1회
    - `0x64`(100) 1 → 0회
    - `0xf9`(249) 1 → 0회
    - `0xfa`(250) 1 → 0회
    - `0xff`(255) 3 → 1회
    - `0x550`(1360) 0 → 2회
    - `0x598`(1432) 3 → 0회
    - `0x1018`(4120) 3 → 1회
    - `0x10100`(65792) 1 → 0회
    - `0x10300`(66304) 1 → 0회
    - `0x1410137d0`(5385566160) 1 → 0회
    - `0x1410191e0`(5385589216) 1 → 0회
    - `0x1410667c0`(5385906112) 0 → 1회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x40` 3 → 0회
    - `+0x208` 1 → 0회

### game-ai\src\plan\team_plan\objective_handlers.rs — `0x1125970` → `0x1209f30`   **EDITED**

- 크기 1841 → 345 B · 명령 391 → 88
- ★**사라진 소스 행**: objective_handlers.rs:49:8, objective_handlers.rs:734:12, objective_handlers.rs:735:12, objective_handlers.rs:740:12, objective_handlers.rs:750:14, objective_handlers.rs:751:14, objective_handlers.rs:758:50, objective_handlers.rs:759:52, objective_handlers.rs:761:14, objective_handlers.rs:763:16, objective_handlers.rs:794:26, objective_handlers.rs:795:14, objective_handlers.rs:811:16, objective_handlers.rs:834:14, objective_handlers.rs:839:16
- 상수 변화 73종:
    - `0xffffffffffffffb0`(-80) 2 → 1회
    - `0x11`(17) 1 → 0회
    - `0x15`(21) 1 → 0회
    - `0x20`(32) 1 → 0회
    - `0x21`(33) 1 → 0회
    - `0x50`(80) 2 → 1회
    - `0x64`(100) 1 → 0회
    - `0xff`(255) 3 → 0회
    - `0x1a1`(417) 1 → 0회
    - `0x548`(1352) 0 → 2회
    - `0x598`(1432) 3 → 0회
    - `0x1018`(4120) 3 → 1회
    - `0x10101`(65793) 1 → 0회
    - `0x10301`(66305) 1 → 0회
    - `0x1410137d0`(5385566160) 1 → 0회
    - `0x1410191e0`(5385589216) 1 → 0회
    - `0x1410594b0`(5385852080) 0 → 1회
    - `0x14105e770`(5385873264) 0 → 1회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x40` 3 → 0회
    - `+0x208` 1 → 0회

### game-ai\src\plan\team_plan\objective_helpers.rs — `0x1232580` → `0x12a0fc0`   **EDITED**

- 크기 598 → 403 B · 명령 156 → 104
- ★**사라진 소스 행**: objective_helpers.rs:154:21
- ★**생긴 소스 행**: objective_helpers.rs:15:3
- 상수 변화 35종:
    - `0xfffffffffffd1200`(-192000) 0 → 2회
    - `0x20`(32) 0 → 1회
    - `0x28`(40) 2 → 4회
    - `0x3f`(63) 0 → 2회
    - `0x48`(72) 2 → 0회
    - `0x64`(100) 0 → 1회
    - `0x185`(389) 1 → 0회
    - `0x1ab`(427) 1 → 0회
    - `0x1b1`(433) 1 → 0회
    - `0xfa00`(64000) 0 → 2회
    - `0x2bf20`(180000) 2 → 0회
    - `0x2ee01`(192001) 0 → 2회
    - `0xe8d4a51`(244140625) 1 → 0회
    - `0x1412321d0`(5387788752) 1 → 0회
    - `0x1412325ea`(5387789802) 1 → 0회
    - `0x141232606`(5387789830) 1 → 0회
    - `0x141232622`(5387789858) 2 → 0회
    - `0x141232678`(5387789944) 1 → 0회

### game-ai\src\plan\team_plan\objective_helpers.rs — `0x1231e20` → `0x1232410`   **EDITED**

- 크기 614 → 126 B · 명령 154 → 37
- ★**사라진 소스 행**: objective_helpers.rs:218:12
- ★**생긴 소스 행**: objective_helpers.rs:15:3
- 상수 변화 35종:
    - `0x20`(32) 0 → 1회
    - `0x28`(40) 3 → 2회
    - `0x32`(50) 0 → 1회
    - `0x38`(56) 2 → 0회
    - `0x64`(100) 0 → 1회
    - `0x198`(408) 1 → 0회
    - `0x1a1`(417) 1 → 0회
    - `0x1c8`(456) 1 → 0회
    - `0x2bf20`(180000) 3 → 0회
    - `0x1411f6fe0`(5387546592) 1 → 0회
    - `0x141231e59`(5387787865) 1 → 0회
    - `0x141231e7b`(5387787899) 1 → 0회
    - `0x141231e9a`(5387787930) 1 → 0회
    - `0x141231e9e`(5387787934) 1 → 0회
    - `0x141231ec3`(5387787971) 1 → 0회
    - `0x141231ee3`(5387788003) 1 → 0회
    - `0x141231ff4`(5387788276) 6 → 0회
    - `0x141231ff6`(5387788278) 3 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x40` 1 → 0회
    - `+0xf8` 1 → 0회
    - `+0x208` 2 → 0회

### game-ai\src\plan\team_plan\opportunities.rs — `0x114ddd0` → `0x1060370`   **EDITED**

- 크기 3503 → 3498 B · 명령 821 → 829
- ★**사라진 소스 행**: opportunities.rs:78:9
- ★**생긴 소스 행**: opportunities.rs:98:7
- 상수 변화 196종:
    - `0x210`(528) 2 → 0회
    - `0x14105f730`(5385877296) 0 → 1회
    - `0x1410603db`(5385880539) 0 → 2회
    - `0x1410603ee`(5385880558) 0 → 1회
    - `0x14106043b`(5385880635) 0 → 1회
    - `0x141060454`(5385880660) 0 → 1회
    - `0x141060458`(5385880664) 0 → 1회
    - `0x141060477`(5385880695) 0 → 1회
    - `0x1410604a2`(5385880738) 0 → 1회
    - `0x1410604a6`(5385880742) 0 → 1회
    - `0x1410604ae`(5385880750) 0 → 2회
    - `0x1410604e3`(5385880803) 0 → 1회
    - `0x1410604e7`(5385880807) 0 → 1회
    - `0x1410604ef`(5385880815) 0 → 1회
    - `0x141060524`(5385880868) 0 → 1회
    - `0x141060528`(5385880872) 0 → 1회
    - `0x141060530`(5385880880) 0 → 1회
    - `0x141060565`(5385880933) 0 → 1회

### game-ai\src\plan\team_plan\opportunities.rs — `0x114eb80` → `0x10615b0`   **EDITED**

- 크기 1285 → 5404 B · 명령 309 → 1262
- ★**사라진 소스 행**: opportunities.rs:159:93, opportunities.rs:160:47, opportunities.rs:161:94, opportunities.rs:162:47, opportunities.rs:164:95, opportunities.rs:165:96, opportunities.rs:176:12, simulation.rs:1875:24, simulation.rs:1876:25, simulation.rs:1877:27
- ★**생긴 소스 행**: opportunities.rs:297:79, opportunities.rs:342:64, opportunities.rs:342:74, opportunities.rs:352:62, opportunities.rs:380:10, opportunities.rs:390:7, opportunities.rs:429:5, opportunities.rs:493:24, simulation.rs:2056:5, utils.rs:69:17, utils.rs:71:14
- 상수 변화 200종:
    - `0xfffffffffffd1200`(-192000) 0 → 1회
    - `0xfffffffffffffc17`(-1001) 0 → 1회
    - `0xffffffffffffffea`(-22) 0 → 2회
    - `0xffffffffffffffec`(-20) 0 → 1회
    - `0x10`(16) 1 → 0회
    - `0x20`(32) 0 → 10회
    - `0x31`(49) 0 → 4회
    - `0x32`(50) 0 → 5회
    - `0x3d`(61) 0 → 1회
    - `0x3f`(63) 0 → 1회
    - `0x51`(81) 0 → 1회
    - `0x64`(100) 2 → 9회
    - `0x68`(104) 2 → 0회
    - `0x78`(120) 1 → 7회
    - `0xc8`(200) 0 → 1회
    - `0xfa`(250) 3 → 0회
    - `0xff`(255) 0 → 2회
    - `0x185`(389) 1 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x28` 0 → 7회
    - `+0x40` 6 → 0회
    - `+0xf8` 0 → 7회
    - `+0x168` 0 → 7회
    - `+0x208` 0 → 1회
    - `+0x220` 0 → 2회

### game-ai\src\plan_skip.rs — `0x10b10e0` → `0x1274e70`   **EDITED**

- 크기 5619 → 5575 B · 명령 1232 → 1233
- ★**사라진 소스 행**: plan_skip.rs:296:14
- ★**생긴 소스 행**: ai_utils.rs:22:3
- 상수 변화 180종:
    - `0x140f49010`(5384736784) 1 → 0회
    - `0x140f4a260`(5384741472) 1 → 0회
    - `0x1410b1121`(5386211617) 2 → 0회
    - `0x1410b112e`(5386211630) 1 → 0회
    - `0x1410b1151`(5386211665) 1 → 0회
    - `0x1410b12db`(5386212059) 1 → 0회
    - `0x1410b130a`(5386212106) 4 → 0회
    - `0x1410b13fb`(5386212347) 1 → 0회
    - `0x1410b140a`(5386212362) 2 → 0회
    - `0x1410b14af`(5386212527) 1 → 0회
    - `0x1410b14b4`(5386212532) 1 → 0회
    - `0x1410b14c8`(5386212552) 3 → 0회
    - `0x1410b151e`(5386212638) 1 → 0회
    - `0x1410b15ca`(5386212810) 2 → 0회
    - `0x1410b15d7`(5386212823) 1 → 0회
    - `0x1410b15e4`(5386212836) 1 → 0회
    - `0x1410b15f1`(5386212849) 2 → 0회
    - `0x1410b15fe`(5386212862) 2 → 0회

### game-ai\src\position_eval.rs — `0x12bacf0` → `0xf61870`   **EDITED**

- 크기 42881 → 45220 B · 명령 8665 → 9186
- ★**사라진 소스 행**: position_eval.rs:457:34, position_eval.rs:466:36, position_eval.rs:987:19, position_eval.rs:995:21, position_eval.rs:1014:21, position_eval.rs:1090:32, position_eval.rs:1108:24, position_eval.rs:1135:46, position_eval.rs:1189:32, position_eval.rs:1208:32, position_eval.rs:1210:15, position_eval.rs:1226:25, position_eval.rs:1542:77, position_eval.rs:1747:23, position_eval.rs:1908:26, position_eval.rs:1908:28
- ★**생긴 소스 행**: position_eval.rs:490:34, position_eval.rs:499:36, position_eval.rs:1081:19, position_eval.rs:1089:21, position_eval.rs:1108:21, position_eval.rs:1184:32, position_eval.rs:1202:24, position_eval.rs:1229:46, position_eval.rs:1283:32, position_eval.rs:1302:32, position_eval.rs:1304:15, position_eval.rs:1320:25, position_eval.rs:1652:77, position_eval.rs:1857:23, position_eval.rs:2052:22, position_eval.rs:2058:7, position_eval.rs:2062:40
- 상수 변화 1831종:
    - `0xaaaaaaaaaaaaaaab`(-6148914691236517205) 1 → 3회
    - `0x10`(16) 36 → 30회
    - `0x11`(17) 6 → 1회
    - `0x15`(21) 5 → 0회
    - `0x18`(24) 9 → 7회
    - `0x20`(32) 66 → 58회
    - `0x3f`(63) 24 → 22회
    - `0x40`(64) 5 → 6회
    - `0x58`(88) 5 → 4회
    - `0x78`(120) 3 → 1회
    - `0x96`(150) 32 → 34회
    - `0xb8`(184) 4 → 3회
    - `0xfe`(254) 1 → 0회
    - `0xff`(255) 3 → 2회
    - `0x122`(290) 2 → 1회
    - `0x12c`(300) 2 → 1회
    - `0x15e`(350) 3 → 5회
    - `0x190`(400) 0 → 2회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x208` 4 → 5회
    - `+0xa30` 0 → 1회
    - `+0xa48` 1 → 0회

### game-ai\src\position_eval.rs — `0x12c7540` → `0xf6e9d0`   **EDITED**

- 크기 5833 → 6578 B · 명령 1216 → 1382
- ★**사라진 소스 행**: position_eval.rs:581:45, position_eval.rs:669:28
- ★**생긴 소스 행**: ai_utils.rs:22:3, position_eval.rs:614:45, position_eval.rs:754:7
- 상수 변화 247종:
    - `0x10`(16) 2 → 4회
    - `0x15`(21) 1 → 11회
    - `0x1d`(29) 8 → 13회
    - `0x2a`(42) 1 → 11회
    - `0x34`(52) 1 → 11회
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x428`(1064) 0 → 2회
    - `0x438`(1080) 2 → 0회
    - `0x800`(2048) 1 → 3회
    - `0xf4240000`(4096000000) 1 → 2회
    - `0x140f61870`(5384837232) 0 → 1회
    - `0x140f6ed2d`(5384891693) 0 → 10회
    - `0x140f6ee23`(5384891939) 0 → 1회
    - `0x140f6ee84`(5384892036) 0 → 2회
    - `0x140f6eeaf`(5384892079) 0 → 1회
    - `0x140f6eeed`(5384892141) 0 → 1회
    - `0x140f6eef2`(5384892146) 0 → 1회

### game-ai\src\position_eval.rs — `0x1289f70` → `0xfefc00`   **EDITED**

- 크기 571 → 602 B · 명령 141 → 151
- ★**사라진 소스 행**: position_eval.rs:289:7
- ★**생긴 소스 행**: position_eval.rs:318:15
- 상수 변화 26종:
    - `0x8000`(32768) 0 → 1회
    - `0x140fefd24`(5385420068) 0 → 1회
    - `0x140fefd68`(5385420136) 0 → 1회
    - `0x140fefd6c`(5385420140) 0 → 1회
    - `0x140fefd80`(5385420160) 0 → 1회
    - `0x140fefde4`(5385420260) 0 → 9회
    - `0x140fefde6`(5385420262) 0 → 2회
    - `0x140fefe26`(5385420326) 0 → 1회
    - `0x140fefe34`(5385420340) 0 → 1회
    - `0x140fefe42`(5385420354) 0 → 1회
    - `0x14128a07d`(5388148861) 1 → 0회
    - `0x14128a0c3`(5388148931) 1 → 0회
    - `0x14128a0c7`(5388148935) 1 → 0회
    - `0x14128a0e0`(5388148960) 1 → 0회
    - `0x14128a134`(5388149044) 8 → 0회
    - `0x14128a136`(5388149046) 2 → 0회
    - `0x14128a177`(5388149111) 1 → 0회
    - `0x14128a185`(5388149125) 1 → 0회

### game-ai\src\position_eval.rs — `0x12c8f20` → `0xf70ef0`   **EDITED**

- 크기 9359 → 7129 B · 명령 2018 → 1532
- ★**사라진 소스 행**: position_eval.rs:2186:21, position_eval.rs:2216:62, position_eval.rs:2218:19, position_eval.rs:2223:32, position_eval.rs:2311:51
- ★**생긴 소스 행**: ai_utils.rs:22:3, position_eval.rs:2333:62, position_eval.rs:2335:19, position_eval.rs:2341:61, position_eval.rs:2426:51
- 상수 변화 401종:
    - `0xffffffffffffec00`(-5120) 1 → 0회
    - `0xfffffffffffffec8`(-312) 1 → 0회
    - `0xfffffffffffffff0`(-16) 11 → 7회
    - `0x10`(16) 12 → 7회
    - `0x20`(32) 3 → 5회
    - `0x3f`(63) 3 → 1회
    - `0x64`(100) 12 → 10회
    - `0xb4`(180) 3 → 1회
    - `0x120`(288) 4 → 3회
    - `0x318`(792) 0 → 2회
    - `0x348`(840) 2 → 0회
    - `0x4650`(18000) 2 → 1회
    - `0x4e20`(20000) 2 → 0회
    - `0x746c`(29804) 1 → 0회
    - `0x7d00`(32000) 9 → 7회
    - `0xc350`(50000) 4 → 1회
    - `0xffff`(65535) 1 → 0회
    - `0xe8d4a50`(244140624) 1 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x80` 0 → 1회
    - `+0x90` 0 → 1회
    - `+0x208` 1 → 0회
    - `+0x228` 1 → 0회
    - `+0x2b0` 5 → 3회
    - `+0x2b8` 5 → 3회

### game-ai\src\position_eval.rs — `0x12871f0` → `0xfef780`   **EDITED**

- 크기 333 → 412 B · 명령 88 → 105
- ★**사라진 소스 행**: position_eval.rs:664:45
- ★**생긴 소스 행**: position_eval.rs:739:15, position_eval.rs:740:8
- 상수 변화 17종:
    - `0xc8`(200) 2 → 0회
    - `0xd8`(216) 1 → 3회
    - `0x800`(2048) 0 → 1회
    - `0x140fef8a2`(5385418914) 0 → 9회
    - `0x140fef8e8`(5385418984) 0 → 1회
    - `0x140fef8f6`(5385418998) 0 → 1회
    - `0x140fef904`(5385419012) 0 → 1회
    - `0x1412872dd`(5388137181) 8 → 0회
    - `0x141287321`(5388137249) 1 → 0회
    - `0x14128732f`(5388137263) 1 → 0회
    - `0x144492083`(5440610435) 2 → 0회
    - `0x144495780`(5440624512) 1 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회
    - `0x144624f33`(5442260787) 0 → 2회
    - `0x144628630`(5442274864) 0 → 1회
    - `0x144628753`(5442275155) 0 → 1회
    - `0x1447573d0`(5443515344) 0 → 1회

### game-ai\src\position_eval.rs — `0x126dce0` → `0xf70640`   **EDITED**

- 크기 229 → 576 B · 명령 60 → 147
- ★**사라진 소스 행**: local.rs:428:25, position_eval.rs:1905:34, position_eval.rs:1905:36
- ★**생긴 소스 행**: position_eval.rs:2465:17
- 상수 변화 31종:
    - `0x38`(56) 2 → 0회
    - `0x78`(120) 0 → 2회
    - `0x1b8`(440) 1 → 0회
    - `0x7d00`(32000) 0 → 1회
    - `0x140f471d0`(5384729040) 0 → 1회
    - `0x140f706f0`(5384898288) 0 → 5회
    - `0x140f706fd`(5384898301) 0 → 1회
    - `0x140f707e0`(5384898528) 0 → 1회
    - `0x140f707e5`(5384898533) 0 → 1회
    - `0x140f707f0`(5384898544) 0 → 1회
    - `0x140f707f3`(5384898547) 0 → 1회
    - `0x140f70816`(5384898582) 0 → 1회
    - `0x140f7082e`(5384898606) 0 → 1회
    - `0x140f70842`(5384898626) 0 → 1회
    - `0x140f70851`(5384898641) 0 → 1회
    - `0x140f7085a`(5384898650) 0 → 2회
    - `0x140f7085c`(5384898652) 0 → 2회
    - `0x140f7086d`(5384898669) 0 → 1회

### game-ai\src\relocation.rs — `0x1036800` → `0x12921b0`   **EDITED**

- 크기 8093 → 8198 B · 명령 1579 → 1650
- ★**사라진 소스 행**: local.rs:428:25, relocation.rs:35:19, relocation.rs:170:18, relocation.rs:187:21, relocation.rs:238:44, relocation.rs:259:27, simulation.rs:1970:5
- ★**생긴 소스 행**: relocation.rs:18:19, relocation.rs:148:21, relocation.rs:149:15, relocation.rs:178:20, relocation.rs:291:22, relocation.rs:293:11, simulation.rs:2056:5
- 상수 변화 301종:
    - `0x9e3779b97f4a7c15`(-7046029254386353131) 1 → 0회
    - `0xffffffffffffffe0`(-32) 1 → 0회
    - `0xfffffffffffffff0`(-16) 3 → 2회
    - `0x10`(16) 6 → 5회
    - `0x1d`(29) 1 → 0회
    - `0x20`(32) 10 → 9회
    - `0x38`(56) 4 → 0회
    - `0x3d`(61) 1 → 0회
    - `0x64`(100) 0 → 2회
    - `0x68`(104) 0 → 2회
    - `0x70`(112) 0 → 9회
    - `0xff`(255) 0 → 15회
    - `0x120`(288) 0 → 1회
    - `0x1ae`(430) 2 → 1회
    - `0x1d0`(464) 0 → 1회
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x350`(848) 3 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0xb8` 3 → 1회
    - `+0xc0` 3 → 1회
    - `+0xd8` 2 → 1회
    - `+0xe8` 3 → 1회
    - `+0x208` 1 → 0회
    - `+0x2b0` 0 → 1회
    - `+0x2b8` 0 → 1회

### game-ai\src\relocation.rs — `0x1036350` → `0x126e6d0`   **EDITED**

- 크기 1189 → 646 B · 명령 270 → 169
- ★**사라진 소스 행**: relocation.rs:97:24, relocation.rs:105:41, relocation.rs:106:41
- ★**생긴 소스 행**: relocation.rs:107:78, relocation.rs:116:43, relocation.rs:117:43
- 상수 변화 46종:
    - `0xfffffffffffffff0`(-16) 2 → 0회
    - `0x10`(16) 2 → 0회
    - `0x58`(88) 0 → 2회
    - `0x64`(100) 2 → 0회
    - `0x98`(152) 2 → 0회
    - `0x141036408`(5385708552) 1 → 0회
    - `0x141036465`(5385708645) 2 → 0회
    - `0x14103648e`(5385708686) 1 → 0회
    - `0x1410364ad`(5385708717) 1 → 0회
    - `0x1410364b0`(5385708720) 3 → 0회
    - `0x1410364f9`(5385708793) 1 → 0회
    - `0x141036501`(5385708801) 1 → 0회
    - `0x141036523`(5385708835) 1 → 0회
    - `0x14103652a`(5385708842) 1 → 0회
    - `0x141036563`(5385708899) 1 → 0회
    - `0x141036577`(5385708919) 1 → 0회
    - `0x14103657e`(5385708926) 1 → 0회
    - `0x1410365b2`(5385708978) 1 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0xb8` 1 → 0회
    - `+0xc0` 1 → 0회
    - `+0xd8` 1 → 0회
    - `+0xe8` 1 → 0회
    - `+0x2b0` 1 → 0회
    - `+0x2b8` 1 → 0회

### game-ai\src\rl.rs — `0xfe4390` → `0xfc2440`   **EDITED**

- 크기 419 → 419 B · 명령 95 → 95
- ★**사라진 소스 행**: auction.rs:16:16
- ★**생긴 소스 행**: ai_utils.rs:22:3
- 상수 변화 34종:
    - `0x140f86500`(5384987904) 0 → 1회
    - `0x140fa6340`(5385118528) 1 → 0회
    - `0x140fc24f5`(5385233653) 0 → 1회
    - `0x140fc24f7`(5385233655) 0 → 1회
    - `0x140fc2512`(5385233682) 0 → 1회
    - `0x140fc2553`(5385233747) 0 → 1회
    - `0x140fc25a2`(5385233826) 0 → 1회
    - `0x140fc25b1`(5385233841) 0 → 1회
    - `0x140fc25c0`(5385233856) 0 → 2회
    - `0x140fc25cf`(5385233871) 0 → 1회
    - `0x140fc25e1`(5385233889) 0 → 2회
    - `0x140fc3420`(5385237536) 0 → 1회
    - `0x140fe4445`(5385372741) 1 → 0회
    - `0x140fe4447`(5385372743) 1 → 0회
    - `0x140fe4462`(5385372770) 1 → 0회
    - `0x140fe44a3`(5385372835) 1 → 0회
    - `0x140fe44f2`(5385372914) 1 → 0회
    - `0x140fe4501`(5385372929) 1 → 0회

### game-ai\src\score_parameter.rs — `0x1041b10` → `0xf73c70`   **EDITED**

- 크기 1474 → 868 B · 명령 321 → 192
- ★**사라진 소스 행**: score_parameter.rs:1129:34
- 상수 변화 68종:
    - `0xfffffffffffffff0`(-16) 3 → 0회
    - `0x10`(16) 3 → 0회
    - `0x98`(152) 0 → 2회
    - `0xc8`(200) 2 → 0회
    - `0x140f482d0`(5384733392) 1 → 0회
    - `0x140f59240`(5384802880) 0 → 1회
    - `0x140f72ba0`(5384907680) 0 → 3회
    - `0x140f73cea`(5384912106) 0 → 1회
    - `0x140f73d80`(5384912256) 0 → 1회
    - `0x140f73d89`(5384912265) 0 → 9회
    - `0x140f73d96`(5384912278) 0 → 1회
    - `0x140f73da6`(5384912294) 0 → 1회
    - `0x140f73e1f`(5384912415) 0 → 1회
    - `0x140f73e36`(5384912438) 0 → 1회
    - `0x140f73ebe`(5384912574) 0 → 1회
    - `0x140f73ec6`(5384912582) 0 → 1회
    - `0x140f73eec`(5384912620) 0 → 1회
    - `0x140f73f04`(5384912644) 0 → 1회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x70` 3 → 0회

### game-ai\src\small_action.rs — `0x10d0400` → `0x113cb50`   **EDITED**

- 크기 1501 → 1495 B · 명령 317 → 317
- ★**사라진 소스 행**: small_action.rs:173:21
- ★**생긴 소스 행**: ai_utils.rs:22:3
- 상수 변화 44종:
    - `0x140f85d90`(5384986000) 0 → 2회
    - `0x140ff4680`(5385438848) 0 → 2회
    - `0x1410d0498`(5386339480) 1 → 0회
    - `0x1410d04ac`(5386339500) 1 → 0회
    - `0x1410d053d`(5386339645) 3 → 0회
    - `0x1410d0568`(5386339688) 3 → 0회
    - `0x1410d0592`(5386339730) 3 → 0회
    - `0x1410d05bc`(5386339772) 3 → 0회
    - `0x1410d05f8`(5386339832) 3 → 0회
    - `0x1410d0630`(5386339888) 3 → 0회
    - `0x1410d0650`(5386339920) 3 → 0회
    - `0x1410d065d`(5386339933) 1 → 0회
    - `0x1410d067d`(5386339965) 9 → 0회
    - `0x1410d07a9`(5386340265) 1 → 0회
    - `0x1410d0833`(5386340403) 1 → 0회
    - `0x1410d091a`(5386340634) 2 → 0회
    - `0x1410d0983`(5386340739) 9 → 0회
    - `0x1410d0985`(5386340741) 2 → 0회

### game-ai\src\small_action.rs — `0x10abeb0` → `0x11161b0`   **EDITED**

- 크기 3090 → 3060 B · 명령 731 → 705
- ★**사라진 소스 행**: small_action.rs:213:19, small_action.rs:257:99
- ★**생긴 소스 행**: ai_utils.rs:22:3, small_action.rs:257:47
- 상수 변화 133종:
    - `0xfffffffffff15a00`(-960000) 1 → 0회
    - `0x20`(32) 2 → 0회
    - `0x28`(40) 0 → 2회
    - `0x2b`(43) 0 → 2회
    - `0xe8`(232) 0 → 2회
    - `0xf0`(240) 0 → 2회
    - `0x108`(264) 2 → 0회
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x3f7a0`(260000) 2 → 0회
    - `0xea5ff`(959999) 0 → 4회
    - `0xea600`(960000) 3 → 1회
    - `0x1ffff8`(2097144) 0 → 2회
    - `0x10624dd3`(274877907) 0 → 4회
    - `0x140f4b9e0`(5384747488) 0 → 1회
    - `0x140f52970`(5384776048) 0 → 1회
    - `0x140f594a0`(5384803488) 0 → 1회
    - `0x1410032e0`(5385499360) 0 → 2회

### game-ai\src\small_action\around.rs — `0x1087130` → `0x100f4f0`   **EDITED**

- 크기 546 → 546 B · 명령 117 → 117
- ★**사라진 소스 행**: around.rs:1180:17, around.rs:1180:95
- ★**생긴 소스 행**: ai_utils.rs:22:3, around.rs:1054:43
- 상수 변화 24종:
    - `0x14100f66e`(5385549422) 0 → 2회
    - `0x14100f69a`(5385549466) 0 → 1회
    - `0x14100f6c7`(5385549511) 0 → 1회
    - `0x14100f6e3`(5385549539) 0 → 1회
    - `0x14100f6f1`(5385549553) 0 → 1회
    - `0x14100f6ff`(5385549567) 0 → 1회
    - `0x141011690`(5385557648) 1 → 0회
    - `0x14106cdc0`(5385932224) 0 → 1회
    - `0x1410872ae`(5386039982) 2 → 0회
    - `0x1410872da`(5386040026) 1 → 0회
    - `0x141087307`(5386040071) 1 → 0회
    - `0x141087323`(5386040099) 1 → 0회
    - `0x141087331`(5386040113) 1 → 0회
    - `0x14108733f`(5386040127) 1 → 0회
    - `0x141170e30`(5386997296) 0 → 1회
    - `0x141292df0`(5388185072) 1 → 0회
    - `0x144492083`(5440610435) 1 → 0회
    - `0x144495800`(5440624640) 2 → 0회

### game-ai\src\small_action\around.rs — `0x1090cd0` → `0x1021580`   **EDITED**

- 크기 2907 → 3273 B · 명령 606 → 677
- ★**사라진 소스 행**: around.rs:29:21, around.rs:147:7
- ★**생긴 소스 행**: ai_utils.rs:22:3, around.rs:138:5
- 상수 변화 143종:
    - `0xfffffffffff29280`(-880000) 0 → 2회
    - `0xfffffffffffffd90`(-624) 0 → 2회
    - `0x1d`(29) 7 → 9회
    - `0x30`(48) 3 → 2회
    - `0x31`(49) 4 → 5회
    - `0x32`(50) 2 → 1회
    - `0xf0`(240) 1 → 4회
    - `0xd48`(3400) 0 → 2회
    - `0xd58`(3416) 2 → 0회
    - `0x3e80`(16000) 2 → 0회
    - `0xfa00`(64000) 1 → 2회
    - `0xfa01`(64001) 3 → 2회
    - `0x27100`(160000) 1 → 2회
    - `0x27101`(160001) 3 → 2회
    - `0x140f1b5b0`(5384549808) 1 → 0회
    - `0x140f59f70`(5384806256) 1 → 0회
    - `0x140fecb50`(5385407312) 0 → 1회
    - `0x140ffab30`(5385464624) 0 → 1회

### game-ai\src\small_action\around.rs — `0x1092340` → `0x10224c0`   **EDITED**

- 크기 1344 → 1333 B · 명령 289 → 288
- ★**사라진 소스 행**: around.rs:176:69
- ★**생긴 소스 행**: around.rs:165:67
- 상수 변화 48종:
    - `0x140f6e9d0`(5384890832) 0 → 1회
    - `0x140fecce0`(5385407712) 0 → 1회
    - `0x141021580`(5385622912) 0 → 1회
    - `0x1410226d1`(5385627345) 0 → 1회
    - `0x1410226fc`(5385627388) 0 → 1회
    - `0x141022701`(5385627393) 0 → 1회
    - `0x14102282f`(5385627695) 0 → 3회
    - `0x14102283a`(5385627706) 0 → 1회
    - `0x14102287f`(5385627775) 0 → 2회
    - `0x1410228a6`(5385627814) 0 → 1회
    - `0x1410228da`(5385627866) 0 → 1회
    - `0x1410228ee`(5385627886) 0 → 1회
    - `0x14102298a`(5385628042) 0 → 1회
    - `0x141022998`(5385628056) 0 → 1회
    - `0x1410229af`(5385628079) 0 → 1회
    - `0x1410229d0`(5385628112) 0 → 1회
    - `0x1410229de`(5385628126) 0 → 1회
    - `0x141090cd0`(5386079440) 1 → 0회

### game-ai\src\small_action\around.rs — `0x10949c0` → `0x1024440`   **EDITED**

- 크기 4661 → 2739 B · 명령 950 → 524
- ★**사라진 소스 행**: path_field.rs:579:8, path_field.rs:627:9, around.rs:1271:21
- ★**생긴 소스 행**: ai_utils.rs:22:3
- 상수 변화 267종:
    - `0x10`(16) 6 → 2회
    - `0x14`(20) 1 → 0회
    - `0x1d`(29) 7 → 0회
    - `0x1e`(30) 12 → 6회
    - `0x40`(64) 1 → 0회
    - `0x48`(72) 1 → 0회
    - `0x78`(120) 2 → 1회
    - `0xf0`(240) 7 → 2회
    - `0xff`(255) 1 → 0회
    - `0x350`(848) 4 → 0회
    - `0x383`(899) 1 → 0회
    - `0x384`(900) 10 → 5회
    - `0xa50`(2640) 0 → 1회
    - `0xe10`(3600) 1 → 0회
    - `0x22f8`(8952) 1 → 0회
    - `0x2674`(9844) 0 → 2회
    - `0x267c`(9852) 2 → 0회
    - `0x29f8`(10744) 0 → 1회

### game-ai\src\small_action\around.rs — `0x44c7320` → `0x10222b0`   **EDITED**

- 크기 748 → 473 B · 명령 174 → 121
- ★**사라진 소스 행**: lazy.rs:237:76, ai_utils.rs:999:29, around.rs:846:28
- 상수 변화 42종:
    - `0x10`(16) 1 → 2회
    - `0x1f`(31) 1 → 0회
    - `0x20`(32) 0 → 1회
    - `0x28`(40) 1 → 0회
    - `0xa8`(168) 0 → 2회
    - `0xd8`(216) 2 → 0회
    - `0x6e8`(1768) 1 → 0회
    - `0xa80`(2688) 1 → 0회
    - `0xa88`(2696) 1 → 0회
    - `0x1018`(4120) 1 → 0회
    - `0x140f39e90`(5384674960) 0 → 1회
    - `0x140f482d0`(5384733392) 1 → 0회
    - `0x141022384`(5385626500) 0 → 2회
    - `0x141022390`(5385626512) 0 → 1회
    - `0x1410223b8`(5385626552) 0 → 1회
    - `0x1410223d0`(5385626576) 0 → 1회
    - `0x141022409`(5385626633) 0 → 1회
    - `0x141022427`(5385626663) 0 → 2회

### game-ai\src\small_action\around.rs — `0x1087850` → `0x100fc10`   **EDITED**

- 크기 4180 → 1613 B · 명령 886 → 343
- ★**사라진 소스 행**: path_finder.rs:377:20, path_finder.rs:378:40, around.rs:1150:17, around.rs:1150:95
- ★**생긴 소스 행**: ai_utils.rs:22:3, around.rs:1024:43
- 상수 변화 128종:
    - `0x12`(18) 6 → 0회
    - `0x1d`(29) 15 → 3회
    - `0x3f`(63) 1 → 0회
    - `0x46`(70) 6 → 0회
    - `0x90`(144) 2 → 1회
    - `0x118`(280) 2 → 0회
    - `0x460`(1120) 2 → 0회
    - `0x528`(1320) 0 → 2회
    - `0x638`(1592) 2 → 0회
    - `0x3d08`(15624) 6 → 0회
    - `0x35a4e9`(3515625) 1 → 0회
    - `0x8954400`(144000000) 1 → 0회
    - `0x3b9aca00`(1000000000) 1 → 0회
    - `0xf4240000`(4096000000) 1 → 0회
    - `0xffffffff`(4294967295) 1 → 0회
    - `0x14100fd86`(5385551238) 0 → 1회
    - `0x14100fe39`(5385551417) 0 → 1회
    - `0x14100fe66`(5385551462) 0 → 1회

### game-ai\src\small_action\around.rs — `0x1104ee0` → `0x1024240`   **EDITED**

- 크기 394 → 457 B · 명령 101 → 119
- ★**사라진 소스 행**: around.rs:225:23
- ★**생긴 소스 행**: around.rs:1230:13
- 상수 변화 26종:
    - `0x10`(16) 0 → 2회
    - `0x20`(32) 0 → 1회
    - `0x48`(72) 2 → 0회
    - `0x78`(120) 1 → 0회
    - `0xa8`(168) 0 → 2회
    - `0x1018`(4120) 1 → 0회
    - `0x140f3a7f0`(5384677360) 0 → 1회
    - `0x141024303`(5385634563) 0 → 1회
    - `0x14102430f`(5385634575) 0 → 1회
    - `0x141024337`(5385634615) 0 → 1회
    - `0x141024350`(5385634640) 0 → 1회
    - `0x141024389`(5385634697) 0 → 1회
    - `0x1410243a7`(5385634727) 0 → 2회
    - `0x1410243cd`(5385634765) 0 → 2회
    - `0x1410243e0`(5385634784) 0 → 1회
    - `0x1410243f9`(5385634809) 0 → 1회
    - `0x141024407`(5385634823) 0 → 1회
    - `0x141104f40`(5386555200) 2 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x28` 1 → 0회
    - `+0xf8` 1 → 0회
    - `+0x168` 1 → 0회

### game-ai\src\small_action\around.rs — `0x10928c0` → `0x1022ca0`   **EDITED**

- 크기 125 → 596 B · 명령 30 → 150
- ★**사라진 소스 행**: around.rs:29:21
- ★**생긴 소스 행**: around.rs:237:22, around.rs:238:7
- 상수 변화 27종:
    - `0x10`(16) 0 → 1회
    - `0x1f`(31) 0 → 1회
    - `0x38`(56) 3 → 0회
    - `0x98`(152) 0 → 2회
    - `0x2d8`(728) 0 → 1회
    - `0x6e8`(1768) 0 → 1회
    - `0xa80`(2688) 0 → 1회
    - `0x1018`(4120) 0 → 1회
    - `0x140f59240`(5384802880) 0 → 1회
    - `0x141022d30`(5385628976) 0 → 3회
    - `0x141022d50`(5385629008) 0 → 1회
    - `0x141022d69`(5385629033) 0 → 1회
    - `0x141022d85`(5385629061) 0 → 1회
    - `0x141022da4`(5385629092) 0 → 1회
    - `0x141022dc0`(5385629120) 0 → 4회
    - `0x141022e2d`(5385629229) 0 → 2회
    - `0x141022e3b`(5385629243) 0 → 1회
    - `0x141022e76`(5385629302) 0 → 1회

### game-ai\src\small_action\around.rs — `0x1086350` → `0x10103d0`   **EDITED**

- 크기 3262 → 3813 B · 명령 703 → 776
- ★**사라진 소스 행**: path_finder.rs:377:20, path_finder.rs:378:40, around.rs:1011:17, around.rs:1011:95
- ★**생긴 소스 행**: ai_utils.rs:22:3, around.rs:476:10, map_def.rs:353:5
- 상수 변화 167종:
    - `0xfffffffffffffd90`(-624) 0 → 2회
    - `0x10`(16) 1 → 0회
    - `0x11`(17) 0 → 1회
    - `0x12`(18) 7 → 0회
    - `0x15`(21) 0 → 1회
    - `0x18`(24) 0 → 1회
    - `0x19`(25) 0 → 3회
    - `0x1b`(27) 0 → 2회
    - `0x1d`(29) 15 → 12회
    - `0x1e`(30) 0 → 6회
    - `0x2b`(43) 0 → 2회
    - `0x32`(50) 0 → 1회
    - `0x33`(51) 0 → 1회
    - `0x3f`(63) 1 → 0회
    - `0x46`(70) 6 → 0회
    - `0x64`(100) 0 → 2회
    - `0x90`(144) 2 → 3회
    - `0xf0`(240) 0 → 7회

### game-ai\src\small_action\cast.rs — `0x1189a30` → `0x1101910`   **EDITED**

- 크기 6197 → 6255 B · 명령 1404 → 1430
- ★**사라진 소스 행**: cast.rs:329:15, cast.rs:329:93, cast.rs:350:41, cast.rs:426:86, cast.rs:431:12, cast.rs:445:21
- ★**생긴 소스 행**: ai_utils.rs:22:3, cast.rs:215:41, cast.rs:249:41, cast.rs:332:84, cast.rs:337:10, cast.rs:351:19
- 상수 변화 288종:
    - `0x1e`(30) 1 → 2회
    - `0x64`(100) 6 → 5회
    - `0x178`(376) 0 → 2회
    - `0x198`(408) 2 → 0회
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140f482d0`(5384733392) 1 → 0회
    - `0x140f59240`(5384802880) 0 → 1회
    - `0x14100a320`(5385528096) 1 → 0회
    - `0x14100a4e0`(5385528544) 1 → 0회
    - `0x14100d5b0`(5385541040) 1 → 0회
    - `0x1410406b0`(5385750192) 0 → 1회
    - `0x1410431b0`(5385761200) 0 → 1회
    - `0x14106b870`(5385926768) 0 → 1회
    - `0x14106ba80`(5385927296) 0 → 1회
    - `0x14106bc50`(5385927760) 0 → 1회
    - `0x1410c94e0`(5386310880) 0 → 1회
    - `0x1410fdbf0`(5386525680) 0 → 3회

### game-ai\src\small_action\cast.rs — `0x11893b0` → `0x1101280`   **EDITED**

- 크기 1655 → 1679 B · 명령 403 → 407
- ★**사라진 소스 행**: cast.rs:52:15, cast.rs:52:93
- ★**생긴 소스 행**: ai_utils.rs:22:3, cast.rs:31:41
- 상수 변화 77종:
    - `0xffffffffffffffcf`(-49) 1 → 0회
    - `0x10`(16) 1 → 3회
    - `0x13`(19) 1 → 0회
    - `0x22`(34) 0 → 1회
    - `0x32`(50) 7 → 6회
    - `0x64`(100) 8 → 10회
    - `0x96`(150) 1 → 3회
    - `0x109a`(4250) 1 → 0회
    - `0x199a`(6554) 0 → 2회
    - `0xcccd`(52429) 1 → 0회
    - `0xffffffce`(4294967246) 1 → 0회
    - `0x140f482d0`(5384733392) 1 → 0회
    - `0x140f59240`(5384802880) 0 → 1회
    - `0x1410c7720`(5386303264) 0 → 1회
    - `0x1410cf2a0`(5386334880) 1 → 0회
    - `0x1411013c0`(5386539968) 0 → 2회
    - `0x1411013cc`(5386539980) 0 → 1회
    - `0x1411013fb`(5386540027) 0 → 1회

### game-ai\src\small_action\cast.rs — `0x1161750` → `0x10ff780`   **EDITED**

- 크기 532 → 547 B · 명령 128 → 132
- ★**사라진 소스 행**: cast.rs:148:19, cast.rs:148:97, cast.rs:154:85
- ★**생긴 소스 행**: ai_utils.rs:22:3, cast.rs:96:41, cast.rs:101:74
- 상수 변화 29종:
    - `0x38`(56) 2 → 0회
    - `0x58`(88) 0 → 2회
    - `0x14103f2a0`(5385745056) 1 → 0회
    - `0x1410404f0`(5385749744) 1 → 0회
    - `0x141075f00`(5385969408) 0 → 1회
    - `0x141076fa0`(5385973664) 0 → 1회
    - `0x1410ff878`(5386532984) 0 → 1회
    - `0x1410ff8b6`(5386533046) 0 → 4회
    - `0x1410ff8c2`(5386533058) 0 → 4회
    - `0x1410ff92a`(5386533162) 0 → 1회
    - `0x1410ff93d`(5386533181) 0 → 1회
    - `0x1410ff960`(5386533216) 0 → 2회
    - `0x1410ff974`(5386533236) 0 → 1회
    - `0x1410ff982`(5386533250) 0 → 1회
    - `0x1410ff990`(5386533264) 0 → 1회
    - `0x141101280`(5386539648) 0 → 1회
    - `0x14116184e`(5386934350) 1 → 0회
    - `0x14116188c`(5386934412) 4 → 0회

### game-ai\src\small_action\cast.rs — `0x1161aa0` → `0x10ff1d0`   **EDITED**

- 크기 548 → 563 B · 명령 131 → 135
- ★**사라진 소스 행**: cast.rs:211:19, cast.rs:211:97, cast.rs:217:86
- ★**생긴 소스 행**: ai_utils.rs:22:3, cast.rs:96:41, cast.rs:101:74
- 상수 변화 29종:
    - `0x38`(56) 2 → 0회
    - `0x58`(88) 0 → 2회
    - `0x14103f2a0`(5385745056) 1 → 0회
    - `0x141040f10`(5385752336) 1 → 0회
    - `0x141075f00`(5385969408) 0 → 1회
    - `0x141077980`(5385976192) 0 → 1회
    - `0x1410ff2c8`(5386531528) 0 → 1회
    - `0x1410ff306`(5386531590) 0 → 4회
    - `0x1410ff312`(5386531602) 0 → 4회
    - `0x1410ff38a`(5386531722) 0 → 1회
    - `0x1410ff39d`(5386531741) 0 → 1회
    - `0x1410ff3c0`(5386531776) 0 → 2회
    - `0x1410ff3d4`(5386531796) 0 → 1회
    - `0x1410ff3e2`(5386531810) 0 → 1회
    - `0x1410ff3f0`(5386531824) 0 → 1회
    - `0x141101280`(5386539648) 0 → 1회
    - `0x141161b9e`(5386935198) 1 → 0회
    - `0x141161bdc`(5386935260) 4 → 0회

### game-ai\src\small_action\cast.rs — `0x1161e00` → `0x10ff410`   **EDITED**

- 크기 548 → 563 B · 명령 131 → 135
- ★**사라진 소스 행**: cast.rs:275:19, cast.rs:275:97, cast.rs:281:83
- ★**생긴 소스 행**: ai_utils.rs:22:3, cast.rs:96:41, cast.rs:101:74
- 상수 변화 29종:
    - `0x38`(56) 2 → 0회
    - `0x58`(88) 0 → 2회
    - `0x14103f2a0`(5385745056) 1 → 0회
    - `0x141040140`(5385748800) 1 → 0회
    - `0x141075f00`(5385969408) 0 → 1회
    - `0x141076bf0`(5385972720) 0 → 1회
    - `0x1410ff508`(5386532104) 0 → 1회
    - `0x1410ff546`(5386532166) 0 → 4회
    - `0x1410ff552`(5386532178) 0 → 4회
    - `0x1410ff5ca`(5386532298) 0 → 1회
    - `0x1410ff5dd`(5386532317) 0 → 1회
    - `0x1410ff600`(5386532352) 0 → 2회
    - `0x1410ff614`(5386532372) 0 → 1회
    - `0x1410ff622`(5386532386) 0 → 1회
    - `0x1410ff630`(5386532400) 0 → 1회
    - `0x141101280`(5386539648) 0 → 1회
    - `0x141161efe`(5386936062) 1 → 0회
    - `0x141161f3c`(5386936124) 4 → 0회

### game-ai\src\small_action\lane_minion.rs — `0x12cfee0` → `0xf80800`   **EDITED**

- 크기 3136 → 3146 B · 명령 667 → 668
- ★**사라진 소스 행**: lane_minion.rs:91:21, lane_minion.rs:142:33
- ★**생긴 소스 행**: ai_utils.rs:22:3, lane_minion.rs:148:24
- 상수 변화 128종:
    - `0x140f4b460`(5384746080) 0 → 1회
    - `0x140f80861`(5384964193) 0 → 1회
    - `0x140f80866`(5384964198) 0 → 1회
    - `0x140f8091a`(5384964378) 0 → 1회
    - `0x140f80928`(5384964392) 0 → 1회
    - `0x140f809a0`(5384964512) 0 → 2회
    - `0x140f809ac`(5384964524) 0 → 1회
    - `0x140f809db`(5384964571) 0 → 1회
    - `0x140f809dd`(5384964573) 0 → 1회
    - `0x140f809e0`(5384964576) 0 → 4회
    - `0x140f80a3e`(5384964670) 0 → 1회
    - `0x140f80a8b`(5384964747) 0 → 1회
    - `0x140f80ae0`(5384964832) 0 → 2회
    - `0x140f80aec`(5384964844) 0 → 1회
    - `0x140f80b1b`(5384964891) 0 → 1회
    - `0x140f80b35`(5384964917) 0 → 1회
    - `0x140f80b37`(5384964919) 0 → 1회
    - `0x140f80b3a`(5384964922) 0 → 4회

### game-ai\src\small_action\move_actions.rs — `0x1255950` → `0xf59390`   **EDITED**

- 크기 262 → 262 B · 명령 58 → 58
- ★**사라진 소스 행**: move_actions.rs:1592:17, move_actions.rs:1592:95
- ★**생긴 소스 행**: ai_utils.rs:22:3, move_actions.rs:1566:43
- 상수 변화 14종:
    - `0x140f59418`(5384803352) 0 → 3회
    - `0x140f5946b`(5384803435) 0 → 1회
    - `0x140f5946d`(5384803437) 0 → 1회
    - `0x140f59472`(5384803442) 0 → 1회
    - `0x140f59480`(5384803456) 0 → 1회
    - `0x1412559d8`(5387934168) 3 → 0회
    - `0x141255a2b`(5387934251) 1 → 0회
    - `0x141255a2d`(5387934253) 1 → 0회
    - `0x141255a32`(5387934258) 1 → 0회
    - `0x141255a40`(5387934272) 1 → 0회
    - `0x144495800`(5440624640) 1 → 0회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x1446286b0`(5442274992) 0 → 1회
    - `0x144628753`(5442275155) 0 → 1회

### game-ai\src\small_action\move_actions.rs — `0x1255a60` → `0xf594a0`   **EDITED**

- 크기 11815 → 11391 B · 명령 2434 → 2329
- ★**사라진 소스 행**: move_actions.rs:1327:17, move_actions.rs:1327:95, move_actions.rs:1377:18, move_actions.rs:1415:39
- ★**생긴 소스 행**: ai_utils.rs:22:3, move_actions.rs:1302:14, move_actions.rs:1315:43, move_actions.rs:1366:96
- 상수 변화 429종:
    - `0xfffffffffffffd90`(-624) 1 → 2회
    - `0x10`(16) 4 → 5회
    - `0x1e`(30) 3 → 5회
    - `0x32`(50) 2 → 1회
    - `0x33`(51) 2 → 1회
    - `0x64`(100) 4 → 2회
    - `0x78`(120) 6 → 2회
    - `0xf0`(240) 5 → 4회
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x384`(900) 2 → 3회
    - `0x900`(2304) 0 → 2회
    - `0x960`(2400) 1 → 0회
    - `0xc98`(3224) 0 → 2회
    - `0xcd8`(3288) 2 → 0회
    - `0x3e80`(16000) 7 → 6회
    - `0xffff`(65535) 1 → 2회
    - `0xe2900`(928000) 2 → 1회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x28` 5 → 2회
    - `+0xf8` 5 → 2회
    - `+0x168` 5 → 2회

### game-ai\src\small_action\move_actions.rs — `0x1107190` → `0xf393a0`   **EDITED**

- 크기 394 → 1150 B · 명령 101 → 255
- ★**사라진 소스 행**: move_actions.rs:744:19
- ★**생긴 소스 행**: move_actions.rs:168:22, move_actions.rs:172:33, move_actions.rs:177:24, move_actions.rs:179:10, move_actions.rs:188:12
- 상수 변화 46종:
    - `0x10`(16) 0 → 2회
    - `0x11`(17) 0 → 1회
    - `0x1c`(28) 0 → 1회
    - `0x1e`(30) 0 → 2회
    - `0x40`(64) 0 → 3회
    - `0x48`(72) 2 → 0회
    - `0x78`(120) 1 → 0회
    - `0x383`(899) 0 → 15회
    - `0x384`(900) 0 → 4회
    - `0x387`(903) 0 → 1회
    - `0x1018`(4120) 1 → 0회
    - `0x1c20`(7200) 0 → 2회
    - `0xffffffff`(4294967295) 0 → 9회
    - `0x140f393e6`(5384672230) 0 → 1회
    - `0x140f3942e`(5384672302) 0 → 2회
    - `0x140f39450`(5384672336) 0 → 1회
    - `0x140f39470`(5384672368) 0 → 1회
    - `0x140f3947a`(5384672378) 0 → 1회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x28` 1 → 0회
    - `+0xf8` 1 → 0회
    - `+0x168` 1 → 0회

### game-ai\src\small_action\trace.rs — `0x11b2910` → `0x10b2060`   **EDITED**

- 크기 360 → 348 B · 명령 84 → 84
- ★**사라진 소스 행**: trace.rs:441:17, trace.rs:441:95
- ★**생긴 소스 행**: ai_utils.rs:22:3, trace.rs:420:43
- 상수 변화 14종:
    - `0x1410b2130`(5386215728) 0 → 3회
    - `0x1410b217b`(5386215803) 0 → 4회
    - `0x1410b2185`(5386215813) 0 → 1회
    - `0x1410b2193`(5386215827) 0 → 1회
    - `0x1410b21a9`(5386215849) 0 → 1회
    - `0x1411b29ec`(5387266540) 3 → 0회
    - `0x1411b2a37`(5387266615) 4 → 0회
    - `0x1411b2a41`(5387266625) 1 → 0회
    - `0x1411b2a4f`(5387266639) 1 → 0회
    - `0x1411b2a65`(5387266661) 1 → 0회
    - `0x144495800`(5440624640) 1 → 0회
    - `0x1444958a3`(5440624803) 2 → 0회
    - `0x1446286b0`(5442274992) 0 → 1회
    - `0x144628753`(5442275155) 0 → 2회

### game-ai\src\small_action\trace.rs — `0x11b2a80` → `0x10b21c0`   **EDITED**

- 크기 5142 → 4455 B · 명령 1051 → 916
- ★**사라진 소스 행**: trace.rs:229:19, trace.rs:229:97, trace.rs:233:60
- ★**생긴 소스 행**: ai_utils.rs:22:3, trace.rs:213:43, trace.rs:217:58
- 상수 변화 194종:
    - `0x10`(16) 4 → 2회
    - `0x28`(40) 0 → 1회
    - `0x2b`(43) 0 → 1회
    - `0xf0`(240) 1 → 2회
    - `0x6e8`(1768) 1 → 2회
    - `0xba8`(2984) 0 → 2회
    - `0xc08`(3080) 2 → 0회
    - `0xea5ff`(959999) 0 → 2회
    - `0x1ffff8`(2097144) 0 → 1회
    - `0x10624dd3`(274877907) 0 → 2회
    - `0x140033a50`(5368920656) 3 → 1회
    - `0x140f482d0`(5384733392) 1 → 0회
    - `0x140f52970`(5384776048) 0 → 1회
    - `0x140f59240`(5384802880) 0 → 1회
    - `0x140f794a0`(5384934560) 0 → 2회
    - `0x14104ba30`(5385796144) 1 → 0회
    - `0x14104f220`(5385810464) 1 → 0회
    - `0x14104fa40`(5385812544) 1 → 0회

### game-ai\src\tower_discipline.rs — `0x128e640` → `0xff48c0`   **EDITED**

- 크기 1317 → 1172 B · 명령 340 → 261
- ★**사라진 소스 행**: tower_discipline.rs:29:19, tower_discipline.rs:34:8, tower_discipline.rs:35:7, tower_discipline.rs:37:26
- ★**생긴 소스 행**: tower_discipline.rs:29:19, tower_discipline.rs:39:8
- 상수 변화 74종:
    - `0x8000000000000002`(-9223372036854775806) 1 → 0회
    - `0xfffffffffffffc18`(-1000) 0 → 2회
    - `0xfffffffffffffc9e`(-866) 0 → 4회
    - `0xfffffffffffffe0c`(-500) 0 → 4회
    - `0x20`(32) 1 → 0회
    - `0x28`(40) 0 → 1회
    - `0x2b`(43) 0 → 1회
    - `0x3f`(63) 0 → 2회
    - `0x68`(104) 2 → 0회
    - `0xf0`(240) 0 → 1회
    - `0x128`(296) 0 → 2회
    - `0x1f4`(500) 0 → 4회
    - `0x362`(866) 0 → 4회
    - `0x3e8`(1000) 0 → 2회
    - `0xea5ff`(959999) 0 → 2회
    - `0x1ffff8`(2097144) 0 → 1회
    - `0x10624dd3`(274877907) 0 → 2회
    - `0x140f479b0`(5384731056) 0 → 1회

### game-ai\src\tower_discipline.rs — `0x117c620` → `0xf7bcc0`   **EDITED**

- 크기 1150 → 1422 B · 명령 266 → 339
- ★**사라진 소스 행**: tower_discipline.rs:235:32, simulation.rs:1915:5
- ★**생긴 소스 행**: tower_discipline.rs:255:23, tower_discipline.rs:261:32, tower_discipline.rs:272:8, tower_discipline.rs:274:31
- 상수 변화 69종:
    - `0x10`(16) 1 → 2회
    - `0x3f`(63) 1 → 0회
    - `0x68`(104) 0 → 2회
    - `0x70`(112) 0 → 1회
    - `0xb8`(184) 2 → 0회
    - `0x140f7bd24`(5384944932) 0 → 1회
    - `0x140f7bdbd`(5384945085) 0 → 6회
    - `0x140f7be20`(5384945184) 0 → 2회
    - `0x140f7be2c`(5384945196) 0 → 1회
    - `0x140f7be64`(5384945252) 0 → 1회
    - `0x140f7be6c`(5384945260) 0 → 3회
    - `0x140f7be77`(5384945271) 0 → 1회
    - `0x140f7be82`(5384945282) 0 → 2회
    - `0x140f7bedd`(5384945373) 0 → 1회
    - `0x140f7bf50`(5384945488) 0 → 3회
    - `0x140f7bf5c`(5384945500) 0 → 4회
    - `0x140f7bf74`(5384945524) 0 → 1회
    - `0x140f7bfe0`(5384945632) 0 → 1회

### game-ai\src\tower_discipline.rs — `0x128f300` → `0xff43d0`   **EDITED**

- 크기 1349 → 623 B · 명령 342 → 173
- ★**사라진 소스 행**: tower_discipline.rs:29:19, tower_discipline.rs:34:8, tower_discipline.rs:35:7, tower_discipline.rs:37:26
- ★**생긴 소스 행**: tower_discipline.rs:29:19, tower_discipline.rs:39:8
- 상수 변화 55종:
    - `0x8000000000000002`(-9223372036854775806) 1 → 0회
    - `0xffffffffffffffe8`(-24) 1 → 2회
    - `0x20`(32) 1 → 0회
    - `0x38`(56) 0 → 2회
    - `0x68`(104) 2 → 0회
    - `0x3e80`(16000) 2 → 0회
    - `0x7d00`(32000) 2 → 0회
    - `0x140f479b0`(5384731056) 0 → 1회
    - `0x140ff446b`(5385438315) 0 → 3회
    - `0x140ff448e`(5385438350) 0 → 1회
    - `0x140ff44e9`(5385438441) 0 → 1회
    - `0x140ff4528`(5385438504) 0 → 1회
    - `0x140ff4531`(5385438513) 0 → 1회
    - `0x140ff4550`(5385438544) 0 → 1회
    - `0x140ff4592`(5385438610) 0 → 1회
    - `0x140ff45a0`(5385438624) 0 → 1회
    - `0x140ff45e2`(5385438690) 0 → 3회
    - `0x140ff45f7`(5385438711) 0 → 1회

### game-ai\src\tower_discipline.rs — `0x128e020` → `0xff4da0`   **EDITED**

- 크기 1429 → 538 B · 명령 372 → 142
- ★**사라진 소스 행**: tower_discipline.rs:29:19, tower_discipline.rs:34:8, tower_discipline.rs:35:7, tower_discipline.rs:37:26
- ★**생긴 소스 행**: tower_discipline.rs:29:19, tower_discipline.rs:39:8
- 상수 변화 55종:
    - `0x8000000000000002`(-9223372036854775806) 1 → 0회
    - `0xffffffffffffffe8`(-24) 2 → 1회
    - `0x20`(32) 1 → 0회
    - `0x38`(56) 0 → 2회
    - `0x78`(120) 2 → 0회
    - `0x3e80`(16000) 0 → 2회
    - `0x7d00`(32000) 0 → 2회
    - `0x140f479b0`(5384731056) 0 → 1회
    - `0x140ff4e2f`(5385440815) 0 → 3회
    - `0x140ff4e52`(5385440850) 0 → 1회
    - `0x140ff4eac`(5385440940) 0 → 1회
    - `0x140ff4ee6`(5385440998) 0 → 1회
    - `0x140ff4eea`(5385441002) 0 → 1회
    - `0x140ff4f20`(5385441056) 0 → 1회
    - `0x140ff4f62`(5385441122) 0 → 3회
    - `0x140ff4f72`(5385441138) 0 → 1회
    - `0x140ff4f80`(5385441152) 0 → 1회
    - `0x140ff4f8e`(5385441166) 0 → 1회

### game-ai\src\tower_discipline.rs — `0x128ebf0` → `0xff4680`   **EDITED**

- 크기 1659 → 522 B · 명령 384 → 140
- ★**사라진 소스 행**: tower_discipline.rs:29:19, tower_discipline.rs:34:8, tower_discipline.rs:35:7, tower_discipline.rs:37:26
- ★**생긴 소스 행**: tower_discipline.rs:29:19, tower_discipline.rs:39:8
- 상수 변화 60종:
    - `0x8000000000000002`(-9223372036854775806) 1 → 0회
    - `0xfffffffffffffc18`(-1000) 2 → 0회
    - `0xfffffffffffffc9e`(-866) 4 → 0회
    - `0xfffffffffffffe0c`(-500) 4 → 0회
    - `0x20`(32) 1 → 0회
    - `0x38`(56) 0 → 2회
    - `0x3f`(63) 2 → 0회
    - `0x148`(328) 2 → 0회
    - `0x1f4`(500) 4 → 0회
    - `0x362`(866) 4 → 0회
    - `0x3e8`(1000) 2 → 0회
    - `0x140f479b0`(5384731056) 0 → 1회
    - `0x140ff470f`(5385438991) 0 → 3회
    - `0x140ff4732`(5385439026) 0 → 1회
    - `0x140ff478c`(5385439116) 0 → 1회
    - `0x140ff47c6`(5385439174) 0 → 1회
    - `0x140ff47ca`(5385439178) 0 → 1회
    - `0x140ff47f0`(5385439216) 0 → 1회

### game-ai\src\tower_discipline.rs — `0x1179dc0` → `0xff8840`   **EDITED**

- 크기 549 → 979 B · 명령 120 → 246
- ★**사라진 소스 행**: tower_discipline.rs:541:21
- ★**생긴 소스 행**: tower_discipline.rs:268:22, tower_discipline.rs:272:8, tower_discipline.rs:274:31
- 상수 변화 60종:
    - `0x18`(24) 0 → 1회
    - `0x1e`(30) 2 → 0회
    - `0x20`(32) 2 → 3회
    - `0x28`(40) 0 → 1회
    - `0x2d`(45) 0 → 1회
    - `0x3c`(60) 2 → 1회
    - `0x41`(65) 0 → 1회
    - `0x50`(80) 0 → 1회
    - `0x64`(100) 0 → 5회
    - `0x70`(112) 0 → 1회
    - `0x78`(120) 0 → 2회
    - `0xd0`(208) 2 → 0회
    - `0xf0`(240) 0 → 1회
    - `0x130`(304) 0 → 1회
    - `0x7d00`(32000) 2 → 0회
    - `0x140f72ba0`(5384907680) 0 → 1회
    - `0x140ff88bb`(5385455803) 0 → 2회
    - `0x140ff88d0`(5385455824) 0 → 5회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x80` 0 → 1회
    - `+0x90` 0 → 1회

### game-ai\src\abstract_input.rs — `0x103ebe0` → `0x10754a0`   **SHIFTED(abstract_input.rs+0, entity.rs+53)**

- 크기 359 → 534 B · 명령 101 → 141
- 상수 변화 40종:
    - `0x28`(40) 0 → 1회
    - `0x2b`(43) 0 → 1회
    - `0x38`(56) 2 → 0회
    - `0x48`(72) 0 → 2회
    - `0xf0`(240) 0 → 1회
    - `0xea5ff`(959999) 0 → 2회
    - `0x1ffff8`(2097144) 0 → 1회
    - `0x10624dd3`(274877907) 0 → 2회
    - `0x14103ec3e`(5385743422) 2 → 0회
    - `0x14103ecb3`(5385743539) 1 → 0회
    - `0x14103ecbd`(5385743549) 1 → 0회
    - `0x14103ecd6`(5385743574) 1 → 0회
    - `0x14103ecdd`(5385743581) 1 → 0회
    - `0x14103ed09`(5385743625) 1 → 0회
    - `0x14103ed23`(5385743651) 1 → 0회
    - `0x14103ed31`(5385743665) 1 → 0회
    - `0x14103f2a0`(5385745056) 1 → 0회
    - `0x1410754f3`(5385966835) 0 → 2회

### game-ai\src\action_score.rs — `0xf76a90` → `0x11c2bd0`   **SHIFTED(-51)**

- 크기 544 → 544 B · 명령 143 → 143
- 상수 변화 26종:
    - `0x140f76b04`(5384923908) 1 → 0회
    - `0x140f76b58`(5384923992) 1 → 0회
    - `0x140f76b6d`(5384924013) 1 → 0회
    - `0x140f76ba3`(5384924067) 1 → 0회
    - `0x140f76bad`(5384924077) 1 → 0회
    - `0x140f76bca`(5384924106) 1 → 0회
    - `0x140f76bd0`(5384924112) 1 → 0회
    - `0x140f76bfe`(5384924158) 1 → 0회
    - `0x140f76c12`(5384924178) 1 → 0회
    - `0x140f76c16`(5384924182) 1 → 0회
    - `0x140f76c63`(5384924259) 1 → 0회
    - `0x1411c2c44`(5387332676) 0 → 1회
    - `0x1411c2c98`(5387332760) 0 → 1회
    - `0x1411c2cad`(5387332781) 0 → 1회
    - `0x1411c2ce3`(5387332835) 0 → 1회
    - `0x1411c2ced`(5387332845) 0 → 1회
    - `0x1411c2d0a`(5387332874) 0 → 1회
    - `0x1411c2d10`(5387332880) 0 → 1회

### game-ai\src\action_score.rs — `0xf7b0b0` → `0x11c6e40`   **SHIFTED(action_score.rs-20, simulation.rs+86, entity.rs+53, utils.rs+0)**

- 크기 4321 → 4299 B · 명령 1015 → 1015
- 상수 변화 210종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140836cd0`(5377322192) 1 → 0회
    - `0x140e55af0`(5383740144) 0 → 1회
    - `0x140f7b14e`(5384941902) 1 → 0회
    - `0x140f7b163`(5384941923) 2 → 0회
    - `0x140f7b17f`(5384941951) 1 → 0회
    - `0x140f7b195`(5384941973) 1 → 0회
    - `0x140f7b19b`(5384941979) 1 → 0회
    - `0x140f7b1af`(5384941999) 1 → 0회
    - `0x140f7b1fe`(5384942078) 1 → 0회
    - `0x140f7b203`(5384942083) 1 → 0회
    - `0x140f7b278`(5384942200) 15 → 0회
    - `0x140f7b280`(5384942208) 3 → 0회
    - `0x140f7b2d6`(5384942294) 4 → 0회
    - `0x140f7b2f0`(5384942320) 1 → 0회
    - `0x140f7b30b`(5384942347) 1 → 0회
    - `0x140f7b350`(5384942416) 1 → 0회

### game-ai\src\action_score.rs — `0xf78540` → `0x11c4300`   **SHIFTED(-51)**

- 크기 6588 → 6547 B · 명령 1381 → 1391
- 상수 변화 255종:
    - `0x140f50650`(5384767056) 0 → 2회
    - `0x140f66240`(5384856128) 1 → 0회
    - `0x140f6fe20`(5384896032) 1 → 0회
    - `0x140f76cb0`(5384924336) 2 → 0회
    - `0x140f78693`(5384930963) 1 → 0회
    - `0x140f786ba`(5384931002) 1 → 0회
    - `0x140f786ed`(5384931053) 1 → 0회
    - `0x140f78703`(5384931075) 1 → 0회
    - `0x140f787be`(5384931262) 1 → 0회
    - `0x140f787c9`(5384931273) 1 → 0회
    - `0x140f7880d`(5384931341) 1 → 0회
    - `0x140f78825`(5384931365) 1 → 0회
    - `0x140f7882b`(5384931371) 2 → 0회
    - `0x140f7887b`(5384931451) 1 → 0회
    - `0x140f78894`(5384931476) 1 → 0회
    - `0x140f788f7`(5384931575) 1 → 0회
    - `0x140f78936`(5384931638) 3 → 0회
    - `0x140f78980`(5384931712) 1 → 0회

### game-ai\src\action_score.rs — `0xf6ee70` → `0x11ba680`   **SHIFTED(-4)**

- 크기 282 → 272 B · 명령 70 → 70
- 상수 변화 14종:
    - `0x140f482d0`(5384733392) 1 → 0회
    - `0x140f6eea9`(5384892073) 1 → 0회
    - `0x140f6ef66`(5384892262) 7 → 0회
    - `0x140f6ef68`(5384892264) 2 → 0회
    - `0x140f6ef70`(5384892272) 1 → 0회
    - `0x140f6ef77`(5384892279) 1 → 0회
    - `0x1411b6b50`(5387283280) 0 → 1회
    - `0x1411ba6b9`(5387298489) 0 → 1회
    - `0x1411ba76c`(5387298668) 0 → 7회
    - `0x1411ba76e`(5387298670) 0 → 2회
    - `0x1411ba776`(5387298678) 0 → 1회
    - `0x1411ba77d`(5387298685) 0 → 1회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x144628753`(5442275155) 0 → 1회

### game-ai\src\action_score.rs — `0xf7c6b0` → `0x11c8320`   **SHIFTED(-51)**

- 크기 1257 → 1241 B · 명령 274 → 273
- 상수 변화 44종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140f482d0`(5384733392) 1 → 0회
    - `0x140f7c7d8`(5384947672) 1 → 0회
    - `0x140f7c7df`(5384947679) 1 → 0회
    - `0x140f7c7e1`(5384947681) 2 → 0회
    - `0x140f7c7ee`(5384947694) 2 → 0회
    - `0x140f7c88c`(5384947852) 1 → 0회
    - `0x140f7c89b`(5384947867) 6 → 0회
    - `0x140f7c940`(5384948032) 4 → 0회
    - `0x140f7c9e5`(5384948197) 4 → 0회
    - `0x140f7ca8a`(5384948362) 4 → 0회
    - `0x140f7cac9`(5384948425) 1 → 0회
    - `0x140f7cae4`(5384948452) 1 → 0회
    - `0x140f7cafb`(5384948475) 1 → 0회
    - `0x140f7cb00`(5384948480) 1 → 0회
    - `0x140f7cb20`(5384948512) 1 → 0회
    - `0x140f7cb47`(5384948551) 1 → 0회

### game-ai\src\ai_utils.rs — `0xf4e840` → `0x109ebf0`   **SHIFTED(+29)**

- 크기 241 → 241 B · 명령 71 → 71
- 상수 변화 20종:
    - `0x140f482d0`(5384733392) 1 → 0회
    - `0x140f4e880`(5384759424) 1 → 0회
    - `0x140f4e8e3`(5384759523) 2 → 0회
    - `0x140f4e8e5`(5384759525) 3 → 0회
    - `0x140f4e8f1`(5384759537) 2 → 0회
    - `0x140f4e8ff`(5384759551) 1 → 0회
    - `0x140f4e91b`(5384759579) 1 → 0회
    - `0x140f59240`(5384802880) 0 → 1회
    - `0x140f7cda0`(5384949152) 0 → 1회
    - `0x14109ec30`(5386136624) 0 → 1회
    - `0x14109ec93`(5386136723) 0 → 2회
    - `0x14109ec95`(5386136725) 0 → 3회
    - `0x14109eca1`(5386136737) 0 → 2회
    - `0x14109ecaf`(5386136751) 0 → 1회
    - `0x14109eccb`(5386136779) 0 → 1회
    - `0x1410c94e0`(5386310880) 0 → 1회
    - `0x14117d380`(5387047808) 1 → 0회
    - `0x141180440`(5387060288) 1 → 0회

### game-ai\src\ai_utils.rs — `0x11023b0` → `0x108dc70`   **SHIFTED(ai_utils.rs+18, utils.rs+0)**

- 크기 2207 → 2207 B · 명령 452 → 452
- 상수 변화 74종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x14108d490`(5386065040) 0 → 1회
    - `0x14108dd80`(5386067328) 0 → 1회
    - `0x14108ddf6`(5386067446) 0 → 1회
    - `0x14108df0a`(5386067722) 0 → 1회
    - `0x14108df30`(5386067760) 0 → 6회
    - `0x14108df4a`(5386067786) 0 → 2회
    - `0x14108df80`(5386067840) 0 → 1회
    - `0x14108df8b`(5386067851) 0 → 1회
    - `0x14108dfab`(5386067883) 0 → 1회
    - `0x14108dfcc`(5386067916) 0 → 1회
    - `0x14108dfe2`(5386067938) 0 → 1회
    - `0x14108e03b`(5386068027) 0 → 4회
    - `0x14108e060`(5386068064) 0 → 1회
    - `0x14108e0c2`(5386068162) 0 → 1회
    - `0x14108e0c6`(5386068166) 0 → 1회
    - `0x14108e22d`(5386068525) 0 → 1회

### game-ai\src\ai_utils.rs — `0x1122530` → `0x120fb40`   **SHIFTED(+29)**

- 크기 1436 → 1436 B · 명령 332 → 332
- 상수 변화 68종:
    - `0x140f482d0`(5384733392) 1 → 0회
    - `0x140f59240`(5384802880) 0 → 1회
    - `0x14104fd50`(5385813328) 0 → 1회
    - `0x1410c94e0`(5386310880) 0 → 1회
    - `0x1410ed2c0`(5386457792) 0 → 1회
    - `0x1410eec00`(5386464256) 0 → 1회
    - `0x1411225ba`(5386675642) 1 → 0회
    - `0x1411226af`(5386675887) 1 → 0회
    - `0x1411226d9`(5386675929) 1 → 0회
    - `0x1411226f0`(5386675952) 1 → 0회
    - `0x1411226f5`(5386675957) 1 → 0회
    - `0x141122704`(5386675972) 1 → 0회
    - `0x141122740`(5386676032) 1 → 0회
    - `0x141122746`(5386676038) 1 → 0회
    - `0x141122775`(5386676085) 1 → 0회
    - `0x14112277b`(5386676091) 1 → 0회
    - `0x1411227a9`(5386676137) 1 → 0회
    - `0x1411227ad`(5386676141) 1 → 0회

### game-ai\src\ai_utils.rs — `0x1181930` → `0x10ca930`   **SHIFTED(+29)**

- 크기 160 → 160 B · 명령 44 → 44
- 상수 변화 14종:
    - `0x140f482d0`(5384733392) 1 → 0회
    - `0x140f59240`(5384802880) 0 → 1회
    - `0x1410c94e0`(5386310880) 0 → 1회
    - `0x1410ca9a8`(5386316200) 0 → 1회
    - `0x1410ca9ac`(5386316204) 0 → 3회
    - `0x1410ca9b5`(5386316213) 0 → 1회
    - `0x1410ca9bd`(5386316221) 0 → 1회
    - `0x141180440`(5387060288) 1 → 0회
    - `0x1411819a8`(5387065768) 1 → 0회
    - `0x1411819ac`(5387065772) 3 → 0회
    - `0x1411819b5`(5387065781) 1 → 0회
    - `0x1411819bd`(5387065789) 1 → 0회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x144628753`(5442275155) 0 → 1회

### game-ai\src\ai_utils.rs — `0x1181b10` → `0x10cab10`   **SHIFTED(+29)**

- 크기 154 → 154 B · 명령 41 → 41
- 상수 변화 12종:
    - `0x140f482d0`(5384733392) 1 → 0회
    - `0x140f59240`(5384802880) 0 → 1회
    - `0x1410c94e0`(5386310880) 0 → 1회
    - `0x1410cab7b`(5386316667) 0 → 2회
    - `0x1410cab89`(5386316681) 0 → 1회
    - `0x1410cab97`(5386316695) 0 → 1회
    - `0x141180440`(5387060288) 1 → 0회
    - `0x141181b7b`(5387066235) 2 → 0회
    - `0x141181b89`(5387066249) 1 → 0회
    - `0x141181b97`(5387066263) 1 → 0회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x144628753`(5442275155) 0 → 1회

### game-ai\src\ai_utils.rs — `0x1183090` → `0x10cbe20`   **SHIFTED(local.rs+0, ai_utils.rs+141)**

- 크기 2850 → 2850 B · 명령 666 → 666
- 상수 변화 66종:
    - `0x140fed360`(5385409376) 0 → 1회
    - `0x1410cc000`(5386321920) 0 → 1회
    - `0x1410cc044`(5386321988) 0 → 1회
    - `0x1410cc04a`(5386321994) 0 → 2회
    - `0x1410cc090`(5386322064) 0 → 1회
    - `0x1410cc0cf`(5386322127) 0 → 2회
    - `0x1410cc53c`(5386323260) 0 → 18회
    - `0x1410cc550`(5386323280) 0 → 2회
    - `0x1410cc5a9`(5386323369) 0 → 1회
    - `0x1410cc5c7`(5386323399) 0 → 3회
    - `0x1410cc660`(5386323552) 0 → 1회
    - `0x1410cc6bd`(5386323645) 0 → 1회
    - `0x1410cc6d0`(5386323664) 0 → 1회
    - `0x1410cc727`(5386323751) 0 → 1회
    - `0x1410cc744`(5386323780) 0 → 1회
    - `0x1410cc748`(5386323784) 0 → 1회
    - `0x1410cc78b`(5386323851) 0 → 1회
    - `0x1410cc78f`(5386323855) 0 → 1회

### game-ai\src\ai_utils.rs — `0x11879c0` → `0x10d0c50`   **SHIFTED(+141)**

- 크기 2267 → 2267 B · 명령 485 → 485
- 상수 변화 98종:
    - `0x140ff0ed0`(5385424592) 0 → 1회
    - `0x140ff10b0`(5385425072) 0 → 1회
    - `0x1410d0d26`(5386341670) 0 → 1회
    - `0x1410d0d36`(5386341686) 0 → 1회
    - `0x1410d0d49`(5386341705) 0 → 1회
    - `0x1410d0fa1`(5386342305) 0 → 1회
    - `0x1410d0fab`(5386342315) 0 → 1회
    - `0x1410d0fc2`(5386342338) 0 → 1회
    - `0x1410d0ff0`(5386342384) 0 → 3회
    - `0x1410d106f`(5386342511) 0 → 1회
    - `0x1410d1081`(5386342529) 0 → 1회
    - `0x1410d10af`(5386342575) 0 → 3회
    - `0x1410d1130`(5386342704) 0 → 1회
    - `0x1410d1142`(5386342722) 0 → 1회
    - `0x1410d1170`(5386342768) 0 → 3회
    - `0x1410d11d1`(5386342865) 0 → 1회
    - `0x1410d11ee`(5386342894) 0 → 1회
    - `0x1410d11ff`(5386342911) 0 → 3회

### game-ai\src\ai_utils.rs — `0x11922d0` → `0x10dd1b0`   **SHIFTED(ai_utils.rs+18, utils.rs+0)**

- 크기 1495 → 1495 B · 명령 361 → 361
- 상수 변화 66종:
    - `0x1410dd285`(5386392197) 0 → 1회
    - `0x1410dd357`(5386392407) 0 → 2회
    - `0x1410dd3c0`(5386392512) 0 → 1회
    - `0x1410dd3cb`(5386392523) 0 → 1회
    - `0x1410dd3eb`(5386392555) 0 → 1회
    - `0x1410dd40d`(5386392589) 0 → 4회
    - `0x1410dd40f`(5386392591) 0 → 5회
    - `0x1410dd426`(5386392614) 0 → 1회
    - `0x1410dd42e`(5386392622) 0 → 1회
    - `0x1410dd4c0`(5386392768) 0 → 2회
    - `0x1410dd4f0`(5386392816) 0 → 3회
    - `0x1410dd519`(5386392857) 0 → 1회
    - `0x1410dd524`(5386392868) 0 → 1회
    - `0x1410dd548`(5386392904) 0 → 5회
    - `0x1410dd57f`(5386392959) 0 → 1회
    - `0x1410dd589`(5386392969) 0 → 1회
    - `0x1410dd5b9`(5386393017) 0 → 1회
    - `0x1410dd5bb`(5386393019) 0 → 1회

### game-ai\src\ai_utils.rs — `0x122a450` → `0x1251fe0`   **SHIFTED(ai_utils.rs+29, simulation.rs+86)**

- 크기 586 → 586 B · 명령 141 → 141
- 상수 변화 28종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140f482d0`(5384733392) 1 → 0회
    - `0x140f59240`(5384802880) 0 → 1회
    - `0x1410c94e0`(5386310880) 0 → 2회
    - `0x141180440`(5387060288) 2 → 0회
    - `0x1412297f0`(5387753456) 1 → 0회
    - `0x14122a4dd`(5387756765) 2 → 0회
    - `0x14122a500`(5387756800) 5 → 0회
    - `0x14122a50a`(5387756810) 2 → 0회
    - `0x14122a5a0`(5387756960) 3 → 0회
    - `0x14122a5a8`(5387756968) 2 → 0회
    - `0x14122a5d9`(5387757017) 1 → 0회
    - `0x14122a5e7`(5387757031) 1 → 0회
    - `0x14122a66f`(5387757167) 1 → 0회
    - `0x14122a687`(5387757191) 1 → 0회
    - `0x141251370`(5387916144) 0 → 1회
    - `0x14125206d`(5387919469) 0 → 2회

### game-ai\src\ai_utils.rs — `0x1287040` → `0xfed360`   **SHIFTED(local.rs+0, ai_utils.rs+141)**

- 크기 207 → 207 B · 명령 59 → 59
- 상수 변화 12종:
    - `0x140fed405`(5385409541) 0 → 8회
    - `0x140fed407`(5385409543) 0 → 1회
    - `0x140fed413`(5385409555) 0 → 1회
    - `0x140fed421`(5385409569) 0 → 1회
    - `0x1412870e5`(5388136677) 8 → 0회
    - `0x1412870e7`(5388136679) 1 → 0회
    - `0x1412870f3`(5388136691) 1 → 0회
    - `0x141287101`(5388136705) 1 → 0회
    - `0x144495780`(5440624512) 1 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회
    - `0x144628630`(5442274864) 0 → 1회
    - `0x1447573d0`(5443515344) 0 → 1회

### game-ai\src\ai_utils.rs — `0x128b210` → `0xff0ed0`   **SHIFTED(local.rs+0, ai_utils.rs+141)**

- 크기 447 → 447 B · 명령 100 → 100
- 상수 변화 22종:
    - `0x140ff0f31`(5385424689) 0 → 2회
    - `0x140ff0fab`(5385424811) 0 → 1회
    - `0x140ff1017`(5385424919) 0 → 3회
    - `0x140ff1040`(5385424960) 0 → 1회
    - `0x140ff104e`(5385424974) 0 → 1회
    - `0x140ff105c`(5385424988) 0 → 1회
    - `0x140ff1074`(5385425012) 0 → 1회
    - `0x140ff108d`(5385425037) 0 → 1회
    - `0x14128b271`(5388153457) 2 → 0회
    - `0x14128b2eb`(5388153579) 1 → 0회
    - `0x14128b357`(5388153687) 3 → 0회
    - `0x14128b380`(5388153728) 1 → 0회
    - `0x14128b38e`(5388153742) 1 → 0회
    - `0x14128b39c`(5388153756) 1 → 0회
    - `0x14128b3b4`(5388153780) 1 → 0회
    - `0x14128b3cd`(5388153805) 1 → 0회
    - `0x144495740`(5440624448) 1 → 0회
    - `0x1444958a3`(5440624803) 2 → 0회

### game-ai\src\ai_utils.rs — `0x128b3f0` → `0xff10b0`   **SHIFTED(local.rs+0, ai_utils.rs+141)**

- 크기 316 → 316 B · 명령 76 → 76
- 상수 변화 18종:
    - `0x140ff118f`(5385425295) 0 → 3회
    - `0x140ff119d`(5385425309) 0 → 1회
    - `0x140ff11ab`(5385425323) 0 → 1회
    - `0x140ff11b9`(5385425337) 0 → 1회
    - `0x140ff11d1`(5385425361) 0 → 1회
    - `0x140ff11ea`(5385425386) 0 → 1회
    - `0x14128b4cf`(5388154063) 3 → 0회
    - `0x14128b4dd`(5388154077) 1 → 0회
    - `0x14128b4eb`(5388154091) 1 → 0회
    - `0x14128b4f9`(5388154105) 1 → 0회
    - `0x14128b511`(5388154129) 1 → 0회
    - `0x14128b52a`(5388154154) 1 → 0회
    - `0x144495740`(5440624448) 1 → 0회
    - `0x1444958a3`(5440624803) 2 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회
    - `0x1446285f0`(5442274800) 0 → 1회
    - `0x144628753`(5442275155) 0 → 2회
    - `0x1447573d0`(5443515344) 0 → 1회

### game-ai\src\ai_utils.rs — `0x1290c20` → `0xff6330`   **SHIFTED(local.rs+0, ai_utils.rs+18, fight_check.rs-9, lane_positioning.rs+0, simulation.rs+75, entity.rs+53, utils.rs+0)**

- 크기 4775 → 4791 B · 명령 1160 → 1160
- 상수 변화 274종:
    - `0x210`(528) 2 → 1회
    - `0x2d8`(728) 0 → 1회
    - `0x140ff63ec`(5385446380) 0 → 1회
    - `0x140ff63f3`(5385446387) 0 → 5회
    - `0x140ff64a8`(5385446568) 0 → 1회
    - `0x140ff64c0`(5385446592) 0 → 3회
    - `0x140ff64e0`(5385446624) 0 → 1회
    - `0x140ff64ec`(5385446636) 0 → 1회
    - `0x140ff6500`(5385446656) 0 → 2회
    - `0x140ff6520`(5385446688) 0 → 2회
    - `0x140ff6558`(5385446744) 0 → 1회
    - `0x140ff659d`(5385446813) 0 → 1회
    - `0x140ff65b0`(5385446832) 0 → 1회
    - `0x140ff6650`(5385446992) 0 → 1회
    - `0x140ff6682`(5385447042) 0 → 1회
    - `0x140ff669f`(5385447071) 0 → 1회
    - `0x140ff66dc`(5385447132) 0 → 1회
    - `0x140ff66fb`(5385447163) 0 → 1회

### game-ai\src\ai_utils.rs — `0x129aae0` → `0xf48720`   **SHIFTED(ai_utils.rs+18, utils.rs+0)**

- 크기 2545 → 2549 B · 명령 609 → 609
- 상수 변화 122종:
    - `0x140f471d0`(5384729040) 0 → 1회
    - `0x140f4879b`(5384734619) 0 → 1회
    - `0x140f4879f`(5384734623) 0 → 1회
    - `0x140f48878`(5384734840) 0 → 2회
    - `0x140f488d7`(5384734935) 0 → 1회
    - `0x140f48900`(5384734976) 0 → 1회
    - `0x140f4890b`(5384734987) 0 → 1회
    - `0x140f4892b`(5384735019) 0 → 1회
    - `0x140f4894c`(5384735052) 0 → 1회
    - `0x140f48969`(5384735081) 0 → 1회
    - `0x140f4897d`(5384735101) 0 → 1회
    - `0x140f489dd`(5384735197) 0 → 3회
    - `0x140f48a80`(5384735360) 0 → 1회
    - `0x140f48a8a`(5384735370) 0 → 1회
    - `0x140f48aaa`(5384735402) 0 → 1회
    - `0x140f48acc`(5384735436) 0 → 1회
    - `0x140f48af4`(5384735476) 0 → 1회
    - `0x140f48b0e`(5384735502) 0 → 2회

### game-ai\src\ai_utils.rs — `0x1101bc0` → `0x108d490`   **SHIFTED(ai_utils.rs+18, utils.rs+0)**

- 크기 2030 → 2014 B · 명령 441 → 441
- 상수 변화 78종:
    - `0x14108d590`(5386065296) 0 → 1회
    - `0x14108d5aa`(5386065322) 0 → 1회
    - `0x14108d5d5`(5386065365) 0 → 1회
    - `0x14108d68b`(5386065547) 0 → 1회
    - `0x14108d764`(5386065764) 0 → 1회
    - `0x14108d780`(5386065792) 0 → 1회
    - `0x14108d78b`(5386065803) 0 → 1회
    - `0x14108d7a7`(5386065831) 0 → 1회
    - `0x14108d7c8`(5386065864) 0 → 1회
    - `0x14108d7e2`(5386065890) 0 → 1회
    - `0x14108d832`(5386065970) 0 → 1회
    - `0x14108d835`(5386065973) 0 → 1회
    - `0x14108d8e0`(5386066144) 0 → 2회
    - `0x14108d911`(5386066193) 0 → 3회
    - `0x14108d935`(5386066229) 0 → 1회
    - `0x14108d940`(5386066240) 0 → 1회
    - `0x14108d95f`(5386066271) 0 → 5회
    - `0x14108d98d`(5386066317) 0 → 2회

### game-ai\src\ai_utils.rs — `0x117f9f0` → `0x10c8aa0`   **SHIFTED(ai_utils.rs+18, map_def.rs+0, utils.rs+0)**

- 크기 1213 → 1213 B · 명령 294 → 295
- 상수 변화 62종:
    - `0x1410c8b46`(5386308422) 0 → 3회
    - `0x1410c8bde`(5386308574) 0 → 1회
    - `0x1410c8bfb`(5386308603) 0 → 1회
    - `0x1410c8c9c`(5386308764) 0 → 2회
    - `0x1410c8cd0`(5386308816) 0 → 1회
    - `0x1410c8cdb`(5386308827) 0 → 1회
    - `0x1410c8cf7`(5386308855) 0 → 1회
    - `0x1410c8d19`(5386308889) 0 → 1회
    - `0x1410c8d28`(5386308904) 0 → 5회
    - `0x1410c8d2f`(5386308911) 0 → 2회
    - `0x1410c8d90`(5386309008) 0 → 1회
    - `0x1410c8d99`(5386309017) 0 → 9회
    - `0x1410c8daa`(5386309034) 0 → 1회
    - `0x1410c8db2`(5386309042) 0 → 1회
    - `0x1410c8e55`(5386309205) 0 → 1회
    - `0x1410c8ea5`(5386309285) 0 → 1회
    - `0x1410c8eb9`(5386309305) 0 → 1회
    - `0x1410c8ecc`(5386309324) 0 → 1회

### game-ai\src\ai_utils.rs — `0xf6d4e0` → `0x10102b0`   **SHIFTED(+18)**

- 크기 279 → 279 B · 명령 73 → 73
- 상수 변화 14종:
    - `0x140f6d545`(5384885573) 1 → 0회
    - `0x140f6d55a`(5384885594) 2 → 0회
    - `0x140f6d566`(5384885606) 1 → 0회
    - `0x140f6d5b2`(5384885682) 1 → 0회
    - `0x140f6d5cb`(5384885707) 1 → 0회
    - `0x140f6d5e1`(5384885729) 1 → 0회
    - `0x141010315`(5385552661) 0 → 1회
    - `0x14101032a`(5385552682) 0 → 2회
    - `0x141010336`(5385552694) 0 → 1회
    - `0x141010382`(5385552770) 0 → 1회
    - `0x14101039b`(5385552795) 0 → 1회
    - `0x1410103b1`(5385552817) 0 → 1회
    - `0x1444958a3`(5440624803) 3 → 0회
    - `0x144628753`(5442275155) 0 → 3회

### game-ai\src\ai_utils.rs — `0x1035d40` → `0x11b6620`   **SHIFTED(+18)**

- 크기 279 → 279 B · 명령 73 → 73
- 상수 변화 14종:
    - `0x141035da5`(5385706917) 1 → 0회
    - `0x141035dba`(5385706938) 2 → 0회
    - `0x141035dc6`(5385706950) 1 → 0회
    - `0x141035e12`(5385707026) 1 → 0회
    - `0x141035e2b`(5385707051) 1 → 0회
    - `0x141035e41`(5385707073) 1 → 0회
    - `0x1411b6685`(5387282053) 0 → 1회
    - `0x1411b669a`(5387282074) 0 → 2회
    - `0x1411b66a6`(5387282086) 0 → 1회
    - `0x1411b66f2`(5387282162) 0 → 1회
    - `0x1411b670b`(5387282187) 0 → 1회
    - `0x1411b6721`(5387282209) 0 → 1회
    - `0x1444958a3`(5440624803) 3 → 0회
    - `0x144628753`(5442275155) 0 → 3회

### game-ai\src\ai_utils.rs — `0x1180440` → `0x10c94e0`   **SHIFTED(ai_utils.rs+29, fight_check.rs-9)**

- 크기 1266 → 1273 B · 명령 289 → 298
- 상수 변화 61종:
    - `0x88`(136) 2 → 3회
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140f482d0`(5384733392) 1 → 0회
    - `0x140f59240`(5384802880) 0 → 1회
    - `0x140ff4180`(5385437568) 0 → 1회
    - `0x140ff4290`(5385437840) 0 → 1회
    - `0x1410c9518`(5386310936) 0 → 1회
    - `0x1410c954b`(5386310987) 0 → 1회
    - `0x1410c9563`(5386311011) 0 → 1회
    - `0x1410c95cb`(5386311115) 0 → 2회
    - `0x1410c964d`(5386311245) 0 → 1회
    - `0x1410c970a`(5386311434) 0 → 1회
    - `0x1410c9712`(5386311442) 0 → 1회
    - `0x1410c9716`(5386311446) 0 → 2회
    - `0x1410c971d`(5386311453) 0 → 1회
    - `0x1410c9724`(5386311460) 0 → 1회
    - `0x1410c972b`(5386311467) 0 → 1회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0xf8` 3 → 2회

### game-ai\src\ai_utils.rs — `0x11cb900` → `0x121c6b0`   **SHIFTED(+18)**

- 크기 279 → 279 B · 명령 73 → 73
- 상수 변화 14종:
    - `0x1411cb965`(5387368805) 1 → 0회
    - `0x1411cb97a`(5387368826) 2 → 0회
    - `0x1411cb986`(5387368838) 1 → 0회
    - `0x1411cb9d2`(5387368914) 1 → 0회
    - `0x1411cb9eb`(5387368939) 1 → 0회
    - `0x1411cba01`(5387368961) 1 → 0회
    - `0x14121c715`(5387699989) 0 → 1회
    - `0x14121c72a`(5387700010) 0 → 2회
    - `0x14121c736`(5387700022) 0 → 1회
    - `0x14121c782`(5387700098) 0 → 1회
    - `0x14121c79b`(5387700123) 0 → 1회
    - `0x14121c7b1`(5387700145) 0 → 1회
    - `0x1444958a3`(5440624803) 3 → 0회
    - `0x144628753`(5442275155) 0 → 3회

### game-ai\src\ai_utils.rs — `0x1181720` → `0x10ca720`   **SHIFTED(+18)**

- 크기 519 → 519 B · 명령 138 → 138
- 상수 변화 22종:
    - `0x1410ca777`(5386315639) 0 → 1회
    - `0x1410ca7fb`(5386315771) 0 → 1회
    - `0x1410ca822`(5386315810) 0 → 1회
    - `0x1410ca82b`(5386315819) 0 → 1회
    - `0x1410ca848`(5386315848) 0 → 1회
    - `0x1410ca84f`(5386315855) 0 → 1회
    - `0x1410ca876`(5386315894) 0 → 2회
    - `0x1410ca88d`(5386315917) 0 → 1회
    - `0x1410ca8da`(5386315994) 0 → 1회
    - `0x141181777`(5387065207) 1 → 0회
    - `0x1411817fb`(5387065339) 1 → 0회
    - `0x141181822`(5387065378) 1 → 0회
    - `0x14118182b`(5387065387) 1 → 0회
    - `0x141181848`(5387065416) 1 → 0회
    - `0x14118184f`(5387065423) 1 → 0회
    - `0x141181876`(5387065462) 2 → 0회
    - `0x14118188d`(5387065485) 1 → 0회
    - `0x1411818da`(5387065562) 1 → 0회

### game-ai\src\ai_utils.rs — `0x1181dd0` → `0x10cac10`   **SHIFTED(ai_utils.rs+18, blackboard.rs-2)**

- 크기 867 → 855 B · 명령 206 → 206
- 상수 변화 32종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x1410cac3e`(5386316862) 0 → 6회
    - `0x1410cac40`(5386316864) 0 → 5회
    - `0x1410cac51`(5386316881) 0 → 1회
    - `0x1410cad3c`(5386317116) 0 → 1회
    - `0x1410cad7f`(5386317183) 0 → 3회
    - `0x1410cadee`(5386317294) 0 → 2회
    - `0x1410cae54`(5386317396) 0 → 2회
    - `0x1410caeba`(5386317498) 0 → 2회
    - `0x1410caf20`(5386317600) 0 → 2회
    - `0x1410caf27`(5386317607) 0 → 1회
    - `0x1410caf3b`(5386317627) 0 → 1회
    - `0x1410caf51`(5386317649) 0 → 1회
    - `0x141181e04`(5387066884) 6 → 0회
    - `0x141181e06`(5387066886) 5 → 0회
    - `0x141181e17`(5387066903) 1 → 0회
    - `0x141181f08`(5387067144) 1 → 0회

### game-ai\src\ai_utils.rs — `0x1125730` → `0x1214ca0`   **SHIFTED(+29)**

- 크기 569 → 563 B · 명령 153 → 153
- 상수 변화 32종:
    - `0x140f482d0`(5384733392) 1 → 0회
    - `0x140f59240`(5384802880) 0 → 1회
    - `0x1410c94e0`(5386310880) 0 → 1회
    - `0x14112577d`(5386688381) 1 → 0회
    - `0x141125784`(5386688388) 3 → 0회
    - `0x1411257ab`(5386688427) 1 → 0회
    - `0x1411257ca`(5386688458) 1 → 0회
    - `0x141125806`(5386688518) 2 → 0회
    - `0x141125825`(5386688549) 1 → 0회
    - `0x14112582a`(5386688554) 1 → 0회
    - `0x14112589b`(5386688667) 1 → 0회
    - `0x1411258a2`(5386688674) 1 → 0회
    - `0x1411258ee`(5386688750) 1 → 0회
    - `0x141125947`(5386688839) 1 → 0회
    - `0x141125956`(5386688854) 1 → 0회
    - `0x141176050`(5387018320) 1 → 0회
    - `0x141180440`(5387060288) 1 → 0회
    - `0x14119ba20`(5387172384) 0 → 1회

### game-ai\src\ai_utils.rs — `0x1183bc0` → `0x10cc950`   **SHIFTED(+18)**

- 크기 709 → 697 B · 명령 176 → 176
- 상수 변화 52종:
    - `0x140f482d0`(5384733392) 1 → 0회
    - `0x140f59240`(5384802880) 0 → 1회
    - `0x140f78a10`(5384931856) 0 → 1회
    - `0x1410c8f60`(5386309472) 0 → 1회
    - `0x1410cc97c`(5386324348) 0 → 8회
    - `0x1410cc97e`(5386324350) 0 → 2회
    - `0x1410cc98f`(5386324367) 0 → 1회
    - `0x1410cc9b0`(5386324400) 0 → 1회
    - `0x1410cc9bf`(5386324415) 0 → 1회
    - `0x1410cc9f0`(5386324464) 0 → 1회
    - `0x1410cca07`(5386324487) 0 → 1회
    - `0x1410cca30`(5386324528) 0 → 2회
    - `0x1410cca44`(5386324548) 0 → 1회
    - `0x1410cca82`(5386324610) 0 → 1회
    - `0x1410cca84`(5386324612) 0 → 3회
    - `0x1410ccab0`(5386324656) 0 → 1회
    - `0x1410ccac9`(5386324681) 0 → 1회
    - `0x1410ccad2`(5386324690) 0 → 3회

### game-ai\src\ai_utils.rs — `0x11a9c20` → `0x10f7bf0`   **SHIFTED(+29)**

- 크기 479 → 478 B · 명령 131 → 129
- 상수 변화 32종:
    - `0x140f23b70`(5384584048) 1 → 0회
    - `0x140f244f0`(5384586480) 1 → 0회
    - `0x140f482d0`(5384733392) 1 → 0회
    - `0x140f59240`(5384802880) 0 → 1회
    - `0x140f7cda0`(5384949152) 0 → 1회
    - `0x140ffa090`(5385461904) 0 → 1회
    - `0x14109ac20`(5386120224) 0 → 1회
    - `0x14109adb0`(5386120624) 0 → 1회
    - `0x1410c94e0`(5386310880) 0 → 1회
    - `0x1410f7c30`(5386501168) 0 → 1회
    - `0x1410f7c34`(5386501172) 0 → 1회
    - `0x1410f7c40`(5386501184) 0 → 6회
    - `0x1410f7cc0`(5386501312) 0 → 4회
    - `0x1410f7ce6`(5386501350) 0 → 2회
    - `0x1410f7d6a`(5386501482) 0 → 2회
    - `0x1410f7d78`(5386501496) 0 → 1회
    - `0x1410f7d97`(5386501527) 0 → 1회
    - `0x1410f7dba`(5386501562) 0 → 1회

### game-ai\src\ai_utils.rs — `0x12244c0` → `0x1053fd0`   **SHIFTED(+29)**

- 크기 849 → 837 B · 명령 214 → 214
- 상수 변화 32종:
    - `0x140f482d0`(5384733392) 2 → 0회
    - `0x140f59240`(5384802880) 0 → 2회
    - `0x141054037`(5385830455) 0 → 1회
    - `0x141054100`(5385830656) 0 → 1회
    - `0x14105412a`(5385830698) 0 → 1회
    - `0x1410541f0`(5385830896) 0 → 1회
    - `0x1410541f7`(5385830903) 0 → 2회
    - `0x141054208`(5385830920) 0 → 1회
    - `0x141054249`(5385830985) 0 → 2회
    - `0x14105425a`(5385831002) 0 → 1회
    - `0x14105429d`(5385831069) 0 → 8회
    - `0x1410542ba`(5385831098) 0 → 1회
    - `0x1410542de`(5385831134) 0 → 1회
    - `0x141054302`(5385831170) 0 → 2회
    - `0x1410c94e0`(5386310880) 0 → 2회
    - `0x141180440`(5387060288) 2 → 0회
    - `0x141224527`(5387732263) 1 → 0회
    - `0x1412245f6`(5387732470) 1 → 0회

### game-ai\src\ai_utils.rs — `0x1182140` → `0x10caf70`   **SHIFTED(+18)**

- 크기 563 → 539 B · 명령 152 → 144
- 상수 변화 21종:
    - `0xffffffffffffff80`(-128) 1 → 0회
    - `0xc0`(192) 1 → 0회
    - `0x1410cafbe`(5386317758) 0 → 1회
    - `0x1410cb080`(5386317952) 0 → 1회
    - `0x1410cb0d6`(5386318038) 0 → 1회
    - `0x1410cb142`(5386318146) 0 → 3회
    - `0x1410cb156`(5386318166) 0 → 1회
    - `0x1410cb175`(5386318197) 0 → 1회
    - `0x14118218e`(5387067790) 1 → 0회
    - `0x1411821ab`(5387067819) 1 → 0회
    - `0x1411821bc`(5387067836) 1 → 0회
    - `0x141182250`(5387067984) 1 → 0회
    - `0x1411822a6`(5387068070) 1 → 0회
    - `0x141182312`(5387068178) 1 → 0회
    - `0x14118232a`(5387068202) 3 → 0회
    - `0x14118233e`(5387068222) 1 → 0회
    - `0x14118235d`(5387068253) 1 → 0회
    - `0x1444958a3`(5440624803) 1 → 0회

### game-ai\src\ai_utils.rs — `0x1180940` → `0x10c99e0`   **SHIFTED(+18)**

- 크기 813 → 781 B · 명령 194 → 186
- 상수 변화 45종:
    - `0x38`(56) 0 → 2회
    - `0x48`(72) 3 → 1회
    - `0x140f482d0`(5384733392) 1 → 0회
    - `0x140f59240`(5384802880) 0 → 1회
    - `0x1410c9a3e`(5386312254) 0 → 1회
    - `0x1410c9a50`(5386312272) 0 → 1회
    - `0x1410c9a90`(5386312336) 0 → 6회
    - `0x1410c9ac1`(5386312385) 0 → 1회
    - `0x1410c9ac8`(5386312392) 0 → 2회
    - `0x1410c9aeb`(5386312427) 0 → 2회
    - `0x1410c9b0e`(5386312462) 0 → 2회
    - `0x1410c9b31`(5386312497) 0 → 2회
    - `0x1410c9b54`(5386312532) 0 → 2회
    - `0x1410c9b75`(5386312565) 0 → 2회
    - `0x1410c9b93`(5386312595) 0 → 1회
    - `0x1410c9bad`(5386312621) 0 → 2회
    - `0x1410c9bc7`(5386312647) 0 → 2회
    - `0x1410c9bea`(5386312682) 0 → 2회

### game-ai\src\ai_utils.rs — `0x1184200` → `0x10cd0f0`   **SHIFTED(+18)**

- 크기 758 → 724 B · 명령 191 → 191
- 상수 변화 28종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x1410cd194`(5386326420) 0 → 1회
    - `0x1410cd1b4`(5386326452) 0 → 4회
    - `0x1410cd20f`(5386326543) 0 → 1회
    - `0x1410cd22f`(5386326575) 0 → 4회
    - `0x1410cd28a`(5386326666) 0 → 1회
    - `0x1410cd2aa`(5386326698) 0 → 4회
    - `0x1410cd305`(5386326789) 0 → 1회
    - `0x1410cd321`(5386326817) 0 → 4회
    - `0x1410cd382`(5386326914) 0 → 1회
    - `0x1410cd39e`(5386326942) 0 → 4회
    - `0x1410cd3a0`(5386326944) 0 → 5회
    - `0x1410cd3b1`(5386326961) 0 → 1회
    - `0x1411842aa`(5387076266) 1 → 0회
    - `0x1411842ca`(5387076298) 4 → 0회
    - `0x14118432b`(5387076395) 1 → 0회
    - `0x14118434b`(5387076427) 4 → 0회

### game-ai\src\ai_utils.rs — `0xf3f250` → `0x111acb0`   **SHIFTED(+29)**

- 크기 1373 → 1452 B · 명령 300 → 336
- 상수 변화 65종:
    - `0x98`(152) 0 → 2회
    - `0xc8`(200) 2 → 0회
    - `0x6e8`(1768) 0 → 5회
    - `0x8c7`(2247) 1 → 0회
    - `0xa80`(2688) 2 → 5회
    - `0xa88`(2696) 1 → 5회
    - `0x1018`(4120) 2 → 5회
    - `0x140f3f2e5`(5384696549) 3 → 0회
    - `0x140f3f2f0`(5384696560) 1 → 0회
    - `0x140f3f2f2`(5384696562) 1 → 0회
    - `0x140f3f300`(5384696576) 1 → 0회
    - `0x140f3f380`(5384696704) 2 → 0회
    - `0x140f3f390`(5384696720) 1 → 0회
    - `0x140f3f3a9`(5384696745) 2 → 0회
    - `0x140f3f3b6`(5384696758) 1 → 0회
    - `0x140f3f3fe`(5384696830) 1 → 0회
    - `0x140f3f45d`(5384696925) 1 → 0회
    - `0x140f3f470`(5384696944) 2 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x208` 1 → 0회

### game-ai\src\ai_utils.rs — `0x1112b50` → `0x10cd790`   **SHIFTED(+29)**

- 크기 313 → 198 B · 명령 86 → 55
- 상수 변화 18종:
    - `0x140f482d0`(5384733392) 1 → 0회
    - `0x140f59240`(5384802880) 0 → 1회
    - `0x1410c94e0`(5386310880) 0 → 1회
    - `0x1410cd80a`(5386328074) 0 → 3회
    - `0x1410cd811`(5386328081) 0 → 2회
    - `0x1410cd837`(5386328119) 0 → 1회
    - `0x1410cd83b`(5386328123) 0 → 1회
    - `0x1410cd843`(5386328131) 0 → 1회
    - `0x141112b90`(5386611600) 1 → 0회
    - `0x141112ba4`(5386611620) 2 → 0회
    - `0x141112c20`(5386611744) 3 → 0회
    - `0x141112c28`(5386611752) 2 → 0회
    - `0x141112c61`(5386611809) 1 → 0회
    - `0x141112c63`(5386611811) 2 → 0회
    - `0x141112c76`(5386611830) 1 → 0회
    - `0x141180440`(5387060288) 1 → 0회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x144628753`(5442275155) 0 → 1회

### game-ai\src\ai_utils.rs — `0xf393f0` → `0x1065710`   **SHIFTED(+29)**

- 크기 1537 → 1037 B · 명령 350 → 228
- 상수 변화 64종:
    - `0x88`(136) 2 → 0회
    - `0x178`(376) 0 → 2회
    - `0xa88`(2696) 0 → 1회
    - `0xfd1`(4049) 1 → 0회
    - `0x1d4c0`(120000) 0 → 1회
    - `0x140f394c1`(5384672449) 3 → 0회
    - `0x140f394d3`(5384672467) 1 → 0회
    - `0x140f39549`(5384672585) 1 → 0회
    - `0x140f3955f`(5384672607) 2 → 0회
    - `0x140f3956d`(5384672621) 1 → 0회
    - `0x140f39586`(5384672646) 1 → 0회
    - `0x140f39594`(5384672660) 1 → 0회
    - `0x140f395fe`(5384672766) 2 → 0회
    - `0x140f3960c`(5384672780) 1 → 0회
    - `0x140f39625`(5384672805) 1 → 0회
    - `0x140f39633`(5384672819) 1 → 0회
    - `0x140f396af`(5384672943) 1 → 0회
    - `0x140f396d0`(5384672976) 1 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x208` 1 → 0회

### game-ai\src\buff_value.rs — `0x10ca5d0` → `0x1122c40`   **SHIFTED(+80)**

- 크기 1134 → 1134 B · 명령 288 → 288
- 상수 변화 54종:
    - `0x210`(528) 2 → 0회
    - `0x2d8`(728) 0 → 2회
    - `0x1410ca64e`(5386315342) 1 → 0회
    - `0x1410ca6c2`(5386315458) 1 → 0회
    - `0x1410ca6d0`(5386315472) 6 → 0회
    - `0x1410ca740`(5386315584) 1 → 0회
    - `0x1410ca760`(5386315616) 1 → 0회
    - `0x1410ca771`(5386315633) 1 → 0회
    - `0x1410ca780`(5386315648) 1 → 0회
    - `0x1410ca78d`(5386315661) 3 → 0회
    - `0x1410ca808`(5386315784) 1 → 0회
    - `0x1410ca820`(5386315808) 1 → 0회
    - `0x1410ca850`(5386315856) 1 → 0회
    - `0x1410ca89f`(5386315935) 1 → 0회
    - `0x1410ca8a5`(5386315941) 1 → 0회
    - `0x1410ca8f0`(5386316016) 1 → 0회
    - `0x1410ca8f6`(5386316022) 1 → 0회
    - `0x1410ca941`(5386316097) 1 → 0회

### game-ai\src\buff_value.rs — `0x10cc510` → `0x1124b10`   **SHIFTED(buff_value.rs+73, simulation.rs+86)**

- 크기 3598 → 3586 B · 명령 872 → 871
- 상수 변화 184종:
    - `0x140f482d0`(5384733392) 2 → 0회
    - `0x1410cbe20`(5386321440) 0 → 1회
    - `0x1410cc588`(5386323336) 1 → 0회
    - `0x1410cc58f`(5386323343) 1 → 0회
    - `0x1410cc59c`(5386323356) 1 → 0회
    - `0x1410cc660`(5386323552) 3 → 0회
    - `0x1410cc66e`(5386323566) 2 → 0회
    - `0x1410cc73c`(5386323772) 2 → 0회
    - `0x1410cc7eb`(5386323947) 1 → 0회
    - `0x1410cc7f2`(5386323954) 1 → 0회
    - `0x1410cc7f9`(5386323961) 1 → 0회
    - `0x1410cc7fc`(5386323964) 1 → 0회
    - `0x1410cc868`(5386324072) 1 → 0회
    - `0x1410cc86d`(5386324077) 1 → 0회
    - `0x1410cc88e`(5386324110) 1 → 0회
    - `0x1410cc8a4`(5386324132) 1 → 0회
    - `0x1410cc8b3`(5386324147) 1 → 0회
    - `0x1410cc8cb`(5386324171) 2 → 0회

### game-ai\src\buff_value.rs — `0x10c2ca0` → `0x111b260`   **SHIFTED(buff_value.rs+73, simulation.rs+86)**

- 크기 1426 → 1422 B · 명령 310 → 310
- 상수 변화 46종:
    - `0x910`(2320) 1 → 0회
    - `0x9d0`(2512) 0 → 1회
    - `0x140f482d0`(5384733392) 2 → 0회
    - `0x1410c2e20`(5386284576) 3 → 0회
    - `0x1410c2e24`(5386284580) 3 → 0회
    - `0x1410c2f42`(5386284866) 1 → 0회
    - `0x1410c2f47`(5386284871) 2 → 0회
    - `0x1410c2f8d`(5386284941) 1 → 0회
    - `0x1410c2f9e`(5386284958) 1 → 0회
    - `0x1410c2faf`(5386284975) 2 → 0회
    - `0x1410c2fb1`(5386284977) 4 → 0회
    - `0x1410c2fc5`(5386284997) 1 → 0회
    - `0x1410c303d`(5386285117) 1 → 0회
    - `0x1410c3044`(5386285124) 1 → 0회
    - `0x1410c3068`(5386285160) 1 → 0회
    - `0x1410c3070`(5386285168) 1 → 0회
    - `0x1410c30fc`(5386285308) 1 → 0회
    - `0x1410c3105`(5386285317) 1 → 0회

### game-ai\src\buff_value.rs — `0x10c8100` → `0x1120810`   **SHIFTED(buff_value.rs+73, simulation.rs+86)**

- 크기 695 → 692 B · 명령 169 → 169
- 상수 변화 32종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140f482d0`(5384733392) 2 → 0회
    - `0x1410c81e1`(5386306017) 2 → 0회
    - `0x1410c8230`(5386306096) 4 → 0회
    - `0x1410c823a`(5386306106) 2 → 0회
    - `0x1410c830c`(5386306316) 3 → 0회
    - `0x1410c830e`(5386306318) 1 → 0회
    - `0x1410c831f`(5386306335) 1 → 0회
    - `0x1410c8325`(5386306341) 1 → 0회
    - `0x1410c8363`(5386306403) 1 → 0회
    - `0x1410c8367`(5386306407) 1 → 0회
    - `0x1410c8383`(5386306435) 1 → 0회
    - `0x1410c8396`(5386306454) 1 → 0회
    - `0x1410c83a4`(5386306468) 1 → 0회
    - `0x1411208ed`(5386668269) 0 → 2회
    - `0x141120940`(5386668352) 0 → 4회
    - `0x14112094a`(5386668362) 0 → 2회

### game-ai\src\buff_value.rs — `0x10c3240` → `0x111b7f0`   **SHIFTED(+73)**

- 크기 593 → 589 B · 명령 141 → 141
- 상수 변화 28종:
    - `0x140f482d0`(5384733392) 1 → 0회
    - `0x1410c333f`(5386285887) 2 → 0회
    - `0x1410c3346`(5386285894) 1 → 0회
    - `0x1410c334e`(5386285902) 1 → 0회
    - `0x1410c33c8`(5386286024) 2 → 0회
    - `0x1410c3405`(5386286085) 1 → 0회
    - `0x1410c340c`(5386286092) 1 → 0회
    - `0x1410c3445`(5386286149) 1 → 0회
    - `0x1410c3449`(5386286153) 1 → 0회
    - `0x1410c3463`(5386286179) 1 → 0회
    - `0x1410c3470`(5386286192) 1 → 0회
    - `0x1410c3483`(5386286211) 1 → 0회
    - `0x14111b8eb`(5386647787) 0 → 2회
    - `0x14111b8f2`(5386647794) 0 → 1회
    - `0x14111b8fa`(5386647802) 0 → 1회
    - `0x14111b974`(5386647924) 0 → 2회
    - `0x14111b9b1`(5386647985) 0 → 1회
    - `0x14111b9b8`(5386647992) 0 → 1회

### game-ai\src\buff_value.rs — `0xf6e960` → `0x11ba190`   **SHIFTED(buff_value.rs+0, entity.rs+53)**

- 크기 1292 → 1260 B · 명령 294 → 293
- 상수 변화 58종:
    - `0x140f482d0`(5384733392) 1 → 0회
    - `0x140f6ea35`(5384890933) 1 → 0회
    - `0x140f6ea3e`(5384890942) 1 → 0회
    - `0x140f6ea57`(5384890967) 1 → 0회
    - `0x140f6eac9`(5384891081) 10 → 0회
    - `0x140f6eb8e`(5384891278) 2 → 0회
    - `0x140f6eba3`(5384891299) 2 → 0회
    - `0x140f6ebbe`(5384891326) 2 → 0회
    - `0x140f6ebc5`(5384891333) 2 → 0회
    - `0x140f6ebcd`(5384891341) 1 → 0회
    - `0x140f6ec26`(5384891430) 1 → 0회
    - `0x140f6ec40`(5384891456) 2 → 0회
    - `0x140f6ec7b`(5384891515) 4 → 0회
    - `0x140f6ec85`(5384891525) 1 → 0회
    - `0x140f6ecee`(5384891630) 1 → 0회
    - `0x140f6ed1a`(5384891674) 1 → 0회
    - `0x140f6ed1f`(5384891679) 1 → 0회
    - `0x140f6ed30`(5384891696) 2 → 0회

### game-ai\src\buff_value.rs — `0x10cae00` → `0x1123440`   **SHIFTED(+73)**

- 크기 2489 → 2467 B · 명령 509 → 509
- 상수 변화 92종:
    - `0x141092c80`(5386087552) 0 → 1회
    - `0x1410cafd6`(5386317782) 1 → 0회
    - `0x1410cafe0`(5386317792) 1 → 0회
    - `0x1410cb070`(5386317936) 5 → 0회
    - `0x1410cb092`(5386317970) 3 → 0회
    - `0x1410cb094`(5386317972) 1 → 0회
    - `0x1410cb0a8`(5386317992) 1 → 0회
    - `0x1410cb0e0`(5386318048) 2 → 0회
    - `0x1410cb0f0`(5386318064) 1 → 0회
    - `0x1410cb111`(5386318097) 2 → 0회
    - `0x1410cb269`(5386318441) 1 → 0회
    - `0x1410cb2ba`(5386318522) 1 → 0회
    - `0x1410cb2db`(5386318555) 1 → 0회
    - `0x1410cb336`(5386318646) 2 → 0회
    - `0x1410cb343`(5386318659) 1 → 0회
    - `0x1410cb390`(5386318736) 2 → 0회
    - `0x1410cb39b`(5386318747) 1 → 0회
    - `0x1410cb3de`(5386318814) 1 → 0회

### game-ai\src\buff_value.rs — `0x10cd9e0` → `0x1125fe0`   **SHIFTED(+73)**

- 크기 1043 → 1074 B · 명령 259 → 262
- 상수 변화 56종:
    - `0x48`(72) 0 → 2회
    - `0x60`(96) 2 → 0회
    - `0x1410a8c10`(5386177552) 3 → 0회
    - `0x1410cda77`(5386328695) 1 → 0회
    - `0x1410cdaf7`(5386328823) 1 → 0회
    - `0x1410cdb49`(5386328905) 1 → 0회
    - `0x1410cdb52`(5386328914) 1 → 0회
    - `0x1410cdbd5`(5386329045) 1 → 0회
    - `0x1410cdc2c`(5386329132) 1 → 0회
    - `0x1410cdc36`(5386329142) 1 → 0회
    - `0x1410cdc38`(5386329144) 1 → 0회
    - `0x1410cdc77`(5386329207) 1 → 0회
    - `0x1410cdc7e`(5386329214) 1 → 0회
    - `0x1410cdc82`(5386329218) 1 → 0회
    - `0x1410cdca5`(5386329253) 1 → 0회
    - `0x1410cdcab`(5386329259) 1 → 0회
    - `0x1410cdcd6`(5386329302) 1 → 0회
    - `0x1410cdcf9`(5386329337) 1 → 0회

### game-ai\src\fight_check.rs — `0xf4e9d0` → `0x11a3950`   **SHIFTED(-9)**

- 크기 1603 → 1603 B · 명령 380 → 380
- 상수 변화 108종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140f233c0`(5384582080) 6 → 0회
    - `0x140f4ea29`(5384759849) 1 → 0회
    - `0x140f4ea42`(5384759874) 1 → 0회
    - `0x140f4ea83`(5384759939) 1 → 0회
    - `0x140f4ea8d`(5384759949) 1 → 0회
    - `0x140f4ead8`(5384760024) 4 → 0회
    - `0x140f4eafe`(5384760062) 2 → 0회
    - `0x140f4eb20`(5384760096) 2 → 0회
    - `0x140f4eb42`(5384760130) 2 → 0회
    - `0x140f4eb64`(5384760164) 2 → 0회
    - `0x140f4eb86`(5384760198) 2 → 0회
    - `0x140f4eba8`(5384760232) 2 → 0회
    - `0x140f4ebc5`(5384760261) 1 → 0회
    - `0x140f4ebcd`(5384760269) 2 → 0회
    - `0x140f4ebea`(5384760298) 1 → 0회
    - `0x140f4ebf5`(5384760309) 2 → 0회

### game-ai\src\fight_check.rs — `0xf51030` → `0x11a4630`   **SHIFTED(-9)**

- 크기 1667 → 1667 B · 명령 400 → 400
- 상수 변화 110종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140f233c0`(5384582080) 5 → 0회
    - `0x140f4baf0`(5384747760) 5 → 0회
    - `0x140f5108e`(5384769678) 1 → 0회
    - `0x140f510a7`(5384769703) 1 → 0회
    - `0x140f510d8`(5384769752) 1 → 0회
    - `0x140f510e2`(5384769762) 1 → 0회
    - `0x140f51127`(5384769831) 4 → 0회
    - `0x140f5114d`(5384769869) 2 → 0회
    - `0x140f5116f`(5384769903) 2 → 0회
    - `0x140f51191`(5384769937) 2 → 0회
    - `0x140f511b3`(5384769971) 2 → 0회
    - `0x140f511d5`(5384770005) 2 → 0회
    - `0x140f511f7`(5384770039) 2 → 0회
    - `0x140f51214`(5384770068) 1 → 0회
    - `0x140f5121c`(5384770076) 2 → 0회
    - `0x140f51239`(5384770105) 1 → 0회

### game-ai\src\fight_check.rs — `0xf66240` → `0x11aa610`   **SHIFTED(-9)**

- 크기 384 → 384 B · 명령 101 → 101
- 상수 변화 36종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140f6628d`(5384856205) 1 → 0회
    - `0x140f662a2`(5384856226) 1 → 0회
    - `0x140f662da`(5384856282) 1 → 0회
    - `0x140f662e4`(5384856292) 1 → 0회
    - `0x140f6631b`(5384856347) 4 → 0회
    - `0x140f6632d`(5384856365) 1 → 0회
    - `0x140f66332`(5384856370) 1 → 0회
    - `0x140f6633a`(5384856378) 1 → 0회
    - `0x140f66342`(5384856386) 1 → 0회
    - `0x140f6634a`(5384856394) 1 → 0회
    - `0x140f66350`(5384856400) 4 → 0회
    - `0x140f66353`(5384856403) 1 → 0회
    - `0x140f66394`(5384856468) 1 → 0회
    - `0x140f663aa`(5384856490) 1 → 0회
    - `0x141130ad0`(5386734288) 0 → 1회
    - `0x1411aa65d`(5387232861) 0 → 1회

### game-ai\src\fight_check.rs — `0x1041470` → `0xf735d0`   **SHIFTED(fight_check.rs-9, ai_reactive.rs+0)**

- 크기 1685 → 1685 B · 명령 402 → 402
- 상수 변화 76종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140f73673`(5384910451) 0 → 1회
    - `0x140f7368c`(5384910476) 0 → 1회
    - `0x140f736bd`(5384910525) 0 → 1회
    - `0x140f736c7`(5384910535) 0 → 1회
    - `0x140f736fb`(5384910587) 0 → 1회
    - `0x140f73700`(5384910592) 0 → 1회
    - `0x140f73708`(5384910600) 0 → 1회
    - `0x140f73710`(5384910608) 0 → 1회
    - `0x140f73716`(5384910614) 0 → 4회
    - `0x140f73719`(5384910617) 0 → 1회
    - `0x140f73754`(5384910676) 0 → 6회
    - `0x140f737e6`(5384910822) 0 → 1회
    - `0x140f73800`(5384910848) 0 → 1회
    - `0x140f73814`(5384910868) 0 → 1회
    - `0x140f73845`(5384910917) 0 → 3회
    - `0x140f738a9`(5384911017) 0 → 1회

### game-ai\src\fight_check.rs — `0x10aa760` → `0x126d7b0`   **SHIFTED(-9)**

- 크기 601 → 601 B · 명령 147 → 147
- 상수 변화 50종:
    - `0x210`(528) 2 → 0회
    - `0x2d8`(728) 0 → 2회
    - `0x1410aa7a3`(5386184611) 1 → 0회
    - `0x1410aa7bc`(5386184636) 1 → 0회
    - `0x1410aa7fb`(5386184699) 5 → 0회
    - `0x1410aa819`(5386184729) 1 → 0회
    - `0x1410aa823`(5386184739) 1 → 0회
    - `0x1410aa86e`(5386184814) 1 → 0회
    - `0x1410aa885`(5386184837) 1 → 0회
    - `0x1410aa89f`(5386184863) 1 → 0회
    - `0x1410aa8b9`(5386184889) 1 → 0회
    - `0x1410aa8d1`(5386184913) 5 → 0회
    - `0x1410aa8da`(5386184922) 1 → 0회
    - `0x1410aa90c`(5386184972) 1 → 0회
    - `0x1410aa916`(5386184982) 1 → 0회
    - `0x1410aa947`(5386185031) 7 → 0회
    - `0x1410aa955`(5386185045) 1 → 0회
    - `0x1410aa95a`(5386185050) 1 → 0회

### game-ai\src\fight_check.rs — `0x11629d0` → `0x1072e30`   **SHIFTED(-9)**

- 크기 1203 → 1203 B · 명령 266 → 266
- 상수 변화 76종:
    - `0x210`(528) 2 → 0회
    - `0x2d8`(728) 0 → 2회
    - `0x140feda70`(5385411184) 0 → 1회
    - `0x140feddf0`(5385412080) 0 → 1회
    - `0x141072ea1`(5385957025) 0 → 1회
    - `0x141072ea4`(5385957028) 0 → 5회
    - `0x141072eb6`(5385957046) 0 → 1회
    - `0x141072ecd`(5385957069) 0 → 1회
    - `0x141072f09`(5385957129) 0 → 1회
    - `0x141072f13`(5385957139) 0 → 1회
    - `0x141072f64`(5385957220) 0 → 1회
    - `0x141072f70`(5385957232) 0 → 4회
    - `0x141072f73`(5385957235) 0 → 1회
    - `0x14107305d`(5385957469) 0 → 1회
    - `0x141073074`(5385957492) 0 → 1회
    - `0x1410730b4`(5385957556) 0 → 1회
    - `0x1410730c3`(5385957571) 0 → 8회
    - `0x1410730f0`(5385957616) 0 → 1회

### game-ai\src\fight_check.rs — `0x1162e90` → `0x10732f0`   **SHIFTED(-9)**

- 크기 1130 → 1130 B · 명령 256 → 256
- 상수 변화 76종:
    - `0x210`(528) 2 → 0회
    - `0x2d8`(728) 0 → 2회
    - `0x140fedfd0`(5385412560) 0 → 1회
    - `0x140fee380`(5385413504) 0 → 1회
    - `0x141073357`(5385958231) 0 → 1회
    - `0x14107335a`(5385958234) 0 → 4회
    - `0x14107336c`(5385958252) 0 → 1회
    - `0x141073383`(5385958275) 0 → 1회
    - `0x1410733c5`(5385958341) 0 → 1회
    - `0x1410733cf`(5385958351) 0 → 1회
    - `0x14107342a`(5385958442) 0 → 1회
    - `0x141073441`(5385958465) 0 → 1회
    - `0x141073459`(5385958489) 0 → 1회
    - `0x141073494`(5385958548) 0 → 1회
    - `0x1410734ab`(5385958571) 0 → 1회
    - `0x1410734b5`(5385958581) 0 → 1회
    - `0x14107350b`(5385958667) 0 → 1회
    - `0x141073520`(5385958688) 0 → 5회

### game-ai\src\fight_check.rs — `0x1216c50` → `0x104d1e0`   **SHIFTED(-9)**

- 크기 684 → 684 B · 명령 171 → 171
- 상수 변화 58종:
    - `0x210`(528) 2 → 0회
    - `0x2d8`(728) 0 → 2회
    - `0x14104d205`(5385802245) 0 → 1회
    - `0x14104d21e`(5385802270) 0 → 1회
    - `0x14104d260`(5385802336) 0 → 1회
    - `0x14104d26a`(5385802346) 0 → 1회
    - `0x14104d2ab`(5385802411) 0 → 2회
    - `0x14104d2b3`(5385802419) 0 → 1회
    - `0x14104d2ca`(5385802442) 0 → 5회
    - `0x14104d2e0`(5385802464) 0 → 1회
    - `0x14104d300`(5385802496) 0 → 1회
    - `0x14104d319`(5385802521) 0 → 1회
    - `0x14104d350`(5385802576) 0 → 1회
    - `0x14104d35a`(5385802586) 0 → 1회
    - `0x14104d390`(5385802640) 0 → 1회
    - `0x14104d395`(5385802645) 0 → 1회
    - `0x14104d39d`(5385802653) 0 → 1회
    - `0x14104d3a5`(5385802661) 0 → 1회

### game-ai\src\fight_check.rs — `0x126d8e0` → `0xfdef30`   **SHIFTED(local.rs+0, fight_check.rs+1)**

- 크기 289 → 289 B · 명령 82 → 82
- 상수 변화 16종:
    - `0x140fdeff9`(5385351161) 0 → 1회
    - `0x140fdeffb`(5385351163) 0 → 5회
    - `0x140fdf01d`(5385351197) 0 → 1회
    - `0x140fdf02b`(5385351211) 0 → 1회
    - `0x140fdf039`(5385351225) 0 → 1회
    - `0x14126d9a9`(5388032425) 1 → 0회
    - `0x14126d9ab`(5388032427) 5 → 0회
    - `0x14126d9cd`(5388032461) 1 → 0회
    - `0x14126d9db`(5388032475) 1 → 0회
    - `0x14126d9e9`(5388032489) 1 → 0회
    - `0x144495780`(5440624512) 1 → 0회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회
    - `0x144628630`(5442274864) 0 → 1회
    - `0x144628753`(5442275155) 0 → 1회
    - `0x1447573d0`(5443515344) 0 → 1회

### game-ai\src\fight_check.rs — `0x126e7c0` → `0xfe03d0`   **SHIFTED(local.rs+0, fight_check.rs+1)**

- 크기 364 → 364 B · 명령 93 → 93
- 상수 변화 14종:
    - `0x140fe04bc`(5385356476) 0 → 5회
    - `0x140fe0508`(5385356552) 0 → 1회
    - `0x140fe0516`(5385356566) 0 → 1회
    - `0x140fe0524`(5385356580) 0 → 1회
    - `0x14126e8ac`(5388036268) 5 → 0회
    - `0x14126e8f8`(5388036344) 1 → 0회
    - `0x14126e906`(5388036358) 1 → 0회
    - `0x14126e914`(5388036372) 1 → 0회
    - `0x144495780`(5440624512) 1 → 0회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회
    - `0x144628630`(5442274864) 0 → 1회
    - `0x144628753`(5442275155) 0 → 1회
    - `0x1447573d0`(5443515344) 0 → 1회

### game-ai\src\fight_check.rs — `0x1276330` → `0xfe7cd0`   **SHIFTED(local.rs+0, fight_check.rs-3)**

- 크기 565 → 565 B · 명령 124 → 124
- 상수 변화 24종:
    - `0x140fe7eac`(5385387692) 0 → 5회
    - `0x140fe7eae`(5385387694) 0 → 1회
    - `0x140fe7eb3`(5385387699) 0 → 14회
    - `0x140fe7eb5`(5385387701) 0 → 1회
    - `0x140fe7ec3`(5385387715) 0 → 1회
    - `0x140fe7ed1`(5385387729) 0 → 1회
    - `0x140fe7edf`(5385387743) 0 → 1회
    - `0x140fe7ef7`(5385387767) 0 → 1회
    - `0x14127650c`(5388068108) 5 → 0회
    - `0x14127650e`(5388068110) 1 → 0회
    - `0x141276513`(5388068115) 14 → 0회
    - `0x141276515`(5388068117) 1 → 0회
    - `0x141276523`(5388068131) 1 → 0회
    - `0x141276531`(5388068145) 1 → 0회
    - `0x14127653f`(5388068159) 1 → 0회
    - `0x141276557`(5388068183) 1 → 0회
    - `0x14449209b`(5440610459) 2 → 0회
    - `0x144495780`(5440624512) 1 → 0회

### game-ai\src\fight_check.rs — `0x1286b40` → `0xfece60`   **SHIFTED(local.rs+0, fight_check.rs+1)**

- 크기 206 → 206 B · 명령 61 → 61
- 상수 변화 10종:
    - `0x140fecf04`(5385408260) 0 → 8회
    - `0x140fecf12`(5385408274) 0 → 1회
    - `0x140fecf20`(5385408288) 0 → 1회
    - `0x141286be4`(5388135396) 8 → 0회
    - `0x141286bf2`(5388135410) 1 → 0회
    - `0x141286c00`(5388135424) 1 → 0회
    - `0x144495780`(5440624512) 1 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회
    - `0x144628630`(5442274864) 0 → 1회
    - `0x1447573d0`(5443515344) 0 → 1회

### game-ai\src\fight_check.rs — `0x12883e0` → `0xfee4d0`   **SHIFTED(local.rs+0, fight_check.rs+1)**

- 크기 1378 → 1378 B · 명령 174 → 174
- 상수 변화 20종:
    - `0x140fee537`(5385413943) 0 → 2회
    - `0x140fee989`(5385415049) 0 → 1회
    - `0x140fee9e3`(5385415139) 0 → 1회
    - `0x140fee9f1`(5385415153) 0 → 1회
    - `0x140fee9ff`(5385415167) 0 → 1회
    - `0x140feea17`(5385415191) 0 → 1회
    - `0x140feea30`(5385415216) 0 → 1회
    - `0x141288447`(5388141639) 2 → 0회
    - `0x141288899`(5388142745) 1 → 0회
    - `0x1412888f3`(5388142835) 1 → 0회
    - `0x141288901`(5388142849) 1 → 0회
    - `0x14128890f`(5388142863) 1 → 0회
    - `0x141288927`(5388142887) 1 → 0회
    - `0x141288940`(5388142912) 1 → 0회
    - `0x144495740`(5440624448) 1 → 0회
    - `0x1444958a3`(5440624803) 2 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회
    - `0x1446285f0`(5442274800) 0 → 1회

### game-ai\src\fight_check.rs — `0x1288970` → `0xfeea60`   **SHIFTED(local.rs+0, fight_check.rs+1)**

- 크기 268 → 268 B · 명령 68 → 68
- 상수 변화 18종:
    - `0x140feeb0f`(5385415439) 0 → 3회
    - `0x140feeb1d`(5385415453) 0 → 1회
    - `0x140feeb2b`(5385415467) 0 → 1회
    - `0x140feeb39`(5385415481) 0 → 1회
    - `0x140feeb51`(5385415505) 0 → 1회
    - `0x140feeb6a`(5385415530) 0 → 1회
    - `0x141288a1f`(5388143135) 3 → 0회
    - `0x141288a2d`(5388143149) 1 → 0회
    - `0x141288a3b`(5388143163) 1 → 0회
    - `0x141288a49`(5388143177) 1 → 0회
    - `0x141288a61`(5388143201) 1 → 0회
    - `0x141288a7a`(5388143226) 1 → 0회
    - `0x144495740`(5440624448) 1 → 0회
    - `0x1444958a3`(5440624803) 2 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회
    - `0x1446285f0`(5442274800) 0 → 1회
    - `0x144628753`(5442275155) 0 → 2회
    - `0x1447573d0`(5443515344) 0 → 1회

### game-ai\src\fight_check.rs — `0x1288aa0` → `0xfeeb90`   **SHIFTED(local.rs+0, fight_check.rs+1)**

- 크기 805 → 805 B · 명령 209 → 209
- 상수 변화 52종:
    - `0x140feec6a`(5385415786) 0 → 1회
    - `0x140feec8e`(5385415822) 0 → 1회
    - `0x140feecc2`(5385415874) 0 → 1회
    - `0x140feecd7`(5385415895) 0 → 1회
    - `0x140feecf9`(5385415929) 0 → 1회
    - `0x140feecfd`(5385415933) 0 → 1회
    - `0x140feed40`(5385416000) 0 → 2회
    - `0x140feed4c`(5385416012) 0 → 1회
    - `0x140feed60`(5385416032) 0 → 1회
    - `0x140feed7c`(5385416060) 0 → 1회
    - `0x140feeda6`(5385416102) 0 → 1회
    - `0x140feedde`(5385416158) 0 → 2회
    - `0x140feede3`(5385416163) 0 → 1회
    - `0x140feede5`(5385416165) 0 → 1회
    - `0x140feedfb`(5385416187) 0 → 2회
    - `0x140feee05`(5385416197) 0 → 1회
    - `0x140feee3c`(5385416252) 0 → 1회
    - `0x140feee78`(5385416312) 0 → 1회

### game-ai\src\fight_check.rs — `0x1288e30` → `0xfeef20`   **SHIFTED(local.rs+0, fight_check.rs+1)**

- 크기 620 → 620 B · 명령 158 → 158
- 상수 변화 46종:
    - `0x140feefd4`(5385416660) 0 → 2회
    - `0x140feefdb`(5385416667) 0 → 1회
    - `0x140feefe0`(5385416672) 0 → 1회
    - `0x140fef03e`(5385416766) 0 → 1회
    - `0x140fef05a`(5385416794) 0 → 1회
    - `0x140fef0d1`(5385416913) 0 → 1회
    - `0x140fef0ec`(5385416940) 0 → 1회
    - `0x140fef0ff`(5385416959) 0 → 1회
    - `0x140fef110`(5385416976) 0 → 1회
    - `0x140fef124`(5385416996) 0 → 1회
    - `0x140fef132`(5385417010) 0 → 1회
    - `0x140fef138`(5385417016) 0 → 1회
    - `0x140fef156`(5385417046) 0 → 1회
    - `0x140fef16e`(5385417070) 0 → 1회
    - `0x140fef17c`(5385417084) 0 → 1회
    - `0x140fef18a`(5385417098) 0 → 1회
    - `0x14106f880`(5385943168) 0 → 1회
    - `0x1411b1dd0`(5387263440) 1 → 0회

### game-ai\src\fight_check.rs — `0x12994d0` → `0x11140b0`   **SHIFTED(+1)**

- 크기 948 → 948 B · 명령 225 → 225
- 상수 변화 42종:
    - `0x14111412b`(5386617131) 0 → 1회
    - `0x14111416a`(5386617194) 0 → 1회
    - `0x1411141ae`(5386617262) 0 → 1회
    - `0x1411141e3`(5386617315) 0 → 1회
    - `0x141114200`(5386617344) 0 → 3회
    - `0x14111421a`(5386617370) 0 → 1회
    - `0x141114280`(5386617472) 0 → 1회
    - `0x1411142b0`(5386617520) 0 → 1회
    - `0x1411142b7`(5386617527) 0 → 1회
    - `0x141114320`(5386617632) 0 → 1회
    - `0x141114330`(5386617648) 0 → 2회
    - `0x14111434d`(5386617677) 0 → 1회
    - `0x1411143c0`(5386617792) 0 → 1회
    - `0x1411143d4`(5386617812) 0 → 1회
    - `0x1411143d9`(5386617817) 0 → 1회
    - `0x14111444e`(5386617934) 0 → 1회
    - `0x141134970`(5386750320) 0 → 1회
    - `0x14129954b`(5388211531) 1 → 0회

### game-ai\src\fight_check.rs — `0x12a1310` → `0x1127660`   **SHIFTED(-3)**

- 크기 534 → 534 B · 명령 138 → 138
- 상수 변화 34종:
    - `0x1411276c9`(5386696393) 0 → 1회
    - `0x141127745`(5386696517) 0 → 8회
    - `0x14112775b`(5386696539) 0 → 2회
    - `0x141127775`(5386696565) 0 → 1회
    - `0x141127795`(5386696597) 0 → 4회
    - `0x1411277b7`(5386696631) 0 → 1회
    - `0x1411277e5`(5386696677) 0 → 4회
    - `0x1411277eb`(5386696683) 0 → 1회
    - `0x1411277f7`(5386696695) 0 → 1회
    - `0x14112781e`(5386696734) 0 → 1회
    - `0x141127834`(5386696756) 0 → 2회
    - `0x14112784a`(5386696778) 0 → 1회
    - `0x141127860`(5386696800) 0 → 1회
    - `0x1412a1379`(5388243833) 1 → 0회
    - `0x1412a13f5`(5388243957) 8 → 0회
    - `0x1412a140b`(5388243979) 2 → 0회
    - `0x1412a1425`(5388244005) 1 → 0회
    - `0x1412a1445`(5388244037) 4 → 0회

### game-ai\src\fight_check.rs — `0x12a42e0` → `0x112a610`   **SHIFTED(-9)**

- 크기 1429 → 1429 B · 명령 365 → 365
- 상수 변화 92종:
    - `0x210`(528) 2 → 0회
    - `0x2d8`(728) 0 → 2회
    - `0x140fee4d0`(5385413840) 0 → 1회
    - `0x140feea60`(5385415264) 0 → 1회
    - `0x1411107f0`(5386602480) 0 → 1회
    - `0x141110c60`(5386603616) 0 → 1회
    - `0x14112a650`(5386708560) 0 → 1회
    - `0x14112a665`(5386708581) 0 → 1회
    - `0x14112a67b`(5386708603) 0 → 1회
    - `0x14112a6b6`(5386708662) 0 → 1회
    - `0x14112a6c0`(5386708672) 0 → 1회
    - `0x14112a6f1`(5386708721) 0 → 2회
    - `0x14112a6f9`(5386708729) 0 → 6회
    - `0x14112a707`(5386708743) 0 → 1회
    - `0x14112a717`(5386708759) 0 → 1회
    - `0x14112a72a`(5386708778) 0 → 1회
    - `0x14112a73d`(5386708797) 0 → 1회
    - `0x14112a750`(5386708816) 0 → 1회

### game-ai\src\fight_check.rs — `0x12a5d60` → `0x112c1b0`   **SHIFTED(fight_check.rs+1, simulation.rs+86)**

- 크기 11644 → 11644 B · 명령 2429 → 2429
- 상수 변화 456종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x141072e30`(5385956912) 0 → 8회
    - `0x1410732f0`(5385958128) 0 → 7회
    - `0x14112c25c`(5386715740) 0 → 1회
    - `0x14112c260`(5386715744) 0 → 1회
    - `0x14112c2a0`(5386715808) 0 → 1회
    - `0x14112c410`(5386716176) 0 → 2회
    - `0x14112c439`(5386716217) 0 → 1회
    - `0x14112c45c`(5386716252) 0 → 1회
    - `0x14112c465`(5386716261) 0 → 1회
    - `0x14112c476`(5386716278) 0 → 1회
    - `0x14112c4b1`(5386716337) 0 → 1회
    - `0x14112c4d2`(5386716370) 0 → 1회
    - `0x14112c4f2`(5386716402) 0 → 1회
    - `0x14112c56a`(5386716522) 0 → 2회
    - `0x14112c573`(5386716531) 0 → 1회
    - `0x14112c5b9`(5386716601) 0 → 1회

### game-ai\src\fight_check.rs — `0x12a8bd0` → `0x112f020`   **SHIFTED(+1)**

- 크기 6755 → 6755 B · 명령 1432 → 1432
- 상수 변화 280종:
    - `0x141072e30`(5385956912) 0 → 3회
    - `0x1410732f0`(5385958128) 0 → 2회
    - `0x14112f089`(5386727561) 0 → 1회
    - `0x14112f08e`(5386727566) 0 → 1회
    - `0x14112f10c`(5386727692) 0 → 1회
    - `0x14112f110`(5386727696) 0 → 1회
    - `0x14112f130`(5386727728) 0 → 1회
    - `0x14112f183`(5386727811) 0 → 1회
    - `0x14112f1fc`(5386727932) 0 → 1회
    - `0x14112f220`(5386727968) 0 → 3회
    - `0x14112f230`(5386727984) 0 → 1회
    - `0x14112f248`(5386728008) 0 → 1회
    - `0x14112f251`(5386728017) 0 → 1회
    - `0x14112f260`(5386728032) 0 → 1회
    - `0x14112f269`(5386728041) 0 → 1회
    - `0x14112f275`(5386728053) 0 → 1회
    - `0x14112f27d`(5386728061) 0 → 1회
    - `0x14112f282`(5386728066) 0 → 1회

### game-ai\src\fight_check.rs — `0x1162280` → `0x10726f0`   **SHIFTED(fight_check.rs-9, kit_ledger.rs+0)**

- 크기 1857 → 1851 B · 명령 424 → 424
- 상수 변화 130종:
    - `0x210`(528) 4 → 0회
    - `0x2d8`(728) 0 → 4회
    - `0x140fed610`(5385410064) 0 → 1회
    - `0x140fed920`(5385410848) 0 → 1회
    - `0x141072780`(5385955200) 0 → 1회
    - `0x1410727be`(5385955262) 0 → 1회
    - `0x1410727c1`(5385955265) 0 → 6회
    - `0x1410727db`(5385955291) 0 → 1회
    - `0x1410727fa`(5385955322) 0 → 1회
    - `0x141072834`(5385955380) 0 → 1회
    - `0x14107283e`(5385955390) 0 → 1회
    - `0x14107287e`(5385955454) 0 → 2회
    - `0x141072889`(5385955465) 0 → 2회
    - `0x14107289b`(5385955483) 0 → 1회
    - `0x1410728a2`(5385955490) 0 → 1회
    - `0x1410728b9`(5385955513) 0 → 1회
    - `0x1410728ec`(5385955564) 0 → 1회
    - `0x1410728f3`(5385955571) 0 → 1회

### game-ai\src\fight_check.rs — `0x12aaa00` → `0x1130e50`   **SHIFTED(local.rs+0, fight_check.rs+1)**

- 크기 636 → 630 B · 명령 162 → 159
- 상수 변화 40종:
    - `0x141115270`(5386621552) 0 → 1회
    - `0x141130eaf`(5386735279) 0 → 1회
    - `0x141130f54`(5386735444) 0 → 7회
    - `0x141130f89`(5386735497) 0 → 2회
    - `0x141130fa2`(5386735522) 0 → 1회
    - `0x141130faf`(5386735535) 0 → 2회
    - `0x141130fbb`(5386735547) 0 → 2회
    - `0x141130fec`(5386735596) 0 → 1회
    - `0x141131016`(5386735638) 0 → 1회
    - `0x141131019`(5386735641) 0 → 1회
    - `0x14113102a`(5386735658) 0 → 1회
    - `0x141131056`(5386735702) 0 → 1회
    - `0x14113107e`(5386735742) 0 → 1회
    - `0x14113108c`(5386735756) 0 → 2회
    - `0x1411310aa`(5386735786) 0 → 1회
    - `0x1411310b8`(5386735800) 0 → 1회
    - `0x14129a130`(5388214576) 1 → 0회
    - `0x1412aaa5f`(5388282463) 1 → 0회

### game-ai\src\fight_check.rs — `0x12b0170` → `0x1136350`   **SHIFTED(local.rs+0, fight_check.rs-3)**

- 크기 2874 → 2858 B · 명령 593 → 593
- 상수 변화 86종:
    - `0x140fe7cd0`(5385387216) 0 → 1회
    - `0x1411363ec`(5386757100) 0 → 1회
    - `0x141136403`(5386757123) 0 → 1회
    - `0x1411364f7`(5386757367) 0 → 1회
    - `0x141136586`(5386757510) 0 → 4회
    - `0x14113659c`(5386757532) 0 → 1회
    - `0x1411365c0`(5386757568) 0 → 1회
    - `0x141136766`(5386757990) 0 → 8회
    - `0x1411368b4`(5386758324) 0 → 12회
    - `0x1411369ba`(5386758586) 0 → 1회
    - `0x1411369d0`(5386758608) 0 → 1회
    - `0x1411369f0`(5386758640) 0 → 1회
    - `0x141136a00`(5386758656) 0 → 1회
    - `0x141136a20`(5386758688) 0 → 1회
    - `0x141136a68`(5386758760) 0 → 2회
    - `0x141136a99`(5386758809) 0 → 1회
    - `0x141136aa1`(5386758817) 0 → 1회
    - `0x141136ac0`(5386758848) 0 → 1회

### game-ai\src\fight_check.rs — `0xf65be0` → `0xf471d0`   **SHIFTED(-9)**

- 크기 1632 → 1632 B · 명령 390 → 390
- 상수 변화 102종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140f4725a`(5384729178) 0 → 1회
    - `0x140f47281`(5384729217) 0 → 1회
    - `0x140f4729e`(5384729246) 0 → 1회
    - `0x140f472d7`(5384729303) 0 → 1회
    - `0x140f472e8`(5384729320) 0 → 1회
    - `0x140f472fc`(5384729340) 0 → 1회
    - `0x140f4730f`(5384729359) 0 → 3회
    - `0x140f47341`(5384729409) 0 → 1회
    - `0x140f47358`(5384729432) 0 → 1회
    - `0x140f4738c`(5384729484) 0 → 1회
    - `0x140f47396`(5384729494) 0 → 1회
    - `0x140f473e0`(5384729568) 0 → 9회
    - `0x140f47401`(5384729601) 0 → 1회
    - `0x140f47447`(5384729671) 0 → 2회
    - `0x140f47480`(5384729728) 0 → 2회
    - `0x140f4748c`(5384729740) 0 → 1회

### game-ai\src\fight_check.rs — `0xfab700` → `0xf8af60`   **SHIFTED(-9)**

- 크기 1632 → 1632 B · 명령 390 → 390
- 상수 변화 102종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140f8afea`(5385007082) 0 → 1회
    - `0x140f8b011`(5385007121) 0 → 1회
    - `0x140f8b02e`(5385007150) 0 → 1회
    - `0x140f8b067`(5385007207) 0 → 1회
    - `0x140f8b078`(5385007224) 0 → 1회
    - `0x140f8b08c`(5385007244) 0 → 1회
    - `0x140f8b09f`(5385007263) 0 → 3회
    - `0x140f8b0d1`(5385007313) 0 → 1회
    - `0x140f8b0e8`(5385007336) 0 → 1회
    - `0x140f8b11c`(5385007388) 0 → 1회
    - `0x140f8b126`(5385007398) 0 → 1회
    - `0x140f8b170`(5385007472) 0 → 9회
    - `0x140f8b191`(5385007505) 0 → 1회
    - `0x140f8b1d7`(5385007575) 0 → 2회
    - `0x140f8b210`(5385007632) 0 → 2회
    - `0x140f8b21c`(5385007644) 0 → 1회

### game-ai\src\fight_check.rs — `0x102afa0` → `0x106f220`   **SHIFTED(-9)**

- 크기 1622 → 1622 B · 명령 388 → 388
- 상수 변화 102종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x14102b025`(5385662501) 1 → 0회
    - `0x14102b04c`(5385662540) 1 → 0회
    - `0x14102b069`(5385662569) 1 → 0회
    - `0x14102b0a2`(5385662626) 1 → 0회
    - `0x14102b0b3`(5385662643) 1 → 0회
    - `0x14102b0c7`(5385662663) 1 → 0회
    - `0x14102b0da`(5385662682) 3 → 0회
    - `0x14102b10c`(5385662732) 1 → 0회
    - `0x14102b123`(5385662755) 1 → 0회
    - `0x14102b157`(5385662807) 1 → 0회
    - `0x14102b161`(5385662817) 1 → 0회
    - `0x14102b1ab`(5385662891) 9 → 0회
    - `0x14102b1cc`(5385662924) 1 → 0회
    - `0x14102b212`(5385662994) 2 → 0회
    - `0x14102b250`(5385663056) 2 → 0회
    - `0x14102b25c`(5385663068) 1 → 0회

### game-ai\src\fight_check.rs — `0x102b600` → `0xf47830`   **SHIFTED(-9)**

- 크기 370 → 370 B · 명령 97 → 97
- 상수 변화 36종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140f4787d`(5384730749) 0 → 1회
    - `0x140f47892`(5384730770) 0 → 1회
    - `0x140f478ca`(5384730826) 0 → 1회
    - `0x140f478d4`(5384730836) 0 → 1회
    - `0x140f4790b`(5384730891) 0 → 4회
    - `0x140f4791d`(5384730909) 0 → 1회
    - `0x140f47922`(5384730914) 0 → 1회
    - `0x140f4792a`(5384730922) 0 → 1회
    - `0x140f47932`(5384730930) 0 → 1회
    - `0x140f4793a`(5384730938) 0 → 1회
    - `0x140f47940`(5384730944) 0 → 4회
    - `0x140f47943`(5384730947) 0 → 1회
    - `0x140f47976`(5384730998) 0 → 1회
    - `0x140f4798c`(5384731020) 0 → 1회
    - `0x14102b64d`(5385664077) 1 → 0회
    - `0x14102b662`(5385664098) 1 → 0회

### game-ai\src\fight_check.rs — `0x10a9ca0` → `0x10fdbf0`   **SHIFTED(-9)**

- 크기 1622 → 1632 B · 명령 388 → 390
- 상수 변화 104종:
    - `0x38`(56) 2 → 0회
    - `0x48`(72) 0 → 2회
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x1410a9d25`(5386181925) 1 → 0회
    - `0x1410a9d4c`(5386181964) 1 → 0회
    - `0x1410a9d69`(5386181993) 1 → 0회
    - `0x1410a9da2`(5386182050) 1 → 0회
    - `0x1410a9db3`(5386182067) 1 → 0회
    - `0x1410a9dc7`(5386182087) 1 → 0회
    - `0x1410a9dda`(5386182106) 3 → 0회
    - `0x1410a9e0c`(5386182156) 1 → 0회
    - `0x1410a9e23`(5386182179) 1 → 0회
    - `0x1410a9e57`(5386182231) 1 → 0회
    - `0x1410a9e61`(5386182241) 1 → 0회
    - `0x1410a9eab`(5386182315) 9 → 0회
    - `0x1410a9ecc`(5386182348) 1 → 0회
    - `0x1410a9f12`(5386182418) 2 → 0회

### game-ai\src\fight_check.rs — `0x10aa5e0` → `0x1115270`   **SHIFTED(-9)**

- 크기 370 → 376 B · 명령 97 → 99
- 상수 변화 36종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x1410aa62d`(5386184237) 1 → 0회
    - `0x1410aa642`(5386184258) 1 → 0회
    - `0x1410aa67a`(5386184314) 1 → 0회
    - `0x1410aa684`(5386184324) 1 → 0회
    - `0x1410aa6bb`(5386184379) 4 → 0회
    - `0x1410aa6cd`(5386184397) 1 → 0회
    - `0x1410aa6d2`(5386184402) 1 → 0회
    - `0x1410aa6da`(5386184410) 1 → 0회
    - `0x1410aa6e2`(5386184418) 1 → 0회
    - `0x1410aa6ea`(5386184426) 1 → 0회
    - `0x1410aa6f0`(5386184432) 4 → 0회
    - `0x1410aa6f3`(5386184435) 1 → 0회
    - `0x1410aa726`(5386184486) 1 → 0회
    - `0x1410aa73c`(5386184508) 1 → 0회
    - `0x1411152bb`(5386621627) 0 → 1회
    - `0x1411152d0`(5386621648) 0 → 1회

### game-ai\src\fight_check.rs — `0x1103970` → `0x108f600`   **SHIFTED(fight_check.rs-3, player.rs+0)**

- 크기 747 → 741 B · 명령 172 → 172
- 상수 변화 24종:
    - `0x14108f670`(5386073712) 0 → 10회
    - `0x14108f686`(5386073734) 0 → 1회
    - `0x14108f771`(5386073969) 0 → 1회
    - `0x14108f81c`(5386074140) 0 → 1회
    - `0x14108f85d`(5386074205) 0 → 5회
    - `0x14108f87d`(5386074237) 0 → 1회
    - `0x14108f88b`(5386074251) 0 → 1회
    - `0x14108f892`(5386074258) 0 → 2회
    - `0x14108f8a9`(5386074281) 0 → 1회
    - `0x14108f8bf`(5386074303) 0 → 1회
    - `0x14108f8d2`(5386074322) 0 → 1회
    - `0x1411039e0`(5386549728) 10 → 0회
    - `0x1411039f6`(5386549750) 1 → 0회
    - `0x141103ae7`(5386549991) 1 → 0회
    - `0x141103b92`(5386550162) 1 → 0회
    - `0x141103bd3`(5386550227) 5 → 0회
    - `0x141103bf3`(5386550259) 1 → 0회
    - `0x141103c01`(5386550273) 1 → 0회

### game-ai\src\fight_check.rs — `0x1115e60` → `0x1114c10`   **SHIFTED(-9)**

- 크기 1632 → 1632 B · 명령 390 → 390
- 상수 변화 102종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x141114c9a`(5386620058) 0 → 1회
    - `0x141114cc1`(5386620097) 0 → 1회
    - `0x141114cde`(5386620126) 0 → 1회
    - `0x141114d17`(5386620183) 0 → 1회
    - `0x141114d28`(5386620200) 0 → 1회
    - `0x141114d3c`(5386620220) 0 → 1회
    - `0x141114d4f`(5386620239) 0 → 3회
    - `0x141114d81`(5386620289) 0 → 1회
    - `0x141114d98`(5386620312) 0 → 1회
    - `0x141114dcc`(5386620364) 0 → 1회
    - `0x141114dd6`(5386620374) 0 → 1회
    - `0x141114e20`(5386620448) 0 → 9회
    - `0x141114e41`(5386620481) 0 → 1회
    - `0x141114e87`(5386620551) 0 → 2회
    - `0x141114ec0`(5386620608) 0 → 2회
    - `0x141114ecc`(5386620620) 0 → 1회

### game-ai\src\fight_check.rs — `0x11164c0` → `0x11f1e30`   **SHIFTED(-9)**

- 크기 370 → 370 B · 명령 97 → 97
- 상수 변화 36종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x14111650d`(5386626317) 1 → 0회
    - `0x141116522`(5386626338) 1 → 0회
    - `0x14111655a`(5386626394) 1 → 0회
    - `0x141116564`(5386626404) 1 → 0회
    - `0x14111659b`(5386626459) 4 → 0회
    - `0x1411165ad`(5386626477) 1 → 0회
    - `0x1411165b2`(5386626482) 1 → 0회
    - `0x1411165ba`(5386626490) 1 → 0회
    - `0x1411165c2`(5386626498) 1 → 0회
    - `0x1411165ca`(5386626506) 1 → 0회
    - `0x1411165d0`(5386626512) 4 → 0회
    - `0x1411165d3`(5386626515) 1 → 0회
    - `0x141116606`(5386626566) 1 → 0회
    - `0x14111661c`(5386626588) 1 → 0회
    - `0x141130ad0`(5386734288) 0 → 1회
    - `0x1411f1e7d`(5387525757) 0 → 1회

### game-ai\src\fight_check.rs — `0x11b1770` → `0x11a9fb0`   **SHIFTED(-9)**

- 크기 1632 → 1622 B · 명령 390 → 388
- 상수 변화 104종:
    - `0x38`(56) 0 → 2회
    - `0x48`(72) 2 → 0회
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x1411aa035`(5387231285) 0 → 1회
    - `0x1411aa05c`(5387231324) 0 → 1회
    - `0x1411aa079`(5387231353) 0 → 1회
    - `0x1411aa0b2`(5387231410) 0 → 1회
    - `0x1411aa0c3`(5387231427) 0 → 1회
    - `0x1411aa0d7`(5387231447) 0 → 1회
    - `0x1411aa0ea`(5387231466) 0 → 3회
    - `0x1411aa11c`(5387231516) 0 → 1회
    - `0x1411aa133`(5387231539) 0 → 1회
    - `0x1411aa167`(5387231591) 0 → 1회
    - `0x1411aa171`(5387231601) 0 → 1회
    - `0x1411aa1bb`(5387231675) 0 → 9회
    - `0x1411aa1dc`(5387231708) 0 → 1회
    - `0x1411aa222`(5387231778) 0 → 2회

### game-ai\src\fight_check.rs — `0x11be440` → `0x11f17d0`   **SHIFTED(-9)**

- 크기 1632 → 1632 B · 명령 390 → 390
- 상수 변화 102종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x1411be4ca`(5387314378) 1 → 0회
    - `0x1411be4f1`(5387314417) 1 → 0회
    - `0x1411be50e`(5387314446) 1 → 0회
    - `0x1411be547`(5387314503) 1 → 0회
    - `0x1411be558`(5387314520) 1 → 0회
    - `0x1411be56c`(5387314540) 1 → 0회
    - `0x1411be57f`(5387314559) 3 → 0회
    - `0x1411be5b1`(5387314609) 1 → 0회
    - `0x1411be5c8`(5387314632) 1 → 0회
    - `0x1411be5fc`(5387314684) 1 → 0회
    - `0x1411be606`(5387314694) 1 → 0회
    - `0x1411be650`(5387314768) 9 → 0회
    - `0x1411be671`(5387314801) 1 → 0회
    - `0x1411be6b7`(5387314871) 2 → 0회
    - `0x1411be6f0`(5387314928) 2 → 0회
    - `0x1411be6fc`(5387314940) 1 → 0회

### game-ai\src\fight_check.rs — `0x1299ad0` → `0x126ccf0`   **SHIFTED(-9)**

- 크기 1632 → 1622 B · 명령 390 → 388
- 상수 변화 104종:
    - `0x38`(56) 0 → 2회
    - `0x48`(72) 2 → 0회
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x14126cd75`(5388029301) 0 → 1회
    - `0x14126cd9c`(5388029340) 0 → 1회
    - `0x14126cdb9`(5388029369) 0 → 1회
    - `0x14126cdf2`(5388029426) 0 → 1회
    - `0x14126ce03`(5388029443) 0 → 1회
    - `0x14126ce17`(5388029463) 0 → 1회
    - `0x14126ce2a`(5388029482) 0 → 3회
    - `0x14126ce5c`(5388029532) 0 → 1회
    - `0x14126ce73`(5388029555) 0 → 1회
    - `0x14126cea7`(5388029607) 0 → 1회
    - `0x14126ceb1`(5388029617) 0 → 1회
    - `0x14126cefb`(5388029691) 0 → 9회
    - `0x14126cf1c`(5388029724) 0 → 1회
    - `0x14126cf62`(5388029794) 0 → 2회

### game-ai\src\fight_check.rs — `0x129a130` → `0x126d630`   **SHIFTED(-9)**

- 크기 365 → 370 B · 명령 96 → 97
- 상수 변화 36종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x141130ad0`(5386734288) 0 → 1회
    - `0x14126d67d`(5388031613) 0 → 1회
    - `0x14126d692`(5388031634) 0 → 1회
    - `0x14126d6ca`(5388031690) 0 → 1회
    - `0x14126d6d4`(5388031700) 0 → 1회
    - `0x14126d70b`(5388031755) 0 → 4회
    - `0x14126d71d`(5388031773) 0 → 1회
    - `0x14126d722`(5388031778) 0 → 1회
    - `0x14126d72a`(5388031786) 0 → 1회
    - `0x14126d732`(5388031794) 0 → 1회
    - `0x14126d73a`(5388031802) 0 → 1회
    - `0x14126d740`(5388031808) 0 → 4회
    - `0x14126d743`(5388031811) 0 → 1회
    - `0x14126d776`(5388031862) 0 → 1회
    - `0x14126d78c`(5388031884) 0 → 1회
    - `0x14129a17c`(5388214652) 1 → 0회

### game-ai\src\fight_check.rs — `0x12c64a0` → `0xf6d8e0`   **SHIFTED(-9)**

- 크기 1051 → 1069 B · 명령 246 → 252
- 상수 변화 56종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140f47830`(5384730672) 0 → 3회
    - `0x140f6d940`(5384886592) 0 → 2회
    - `0x140f6d94d`(5384886605) 0 → 1회
    - `0x140f6d9fc`(5384886780) 0 → 1회
    - `0x140f6da3b`(5384886843) 0 → 1회
    - `0x140f6da4f`(5384886863) 0 → 1회
    - `0x140f6da66`(5384886886) 0 → 1회
    - `0x140f6da9a`(5384886938) 0 → 1회
    - `0x140f6daa4`(5384886948) 0 → 1회
    - `0x140f6dadd`(5384887005) 0 → 1회
    - `0x140f6dae2`(5384887010) 0 → 1회
    - `0x140f6daea`(5384887018) 0 → 1회
    - `0x140f6daf2`(5384887026) 0 → 1회
    - `0x140f6daf8`(5384887032) 0 → 4회
    - `0x140f6dafb`(5384887035) 0 → 1회
    - `0x140f6db0e`(5384887054) 0 → 5회

### game-ai\src\fight_check.rs — `0xf53de0` → `0x10869a0`   **SHIFTED(-9)**

- 크기 410 → 332 B · 명령 109 → 89
- 상수 변화 39종:
    - `0x20`(32) 0 → 2회
    - `0x70`(112) 3 → 0회
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140f53e4c`(5384781388) 1 → 0회
    - `0x140f53e61`(5384781409) 1 → 0회
    - `0x140f53e97`(5384781463) 1 → 0회
    - `0x140f53ea1`(5384781473) 1 → 0회
    - `0x140f53ed8`(5384781528) 4 → 0회
    - `0x140f53ee7`(5384781543) 1 → 0회
    - `0x140f53eec`(5384781548) 1 → 0회
    - `0x140f53ef4`(5384781556) 1 → 0회
    - `0x140f53efc`(5384781564) 1 → 0회
    - `0x140f53f04`(5384781572) 1 → 0회
    - `0x140f53f0a`(5384781578) 4 → 0회
    - `0x140f53f0d`(5384781581) 1 → 0회
    - `0x140f53f4e`(5384781646) 1 → 0회
    - `0x140f53f64`(5384781668) 1 → 0회

### game-ai\src\fight_check.rs — `0x12cb710` → `0xf72e40`   **SHIFTED(-9)**

- 크기 1344 → 1508 B · 명령 300 → 322
- 상수 변화 83종:
    - `0x210`(528) 2 → 0회
    - `0x2d8`(728) 0 → 2회
    - `0x328`(808) 2 → 0회
    - `0x338`(824) 0 → 2회
    - `0x140f398c0`(5384673472) 0 → 1회
    - `0x140f5c3f0`(5384815600) 0 → 1회
    - `0x140f5cdd0`(5384818128) 0 → 2회
    - `0x140f5d5d0`(5384820176) 0 → 1회
    - `0x140f72ed7`(5384908503) 0 → 1회
    - `0x140f72eee`(5384908526) 0 → 1회
    - `0x140f72f43`(5384908611) 0 → 1회
    - `0x140f72f50`(5384908624) 0 → 1회
    - `0x140f72f98`(5384908696) 0 → 2회
    - `0x140f72fa8`(5384908712) 0 → 2회
    - `0x140f72fb5`(5384908725) 0 → 1회
    - `0x140f72fbc`(5384908732) 0 → 1회
    - `0x140f72fc1`(5384908737) 0 → 1회
    - `0x140f72fc9`(5384908745) 0 → 3회

### game-ai\src\fight_check.rs — `0x115ef40` → `0x1132be0`   **SHIFTED(-9)**

- 크기 1781 → 1510 B · 명령 433 → 352
- 상수 변화 118종:
    - `0xfffffffffffffff0`(-16) 5 → 0회
    - `0x10`(16) 2 → 0회
    - `0x12`(18) 0 → 3회
    - `0x20`(32) 0 → 3회
    - `0x58`(88) 2 → 0회
    - `0x64`(100) 3 → 0회
    - `0x88`(136) 0 → 2회
    - `0x9a`(154) 0 → 2회
    - `0x120`(288) 3 → 0회
    - `0x210`(528) 1 → 0회
    - `0xf4240`(1000000) 0 → 2회
    - `0x72656469`(1919247465) 3 → 0회
    - `0x141127660`(5386696288) 0 → 2회
    - `0x14112c090`(5386715280) 0 → 2회
    - `0x141132c60`(5386742880) 0 → 2회
    - `0x141132cd8`(5386743000) 0 → 1회
    - `0x141132cde`(5386743006) 0 → 1회
    - `0x141132d0f`(5386743055) 0 → 1회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x2b0` 2 → 0회
    - `+0x2b8` 2 → 0회
    - `+0x328` 2 → 0회

### game-ai\src\fight_check.rs — `0x12b5b60` → `0x113b210`   **SHIFTED(-3)**

- 크기 2500 → 2468 B · 명령 568 → 568
- 상수 변화 70종:
    - `0x14100c250`(5385536080) 1 → 0회
    - `0x141010760`(5385553760) 1 → 0회
    - `0x141041be0`(5385755616) 0 → 1회
    - `0x141044a20`(5385767456) 0 → 1회
    - `0x141114490`(5386618000) 0 → 1회
    - `0x14113b256`(5386777174) 0 → 1회
    - `0x14113b25e`(5386777182) 0 → 1회
    - `0x14113b2d0`(5386777296) 0 → 2회
    - `0x14113b2dc`(5386777308) 0 → 1회
    - `0x14113b30e`(5386777358) 0 → 1회
    - `0x14113b318`(5386777368) 0 → 3회
    - `0x14113b31d`(5386777373) 0 → 1회
    - `0x14113b322`(5386777378) 0 → 2회
    - `0x14113b397`(5386777495) 0 → 1회
    - `0x14113b39e`(5386777502) 0 → 1회
    - `0x14113b3b4`(5386777524) 0 → 1회
    - `0x14113b4a3`(5386777763) 0 → 1회
    - `0x14113b50a`(5386777866) 0 → 5회

### game-ai\src\fight_check.rs — `0x12ae390` → `0x1113910`   **SHIFTED(+1)**

- 크기 1406 → 1942 B · 명령 304 → 417
- 상수 변화 84종:
    - `0xd8`(216) 2 → 0회
    - `0x158`(344) 0 → 2회
    - `0x1410732f0`(5385958128) 0 → 3회
    - `0x14111398c`(5386615180) 0 → 1회
    - `0x1411139a5`(5386615205) 0 → 1회
    - `0x1411139d8`(5386615256) 0 → 1회
    - `0x1411139f1`(5386615281) 0 → 1회
    - `0x141113a11`(5386615313) 0 → 1회
    - `0x141113a2f`(5386615343) 0 → 1회
    - `0x141113a65`(5386615397) 0 → 1회
    - `0x141113ac4`(5386615492) 0 → 1회
    - `0x141113b39`(5386615609) 0 → 3회
    - `0x141113b57`(5386615639) 0 → 1회
    - `0x141113b99`(5386615705) 0 → 1회
    - `0x141113bdc`(5386615772) 0 → 1회
    - `0x141113be3`(5386615779) 0 → 1회
    - `0x141113c1c`(5386615836) 0 → 3회
    - `0x141113c34`(5386615860) 0 → 1회

### game-ai\src\finish_race.rs — `0x11636c0` → `0x11956b0`   **SHIFTED(+24)**

- 크기 801 → 801 B · 명령 203 → 203
- 상수 변화 52종:
    - `0x140`(320) 1 → 0회
    - `0x1d0`(464) 0 → 1회
    - `0x140ffa090`(5385461904) 0 → 2회
    - `0x14116373c`(5386942268) 1 → 0회
    - `0x141163748`(5386942280) 1 → 0회
    - `0x141163770`(5386942320) 1 → 0회
    - `0x14116379d`(5386942365) 1 → 0회
    - `0x1411637a7`(5386942375) 2 → 0회
    - `0x1411637be`(5386942398) 6 → 0회
    - `0x1411637c5`(5386942405) 3 → 0회
    - `0x141163812`(5386942482) 1 → 0회
    - `0x141163820`(5386942496) 1 → 0회
    - `0x141163840`(5386942528) 3 → 0회
    - `0x141163849`(5386942537) 1 → 0회
    - `0x14116386e`(5386942574) 1 → 0회
    - `0x141163895`(5386942613) 1 → 0회
    - `0x1411638ad`(5386942637) 3 → 0회
    - `0x1411638da`(5386942682) 2 → 0회

### game-ai\src\finish_race.rs — `0x11af630` → `0x10fcc90`   **SHIFTED(+25)**

- 크기 231 → 231 B · 명령 72 → 72
- 상수 변화 16종:
    - `0x140ffa090`(5385461904) 0 → 1회
    - `0x1410fccd5`(5386521813) 0 → 1회
    - `0x1410fcce0`(5386521824) 0 → 2회
    - `0x1410fcce8`(5386521832) 0 → 1회
    - `0x1410fcd28`(5386521896) 0 → 1회
    - `0x1410fcd43`(5386521923) 0 → 2회
    - `0x1410fcd62`(5386521954) 0 → 1회
    - `0x1411af675`(5387253365) 1 → 0회
    - `0x1411af680`(5387253376) 2 → 0회
    - `0x1411af688`(5387253384) 1 → 0회
    - `0x1411af6c8`(5387253448) 1 → 0회
    - `0x1411af6e3`(5387253475) 2 → 0회
    - `0x1411af702`(5387253506) 1 → 0회
    - `0x141b37fa0`(5397249952) 1 → 0회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x144628753`(5442275155) 0 → 1회

### game-ai\src\finish_race.rs — `0x126d400` → `0xfdec90`   **SHIFTED(local.rs+0, finish_race.rs+44)**

- 크기 318 → 318 B · 명령 88 → 88
- 상수 변화 20종:
    - `0x140fded56`(5385350486) 0 → 1회
    - `0x140fded64`(5385350500) 0 → 4회
    - `0x140fded6e`(5385350510) 0 → 1회
    - `0x140fded8d`(5385350541) 0 → 1회
    - `0x140fded9b`(5385350555) 0 → 1회
    - `0x140fdedb3`(5385350579) 0 → 1회
    - `0x140fdedcc`(5385350604) 0 → 1회
    - `0x14126d4c6`(5388031174) 1 → 0회
    - `0x14126d4d4`(5388031188) 4 → 0회
    - `0x14126d4de`(5388031198) 1 → 0회
    - `0x14126d4fd`(5388031229) 1 → 0회
    - `0x14126d50b`(5388031243) 1 → 0회
    - `0x14126d523`(5388031267) 1 → 0회
    - `0x14126d53c`(5388031292) 1 → 0회
    - `0x144495780`(5440624512) 1 → 0회
    - `0x1444958a3`(5440624803) 2 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회
    - `0x144628630`(5442274864) 0 → 1회

### game-ai\src\finish_race.rs — `0x126d570` → `0xfdee00`   **SHIFTED(local.rs+0, finish_race.rs+44)**

- 크기 260 → 260 B · 명령 68 → 68
- 상수 변화 16종:
    - `0x140fdeeb5`(5385350837) 0 → 1회
    - `0x140fdeec3`(5385350851) 0 → 1회
    - `0x140fdeed1`(5385350865) 0 → 1회
    - `0x140fdeee9`(5385350889) 0 → 1회
    - `0x140fdef02`(5385350914) 0 → 1회
    - `0x14126d625`(5388031525) 1 → 0회
    - `0x14126d633`(5388031539) 1 → 0회
    - `0x14126d641`(5388031553) 1 → 0회
    - `0x14126d659`(5388031577) 1 → 0회
    - `0x14126d672`(5388031602) 1 → 0회
    - `0x144495740`(5440624448) 1 → 0회
    - `0x1444958a3`(5440624803) 2 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회
    - `0x1446285f0`(5442274800) 0 → 1회
    - `0x144628753`(5442275155) 0 → 2회
    - `0x1447573d0`(5443515344) 0 → 1회

### game-ai\src\finish_race.rs — `0x126e560` → `0xfdfef0`   **SHIFTED(local.rs+0, finish_race.rs+6)**

- 크기 280 → 280 B · 명령 78 → 78
- 상수 변화 16종:
    - `0x140fdffa0`(5385355168) 0 → 1회
    - `0x140fdffae`(5385355182) 0 → 4회
    - `0x140fdffb8`(5385355192) 0 → 1회
    - `0x140fdffdf`(5385355231) 0 → 1회
    - `0x140fdffed`(5385355245) 0 → 1회
    - `0x14126e610`(5388035600) 1 → 0회
    - `0x14126e61e`(5388035614) 4 → 0회
    - `0x14126e628`(5388035624) 1 → 0회
    - `0x14126e64f`(5388035663) 1 → 0회
    - `0x14126e65d`(5388035677) 1 → 0회
    - `0x144495780`(5440624512) 1 → 0회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회
    - `0x144628630`(5442274864) 0 → 1회
    - `0x144628753`(5442275155) 0 → 1회
    - `0x1447573d0`(5443515344) 0 → 1회

### game-ai\src\finish_race.rs — `0x126ea90` → `0xfe06a0`   **SHIFTED(local.rs+0, finish_race.rs+23)**

- 크기 216 → 216 B · 명령 64 → 64
- 상수 변화 18종:
    - `0x140fe06fb`(5385357051) 0 → 5회
    - `0x140fe06ff`(5385357055) 0 → 1회
    - `0x140fe073a`(5385357114) 0 → 1회
    - `0x140fe0744`(5385357124) 0 → 1회
    - `0x140fe0752`(5385357138) 0 → 1회
    - `0x140fe0760`(5385357152) 0 → 1회
    - `0x14126eaeb`(5388036843) 5 → 0회
    - `0x14126eaef`(5388036847) 1 → 0회
    - `0x14126eb2a`(5388036906) 1 → 0회
    - `0x14126eb34`(5388036916) 1 → 0회
    - `0x14126eb42`(5388036930) 1 → 0회
    - `0x14126eb50`(5388036944) 1 → 0회
    - `0x144495780`(5440624512) 1 → 0회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회
    - `0x144628630`(5442274864) 0 → 1회
    - `0x144628753`(5442275155) 0 → 1회
    - `0x1447573d0`(5443515344) 0 → 1회

### game-ai\src\finish_race.rs — `0x1272d50` → `0xfe4960`   **SHIFTED(local.rs+0, finish_race.rs+48)**

- 크기 198 → 198 B · 명령 57 → 57
- 상수 변화 14종:
    - `0x14013c300`(5370004224) 1 → 0회
    - `0x140155480`(5370107008) 0 → 1회
    - `0x140fe49e8`(5385374184) 0 → 2회
    - `0x140fe4a09`(5385374217) 0 → 1회
    - `0x140fe4a16`(5385374230) 0 → 1회
    - `0x140fe4a18`(5385374232) 0 → 1회
    - `0x141272dd8`(5388053976) 2 → 0회
    - `0x141272df9`(5388054009) 1 → 0회
    - `0x141272e06`(5388054022) 1 → 0회
    - `0x141272e08`(5388054024) 1 → 0회
    - `0x144495740`(5440624448) 1 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회
    - `0x1446285f0`(5442274800) 0 → 1회
    - `0x1447573d0`(5443515344) 0 → 1회

### game-ai\src\finish_race.rs — `0x12890d0` → `0xfef1c0`   **SHIFTED(local.rs+0, finish_race.rs-538)**

- 크기 324 → 324 B · 명령 87 → 87
- 상수 변화 24종:
    - `0x140fef23a`(5385417274) 0 → 2회
    - `0x140fef274`(5385417332) 0 → 1회
    - `0x140fef284`(5385417348) 0 → 1회
    - `0x140fef2a6`(5385417382) 0 → 1회
    - `0x140fef2b5`(5385417397) 0 → 1회
    - `0x140fef2c3`(5385417411) 0 → 1회
    - `0x140fef2d1`(5385417425) 0 → 1회
    - `0x140fef2e9`(5385417449) 0 → 1회
    - `0x140fef302`(5385417474) 0 → 1회
    - `0x14128914a`(5388144970) 2 → 0회
    - `0x141289184`(5388145028) 1 → 0회
    - `0x141289194`(5388145044) 1 → 0회
    - `0x1412891b6`(5388145078) 1 → 0회
    - `0x1412891c5`(5388145093) 1 → 0회
    - `0x1412891d3`(5388145107) 1 → 0회
    - `0x1412891e1`(5388145121) 1 → 0회
    - `0x1412891f9`(5388145145) 1 → 0회
    - `0x141289212`(5388145170) 1 → 0회

### game-ai\src\finish_race.rs — `0x1289240` → `0xfef330`   **SHIFTED(local.rs+0, finish_race.rs+6)**

- 크기 696 → 696 B · 명령 115 → 115
- 상수 변화 20종:
    - `0x140fef3b7`(5385417655) 0 → 2회
    - `0x140fef544`(5385418052) 0 → 1회
    - `0x140fef599`(5385418137) 0 → 1회
    - `0x140fef5a7`(5385418151) 0 → 2회
    - `0x140fef5b5`(5385418165) 0 → 1회
    - `0x140fef5cd`(5385418189) 0 → 1회
    - `0x140fef5e6`(5385418214) 0 → 1회
    - `0x1412892c7`(5388145351) 2 → 0회
    - `0x141289454`(5388145748) 1 → 0회
    - `0x1412894a9`(5388145833) 1 → 0회
    - `0x1412894b7`(5388145847) 2 → 0회
    - `0x1412894c5`(5388145861) 1 → 0회
    - `0x1412894dd`(5388145885) 1 → 0회
    - `0x1412894f6`(5388145910) 1 → 0회
    - `0x144495740`(5440624448) 1 → 0회
    - `0x1444958a3`(5440624803) 2 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회
    - `0x1446285f0`(5442274800) 0 → 1회

### game-ai\src\finish_race.rs — `0x1289520` → `0xfef610`   **SHIFTED(local.rs+0, finish_race.rs+6)**

- 크기 331 → 331 B · 명령 78 → 78
- 상수 변화 18종:
    - `0x140fef6fe`(5385418494) 0 → 4회
    - `0x140fef70c`(5385418508) 0 → 1회
    - `0x140fef71a`(5385418522) 0 → 1회
    - `0x140fef728`(5385418536) 0 → 1회
    - `0x140fef740`(5385418560) 0 → 1회
    - `0x140fef759`(5385418585) 0 → 1회
    - `0x14128960e`(5388146190) 4 → 0회
    - `0x14128961c`(5388146204) 1 → 0회
    - `0x14128962a`(5388146218) 1 → 0회
    - `0x141289638`(5388146232) 1 → 0회
    - `0x141289650`(5388146256) 1 → 0회
    - `0x141289669`(5388146281) 1 → 0회
    - `0x144495740`(5440624448) 1 → 0회
    - `0x1444958a3`(5440624803) 2 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회
    - `0x1446285f0`(5442274800) 0 → 1회
    - `0x144628753`(5442275155) 0 → 2회
    - `0x1447573d0`(5443515344) 0 → 1회

### game-ai\src\finish_race.rs — `0x1165250` → `0x11972a0`   **SHIFTED(finish_race.rs+23, game.rs+0)**

- 크기 723 → 695 B · 명령 185 → 181
- 상수 변화 34종:
    - `0x140fe06a0`(5385356960) 0 → 1회
    - `0x1410cabb0`(5386316720) 0 → 1회
    - `0x141165397`(5386949527) 1 → 0회
    - `0x1411653ae`(5386949550) 1 → 0회
    - `0x1411653cc`(5386949580) 1 → 0회
    - `0x1411653d1`(5386949585) 2 → 0회
    - `0x1411653ee`(5386949614) 2 → 0회
    - `0x141165444`(5386949700) 6 → 0회
    - `0x141165446`(5386949702) 2 → 0회
    - `0x1411654c3`(5386949827) 2 → 0회
    - `0x1411654d4`(5386949844) 1 → 0회
    - `0x1411654e2`(5386949858) 1 → 0회
    - `0x1411654fa`(5386949882) 1 → 0회
    - `0x141165510`(5386949904) 1 → 0회
    - `0x141174af0`(5387012848) 2 → 0회
    - `0x141181cc0`(5387066560) 1 → 0회
    - `0x1411973d7`(5387154391) 0 → 1회
    - `0x1411973ee`(5387154414) 0 → 1회

### game-ai\src\finish_race.rs — `0x1166010` → `0x11983e0`   **SHIFTED(+44)**

- 크기 3360 → 3394 B · 명령 814 → 817
- 상수 변화 109종:
    - `0x1f`(31) 0 → 2회
    - `0x140`(320) 1 → 0회
    - `0x1d0`(464) 0 → 1회
    - `0x140f4f320`(5384762144) 6 → 0회
    - `0x141063d60`(5385895264) 0 → 6회
    - `0x1410c99e0`(5386312160) 0 → 1회
    - `0x141166106`(5386952966) 1 → 0회
    - `0x141166120`(5386952992) 1 → 0회
    - `0x141166170`(5386953072) 3 → 0회
    - `0x1411661ee`(5386953198) 1 → 0회
    - `0x141166210`(5386953232) 1 → 0회
    - `0x141166260`(5386953312) 3 → 0회
    - `0x1411662de`(5386953438) 1 → 0회
    - `0x141166300`(5386953472) 1 → 0회
    - `0x141166350`(5386953552) 3 → 0회
    - `0x1411663ce`(5386953678) 1 → 0회
    - `0x1411663f0`(5386953712) 1 → 0회
    - `0x141166440`(5386953792) 3 → 0회

### game-ai\src\finish_race.rs — `0xf61320` → `0x116bcf0`   **SHIFTED(quicksort.rs+0, finish_race.rs+56)**

- 크기 3504 → 3912 B · 명령 836 → 984
- 상수 변화 120종:
    - `0x10`(16) 1 → 2회
    - `0x20`(32) 4 → 6회
    - `0x40`(64) 1 → 2회
    - `0x60`(96) 0 → 1회
    - `0xb8`(184) 2 → 0회
    - `0xc8`(200) 0 → 2회
    - `0x140f21d50`(5384576336) 1 → 0회
    - `0x140f61320`(5384835872) 1 → 0회
    - `0x140f61380`(5384835968) 1 → 0회
    - `0x140f613a0`(5384836000) 1 → 0회
    - `0x140f61510`(5384836368) 1 → 0회
    - `0x140f61532`(5384836402) 1 → 0회
    - `0x140f61626`(5384836646) 1 → 0회
    - `0x140f61660`(5384836704) 1 → 0회
    - `0x140f616b0`(5384836784) 1 → 0회
    - `0x140f618a3`(5384837283) 1 → 0회
    - `0x140f618e0`(5384837344) 1 → 0회
    - `0x140f619a4`(5384837540) 1 → 0회

### game-ai\src\finish_race.rs — `0xf620d0` → `0x116cc90`   **SHIFTED(quicksort.rs+0, finish_race.rs+6)**

- 크기 3504 → 3912 B · 명령 836 → 984
- 상수 변화 120종:
    - `0x10`(16) 1 → 2회
    - `0x20`(32) 4 → 6회
    - `0x40`(64) 1 → 2회
    - `0x60`(96) 0 → 1회
    - `0xb8`(184) 2 → 0회
    - `0xc8`(200) 0 → 2회
    - `0x140f21f90`(5384576912) 1 → 0회
    - `0x140f620d0`(5384839376) 1 → 0회
    - `0x140f62130`(5384839472) 1 → 0회
    - `0x140f62150`(5384839504) 1 → 0회
    - `0x140f622c0`(5384839872) 1 → 0회
    - `0x140f622e2`(5384839906) 1 → 0회
    - `0x140f623d6`(5384840150) 1 → 0회
    - `0x140f62410`(5384840208) 1 → 0회
    - `0x140f62460`(5384840288) 1 → 0회
    - `0x140f62653`(5384840787) 1 → 0회
    - `0x140f62690`(5384840848) 1 → 0회
    - `0x140f62754`(5384841044) 1 → 0회

### game-ai\src\finish_race.rs — `0x1124c80` → `0x1210840`   **SHIFTED(local.rs+0, finish_race.rs-538)**

- 크기 2269 → 2117 B · 명령 514 → 492
- 상수 변화 111종:
    - `0xf8`(248) 0 → 1회
    - `0xf9`(249) 0 → 1회
    - `0xfe`(254) 2 → 0회
    - `0xff`(255) 3 → 2회
    - `0x100`(256) 0 → 1회
    - `0x118`(280) 2 → 0회
    - `0x328`(808) 0 → 2회
    - `0xe95`(3733) 0 → 1회
    - `0xee6`(3814) 1 → 0회
    - `0x1403eadf0`(5372816880) 0 → 1회
    - `0x140fdd000`(5385342976) 0 → 2회
    - `0x140fdd160`(5385343328) 0 → 2회
    - `0x141014380`(5385569152) 1 → 0회
    - `0x141015ef0`(5385576176) 1 → 0회
    - `0x141059f00`(5385854720) 0 → 2회
    - `0x14105b330`(5385859888) 0 → 1회
    - `0x141065c80`(5385903232) 0 → 1회
    - `0x1410660b0`(5385904304) 0 → 2회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x18` 0 → 2회
    - `+0xe8` 4 → 0회
    - `+0x108` 4 → 0회

### game-ai\src\finish_race.rs — `0xf17210` → `0x11530a0`   **SHIFTED(+56)**

- 크기 511 → 511 B · 명령 136 → 136
- 상수 변화 18종:
    - `0x140f172e0`(5384532704) 1 → 0회
    - `0x140f173a3`(5384532899) 1 → 0회
    - `0x140f173a6`(5384532902) 1 → 0회
    - `0x140f173b3`(5384532915) 1 → 0회
    - `0x140f173cd`(5384532941) 1 → 0회
    - `0x140f173e5`(5384532965) 1 → 0회
    - `0x140f173e7`(5384532967) 1 → 0회
    - `0x140f173fb`(5384532987) 1 → 0회
    - `0x141153170`(5386875248) 0 → 1회
    - `0x141153233`(5386875443) 0 → 1회
    - `0x141153236`(5386875446) 0 → 1회
    - `0x141153243`(5386875459) 0 → 1회
    - `0x14115325d`(5386875485) 0 → 1회
    - `0x141153275`(5386875509) 0 → 1회
    - `0x141153277`(5386875511) 0 → 1회
    - `0x14115328b`(5386875531) 0 → 1회
    - `0x1444958a3`(5440624803) 4 → 0회
    - `0x144628753`(5442275155) 0 → 4회

### game-ai\src\finish_race.rs — `0xf17440` → `0x11532d0`   **SHIFTED(+6)**

- 크기 511 → 511 B · 명령 136 → 136
- 상수 변화 18종:
    - `0x140f17510`(5384533264) 1 → 0회
    - `0x140f175d3`(5384533459) 1 → 0회
    - `0x140f175d6`(5384533462) 1 → 0회
    - `0x140f175e3`(5384533475) 1 → 0회
    - `0x140f175fd`(5384533501) 1 → 0회
    - `0x140f17615`(5384533525) 1 → 0회
    - `0x140f17617`(5384533527) 1 → 0회
    - `0x140f1762b`(5384533547) 1 → 0회
    - `0x1411533a0`(5386875808) 0 → 1회
    - `0x141153463`(5386876003) 0 → 1회
    - `0x141153466`(5386876006) 0 → 1회
    - `0x141153473`(5386876019) 0 → 1회
    - `0x14115348d`(5386876045) 0 → 1회
    - `0x1411534a5`(5386876069) 0 → 1회
    - `0x1411534a7`(5386876071) 0 → 1회
    - `0x1411534bb`(5386876091) 0 → 1회
    - `0x1444958a3`(5440624803) 4 → 0회
    - `0x144628753`(5442275155) 0 → 4회

### game-ai\src\finish_race.rs — `0xf18020` → `0x1153eb0`   **SHIFTED(+56)**

- 크기 1154 → 1154 B · 명령 304 → 304
- 상수 변화 18종:
    - `0x140f18407`(5384537095) 3 → 0회
    - `0x140f1841b`(5384537115) 1 → 0회
    - `0x140f18431`(5384537137) 1 → 0회
    - `0x140f18445`(5384537157) 1 → 0회
    - `0x140f18459`(5384537177) 1 → 0회
    - `0x140f1846d`(5384537197) 1 → 0회
    - `0x140f18483`(5384537219) 1 → 0회
    - `0x140f18494`(5384537236) 1 → 0회
    - `0x141154297`(5386879639) 0 → 3회
    - `0x1411542ab`(5386879659) 0 → 1회
    - `0x1411542c1`(5386879681) 0 → 1회
    - `0x1411542d5`(5386879701) 0 → 1회
    - `0x1411542e9`(5386879721) 0 → 1회
    - `0x1411542fd`(5386879741) 0 → 1회
    - `0x141154313`(5386879763) 0 → 1회
    - `0x141154324`(5386879780) 0 → 1회
    - `0x1444958a3`(5440624803) 8 → 0회
    - `0x144628753`(5442275155) 0 → 8회

### game-ai\src\finish_race.rs — `0xf184b0` → `0x1154340`   **SHIFTED(+6)**

- 크기 1154 → 1154 B · 명령 304 → 304
- 상수 변화 18종:
    - `0x140f18897`(5384538263) 3 → 0회
    - `0x140f188ab`(5384538283) 1 → 0회
    - `0x140f188c1`(5384538305) 1 → 0회
    - `0x140f188d5`(5384538325) 1 → 0회
    - `0x140f188e9`(5384538345) 1 → 0회
    - `0x140f188fd`(5384538365) 1 → 0회
    - `0x140f18913`(5384538387) 1 → 0회
    - `0x140f18924`(5384538404) 1 → 0회
    - `0x141154727`(5386880807) 0 → 3회
    - `0x14115473b`(5386880827) 0 → 1회
    - `0x141154751`(5386880849) 0 → 1회
    - `0x141154765`(5386880869) 0 → 1회
    - `0x141154779`(5386880889) 0 → 1회
    - `0x14115478d`(5386880909) 0 → 1회
    - `0x1411547a3`(5386880931) 0 → 1회
    - `0x1411547b4`(5386880948) 0 → 1회
    - `0x1444958a3`(5440624803) 8 → 0회
    - `0x144628753`(5442275155) 0 → 8회

### game-ai\src\finish_race.rs — `0xf1a5e0` → `0x1156070`   **SHIFTED(+56)**

- 크기 725 → 725 B · 명령 198 → 198
- 상수 변화 20종:
    - `0x140f1a630`(5384545840) 1 → 0회
    - `0x140f1a837`(5384546359) 1 → 0회
    - `0x140f1a83b`(5384546363) 1 → 0회
    - `0x140f1a84c`(5384546380) 1 → 0회
    - `0x140f1a880`(5384546432) 1 → 0회
    - `0x140f1a886`(5384546438) 1 → 0회
    - `0x140f1a88d`(5384546445) 2 → 0회
    - `0x140f1a8a1`(5384546465) 2 → 0회
    - `0x1411560c0`(5386887360) 0 → 1회
    - `0x1411562c7`(5386887879) 0 → 1회
    - `0x1411562cb`(5386887883) 0 → 1회
    - `0x1411562dc`(5386887900) 0 → 1회
    - `0x141156310`(5386887952) 0 → 1회
    - `0x141156316`(5386887958) 0 → 1회
    - `0x14115631d`(5386887965) 0 → 2회
    - `0x141156331`(5386887985) 0 → 2회
    - `0x1444958a3`(5440624803) 2 → 0회
    - `0x144495c50`(5440625744) 1 → 0회

### game-ai\src\finish_race.rs — `0xf1a8c0` → `0x1156350`   **SHIFTED(+6)**

- 크기 725 → 725 B · 명령 198 → 198
- 상수 변화 20종:
    - `0x140f1a910`(5384546576) 1 → 0회
    - `0x140f1ab17`(5384547095) 1 → 0회
    - `0x140f1ab1b`(5384547099) 1 → 0회
    - `0x140f1ab2c`(5384547116) 1 → 0회
    - `0x140f1ab60`(5384547168) 1 → 0회
    - `0x140f1ab66`(5384547174) 1 → 0회
    - `0x140f1ab6d`(5384547181) 2 → 0회
    - `0x140f1ab81`(5384547201) 2 → 0회
    - `0x1411563a0`(5386888096) 0 → 1회
    - `0x1411565a7`(5386888615) 0 → 1회
    - `0x1411565ab`(5386888619) 0 → 1회
    - `0x1411565bc`(5386888636) 0 → 1회
    - `0x1411565f0`(5386888688) 0 → 1회
    - `0x1411565f6`(5386888694) 0 → 1회
    - `0x1411565fd`(5386888701) 0 → 2회
    - `0x141156611`(5386888721) 0 → 2회
    - `0x1444958a3`(5440624803) 2 → 0회
    - `0x144495c50`(5440625744) 1 → 0회

### game-ai\src\finish_race.rs — `0x111f5f0` → `0x12101a0`   **SHIFTED(+44)**

- 크기 319 → 319 B · 명령 80 → 80
- 상수 변화 12종:
    - `0x14111f696`(5386663574) 1 → 0회
    - `0x14111f6c0`(5386663616) 1 → 0회
    - `0x14111f710`(5386663696) 2 → 0회
    - `0x14111f712`(5386663698) 3 → 0회
    - `0x14111f71c`(5386663708) 1 → 0회
    - `0x141210246`(5387649606) 0 → 1회
    - `0x141210270`(5387649648) 0 → 1회
    - `0x1412102c0`(5387649728) 0 → 2회
    - `0x1412102c2`(5387649730) 0 → 3회
    - `0x1412102cc`(5387649740) 0 → 1회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x144628753`(5442275155) 0 → 1회

### game-ai\src\finish_race.rs — `0x111f730` → `0x12102e0`   **SHIFTED(+44)**

- 크기 319 → 319 B · 명령 80 → 80
- 상수 변화 12종:
    - `0x14111f7d6`(5386663894) 1 → 0회
    - `0x14111f800`(5386663936) 1 → 0회
    - `0x14111f850`(5386664016) 2 → 0회
    - `0x14111f852`(5386664018) 3 → 0회
    - `0x14111f85c`(5386664028) 1 → 0회
    - `0x141210386`(5387649926) 0 → 1회
    - `0x1412103b0`(5387649968) 0 → 1회
    - `0x141210400`(5387650048) 0 → 2회
    - `0x141210402`(5387650050) 0 → 3회
    - `0x14121040c`(5387650060) 0 → 1회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x144628753`(5442275155) 0 → 1회

### game-ai\src\finish_race.rs — `0x11aecc0` → `0x10fc320`   **SHIFTED(+56)**

- 크기 267 → 267 B · 명령 80 → 80
- 상수 변화 16종:
    - `0x140ffa090`(5385461904) 0 → 1회
    - `0x1410fc37a`(5386519418) 0 → 1회
    - `0x1410fc380`(5386519424) 0 → 3회
    - `0x1410fc388`(5386519432) 0 → 1회
    - `0x1410fc3d8`(5386519512) 0 → 1회
    - `0x1410fc3f3`(5386519539) 0 → 2회
    - `0x1410fc416`(5386519574) 0 → 1회
    - `0x1411aed1a`(5387250970) 1 → 0회
    - `0x1411aed20`(5387250976) 3 → 0회
    - `0x1411aed28`(5387250984) 1 → 0회
    - `0x1411aed78`(5387251064) 1 → 0회
    - `0x1411aed93`(5387251091) 2 → 0회
    - `0x1411aedb6`(5387251126) 1 → 0회
    - `0x141b37fa0`(5397249952) 1 → 0회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x144628753`(5442275155) 0 → 1회

### game-ai\src\finish_race.rs — `0x11af4d0` → `0x10fcb30`   **SHIFTED(+6)**

- 크기 267 → 267 B · 명령 80 → 80
- 상수 변화 16종:
    - `0x140ffa090`(5385461904) 0 → 1회
    - `0x1410fcb8a`(5386521482) 0 → 1회
    - `0x1410fcb90`(5386521488) 0 → 3회
    - `0x1410fcb98`(5386521496) 0 → 1회
    - `0x1410fcbe8`(5386521576) 0 → 1회
    - `0x1410fcc03`(5386521603) 0 → 2회
    - `0x1410fcc26`(5386521638) 0 → 1회
    - `0x1411af52a`(5387253034) 1 → 0회
    - `0x1411af530`(5387253040) 3 → 0회
    - `0x1411af538`(5387253048) 1 → 0회
    - `0x1411af588`(5387253128) 1 → 0회
    - `0x1411af5a3`(5387253155) 2 → 0회
    - `0x1411af5c6`(5387253190) 1 → 0회
    - `0x141b37fa0`(5397249952) 1 → 0회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x144628753`(5442275155) 0 → 1회

### game-ai\src\finish_race.rs — `0x1243b00` → `0x1152740`   **SHIFTED(+56)**

- 크기 494 → 482 B · 명령 136 → 135
- 상수 변화 13종:
    - `0x141152740`(5386872640) 0 → 3회
    - `0x1411527c7`(5386872775) 0 → 1회
    - `0x1411528ef`(5386873071) 0 → 1회
    - `0x141152900`(5386873088) 0 → 1회
    - `0x141152911`(5386873105) 0 → 1회
    - `0x141243b00`(5387860736) 3 → 0회
    - `0x141243b93`(5387860883) 1 → 0회
    - `0x141243cbe`(5387861182) 1 → 0회
    - `0x141243ccf`(5387861199) 1 → 0회
    - `0x141243ce0`(5387861216) 1 → 0회
    - `0x1444958a3`(5440624803) 3 → 0회
    - `0x144628753`(5442275155) 0 → 3회
    - `0x1ffffffffffffff8`(2305843009213693944) 1 → 0회

### game-ai\src\finish_race.rs — `0x1243cf0` → `0x1152930`   **SHIFTED(+6)**

- 크기 494 → 482 B · 명령 136 → 135
- 상수 변화 13종:
    - `0x141152930`(5386873136) 0 → 3회
    - `0x1411529b7`(5386873271) 0 → 1회
    - `0x141152adf`(5386873567) 0 → 1회
    - `0x141152af0`(5386873584) 0 → 1회
    - `0x141152b01`(5386873601) 0 → 1회
    - `0x141243cf0`(5387861232) 3 → 0회
    - `0x141243d83`(5387861379) 1 → 0회
    - `0x141243eae`(5387861678) 1 → 0회
    - `0x141243ebf`(5387861695) 1 → 0회
    - `0x141243ed0`(5387861712) 1 → 0회
    - `0x1444958a3`(5440624803) 3 → 0회
    - `0x144628753`(5442275155) 0 → 3회
    - `0x1ffffffffffffff8`(2305843009213693944) 1 → 0회

### game-ai\src\finish_race.rs — `0xfd5bb0` → `0x1086f90`   **SHIFTED(+44)**

- 크기 580 → 399 B · 명령 136 → 107
- 상수 변화 26종:
    - `0x28`(40) 0 → 3회
    - `0xa0`(160) 2 → 0회
    - `0x140fd5c38`(5385313336) 1 → 0회
    - `0x140fd5c58`(5385313368) 1 → 0회
    - `0x140fd5c82`(5385313410) 1 → 0회
    - `0x140fd5c88`(5385313416) 1 → 0회
    - `0x140fd5c8a`(5385313418) 2 → 0회
    - `0x140fd5cb2`(5385313458) 1 → 0회
    - `0x140fd5d50`(5385313616) 1 → 0회
    - `0x140fd5d80`(5385313664) 1 → 0회
    - `0x140fd5dd0`(5385313744) 2 → 0회
    - `0x140fd5dd2`(5385313746) 4 → 0회
    - `0x140fd5de1`(5385313761) 1 → 0회
    - `0x141087018`(5386039320) 0 → 1회
    - `0x141087095`(5386039445) 0 → 1회
    - `0x1410870b0`(5386039472) 0 → 1회
    - `0x141087100`(5386039552) 0 → 1회
    - `0x141087102`(5386039554) 0 → 3회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0xe8` 1 → 0회
    - `+0x108` 1 → 0회

### game-ai\src\finish_race.rs — `0x1008450` → `0x115de30`   **SHIFTED(+56)**

- 크기 2107 → 3031 B · 명령 486 → 672
- 상수 변화 88종:
    - `0x318`(792) 2 → 0회
    - `0x348`(840) 0 → 2회
    - `0x140f61320`(5384835872) 4 → 0회
    - `0x1410084c7`(5385520327) 1 → 0회
    - `0x1410084ee`(5385520366) 1 → 0회
    - `0x141008540`(5385520448) 1 → 0회
    - `0x141008560`(5385520480) 1 → 0회
    - `0x141008580`(5385520512) 2 → 0회
    - `0x141008590`(5385520528) 2 → 0회
    - `0x1410085f0`(5385520624) 1 → 0회
    - `0x141008610`(5385520656) 1 → 0회
    - `0x141008630`(5385520688) 1 → 0회
    - `0x141008744`(5385520964) 1 → 0회
    - `0x141008770`(5385521008) 1 → 0회
    - `0x141008823`(5385521187) 1 → 0회
    - `0x141008830`(5385521200) 1 → 0회
    - `0x1410088da`(5385521370) 1 → 0회
    - `0x1410088ef`(5385521391) 2 → 0회

### game-ai\src\finish_race.rs — `0x1008c90` → `0x115ea60`   **SHIFTED(+6)**

- 크기 2107 → 3031 B · 명령 486 → 672
- 상수 변화 88종:
    - `0x318`(792) 2 → 0회
    - `0x348`(840) 0 → 2회
    - `0x140f620d0`(5384839376) 4 → 0회
    - `0x141008d07`(5385522439) 1 → 0회
    - `0x141008d2e`(5385522478) 1 → 0회
    - `0x141008d80`(5385522560) 1 → 0회
    - `0x141008da0`(5385522592) 1 → 0회
    - `0x141008dc0`(5385522624) 2 → 0회
    - `0x141008dd0`(5385522640) 2 → 0회
    - `0x141008e30`(5385522736) 1 → 0회
    - `0x141008e50`(5385522768) 1 → 0회
    - `0x141008e70`(5385522800) 1 → 0회
    - `0x141008f84`(5385523076) 1 → 0회
    - `0x141008fb0`(5385523120) 1 → 0회
    - `0x141009063`(5385523299) 1 → 0회
    - `0x141009070`(5385523312) 1 → 0회
    - `0x14100911a`(5385523482) 1 → 0회
    - `0x14100912f`(5385523503) 2 → 0회

### game-ai\src\goal_data.rs — `0x102abd0` → `0x126c580`   **SHIFTED(+17)**

- 크기 971 → 971 B · 명령 256 → 256
- 상수 변화 52종:
    - `0x14102ac5e`(5385661534) 1 → 0회
    - `0x14102ac60`(5385661536) 1 → 0회
    - `0x14102ac9f`(5385661599) 1 → 0회
    - `0x14102aca3`(5385661603) 1 → 0회
    - `0x14102acd5`(5385661653) 1 → 0회
    - `0x14102acea`(5385661674) 1 → 0회
    - `0x14102ad6f`(5385661807) 1 → 0회
    - `0x14102ad72`(5385661810) 1 → 0회
    - `0x14102adbd`(5385661885) 1 → 0회
    - `0x14102adcd`(5385661901) 1 → 0회
    - `0x14102adfd`(5385661949) 3 → 0회
    - `0x14102ae20`(5385661984) 1 → 0회
    - `0x14102ae27`(5385661991) 1 → 0회
    - `0x14102ae2a`(5385661994) 3 → 0회
    - `0x14102aec8`(5385662152) 1 → 0회
    - `0x14102aeca`(5385662154) 1 → 0회
    - `0x14102af18`(5385662232) 1 → 0회
    - `0x14102af2a`(5385662250) 1 → 0회

### game-ai\src\goal_data.rs — `0x1045f20` → `0x1296b30`   **SHIFTED(local.rs+0, fight_check.rs-9, goal_data.rs+17)**

- 크기 717 → 717 B · 명령 182 → 182
- 상수 변화 64종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x14102abd0`(5385661392) 2 → 0회
    - `0x141045f59`(5385772889) 1 → 0회
    - `0x141045f6e`(5385772910) 1 → 0회
    - `0x141045fa2`(5385772962) 1 → 0회
    - `0x141045fac`(5385772972) 1 → 0회
    - `0x141045fdd`(5385773021) 2 → 0회
    - `0x141045fec`(5385773036) 1 → 0회
    - `0x141045ff0`(5385773040) 1 → 0회
    - `0x141045ff7`(5385773047) 1 → 0회
    - `0x141045ffe`(5385773054) 1 → 0회
    - `0x141046005`(5385773061) 1 → 0회
    - `0x14104600a`(5385773066) 4 → 0회
    - `0x14104600d`(5385773069) 1 → 0회
    - `0x141046053`(5385773139) 1 → 0회
    - `0x1410460e0`(5385773280) 6 → 0회
    - `0x1410460f7`(5385773303) 1 → 0회

### game-ai\src\goal_data.rs — `0x1048070` → `0x12abd90`   **SHIFTED(ai_utils.rs+29, goal_data.rs+1, map_def.rs+0, utils.rs+0)**

- 크기 920 → 920 B · 명령 235 → 235
- 상수 변화 46종:
    - `0x140f482d0`(5384733392) 1 → 0회
    - `0x140f59240`(5384802880) 0 → 1회
    - `0x1410481bf`(5385781695) 2 → 0회
    - `0x141048200`(5385781760) 1 → 0회
    - `0x14104820b`(5385781771) 1 → 0회
    - `0x141048227`(5385781799) 1 → 0회
    - `0x141048249`(5385781833) 1 → 0회
    - `0x141048251`(5385781841) 1 → 0회
    - `0x141048269`(5385781865) 1 → 0회
    - `0x1410482dc`(5385781980) 1 → 0회
    - `0x141048303`(5385782019) 2 → 0회
    - `0x141048311`(5385782033) 1 → 0회
    - `0x141048360`(5385782112) 5 → 0회
    - `0x141048374`(5385782132) 1 → 0회
    - `0x141048382`(5385782146) 1 → 0회
    - `0x141048395`(5385782165) 1 → 0회
    - `0x1410483ab`(5385782187) 1 → 0회
    - `0x1410483c1`(5385782209) 1 → 0회

### game-ai\src\goal_data.rs — `0x119e490` → `0x10ee3d0`   **SHIFTED(+1)**

- 크기 260 → 260 B · 명령 79 → 79
- 상수 변화 18종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140ffa090`(5385461904) 0 → 1회
    - `0x1410ee420`(5386462240) 0 → 2회
    - `0x1410ee471`(5386462321) 0 → 1회
    - `0x1410ee486`(5386462342) 0 → 1회
    - `0x1410ee4a9`(5386462377) 0 → 1회
    - `0x1410ee4c0`(5386462400) 0 → 1회
    - `0x1410ee4d2`(5386462418) 0 → 1회
    - `0x14119e4e0`(5387183328) 2 → 0회
    - `0x14119e531`(5387183409) 1 → 0회
    - `0x14119e546`(5387183430) 1 → 0회
    - `0x14119e569`(5387183465) 1 → 0회
    - `0x14119e580`(5387183488) 1 → 0회
    - `0x14119e592`(5387183506) 1 → 0회
    - `0x141b37fa0`(5397249952) 1 → 0회
    - `0x1444958a3`(5440624803) 2 → 0회
    - `0x144628753`(5442275155) 0 → 2회

### game-ai\src\goal_data.rs — `0x11ad9b0` → `0x10fae40`   **SHIFTED(ai_utils.rs+29, goal_data.rs+17, utils.rs+0)**

- 크기 2934 → 2934 B · 명령 680 → 680
- 상수 변화 130종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140f482d0`(5384733392) 1 → 0회
    - `0x140f59240`(5384802880) 0 → 1회
    - `0x140ff8d90`(5385457040) 0 → 2회
    - `0x141030590`(5385684368) 2 → 0회
    - `0x1410c94e0`(5386310880) 0 → 1회
    - `0x1410faedf`(5386514143) 0 → 1회
    - `0x1410faee1`(5386514145) 0 → 1회
    - `0x1410faf39`(5386514233) 0 → 1회
    - `0x1410fafe0`(5386514400) 0 → 1회
    - `0x1410fafea`(5386514410) 0 → 2회
    - `0x1410fb013`(5386514451) 0 → 1회
    - `0x1410fb070`(5386514544) 0 → 1회
    - `0x1410fb075`(5386514549) 0 → 1회
    - `0x1410fb0c6`(5386514630) 0 → 1회
    - `0x1410fb0dd`(5386514653) 0 → 1회
    - `0x1410fb1f6`(5386514934) 0 → 1회

### game-ai\src\goal_data.rs — `0x10461f0` → `0x1296e00`   **SHIFTED(goal_data.rs+17, utils.rs+0)**

- 크기 2367 → 2323 B · 명령 553 → 546
- 상수 변화 118종:
    - `0x140f1b3a0`(5384549280) 1 → 0회
    - `0x140f59ae0`(5384805088) 1 → 0회
    - `0x140ff8d90`(5385457040) 0 → 3회
    - `0x14102afa0`(5385662368) 1 → 0회
    - `0x141030590`(5385684368) 3 → 0회
    - `0x1410463b0`(5385774000) 1 → 0회
    - `0x1410463b4`(5385774004) 1 → 0회
    - `0x1410463f3`(5385774067) 1 → 0회
    - `0x1410463f7`(5385774071) 1 → 0회
    - `0x14104640f`(5385774095) 1 → 0회
    - `0x141046438`(5385774136) 1 → 0회
    - `0x141046450`(5385774160) 1 → 0회
    - `0x141046474`(5385774196) 2 → 0회
    - `0x1410464a0`(5385774240) 1 → 0회
    - `0x141046500`(5385774336) 1 → 0회
    - `0x141046507`(5385774343) 2 → 0회
    - `0x141046528`(5385774376) 3 → 0회
    - `0x141046590`(5385774480) 2 → 0회

### game-ai\src\hit_window.rs — `0x10a9100` → `0x10a6200`   **SHIFTED(-2)**

- 크기 2372 → 2372 B · 명령 630 → 630
- 상수 변화 86종:
    - `0x1410a6227`(5386166823) 0 → 1회
    - `0x1410a6242`(5386166850) 0 → 1회
    - `0x1410a6311`(5386167057) 0 → 2회
    - `0x1410a6351`(5386167121) 0 → 1회
    - `0x1410a6420`(5386167328) 0 → 1회
    - `0x1410a6492`(5386167442) 0 → 1회
    - `0x1410a64a8`(5386167464) 0 → 1회
    - `0x1410a64fa`(5386167546) 0 → 1회
    - `0x1410a6500`(5386167552) 0 → 1회
    - `0x1410a650e`(5386167566) 0 → 1회
    - `0x1410a6520`(5386167584) 0 → 1회
    - `0x1410a659c`(5386167708) 0 → 1회
    - `0x1410a65f0`(5386167792) 0 → 1회
    - `0x1410a663f`(5386167871) 0 → 1회
    - `0x1410a6676`(5386167926) 0 → 1회
    - `0x1410a66a4`(5386167972) 0 → 1회
    - `0x1410a671f`(5386168095) 0 → 1회
    - `0x1410a676a`(5386168170) 0 → 1회

### game-ai\src\lane_economy.rs — `0x1039b90` → `0x1295b40`   **SHIFTED(+121)**

- 크기 407 → 407 B · 명령 121 → 121
- 상수 변화 30종:
    - `0x141039ba7`(5385722791) 1 → 0회
    - `0x141039be8`(5385722856) 1 → 0회
    - `0x141039bff`(5385722879) 1 → 0회
    - `0x141039c5b`(5385722971) 1 → 0회
    - `0x141039c65`(5385722981) 1 → 0회
    - `0x141039c67`(5385722983) 2 → 0회
    - `0x141039ca0`(5385723040) 1 → 0회
    - `0x141039caa`(5385723050) 1 → 0회
    - `0x141039cda`(5385723098) 1 → 0회
    - `0x141039ce2`(5385723106) 1 → 0회
    - `0x141039cf2`(5385723122) 3 → 0회
    - `0x141039cfd`(5385723133) 1 → 0회
    - `0x141039d0b`(5385723147) 1 → 0회
    - `0x141039d19`(5385723161) 1 → 0회
    - `0x141295b57`(5388196695) 0 → 1회
    - `0x141295b98`(5388196760) 0 → 1회
    - `0x141295baf`(5388196783) 0 → 1회
    - `0x141295c0b`(5388196875) 0 → 1회

### game-ai\src\lane_economy.rs — `0x1039d30` → `0x1295ce0`   **SHIFTED(+121)**

- 크기 505 → 505 B · 명령 142 → 142
- 상수 변화 34종:
    - `0x140f50650`(5384767056) 0 → 1회
    - `0x14102f320`(5385679648) 1 → 0회
    - `0x141039dad`(5385723309) 1 → 0회
    - `0x141039daf`(5385723311) 1 → 0회
    - `0x141039dd0`(5385723344) 1 → 0회
    - `0x141039e66`(5385723494) 1 → 0회
    - `0x141039e87`(5385723527) 1 → 0회
    - `0x141039ea1`(5385723553) 1 → 0회
    - `0x141039edf`(5385723615) 1 → 0회
    - `0x141039ee5`(5385723621) 1 → 0회
    - `0x141039eef`(5385723631) 1 → 0회
    - `0x141039efc`(5385723644) 1 → 0회
    - `0x141039eff`(5385723647) 3 → 0회
    - `0x141039f0d`(5385723661) 1 → 0회
    - `0x141039f1b`(5385723675) 1 → 0회
    - `0x1410cbe20`(5386321440) 0 → 1회
    - `0x141183090`(5387071632) 1 → 0회
    - `0x141295d5d`(5388197213) 0 → 1회

### game-ai\src\lib.rs — `0x10a85e0` → `0x126c230`   **SHIFTED(lib.rs+85, blackboard.rs-2)**

- 크기 410 → 410 B · 명령 107 → 107
- 상수 변화 20종:
    - `0x1410a8640`(5386176064) 2 → 0회
    - `0x1410a8647`(5386176071) 1 → 0회
    - `0x1410a8650`(5386176080) 1 → 0회
    - `0x1410a86a0`(5386176160) 1 → 0회
    - `0x1410a86dc`(5386176220) 1 → 0회
    - `0x1410a873b`(5386176315) 2 → 0회
    - `0x1410a873d`(5386176317) 1 → 0회
    - `0x1410a874e`(5386176334) 1 → 0회
    - `0x1410a8764`(5386176356) 1 → 0회
    - `0x14126c290`(5388026512) 0 → 2회
    - `0x14126c297`(5388026519) 0 → 1회
    - `0x14126c2a0`(5388026528) 0 → 1회
    - `0x14126c2f0`(5388026608) 0 → 1회
    - `0x14126c32c`(5388026668) 0 → 1회
    - `0x14126c38b`(5388026763) 0 → 2회
    - `0x14126c38d`(5388026765) 0 → 1회
    - `0x14126c39e`(5388026782) 0 → 1회
    - `0x14126c3b4`(5388026804) 0 → 1회

### game-ai\src\lib.rs — `0x10b2d30` → `0x1282630`   **SHIFTED(+43)**

- 크기 2254 → 2254 B · 명령 574 → 574
- 상수 변화 68종:
    - `0x140f4a840`(5384742976) 1 → 0회
    - `0x1410b2e20`(5386219040) 3 → 0회
    - `0x1410b2e6d`(5386219117) 3 → 0회
    - `0x1410b2eba`(5386219194) 3 → 0회
    - `0x1410b2f07`(5386219271) 3 → 0회
    - `0x1410b2f54`(5386219348) 3 → 0회
    - `0x1410b2f5e`(5386219358) 1 → 0회
    - `0x1410b2fae`(5386219438) 3 → 0회
    - `0x1410b3007`(5386219527) 3 → 0회
    - `0x1410b3060`(5386219616) 3 → 0회
    - `0x1410b30b5`(5386219701) 3 → 0회
    - `0x1410b310a`(5386219786) 9 → 0회
    - `0x1410b3114`(5386219796) 6 → 0회
    - `0x1410b3120`(5386219808) 1 → 0회
    - `0x1410b3145`(5386219845) 2 → 0회
    - `0x1410b315d`(5386219869) 1 → 0회
    - `0x1410b31d0`(5386219984) 5 → 0회
    - `0x1410b31d8`(5386219992) 1 → 0회

### game-ai\src\path_finder.rs — `0x104e000` → `0x1174360`   **SHIFTED(+2)**

- 크기 2399 → 2399 B · 명령 568 → 568
- 상수 변화 74종:
    - `0x140f82860`(5384972384) 0 → 1회
    - `0x14104e054`(5385805908) 1 → 0회
    - `0x14104e059`(5385805913) 1 → 0회
    - `0x14104e0e0`(5385806048) 1 → 0회
    - `0x14104e129`(5385806121) 2 → 0회
    - `0x14104e2aa`(5385806506) 1 → 0회
    - `0x14104e2e1`(5385806561) 1 → 0회
    - `0x14104e31b`(5385806619) 2 → 0회
    - `0x14104e405`(5385806853) 1 → 0회
    - `0x14104e437`(5385806903) 2 → 0회
    - `0x14104e513`(5385807123) 1 → 0회
    - `0x14104e520`(5385807136) 1 → 0회
    - `0x14104e546`(5385807174) 1 → 0회
    - `0x14104e54a`(5385807178) 3 → 0회
    - `0x14104e5b5`(5385807285) 2 → 0회
    - `0x14104e5ca`(5385807306) 2 → 0회
    - `0x14104e624`(5385807396) 1 → 0회
    - `0x14104e67f`(5385807487) 1 → 0회

### game-ai\src\path_finder.rs — `0x1050260` → `0x1177e20`   **SHIFTED(+2)**

- 크기 2202 → 2202 B · 명령 538 → 538
- 상수 변화 76종:
    - `0x140f82860`(5384972384) 0 → 1회
    - `0x1410502ba`(5385814714) 1 → 0회
    - `0x1410502c4`(5385814724) 1 → 0회
    - `0x14105034d`(5385814861) 1 → 0회
    - `0x14105037a`(5385814906) 2 → 0회
    - `0x1410504e6`(5385815270) 1 → 0회
    - `0x141050510`(5385815312) 1 → 0회
    - `0x141050534`(5385815348) 1 → 0회
    - `0x14105053d`(5385815357) 2 → 0회
    - `0x1410505fb`(5385815547) 1 → 0회
    - `0x141050631`(5385815601) 1 → 0회
    - `0x141050703`(5385815811) 1 → 0회
    - `0x141050710`(5385815824) 1 → 0회
    - `0x141050736`(5385815862) 1 → 0회
    - `0x14105073a`(5385815866) 3 → 0회
    - `0x1410507a6`(5385815974) 2 → 0회
    - `0x1410507bb`(5385815995) 2 → 0회
    - `0x1410507f7`(5385816055) 1 → 0회

### game-ai\src\path_finder.rs — `0x1088dc0` → `0x1195050`   **SHIFTED(+14)**

- 크기 402 → 402 B · 명령 112 → 112
- 상수 변화 22종:
    - `0x140ffab30`(5385464624) 0 → 1회
    - `0x141088e10`(5386046992) 1 → 0회
    - `0x141088e66`(5386047078) 1 → 0회
    - `0x141088e8d`(5386047117) 2 → 0회
    - `0x141088e92`(5386047122) 3 → 0회
    - `0x141088ea2`(5386047138) 1 → 0회
    - `0x141088ec0`(5386047168) 2 → 0회
    - `0x141088ecc`(5386047180) 1 → 0회
    - `0x141088f22`(5386047266) 1 → 0회
    - `0x141088f3a`(5386047290) 1 → 0회
    - `0x1411950a0`(5387145376) 0 → 1회
    - `0x1411950f6`(5387145462) 0 → 1회
    - `0x14119511d`(5387145501) 0 → 2회
    - `0x141195122`(5387145506) 0 → 3회
    - `0x141195132`(5387145522) 0 → 1회
    - `0x141195150`(5387145552) 0 → 2회
    - `0x14119515c`(5387145564) 0 → 1회
    - `0x1411951b2`(5387145650) 0 → 1회

### game-ai\src\path_finder.rs — `0x108eab0` → `0x10122d0`   **SHIFTED(+69)**

- 크기 549 → 549 B · 명령 153 → 153
- 상수 변화 20종:
    - `0x14101231f`(5385560863) 0 → 1회
    - `0x14101239e`(5385560990) 0 → 1회
    - `0x1410123eb`(5385561067) 0 → 1회
    - `0x141012438`(5385561144) 0 → 1회
    - `0x141012481`(5385561217) 0 → 1회
    - `0x1410124cf`(5385561295) 0 → 6회
    - `0x1410124d1`(5385561297) 0 → 5회
    - `0x1410124d9`(5385561305) 0 → 1회
    - `0x1410124dd`(5385561309) 0 → 1회
    - `0x14108eaff`(5386070783) 1 → 0회
    - `0x14108eb7e`(5386070910) 1 → 0회
    - `0x14108ebcb`(5386070987) 1 → 0회
    - `0x14108ec18`(5386071064) 1 → 0회
    - `0x14108ec61`(5386071137) 1 → 0회
    - `0x14108ecaf`(5386071215) 6 → 0회
    - `0x14108ecb1`(5386071217) 5 → 0회
    - `0x14108ecb9`(5386071225) 1 → 0회
    - `0x14108ecbd`(5386071229) 1 → 0회

### game-ai\src\path_finder.rs — `0x108f150` → `0x119f510`   **SHIFTED(+69)**

- 크기 1007 → 1007 B · 명령 265 → 265
- 상수 변화 44종:
    - `0x14108ed70`(5386071408) 1 → 0회
    - `0x14108f1ed`(5386072557) 5 → 0회
    - `0x14108f22a`(5386072618) 1 → 0회
    - `0x14108f251`(5386072657) 1 → 0회
    - `0x14108f260`(5386072672) 1 → 0회
    - `0x14108f2e3`(5386072803) 1 → 0회
    - `0x14108f2ef`(5386072815) 1 → 0회
    - `0x14108f340`(5386072896) 2 → 0회
    - `0x14108f34f`(5386072911) 1 → 0회
    - `0x14108f3c5`(5386073029) 1 → 0회
    - `0x14108f3f0`(5386073072) 2 → 0회
    - `0x14108f3fd`(5386073085) 1 → 0회
    - `0x14108f452`(5386073170) 1 → 0회
    - `0x14108f460`(5386073184) 3 → 0회
    - `0x14108f46c`(5386073196) 1 → 0회
    - `0x14108f4c5`(5386073285) 3 → 0회
    - `0x14108f4c7`(5386073287) 5 → 0회
    - `0x14108f4da`(5386073306) 1 → 0회

### game-ai\src\path_finder.rs — `0x10900d0` → `0x11a0480`   **SHIFTED(+69)**

- 크기 1536 → 1536 B · 명령 322 → 322
- 상수 변화 38종:
    - `0x140f85d90`(5384986000) 0 → 3회
    - `0x140ff43d0`(5385438160) 0 → 1회
    - `0x140ff4da0`(5385440672) 0 → 2회
    - `0x14108f150`(5386072400) 1 → 0회
    - `0x141090220`(5386076704) 1 → 0회
    - `0x141090227`(5386076711) 5 → 0회
    - `0x141090329`(5386076969) 1 → 0회
    - `0x14109041b`(5386077211) 2 → 0회
    - `0x141090468`(5386077288) 1 → 0회
    - `0x141090557`(5386077527) 2 → 0회
    - `0x141090562`(5386077538) 1 → 0회
    - `0x1410905c0`(5386077632) 2 → 0회
    - `0x14109061b`(5386077723) 1 → 0회
    - `0x14109062e`(5386077742) 1 → 0회
    - `0x141090640`(5386077760) 1 → 0회
    - `0x14109069b`(5386077851) 1 → 0회
    - `0x1410906a6`(5386077862) 5 → 0회
    - `0x1410906ba`(5386077882) 1 → 0회

### game-ai\src\path_finder.rs — `0x11b67a0` → `0x10dc880`   **SHIFTED(+69)**

- 크기 464 → 464 B · 명령 120 → 120
- 상수 변화 22종:
    - `0x14108f150`(5386072400) 1 → 0회
    - `0x1410900d0`(5386076368) 1 → 0회
    - `0x1410dc8fa`(5386389754) 0 → 3회
    - `0x1410dc940`(5386389824) 0 → 2회
    - `0x1410dc949`(5386389833) 0 → 1회
    - `0x1410dc9a6`(5386389926) 0 → 4회
    - `0x1410dc9f0`(5386390000) 0 → 1회
    - `0x1410dca1f`(5386390047) 0 → 1회
    - `0x1410dca26`(5386390054) 0 → 2회
    - `0x1410dca37`(5386390071) 0 → 1회
    - `0x14119f510`(5387187472) 0 → 1회
    - `0x1411a0480`(5387191424) 0 → 1회
    - `0x1411b681a`(5387282458) 3 → 0회
    - `0x1411b6860`(5387282528) 2 → 0회
    - `0x1411b6869`(5387282537) 1 → 0회
    - `0x1411b68c6`(5387282630) 4 → 0회
    - `0x1411b6910`(5387282704) 1 → 0회
    - `0x1411b693f`(5387282751) 1 → 0회

### game-ai\src\path_finder.rs — `0x1245430` → `0xf46950`   **SHIFTED(+69)**

- 크기 2166 → 2166 B · 명령 559 → 559
- 상수 변화 74종:
    - `0x140f469c7`(5384726983) 0 → 3회
    - `0x140f46a10`(5384727056) 0 → 2회
    - `0x140f46a19`(5384727065) 0 → 1회
    - `0x140f46a6c`(5384727148) 0 → 1회
    - `0x140f46a76`(5384727158) 0 → 2회
    - `0x140f46a79`(5384727161) 0 → 2회
    - `0x140f46b31`(5384727345) 0 → 1회
    - `0x140f46b51`(5384727377) 0 → 7회
    - `0x140f46ba8`(5384727464) 0 → 1회
    - `0x140f46bb3`(5384727475) 0 → 1회
    - `0x140f46bd6`(5384727510) 0 → 2회
    - `0x140f46c07`(5384727559) 0 → 3회
    - `0x140f46c0a`(5384727562) 0 → 3회
    - `0x140f46c81`(5384727681) 0 → 1회
    - `0x140f46d0d`(5384727821) 0 → 2회
    - `0x140f46d72`(5384727922) 0 → 1회
    - `0x140f46dff`(5384728063) 0 → 1회
    - `0x140f46e73`(5384728179) 0 → 1회

### game-ai\src\path_finder.rs — `0x12736e0` → `0xfe52f0`   **SHIFTED(local.rs+0, path_finder.rs+74)**

- 크기 523 → 523 B · 명령 114 → 114
- 상수 변화 22종:
    - `0x140fe53bb`(5385376699) 0 → 5회
    - `0x140fe5449`(5385376841) 0 → 1회
    - `0x140fe544e`(5385376846) 0 → 1회
    - `0x140fe548f`(5385376911) 0 → 1회
    - `0x140fe54c9`(5385376969) 0 → 1회
    - `0x140fe54d7`(5385376983) 0 → 1회
    - `0x140fe54e5`(5385376997) 0 → 1회
    - `0x1412737ab`(5388056491) 5 → 0회
    - `0x141273839`(5388056633) 1 → 0회
    - `0x14127383e`(5388056638) 1 → 0회
    - `0x14127387f`(5388056703) 1 → 0회
    - `0x1412738b9`(5388056761) 1 → 0회
    - `0x1412738c7`(5388056775) 1 → 0회
    - `0x1412738d5`(5388056789) 1 → 0회
    - `0x144492083`(5440610435) 2 → 0회
    - `0x144495740`(5440624448) 1 → 0회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회

### game-ai\src\path_finder.rs — `0x1273920` → `0xfe5530`   **SHIFTED(local.rs+0, path_finder.rs+74)**

- 크기 478 → 478 B · 명령 104 → 104
- 상수 변화 22종:
    - `0x140fe5611`(5385377297) 0 → 5회
    - `0x140fe56ab`(5385377451) 0 → 1회
    - `0x140fe56ad`(5385377453) 0 → 1회
    - `0x140fe56d8`(5385377496) 0 → 1회
    - `0x140fe56dc`(5385377500) 0 → 1회
    - `0x140fe56ea`(5385377514) 0 → 1회
    - `0x140fe56f8`(5385377528) 0 → 1회
    - `0x141273a01`(5388057089) 5 → 0회
    - `0x141273a9b`(5388057243) 1 → 0회
    - `0x141273a9d`(5388057245) 1 → 0회
    - `0x141273ac8`(5388057288) 1 → 0회
    - `0x141273acc`(5388057292) 1 → 0회
    - `0x141273ada`(5388057306) 1 → 0회
    - `0x141273ae8`(5388057320) 1 → 0회
    - `0x144492083`(5440610435) 2 → 0회
    - `0x144495740`(5440624448) 1 → 0회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회

### game-ai\src\path_finder.rs — `0x1273b30` → `0xfe5740`   **SHIFTED(local.rs+0, path_finder.rs+74)**

- 크기 453 → 453 B · 명령 104 → 104
- 상수 변화 22종:
    - `0x140fe5817`(5385377815) 0 → 5회
    - `0x140fe58a5`(5385377957) 0 → 1회
    - `0x140fe58a7`(5385377959) 0 → 1회
    - `0x140fe58d2`(5385378002) 0 → 1회
    - `0x140fe58d6`(5385378006) 0 → 1회
    - `0x140fe58e4`(5385378020) 0 → 1회
    - `0x140fe58f2`(5385378034) 0 → 1회
    - `0x141273c07`(5388057607) 5 → 0회
    - `0x141273c95`(5388057749) 1 → 0회
    - `0x141273c97`(5388057751) 1 → 0회
    - `0x141273cc2`(5388057794) 1 → 0회
    - `0x141273cc6`(5388057798) 1 → 0회
    - `0x141273cd4`(5388057812) 1 → 0회
    - `0x141273ce2`(5388057826) 1 → 0회
    - `0x144492083`(5440610435) 2 → 0회
    - `0x144495740`(5440624448) 1 → 0회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회

### game-ai\src\path_finder.rs — `0x1273d30` → `0xfe5940`   **SHIFTED(local.rs+0, path_finder.rs+74)**

- 크기 662 → 662 B · 명령 137 → 137
- 상수 변화 16종:
    - `0x140fe5a6b`(5385378411) 0 → 1회
    - `0x140fe5a79`(5385378425) 0 → 5회
    - `0x140fe5b64`(5385378660) 0 → 1회
    - `0x140fe5bb5`(5385378741) 0 → 1회
    - `0x140fe5bc3`(5385378755) 0 → 1회
    - `0x141273e5b`(5388058203) 1 → 0회
    - `0x141273e69`(5388058217) 5 → 0회
    - `0x141273f54`(5388058452) 1 → 0회
    - `0x141273fa5`(5388058533) 1 → 0회
    - `0x141273fb3`(5388058547) 1 → 0회
    - `0x144495740`(5440624448) 1 → 0회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회
    - `0x1446285f0`(5442274800) 0 → 1회
    - `0x144628753`(5442275155) 0 → 1회
    - `0x1447573d0`(5443515344) 0 → 1회

### game-ai\src\path_finder.rs — `0x1274520` → `0xfe6130`   **SHIFTED(local.rs+0, path_finder.rs+74)**

- 크기 1476 → 1476 B · 명령 248 → 248
- 상수 변화 20종:
    - `0x140fe6205`(5385380357) 0 → 5회
    - `0x140fe62a5`(5385380517) 0 → 2회
    - `0x140fe64a2`(5385381026) 0 → 1회
    - `0x140fe66c2`(5385381570) 0 → 1회
    - `0x140fe66d0`(5385381584) 0 → 1회
    - `0x140fe66de`(5385381598) 0 → 1회
    - `0x1412745f5`(5388060149) 5 → 0회
    - `0x141274695`(5388060309) 2 → 0회
    - `0x141274892`(5388060818) 1 → 0회
    - `0x141274ab2`(5388061362) 1 → 0회
    - `0x141274ac0`(5388061376) 1 → 0회
    - `0x141274ace`(5388061390) 1 → 0회
    - `0x144492083`(5440610435) 2 → 0회
    - `0x144495740`(5440624448) 1 → 0회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회
    - `0x144624f33`(5442260787) 0 → 2회
    - `0x1446285f0`(5442274800) 0 → 1회

### game-ai\src\path_finder.rs — `0x1274b30` → `0xfe6740`   **SHIFTED(local.rs+0, path_finder.rs+74)**

- 크기 390 → 390 B · 명령 88 → 88
- 상수 변화 16종:
    - `0x140fe67f6`(5385381878) 0 → 5회
    - `0x140fe6886`(5385382022) 0 → 1회
    - `0x140fe6897`(5385382039) 0 → 1회
    - `0x140fe68a5`(5385382053) 0 → 1회
    - `0x140fe68b3`(5385382067) 0 → 1회
    - `0x141274be6`(5388061670) 5 → 0회
    - `0x141274c76`(5388061814) 1 → 0회
    - `0x141274c87`(5388061831) 1 → 0회
    - `0x141274c95`(5388061845) 1 → 0회
    - `0x141274ca3`(5388061859) 1 → 0회
    - `0x144495740`(5440624448) 1 → 0회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회
    - `0x1446285f0`(5442274800) 0 → 1회
    - `0x144628753`(5442275155) 0 → 1회
    - `0x1447573d0`(5443515344) 0 → 1회

### game-ai\src\path_finder.rs — `0x1274ce0` → `0xfe68f0`   **SHIFTED(local.rs+0, path_finder.rs+74)**

- 크기 385 → 385 B · 명령 84 → 84
- 상수 변화 16종:
    - `0x140fe699d`(5385382301) 0 → 4회
    - `0x140fe6a25`(5385382437) 0 → 1회
    - `0x140fe6a42`(5385382466) 0 → 1회
    - `0x140fe6a50`(5385382480) 0 → 1회
    - `0x140fe6a5e`(5385382494) 0 → 1회
    - `0x141274d8d`(5388062093) 4 → 0회
    - `0x141274e15`(5388062229) 1 → 0회
    - `0x141274e32`(5388062258) 1 → 0회
    - `0x141274e40`(5388062272) 1 → 0회
    - `0x141274e4e`(5388062286) 1 → 0회
    - `0x144495740`(5440624448) 1 → 0회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회
    - `0x1446285f0`(5442274800) 0 → 1회
    - `0x144628753`(5442275155) 0 → 1회
    - `0x1447573d0`(5443515344) 0 → 1회

### game-ai\src\path_finder.rs — `0x1275070` → `0xfe6c80`   **SHIFTED(local.rs+0, path_finder.rs+74)**

- 크기 465 → 465 B · 명령 98 → 98
- 상수 변화 16종:
    - `0x140fe6d2d`(5385383213) 0 → 4회
    - `0x140fe6db5`(5385383349) 0 → 1회
    - `0x140fe6e22`(5385383458) 0 → 1회
    - `0x140fe6e30`(5385383472) 0 → 1회
    - `0x140fe6e3e`(5385383486) 0 → 1회
    - `0x14127511d`(5388063005) 4 → 0회
    - `0x1412751a5`(5388063141) 1 → 0회
    - `0x141275212`(5388063250) 1 → 0회
    - `0x141275220`(5388063264) 1 → 0회
    - `0x14127522e`(5388063278) 1 → 0회
    - `0x144495740`(5440624448) 1 → 0회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회
    - `0x1446285f0`(5442274800) 0 → 1회
    - `0x144628753`(5442275155) 0 → 1회
    - `0x1447573d0`(5443515344) 0 → 1회

### game-ai\src\path_finder.rs — `0x1275450` → `0xfe7060`   **SHIFTED(local.rs+0, path_finder.rs+74)**

- 크기 875 → 875 B · 명령 163 → 163
- 상수 변화 18종:
    - `0x140fe7117`(5385384215) 0 → 4회
    - `0x140fe719f`(5385384351) 0 → 1회
    - `0x140fe739c`(5385384860) 0 → 1회
    - `0x140fe73aa`(5385384874) 0 → 1회
    - `0x140fe73b8`(5385384888) 0 → 1회
    - `0x141275507`(5388064007) 4 → 0회
    - `0x14127558f`(5388064143) 1 → 0회
    - `0x14127578c`(5388064652) 1 → 0회
    - `0x14127579a`(5388064666) 1 → 0회
    - `0x1412757a8`(5388064680) 1 → 0회
    - `0x144492083`(5440610435) 1 → 0회
    - `0x144495740`(5440624448) 1 → 0회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회
    - `0x144624f33`(5442260787) 0 → 1회
    - `0x1446285f0`(5442274800) 0 → 1회
    - `0x144628753`(5442275155) 0 → 1회
    - `0x1447573d0`(5443515344) 0 → 1회

### game-ai\src\path_finder.rs — `0x12757f0` → `0xfe7400`   **SHIFTED(local.rs+0, path_finder.rs+74)**

- 크기 394 → 394 B · 명령 87 → 87
- 상수 변화 18종:
    - `0x140fe74b0`(5385385136) 0 → 4회
    - `0x140fe7537`(5385385271) 0 → 1회
    - `0x140fe7558`(5385385304) 0 → 1회
    - `0x140fe7566`(5385385318) 0 → 1회
    - `0x140fe7574`(5385385332) 0 → 1회
    - `0x1412758a0`(5388064928) 4 → 0회
    - `0x141275927`(5388065063) 1 → 0회
    - `0x141275948`(5388065096) 1 → 0회
    - `0x141275956`(5388065110) 1 → 0회
    - `0x141275964`(5388065124) 1 → 0회
    - `0x144492083`(5440610435) 1 → 0회
    - `0x144495740`(5440624448) 1 → 0회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회
    - `0x144624f33`(5442260787) 0 → 1회
    - `0x1446285f0`(5442274800) 0 → 1회
    - `0x144628753`(5442275155) 0 → 1회
    - `0x1447573d0`(5443515344) 0 → 1회

### game-ai\src\path_finder.rs — `0x12759a0` → `0xfe75b0`   **SHIFTED(local.rs+0, path_finder.rs+74)**

- 크기 401 → 401 B · 명령 87 → 87
- 상수 변화 18종:
    - `0x140fe7660`(5385385568) 0 → 4회
    - `0x140fe76e7`(5385385703) 0 → 1회
    - `0x140fe770f`(5385385743) 0 → 1회
    - `0x140fe771d`(5385385757) 0 → 1회
    - `0x140fe772b`(5385385771) 0 → 1회
    - `0x141275a50`(5388065360) 4 → 0회
    - `0x141275ad7`(5388065495) 1 → 0회
    - `0x141275aff`(5388065535) 1 → 0회
    - `0x141275b0d`(5388065549) 1 → 0회
    - `0x141275b1b`(5388065563) 1 → 0회
    - `0x144492083`(5440610435) 1 → 0회
    - `0x144495740`(5440624448) 1 → 0회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회
    - `0x144624f33`(5442260787) 0 → 1회
    - `0x1446285f0`(5442274800) 0 → 1회
    - `0x144628753`(5442275155) 0 → 1회
    - `0x1447573d0`(5443515344) 0 → 1회

### game-ai\src\path_finder.rs — `0x1275b60` → `0xfe7770`   **SHIFTED(local.rs+0, path_finder.rs+74)**

- 크기 390 → 390 B · 명령 86 → 86
- 상수 변화 18종:
    - `0x140fe7820`(5385386016) 0 → 4회
    - `0x140fe78a7`(5385386151) 0 → 1회
    - `0x140fe78c4`(5385386180) 0 → 1회
    - `0x140fe78d2`(5385386194) 0 → 1회
    - `0x140fe78e0`(5385386208) 0 → 1회
    - `0x141275c10`(5388065808) 4 → 0회
    - `0x141275c97`(5388065943) 1 → 0회
    - `0x141275cb4`(5388065972) 1 → 0회
    - `0x141275cc2`(5388065986) 1 → 0회
    - `0x141275cd0`(5388066000) 1 → 0회
    - `0x144492083`(5440610435) 1 → 0회
    - `0x144495740`(5440624448) 1 → 0회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회
    - `0x144624f33`(5442260787) 0 → 1회
    - `0x1446285f0`(5442274800) 0 → 1회
    - `0x144628753`(5442275155) 0 → 1회
    - `0x1447573d0`(5443515344) 0 → 1회

### game-ai\src\path_finder.rs — `0x128c9b0` → `0xff2aa0`   **SHIFTED(local.rs+0, path_finder.rs+69)**

- 크기 286 → 286 B · 명령 73 → 73
- 상수 변화 18종:
    - `0x140ff2b7a`(5385431930) 0 → 2회
    - `0x140ff2b7c`(5385431932) 0 → 1회
    - `0x140ff2b8f`(5385431951) 0 → 1회
    - `0x140ff2b9d`(5385431965) 0 → 1회
    - `0x140ff2bab`(5385431979) 0 → 1회
    - `0x14128ca8a`(5388159626) 2 → 0회
    - `0x14128ca8c`(5388159628) 1 → 0회
    - `0x14128ca9f`(5388159647) 1 → 0회
    - `0x14128caad`(5388159661) 1 → 0회
    - `0x14128cabb`(5388159675) 1 → 0회
    - `0x144492083`(5440610435) 2 → 0회
    - `0x144495740`(5440624448) 1 → 0회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회
    - `0x144624f33`(5442260787) 0 → 2회
    - `0x1446285f0`(5442274800) 0 → 1회
    - `0x144628753`(5442275155) 0 → 1회
    - `0x1447573d0`(5443515344) 0 → 1회

### game-ai\src\path_finder.rs — `0x128cb00` → `0xff2bf0`   **SHIFTED(local.rs+0, path_finder.rs+69)**

- 크기 871 → 871 B · 명령 190 → 190
- 상수 변화 30종:
    - `0x140ff2c57`(5385432151) 0 → 1회
    - `0x140ff2c5b`(5385432155) 0 → 1회
    - `0x140ff2cb0`(5385432240) 0 → 1회
    - `0x140ff2cc2`(5385432258) 0 → 1회
    - `0x140ff2cd0`(5385432272) 0 → 1회
    - `0x140ff2d2f`(5385432367) 0 → 3회
    - `0x140ff2f03`(5385432835) 0 → 26회
    - `0x140ff2f05`(5385432837) 0 → 1회
    - `0x140ff2f25`(5385432869) 0 → 1회
    - `0x140ff2f33`(5385432883) 0 → 1회
    - `0x140ff2f41`(5385432897) 0 → 1회
    - `0x14128cb67`(5388159847) 1 → 0회
    - `0x14128cb6b`(5388159851) 1 → 0회
    - `0x14128cbc0`(5388159936) 1 → 0회
    - `0x14128cbd2`(5388159954) 1 → 0회
    - `0x14128cbe0`(5388159968) 1 → 0회
    - `0x14128cc3f`(5388160063) 3 → 0회
    - `0x14128ce13`(5388160531) 26 → 0회

### game-ai\src\path_finder.rs — `0x128f8d0` → `0xff4ff0`   **SHIFTED(local.rs+0, path_finder.rs+14)**

- 크기 2150 → 2150 B · 명령 547 → 547
- 상수 변화 118종:
    - `0x140ff5087`(5385441415) 0 → 2회
    - `0x140ff50ca`(5385441482) 0 → 2회
    - `0x140ff50e0`(5385441504) 0 → 5회
    - `0x140ff5153`(5385441619) 0 → 1회
    - `0x140ff5163`(5385441635) 0 → 2회
    - `0x140ff5195`(5385441685) 0 → 1회
    - `0x140ff519a`(5385441690) 0 → 1회
    - `0x140ff51c0`(5385441728) 0 → 9회
    - `0x140ff51ce`(5385441742) 0 → 1회
    - `0x140ff5238`(5385441848) 0 → 1회
    - `0x140ff5247`(5385441863) 0 → 1회
    - `0x140ff5254`(5385441876) 0 → 2회
    - `0x140ff52a0`(5385441952) 0 → 2회
    - `0x140ff52ac`(5385441964) 0 → 1회
    - `0x140ff52e6`(5385442022) 0 → 3회
    - `0x140ff52ec`(5385442028) 0 → 1회
    - `0x140ff52f4`(5385442036) 0 → 1회
    - `0x140ff5372`(5385442162) 0 → 1회

### game-ai\src\path_finder.rs — `0x104e9a0` → `0x1174d00`   **SHIFTED(+2)**

- 크기 2103 → 2100 B · 명령 529 → 528
- 상수 변화 84종:
    - `0xe8`(232) 2 → 0회
    - `0xf8`(248) 0 → 2회
    - `0x140f49930`(5384739120) 0 → 1회
    - `0x14104e9f1`(5385808369) 1 → 0회
    - `0x14104e9f6`(5385808374) 1 → 0회
    - `0x14104ea73`(5385808499) 1 → 0회
    - `0x14104eaa0`(5385808544) 2 → 0회
    - `0x14104ec16`(5385808918) 1 → 0회
    - `0x14104ec2d`(5385808941) 1 → 0회
    - `0x14104ec46`(5385808966) 1 → 0회
    - `0x14104ec51`(5385808977) 2 → 0회
    - `0x14104ece2`(5385809122) 2 → 0회
    - `0x14104ed06`(5385809158) 1 → 0회
    - `0x14104edcf`(5385809359) 1 → 0회
    - `0x14104eddc`(5385809372) 1 → 0회
    - `0x14104ee02`(5385809410) 1 → 0회
    - `0x14104ee06`(5385809414) 3 → 0회
    - `0x14104ee6c`(5385809516) 2 → 0회

### game-ai\src\path_finder.rs — `0x104f220` → `0x1175580`   **SHIFTED(+2)**

- 크기 2013 → 2013 B · 명령 506 → 506
- 상수 변화 78종:
    - `0x14102af10`(5385662224) 0 → 1회
    - `0x14104f27a`(5385810554) 1 → 0회
    - `0x14104f27f`(5385810559) 1 → 0회
    - `0x14104f2f6`(5385810678) 1 → 0회
    - `0x14104f323`(5385810723) 2 → 0회
    - `0x14104f487`(5385811079) 1 → 0회
    - `0x14104f49f`(5385811103) 1 → 0회
    - `0x14104f4b5`(5385811125) 1 → 0회
    - `0x14104f4ba`(5385811130) 2 → 0회
    - `0x14104f4e8`(5385811176) 1 → 0회
    - `0x14104f517`(5385811223) 1 → 0회
    - `0x14104f5f3`(5385811443) 1 → 0회
    - `0x14104f600`(5385811456) 1 → 0회
    - `0x14104f626`(5385811494) 1 → 0회
    - `0x14104f62a`(5385811498) 3 → 0회
    - `0x14104f69d`(5385811613) 2 → 0회
    - `0x14104f6b2`(5385811634) 2 → 0회
    - `0x14104f6e2`(5385811682) 1 → 0회

### game-ai\src\path_finder.rs — `0x104fa40` → `0x1175da0`   **SHIFTED(+2)**

- 크기 2013 → 2013 B · 명령 506 → 506
- 상수 변화 78종:
    - `0x14104fa9a`(5385812634) 1 → 0회
    - `0x14104fa9f`(5385812639) 1 → 0회
    - `0x14104fb16`(5385812758) 1 → 0회
    - `0x14104fb43`(5385812803) 2 → 0회
    - `0x14104fca7`(5385813159) 1 → 0회
    - `0x14104fcbf`(5385813183) 1 → 0회
    - `0x14104fcd5`(5385813205) 1 → 0회
    - `0x14104fcda`(5385813210) 2 → 0회
    - `0x14104fd08`(5385813256) 1 → 0회
    - `0x14104fd37`(5385813303) 1 → 0회
    - `0x14104fe13`(5385813523) 1 → 0회
    - `0x14104fe20`(5385813536) 1 → 0회
    - `0x14104fe46`(5385813574) 1 → 0회
    - `0x14104fe4a`(5385813578) 3 → 0회
    - `0x14104febd`(5385813693) 2 → 0회
    - `0x14104fed2`(5385813714) 2 → 0회
    - `0x14104ff02`(5385813762) 1 → 0회
    - `0x14104ff52`(5385813842) 1 → 0회

### game-ai\src\path_finder.rs — `0x1274000` → `0xfe5c10`   **SHIFTED(local.rs+0, path_finder.rs+74)**

- 크기 598 → 598 B · 명령 125 → 125
- 상수 변화 16종:
    - `0x140fe5d21`(5385379105) 0 → 1회
    - `0x140fe5d2f`(5385379119) 0 → 5회
    - `0x140fe5e04`(5385379332) 0 → 1회
    - `0x140fe5e45`(5385379397) 0 → 1회
    - `0x140fe5e53`(5385379411) 0 → 1회
    - `0x141274111`(5388058897) 1 → 0회
    - `0x14127411f`(5388058911) 5 → 0회
    - `0x1412741f4`(5388059124) 1 → 0회
    - `0x141274235`(5388059189) 1 → 0회
    - `0x141274243`(5388059203) 1 → 0회
    - `0x144495740`(5440624448) 1 → 0회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회
    - `0x1446285f0`(5442274800) 0 → 1회
    - `0x144628753`(5442275155) 0 → 1회
    - `0x1447573d0`(5443515344) 0 → 1회

### game-ai\src\path_finder.rs — `0x1274290` → `0xfe5ea0`   **SHIFTED(local.rs+0, path_finder.rs+74)**

- 크기 598 → 598 B · 명령 125 → 125
- 상수 변화 16종:
    - `0x140fe5fb1`(5385379761) 0 → 1회
    - `0x140fe5fbf`(5385379775) 0 → 5회
    - `0x140fe6094`(5385379988) 0 → 1회
    - `0x140fe60d5`(5385380053) 0 → 1회
    - `0x140fe60e3`(5385380067) 0 → 1회
    - `0x1412743a1`(5388059553) 1 → 0회
    - `0x1412743af`(5388059567) 5 → 0회
    - `0x141274484`(5388059780) 1 → 0회
    - `0x1412744c5`(5388059845) 1 → 0회
    - `0x1412744d3`(5388059859) 1 → 0회
    - `0x144495740`(5440624448) 1 → 0회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회
    - `0x1446285f0`(5442274800) 0 → 1회
    - `0x144628753`(5442275155) 0 → 1회
    - `0x1447573d0`(5443515344) 0 → 1회

### game-ai\src\path_finder.rs — `0x1274e90` → `0xfe6aa0`   **SHIFTED(local.rs+0, path_finder.rs+74)**

- 크기 443 → 443 B · 명령 94 → 94
- 상수 변화 16종:
    - `0x140fe6b4d`(5385382733) 0 → 4회
    - `0x140fe6bd5`(5385382869) 0 → 1회
    - `0x140fe6c2c`(5385382956) 0 → 1회
    - `0x140fe6c3a`(5385382970) 0 → 1회
    - `0x140fe6c48`(5385382984) 0 → 1회
    - `0x141274f3d`(5388062525) 4 → 0회
    - `0x141274fc5`(5388062661) 1 → 0회
    - `0x14127501c`(5388062748) 1 → 0회
    - `0x14127502a`(5388062762) 1 → 0회
    - `0x141275038`(5388062776) 1 → 0회
    - `0x144495740`(5440624448) 1 → 0회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회
    - `0x1446285f0`(5442274800) 0 → 1회
    - `0x144628753`(5442275155) 0 → 1회
    - `0x1447573d0`(5443515344) 0 → 1회

### game-ai\src\path_finder.rs — `0x1275270` → `0xfe6e80`   **SHIFTED(local.rs+0, path_finder.rs+74)**

- 크기 443 → 443 B · 명령 94 → 94
- 상수 변화 16종:
    - `0x140fe6f2d`(5385383725) 0 → 4회
    - `0x140fe6fb5`(5385383861) 0 → 1회
    - `0x140fe700c`(5385383948) 0 → 1회
    - `0x140fe701a`(5385383962) 0 → 1회
    - `0x140fe7028`(5385383976) 0 → 1회
    - `0x14127531d`(5388063517) 4 → 0회
    - `0x1412753a5`(5388063653) 1 → 0회
    - `0x1412753fc`(5388063740) 1 → 0회
    - `0x14127540a`(5388063754) 1 → 0회
    - `0x141275418`(5388063768) 1 → 0회
    - `0x144495740`(5440624448) 1 → 0회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회
    - `0x1446285f0`(5442274800) 0 → 1회
    - `0x144628753`(5442275155) 0 → 1회
    - `0x1447573d0`(5443515344) 0 → 1회

### game-ai\src\path_finder.rs — `0x103f2a0` → `0x1075f00`   **SHIFTED(abstract_input.rs+0, path_finder.rs+14)**

- 크기 3739 → 3307 B · 명령 870 → 749
- 상수 변화 173종:
    - `0xfffffffffff15a00`(-960000) 4 → 0회
    - `0x20`(32) 15 → 11회
    - `0x28`(40) 0 → 1회
    - `0x2b`(43) 0 → 1회
    - `0xf0`(240) 0 → 1회
    - `0x3f7a0`(260000) 4 → 0회
    - `0xea5ff`(959999) 0 → 2회
    - `0xea600`(960000) 5 → 1회
    - `0x1ffff8`(2097144) 0 → 1회
    - `0x10624dd3`(274877907) 1 → 3회
    - `0x140f482d0`(5384733392) 1 → 0회
    - `0x140f59240`(5384802880) 0 → 1회
    - `0x14103f321`(5385745185) 1 → 0회
    - `0x14103f373`(5385745267) 1 → 0회
    - `0x14103f37f`(5385745279) 1 → 0회
    - `0x14103f39d`(5385745309) 1 → 0회
    - `0x14103f3d9`(5385745369) 1 → 0회
    - `0x14103f429`(5385745449) 1 → 0회

### game-ai\src\path_finder.rs — `0x1071100` → `0x118f1c0`   **SHIFTED(+69)**

- 크기 709 → 709 B · 명령 192 → 192
- 상수 변화 38종:
    - `0x141071142`(5385949506) 1 → 0회
    - `0x141071180`(5385949568) 1 → 0회
    - `0x1410711ba`(5385949626) 3 → 0회
    - `0x141071200`(5385949696) 2 → 0회
    - `0x141071209`(5385949705) 1 → 0회
    - `0x141071266`(5385949798) 3 → 0회
    - `0x14107128d`(5385949837) 1 → 0회
    - `0x1410712ca`(5385949898) 1 → 0회
    - `0x141071326`(5385949990) 11 → 0회
    - `0x141071337`(5385950007) 2 → 0회
    - `0x141071359`(5385950041) 1 → 0회
    - `0x14107137e`(5385950078) 1 → 0회
    - `0x141071397`(5385950103) 1 → 0회
    - `0x14107139f`(5385950111) 1 → 0회
    - `0x1410713a6`(5385950118) 1 → 0회
    - `0x14108f150`(5386072400) 1 → 0회
    - `0x14118f202`(5387121154) 0 → 1회
    - `0x14118f240`(5387121216) 0 → 1회

### game-ai\src\path_finder.rs — `0x10713d0` → `0x118f490`   **SHIFTED(+69)**

- 크기 709 → 709 B · 명령 192 → 192
- 상수 변화 38종:
    - `0x141071412`(5385950226) 1 → 0회
    - `0x141071450`(5385950288) 1 → 0회
    - `0x14107148a`(5385950346) 3 → 0회
    - `0x1410714d0`(5385950416) 2 → 0회
    - `0x1410714d9`(5385950425) 1 → 0회
    - `0x141071536`(5385950518) 3 → 0회
    - `0x14107155d`(5385950557) 1 → 0회
    - `0x14107159a`(5385950618) 1 → 0회
    - `0x1410715f6`(5385950710) 11 → 0회
    - `0x141071607`(5385950727) 2 → 0회
    - `0x141071629`(5385950761) 1 → 0회
    - `0x14107164e`(5385950798) 1 → 0회
    - `0x141071667`(5385950823) 1 → 0회
    - `0x14107166f`(5385950831) 1 → 0회
    - `0x141071676`(5385950838) 1 → 0회
    - `0x14108f150`(5386072400) 1 → 0회
    - `0x14118f4d2`(5387121874) 0 → 1회
    - `0x14118f510`(5387121936) 0 → 1회

### game-ai\src\path_finder.rs — `0x11b6970` → `0x10dc3b0`   **SHIFTED(+69)**

- 크기 1225 → 1225 B · 명령 286 → 286
- 상수 변화 50종:
    - `0x14108ed70`(5386071408) 1 → 0회
    - `0x1410dc3f9`(5386388473) 0 → 3회
    - `0x1410dc4b9`(5386388665) 0 → 1회
    - `0x1410dc508`(5386388744) 0 → 2회
    - `0x1410dc530`(5386388784) 0 → 6회
    - `0x1410dc550`(5386388816) 0 → 1회
    - `0x1410dc575`(5386388853) 0 → 1회
    - `0x1410dc5b0`(5386388912) 0 → 1회
    - `0x1410dc5d7`(5386388951) 0 → 1회
    - `0x1410dc61c`(5386389020) 0 → 3회
    - `0x1410dc660`(5386389088) 0 → 2회
    - `0x1410dc66d`(5386389101) 0 → 1회
    - `0x1410dc6ca`(5386389194) 0 → 1회
    - `0x1410dc733`(5386389299) 0 → 2회
    - `0x1410dc760`(5386389344) 0 → 6회
    - `0x1410dc780`(5386389376) 0 → 1회
    - `0x1410dc7a5`(5386389413) 0 → 1회
    - `0x1410dc7dc`(5386389468) 0 → 1회

### game-ai\src\path_finder.rs — `0x109ae20` → `0x102b190`   **SHIFTED(+69)**

- 크기 1369 → 1320 B · 명령 341 → 323
- 상수 변화 74종:
    - `0x1d`(29) 6 → 5회
    - `0x1410122d0`(5385560784) 0 → 3회
    - `0x141021210`(5385622032) 0 → 1회
    - `0x14102b1cf`(5385662927) 0 → 1회
    - `0x14102b226`(5385663014) 0 → 3회
    - `0x14102b270`(5385663088) 0 → 2회
    - `0x14102b279`(5385663097) 0 → 1회
    - `0x14102b2d3`(5385663187) 0 → 3회
    - `0x14102b336`(5385663286) 0 → 14회
    - `0x14102b347`(5385663303) 0 → 1회
    - `0x14102b388`(5385663368) 0 → 1회
    - `0x14102b38c`(5385663372) 0 → 1회
    - `0x14102b3cd`(5385663437) 0 → 2회
    - `0x14102b406`(5385663494) 0 → 1회
    - `0x14102b40a`(5385663498) 0 → 1회
    - `0x14102b445`(5385663557) 0 → 1회
    - `0x14102b470`(5385663600) 0 → 1회
    - `0x14102b474`(5385663604) 0 → 1회

### game-ai\src\plan\big_plan\battle.rs — `0xf54a50` → `0x10dd790`   **SHIFTED(-406)**

- 크기 290 → 290 B · 명령 80 → 80
- 상수 변화 22종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140f54aa4`(5384784548) 2 → 0회
    - `0x140f54abb`(5384784571) 1 → 0회
    - `0x140f54ad2`(5384784594) 1 → 0회
    - `0x140f54ae9`(5384784617) 1 → 0회
    - `0x140f54b02`(5384784642) 4 → 0회
    - `0x140f54b2b`(5384784683) 1 → 0회
    - `0x140f54b53`(5384784723) 3 → 0회
    - `0x140f54b58`(5384784728) 1 → 0회
    - `0x140f54b5f`(5384784735) 1 → 0회
    - `0x1410dd7e4`(5386393572) 0 → 2회
    - `0x1410dd7fb`(5386393595) 0 → 1회
    - `0x1410dd812`(5386393618) 0 → 1회
    - `0x1410dd829`(5386393641) 0 → 1회
    - `0x1410dd842`(5386393666) 0 → 4회
    - `0x1410dd86b`(5386393707) 0 → 1회
    - `0x1410dd893`(5386393747) 0 → 3회

### game-ai\src\plan\big_plan\battle.rs — `0xf465c0` → `0x10c3ca0`   **SHIFTED(battle.rs-1940, simulation.rs+75)**

- 크기 4118 → 4116 B · 명령 833 → 837
- 상수 변화 166종:
    - `0x2d8`(728) 0 → 1회
    - `0x723`(1827) 0 → 1회
    - `0x728`(1832) 0 → 1회
    - `0x734`(1844) 0 → 1회
    - `0xeb7`(3767) 1 → 0회
    - `0xebc`(3772) 1 → 0회
    - `0xec8`(3784) 1 → 0회
    - `0x140f2eeb0`(5384629936) 1 → 0회
    - `0x140f3bba0`(5384682400) 1 → 0회
    - `0x140f46745`(5384726341) 1 → 0회
    - `0x140f4675e`(5384726366) 1 → 0회
    - `0x140f46777`(5384726391) 2 → 0회
    - `0x140f4678a`(5384726410) 2 → 0회
    - `0x140f467ab`(5384726443) 1 → 0회
    - `0x140f467cc`(5384726476) 1 → 0회
    - `0x140f467ed`(5384726509) 3 → 0회
    - `0x140f467f6`(5384726518) 3 → 0회
    - `0x140f467fb`(5384726523) 2 → 0회

### game-ai\src\plan\big_plan\defense_nexus.rs — `0x1016140` → `0x105b570`   **SHIFTED(defense_nexus.rs+23, utils.rs+0)**

- 크기 2867 → 2867 B · 명령 662 → 662
- 상수 변화 132종:
    - `0x1410161c0`(5385576896) 3 → 0회
    - `0x1410161d1`(5385576913) 1 → 0회
    - `0x141016270`(5385577072) 6 → 0회
    - `0x14101627d`(5385577085) 1 → 0회
    - `0x1410162b8`(5385577144) 1 → 0회
    - `0x1410162bd`(5385577149) 1 → 0회
    - `0x141016338`(5385577272) 2 → 0회
    - `0x141016350`(5385577296) 7 → 0회
    - `0x14101643c`(5385577532) 1 → 0회
    - `0x141016470`(5385577584) 6 → 0회
    - `0x141016482`(5385577602) 1 → 0회
    - `0x1410164f3`(5385577715) 1 → 0회
    - `0x14101652e`(5385577774) 1 → 0회
    - `0x14101658b`(5385577867) 1 → 0회
    - `0x141016590`(5385577872) 1 → 0회
    - `0x141016595`(5385577877) 1 → 0회
    - `0x141016601`(5385577985) 1 → 0회
    - `0x141016607`(5385577991) 1 → 0회

### game-ai\src\plan\big_plan\defense_nexus.rs — `0x1017970` → `0x105cd70`   **SHIFTED(+18)**

- 크기 1454 → 1454 B · 명령 352 → 352
- 상수 변화 68종:
    - `0x140f482d0`(5384733392) 2 → 0회
    - `0x140f59240`(5384802880) 0 → 2회
    - `0x1410179ed`(5385583085) 1 → 0회
    - `0x141017a33`(5385583155) 5 → 0회
    - `0x141017ad6`(5385583318) 1 → 0회
    - `0x141017af0`(5385583344) 8 → 0회
    - `0x141017b05`(5385583365) 1 → 0회
    - `0x141017b90`(5385583504) 2 → 0회
    - `0x141017bca`(5385583562) 3 → 0회
    - `0x141017bf0`(5385583600) 1 → 0회
    - `0x141017c00`(5385583616) 1 → 0회
    - `0x141017c1e`(5385583646) 5 → 0회
    - `0x141017c35`(5385583669) 1 → 0회
    - `0x141017c80`(5385583744) 2 → 0회
    - `0x141017c92`(5385583762) 1 → 0회
    - `0x141017ce1`(5385583841) 2 → 0회
    - `0x141017d00`(5385583872) 3 → 0회
    - `0x141017d88`(5385584008) 1 → 0회

### game-ai\src\plan\big_plan\defense_nexus.rs — `0x1018150` → `0x105d6d0`   **SHIFTED(defense_nexus.rs+34, game.rs+0)**

- 크기 625 → 625 B · 명령 164 → 164
- 상수 변화 36종:
    - `0x140`(320) 1 → 0회
    - `0x1d0`(464) 0 → 1회
    - `0x14101822c`(5385585196) 2 → 0회
    - `0x14101822e`(5385585198) 5 → 0회
    - `0x14101823f`(5385585215) 2 → 0회
    - `0x141018280`(5385585280) 5 → 0회
    - `0x14101828d`(5385585293) 1 → 0회
    - `0x1410182d1`(5385585361) 1 → 0회
    - `0x1410182e0`(5385585376) 1 → 0회
    - `0x1410182fb`(5385585403) 1 → 0회
    - `0x141018310`(5385585424) 4 → 0회
    - `0x141018319`(5385585433) 1 → 0회
    - `0x141018355`(5385585493) 2 → 0회
    - `0x141018365`(5385585509) 1 → 0회
    - `0x141018378`(5385585528) 2 → 0회
    - `0x141018397`(5385585559) 1 → 0회
    - `0x1410183ab`(5385585579) 1 → 0회
    - `0x14105d7a6`(5385869222) 0 → 2회

### game-ai\src\plan\big_plan\defense_nexus.rs — `0x10193e0` → `0x105ed80`   **SHIFTED(+16)**

- 크기 340 → 340 B · 명령 96 → 96
- 상수 변화 28종:
    - `0x141019430`(5385589808) 1 → 0회
    - `0x14101943c`(5385589820) 1 → 0회
    - `0x14101944c`(5385589836) 1 → 0회
    - `0x141019456`(5385589846) 2 → 0회
    - `0x141019490`(5385589904) 4 → 0회
    - `0x141019499`(5385589913) 1 → 0회
    - `0x1410194e5`(5385589989) 2 → 0회
    - `0x1410194e7`(5385589991) 1 → 0회
    - `0x141019510`(5385590032) 1 → 0회
    - `0x141019512`(5385590034) 3 → 0회
    - `0x141019521`(5385590049) 1 → 0회
    - `0x14105edd0`(5385874896) 0 → 1회
    - `0x14105eddc`(5385874908) 0 → 1회
    - `0x14105edec`(5385874924) 0 → 1회
    - `0x14105edf6`(5385874934) 0 → 2회
    - `0x14105ee30`(5385874992) 0 → 4회
    - `0x14105ee39`(5385875001) 0 → 1회
    - `0x14105ee85`(5385875077) 0 → 2회

### game-ai\src\plan\big_plan\defense_nexus.rs — `0x126e6b0` → `0xfe0040`   **SHIFTED(local.rs+0, defense_nexus.rs+26)**

- 크기 225 → 225 B · 명령 67 → 67
- 상수 변화 16종:
    - `0x140fe00a0`(5385355424) 0 → 1회
    - `0x140fe00da`(5385355482) 0 → 1회
    - `0x140fe00ea`(5385355498) 0 → 1회
    - `0x140fe00f8`(5385355512) 0 → 2회
    - `0x140fe0106`(5385355526) 0 → 1회
    - `0x14126e710`(5388035856) 1 → 0회
    - `0x14126e74a`(5388035914) 1 → 0회
    - `0x14126e75a`(5388035930) 1 → 0회
    - `0x14126e768`(5388035944) 2 → 0회
    - `0x14126e776`(5388035958) 1 → 0회
    - `0x144495780`(5440624512) 1 → 0회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회
    - `0x144628630`(5442274864) 0 → 1회
    - `0x144628753`(5442275155) 0 → 1회
    - `0x1447573d0`(5443515344) 0 → 1회

### game-ai\src\plan\big_plan\defense_nexus.rs — `0x1012470` → `0x1058170`   **SHIFTED(+13)**

- 크기 4317 → 4285 B · 명령 910 → 905
- 상수 변화 159종:
    - `0x210`(528) 2 → 0회
    - `0x2d8`(728) 0 → 2회
    - `0x140ffa090`(5385461904) 0 → 4회
    - `0x1410121c0`(5385560512) 1 → 0회
    - `0x1410125c4`(5385561540) 1 → 0회
    - `0x1410125e0`(5385561568) 1 → 0회
    - `0x1410125e7`(5385561575) 1 → 0회
    - `0x1410125fd`(5385561597) 1 → 0회
    - `0x14101262d`(5385561645) 4 → 0회
    - `0x1410126cf`(5385561807) 1 → 0회
    - `0x141012769`(5385561961) 1 → 0회
    - `0x1410127ca`(5385562058) 1 → 0회
    - `0x14101282b`(5385562155) 1 → 0회
    - `0x141012888`(5385562248) 1 → 0회
    - `0x1410128ed`(5385562349) 4 → 0회
    - `0x141012945`(5385562437) 1 → 0회
    - `0x141012965`(5385562469) 1 → 0회
    - `0x1410129e3`(5385562595) 7 → 0회

### game-ai\src\plan\big_plan\defense_nexus.rs — `0x1018ff0` → `0x105e590`   **SHIFTED(local.rs+0, defense_nexus.rs+23)**

- 크기 482 → 476 B · 명령 122 → 122
- 상수 변화 32종:
    - `0x141016140`(5385576768) 1 → 0회
    - `0x141019057`(5385588823) 1 → 0회
    - `0x1410190b8`(5385588920) 6 → 0회
    - `0x1410190f0`(5385588976) 1 → 0회
    - `0x141019121`(5385589025) 1 → 0회
    - `0x141019156`(5385589078) 1 → 0회
    - `0x141019159`(5385589081) 1 → 0회
    - `0x14101916a`(5385589098) 1 → 0회
    - `0x14101918c`(5385589132) 1 → 0회
    - `0x14101919a`(5385589146) 1 → 0회
    - `0x1410191b6`(5385589174) 1 → 0회
    - `0x1410191c4`(5385589188) 1 → 0회
    - `0x14105b570`(5385860464) 0 → 1회
    - `0x14105e5f7`(5385872887) 0 → 1회
    - `0x14105e658`(5385872984) 0 → 6회
    - `0x14105e68a`(5385873034) 0 → 1회
    - `0x14105e6bb`(5385873083) 0 → 1회
    - `0x14105e6f0`(5385873136) 0 → 1회

### game-ai\src\plan\big_plan\defense_nexus.rs — `0x1016c80` → `0x105c0b0`   **SHIFTED(+14)**

- 크기 1147 → 1134 B · 명령 285 → 280
- 상수 변화 59종:
    - `0x20`(32) 0 → 1회
    - `0x30`(48) 1 → 0회
    - `0x38`(56) 0 → 2회
    - `0x48`(72) 2 → 0회
    - `0x130`(304) 0 → 1회
    - `0x140`(320) 1 → 0회
    - `0x1d0`(464) 0 → 1회
    - `0x141016d30`(5385579824) 3 → 0회
    - `0x141016d39`(5385579833) 1 → 0회
    - `0x141016d70`(5385579888) 1 → 0회
    - `0x141016d8c`(5385579916) 2 → 0회
    - `0x141016db0`(5385579952) 3 → 0회
    - `0x141016db9`(5385579961) 1 → 0회
    - `0x141016df0`(5385580016) 1 → 0회
    - `0x141016e0c`(5385580044) 2 → 0회
    - `0x141016e43`(5385580099) 3 → 0회
    - `0x141016e52`(5385580114) 1 → 0회
    - `0x141016e80`(5385580160) 1 → 0회

### game-ai\src\plan\big_plan\defense_nexus.rs — `0x1018430` → `0x105d9b0`   **SHIFTED(+34)**

- 크기 2162 → 2146 B · 명령 505 → 505
- 상수 변화 74종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140f53a70`(5384780400) 4 → 0회
    - `0x1410184d0`(5385585872) 1 → 0회
    - `0x141018514`(5385585940) 1 → 0회
    - `0x14101852f`(5385585967) 9 → 0회
    - `0x141018531`(5385585969) 9 → 0회
    - `0x141018545`(5385585989) 1 → 0회
    - `0x141018550`(5385586000) 7 → 0회
    - `0x1410185da`(5385586138) 2 → 0회
    - `0x141018600`(5385586176) 8 → 0회
    - `0x141018630`(5385586224) 1 → 0회
    - `0x14101863c`(5385586236) 1 → 0회
    - `0x141018650`(5385586256) 2 → 0회
    - `0x141018670`(5385586288) 2 → 0회
    - `0x14101872f`(5385586479) 1 → 0회
    - `0x14101873d`(5385586493) 1 → 0회
    - `0x14101875c`(5385586524) 2 → 0회

### game-ai\src\plan\big_plan\defense_nexus.rs — `0x1018cb0` → `0x105e220`   **SHIFTED(+34)**

- 크기 822 → 877 B · 명령 194 → 207
- 상수 변화 54종:
    - `0x78`(120) 0 → 2회
    - `0x98`(152) 2 → 0회
    - `0x140`(320) 1 → 0회
    - `0x1d0`(464) 0 → 1회
    - `0x14100a800`(5385529344) 1 → 0회
    - `0x141015280`(5385572992) 1 → 0회
    - `0x141018da0`(5385588128) 3 → 0회
    - `0x141018da7`(5385588135) 1 → 0회
    - `0x141018de0`(5385588192) 1 → 0회
    - `0x141018df7`(5385588215) 1 → 0회
    - `0x141018e04`(5385588228) 2 → 0회
    - `0x141018e20`(5385588256) 3 → 0회
    - `0x141018e25`(5385588261) 1 → 0회
    - `0x141018e60`(5385588320) 1 → 0회
    - `0x141018e77`(5385588343) 1 → 0회
    - `0x141018e81`(5385588353) 1 → 0회
    - `0x141018e97`(5385588375) 1 → 0회
    - `0x141018eac`(5385588396) 1 → 0회

### game-ai\src\plan\big_plan\defense_nexus.rs — `0x1014380` → `0x1059f00`   **SHIFTED(+18)**

- 크기 567 → 432 B · 명령 139 → 112
- 상수 변화 28종:
    - `0x38`(56) 0 → 2회
    - `0x78`(120) 2 → 0회
    - `0x140`(320) 1 → 0회
    - `0x1d0`(464) 0 → 1회
    - `0x210`(528) 2 → 0회
    - `0x2d8`(728) 0 → 2회
    - `0x141014412`(5385569298) 1 → 0회
    - `0x141014415`(5385569301) 2 → 0회
    - `0x141014420`(5385569312) 2 → 0회
    - `0x141014424`(5385569316) 1 → 0회
    - `0x1410144d0`(5385569488) 1 → 0회
    - `0x141014510`(5385569552) 1 → 0회
    - `0x141014529`(5385569577) 2 → 0회
    - `0x14101458d`(5385569677) 1 → 0회
    - `0x141014591`(5385569681) 1 → 0회
    - `0x141014593`(5385569683) 3 → 0회
    - `0x1410145a4`(5385569700) 1 → 0회
    - `0x141059ff0`(5385854960) 0 → 4회

### game-ai\src\plan\big_plan\defense_nexus.rs — `0x1014240` → `0x1059e70`   **SHIFTED(+21)**

- 크기 307 → 136 B · 명령 83 → 42
- 상수 변화 14종:
    - `0x20`(32) 0 → 3회
    - `0x48`(72) 3 → 0회
    - `0x1410142f0`(5385569008) 1 → 0회
    - `0x14101432a`(5385569066) 1 → 0회
    - `0x14101433d`(5385569085) 3 → 0회
    - `0x14101435d`(5385569117) 1 → 0회
    - `0x141018150`(5385584976) 1 → 0회
    - `0x141059ed6`(5385854678) 0 → 2회
    - `0x141059ee2`(5385854690) 0 → 1회
    - `0x14105d6d0`(5385869008) 0 → 1회
    - `0x14105e970`(5385873776) 0 → 1회
    - `0x141fe3e50`(5402148432) 2 → 0회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x144628753`(5442275155) 0 → 1회

### game-ai\src\plan\big_plan\defense_nexus.rs — `0x10191e0` → `0x105d380`   **SHIFTED(-127)**

- 크기 426 → 838 B · 명령 121 → 233
- 상수 변화 44종:
    - `0x10`(16) 1 → 0회
    - `0x18`(24) 1 → 0회
    - `0x20`(32) 1 → 0회
    - `0x28`(40) 1 → 0회
    - `0x30`(48) 1 → 0회
    - `0x38`(56) 2 → 0회
    - `0x48`(72) 0 → 2회
    - `0x50`(80) 2 → 0회
    - `0x100`(256) 0 → 1회
    - `0x1d0`(464) 0 → 1회
    - `0x2d8`(728) 0 → 1회
    - `0x328`(808) 0 → 1회
    - `0x141012470`(5385561200) 1 → 0회
    - `0x141018430`(5385585712) 1 → 0회
    - `0x141019270`(5385589360) 1 → 0회
    - `0x1410192b4`(5385589428) 1 → 0회
    - `0x1410192c6`(5385589446) 6 → 0회
    - `0x1410192ca`(5385589450) 1 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x40` 0 → 1회

### game-ai\src\plan\big_plan\epic.rs — `0x122bbe0` → `0x11cda10`   **SHIFTED(epic.rs-123, simulation.rs+86)**

- 크기 3617 → 3617 B · 명령 843 → 843
- 상수 변화 302종:
    - `0x1411cdb28`(5387377448) 0 → 1회
    - `0x1411cdb60`(5387377504) 0 → 1회
    - `0x1411cdba6`(5387377574) 0 → 1회
    - `0x1411cdbb5`(5387377589) 0 → 2회
    - `0x1411cdbc1`(5387377601) 0 → 1회
    - `0x1411cdbf8`(5387377656) 0 → 1회
    - `0x1411cdc30`(5387377712) 0 → 1회
    - `0x1411cdc73`(5387377779) 0 → 1회
    - `0x1411cdc82`(5387377794) 0 → 1회
    - `0x1411cdc91`(5387377809) 0 → 1회
    - `0x1411cdc94`(5387377812) 0 → 3회
    - `0x1411cdca7`(5387377831) 0 → 1회
    - `0x1411cdcb0`(5387377840) 0 → 2회
    - `0x1411cdce7`(5387377895) 0 → 1회
    - `0x1411cdd20`(5387377952) 0 → 1회
    - `0x1411cdd63`(5387378019) 0 → 1회
    - `0x1411cdd72`(5387378034) 0 → 1회
    - `0x1411cdd81`(5387378049) 0 → 1회

### game-ai\src\plan\big_plan\epic.rs — `0x122f670` → `0x11cef70`   **SHIFTED(-123)**

- 크기 617 → 611 B · 명령 176 → 176
- 상수 변화 48종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x1411ce900`(5387380992) 0 → 1회
    - `0x1411cefd2`(5387382738) 0 → 1회
    - `0x1411cefe5`(5387382757) 0 → 1회
    - `0x1411cf05a`(5387382874) 0 → 1회
    - `0x1411cf0a3`(5387382947) 0 → 1회
    - `0x1411cf0db`(5387383003) 0 → 4회
    - `0x1411cf0e1`(5387383009) 0 → 1회
    - `0x1411cf0e6`(5387383014) 0 → 1회
    - `0x1411cf110`(5387383056) 0 → 1회
    - `0x1411cf130`(5387383088) 0 → 1회
    - `0x1411cf135`(5387383093) 0 → 1회
    - `0x1411cf13a`(5387383098) 0 → 1회
    - `0x1411cf13d`(5387383101) 0 → 1회
    - `0x1411cf140`(5387383104) 0 → 3회
    - `0x1411cf14a`(5387383114) 0 → 1회
    - `0x1411cf158`(5387383128) 0 → 8회

### game-ai\src\plan\big_plan\fight_model.rs — `0x11a10a0` → `0x10f0520`   **SHIFTED(fight_model.rs-987, team_plan.rs+33)**

- 크기 702 → 702 B · 명령 171 → 171
- 상수 변화 32종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x838`(2104) 0 → 1회
    - `0x868`(2152) 1 → 0회
    - `0x140ffa090`(5385461904) 0 → 1회
    - `0x1410cac10`(5386316816) 0 → 1회
    - `0x1410f05c0`(5386470848) 0 → 5회
    - `0x1410f05c9`(5386470857) 0 → 2회
    - `0x1410f0610`(5386470928) 0 → 1회
    - `0x1410f0680`(5386471040) 0 → 3회
    - `0x1410f06aa`(5386471082) 0 → 1회
    - `0x1410f075b`(5386471259) 0 → 1회
    - `0x1410f0770`(5386471280) 0 → 2회
    - `0x1410f079f`(5386471327) 0 → 1회
    - `0x1410f07b3`(5386471347) 0 → 1회
    - `0x1410f07ca`(5386471370) 0 → 1회
    - `0x1410f07dc`(5386471388) 0 → 2회
    - `0x141181dd0`(5387066832) 1 → 0회

### game-ai\src\plan\big_plan\fight_model.rs — `0x1204830` → `0x10486f0`   **SHIFTED(local.rs+0, fight_model.rs-982)**

- 크기 707 → 707 B · 명령 182 → 182
- 상수 변화 36종:
    - `0x1410487b7`(5385783223) 0 → 1회
    - `0x14104886d`(5385783405) 0 → 1회
    - `0x14104888e`(5385783438) 0 → 7회
    - `0x1410488bb`(5385783483) 0 → 1회
    - `0x1410488ec`(5385783532) 0 → 1회
    - `0x141048931`(5385783601) 0 → 1회
    - `0x141048934`(5385783604) 0 → 1회
    - `0x141048947`(5385783623) 0 → 1회
    - `0x14104896f`(5385783663) 0 → 1회
    - `0x14104897d`(5385783677) 0 → 1회
    - `0x141048997`(5385783703) 0 → 1회
    - `0x1410489a5`(5385783717) 0 → 1회
    - `0x14104d1e0`(5385802208) 0 → 1회
    - `0x141052cb0`(5385825456) 0 → 2회
    - `0x1412048f7`(5387602167) 1 → 0회
    - `0x1412049ad`(5387602349) 1 → 0회
    - `0x1412049ce`(5387602382) 7 → 0회
    - `0x1412049fb`(5387602427) 1 → 0회

### game-ai\src\plan\big_plan\fight_model.rs — `0x1213e70` → `0x104a250`   **SHIFTED(-981)**

- 크기 623 → 623 B · 명령 166 → 166
- 상수 변화 32종:
    - `0x14104a250`(5385790032) 0 → 1회
    - `0x14104a2c1`(5385790145) 0 → 1회
    - `0x14104a2d0`(5385790160) 0 → 1회
    - `0x14104a2e5`(5385790181) 0 → 1회
    - `0x14104a2f0`(5385790192) 0 → 1회
    - `0x14104a33a`(5385790266) 0 → 1회
    - `0x14104a35f`(5385790303) 0 → 4회
    - `0x14104a370`(5385790320) 0 → 1회
    - `0x14104a3fa`(5385790458) 0 → 2회
    - `0x14104a420`(5385790496) 0 → 1회
    - `0x14104a423`(5385790499) 0 → 1회
    - `0x14104a42a`(5385790506) 0 → 1회
    - `0x14104a43b`(5385790523) 0 → 1회
    - `0x14104a470`(5385790576) 0 → 1회
    - `0x14104a4ae`(5385790638) 0 → 4회
    - `0x141213e70`(5387665008) 1 → 0회
    - `0x141213ee1`(5387665121) 1 → 0회
    - `0x141213ef0`(5387665136) 1 → 0회

### game-ai\src\plan\big_plan\fight_model.rs — `0x1217010` → `0x104d590`   **SHIFTED(ai_utils.rs+29, fight_model.rs-981, utils.rs+0)**

- 크기 3236 → 3236 B · 명령 711 → 711
- 상수 변화 154종:
    - `0x140f482d0`(5384733392) 1 → 0회
    - `0x140f59240`(5384802880) 0 → 1회
    - `0x14104a250`(5385790032) 0 → 1회
    - `0x14104d600`(5385803264) 0 → 1회
    - `0x14104d63a`(5385803322) 0 → 1회
    - `0x14104d63f`(5385803327) 0 → 1회
    - `0x14104d64b`(5385803339) 0 → 1회
    - `0x14104d64e`(5385803342) 0 → 2회
    - `0x14104d670`(5385803376) 0 → 1회
    - `0x14104d673`(5385803379) 0 → 2회
    - `0x14104d67a`(5385803386) 0 → 1회
    - `0x14104d686`(5385803398) 0 → 1회
    - `0x14104d6a6`(5385803430) 0 → 2회
    - `0x14104d6af`(5385803439) 0 → 2회
    - `0x14104d709`(5385803529) 0 → 3회
    - `0x14104d73e`(5385803582) 0 → 1회
    - `0x14104d742`(5385803586) 0 → 1회
    - `0x14104d760`(5385803616) 0 → 1회

### game-ai\src\plan\big_plan\fight_model.rs — `0x1217cc0` → `0x104e240`   **SHIFTED(-978)**

- 크기 970 → 970 B · 명령 255 → 255
- 상수 변화 26종:
    - `0x14104e2f4`(5385806580) 0 → 2회
    - `0x14104e367`(5385806695) 0 → 2회
    - `0x14104e3da`(5385806810) 0 → 2회
    - `0x14104e44d`(5385806925) 0 → 2회
    - `0x14104e4bc`(5385807036) 0 → 1회
    - `0x14104e4d0`(5385807056) 0 → 5회
    - `0x14104e4d9`(5385807065) 0 → 4회
    - `0x14104e57d`(5385807229) 0 → 1회
    - `0x14104e5e1`(5385807329) 0 → 3회
    - `0x14104e5e3`(5385807331) 0 → 1회
    - `0x14104e5f4`(5385807348) 0 → 5회
    - `0x1410cac10`(5386316816) 0 → 10회
    - `0x141181dd0`(5387066832) 10 → 0회
    - `0x141217d74`(5387681140) 2 → 0회
    - `0x141217de7`(5387681255) 2 → 0회
    - `0x141217e5a`(5387681370) 2 → 0회
    - `0x141217ecd`(5387681485) 2 → 0회
    - `0x141217f3c`(5387681596) 1 → 0회

### game-ai\src\plan\big_plan\fight_model.rs — `0x121ff20` → `0x104f5e0`   **SHIFTED(local.rs+0, fight_model.rs-981)**

- 크기 641 → 641 B · 명령 168 → 168
- 상수 변화 36종:
    - `0x14104d1e0`(5385802208) 0 → 1회
    - `0x14104f67d`(5385811581) 0 → 1회
    - `0x14104f739`(5385811769) 0 → 1회
    - `0x14104f75a`(5385811802) 0 → 7회
    - `0x14104f77d`(5385811837) 0 → 1회
    - `0x14104f7ae`(5385811886) 0 → 1회
    - `0x14104f7ef`(5385811951) 0 → 1회
    - `0x14104f7f2`(5385811954) 0 → 1회
    - `0x14104f805`(5385811973) 0 → 1회
    - `0x14104f81d`(5385811997) 0 → 1회
    - `0x14104f82b`(5385812011) 0 → 1회
    - `0x14104f845`(5385812037) 0 → 1회
    - `0x14104f853`(5385812051) 0 → 1회
    - `0x141055650`(5385836112) 0 → 2회
    - `0x141216c50`(5387676752) 1 → 0회
    - `0x14121ffbd`(5387714493) 1 → 0회
    - `0x141220079`(5387714681) 1 → 0회
    - `0x14122009a`(5387714714) 7 → 0회

### game-ai\src\plan\big_plan\fight_model.rs — `0x1235e40` → `0x1067230`   **SHIFTED(fight_model.rs-982, team_plan.rs+33)**

- 크기 593 → 593 B · 명령 148 → 148
- 상수 변화 28종:
    - `0x140f51030`(5384769584) 2 → 0회
    - `0x1410672b2`(5385908914) 0 → 1회
    - `0x1410672e7`(5385908967) 0 → 1회
    - `0x141067342`(5385909058) 0 → 3회
    - `0x141067361`(5385909089) 0 → 1회
    - `0x141067380`(5385909120) 0 → 1회
    - `0x14106741c`(5385909276) 0 → 1회
    - `0x14106742f`(5385909295) 0 → 5회
    - `0x141067431`(5385909297) 0 → 2회
    - `0x141067445`(5385909317) 0 → 1회
    - `0x141067458`(5385909336) 0 → 1회
    - `0x14106746e`(5385909358) 0 → 1회
    - `0x1410cac10`(5386316816) 0 → 1회
    - `0x141181dd0`(5387066832) 1 → 0회
    - `0x1411a4630`(5387208240) 0 → 2회
    - `0x141235ec2`(5387804354) 1 → 0회
    - `0x141235efd`(5387804413) 1 → 0회
    - `0x141235f58`(5387804504) 3 → 0회

### game-ai\src\plan\big_plan\fight_model.rs — `0x126bef0` → `0xfdd7a0`   **SHIFTED(local.rs+0, fight_model.rs-1014)**

- 크기 432 → 432 B · 명령 117 → 117
- 상수 변화 36종:
    - `0x1748`(5960) 1 → 0회
    - `0x1898`(6296) 0 → 1회
    - `0x5d20`(23840) 1 → 0회
    - `0x6260`(25184) 0 → 1회
    - `0x140fdd820`(5385345056) 0 → 3회
    - `0x140fdd82d`(5385345069) 0 → 1회
    - `0x140fdd8cf`(5385345231) 0 → 1회
    - `0x140fdd8d1`(5385345233) 0 → 1회
    - `0x140fdd8ef`(5385345263) 0 → 1회
    - `0x140fdd906`(5385345286) 0 → 1회
    - `0x140fdd920`(5385345312) 0 → 1회
    - `0x140fdd92e`(5385345326) 0 → 1회
    - `0x140fdd940`(5385345344) 0 → 2회
    - `0x140fdd942`(5385345346) 0 → 1회
    - `0x1410466a0`(5385774752) 0 → 1회
    - `0x141047d70`(5385780592) 0 → 1회
    - `0x141204170`(5387600240) 1 → 0회
    - `0x14126bf70`(5388025712) 3 → 0회

### game-ai\src\plan\big_plan\fight_model.rs — `0x1286560` → `0xfec780`   **SHIFTED(local.rs+0, fight_model.rs-31)**

- 크기 487 → 487 B · 명령 115 → 115
- 상수 변화 16종:
    - `0x140fec8d8`(5385406680) 0 → 2회
    - `0x140fec8db`(5385406683) 0 → 12회
    - `0x140fec90f`(5385406735) 0 → 1회
    - `0x140fec91d`(5385406749) 0 → 1회
    - `0x140fec959`(5385406809) 0 → 1회
    - `0x1412866b8`(5388134072) 2 → 0회
    - `0x1412866bb`(5388134075) 12 → 0회
    - `0x1412866ef`(5388134127) 1 → 0회
    - `0x1412866fd`(5388134141) 1 → 0회
    - `0x141286739`(5388134201) 1 → 0회
    - `0x14449209b`(5440610459) 3 → 0회
    - `0x144495780`(5440624512) 1 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회
    - `0x144624f4b`(5442260811) 0 → 3회
    - `0x144628630`(5442274864) 0 → 1회
    - `0x1447573d0`(5443515344) 0 → 1회

### game-ai\src\plan\big_plan\fight_model.rs — `0x126c360` → `0xfddc00`   **SHIFTED(local.rs+0, fight_model.rs-982)**

- 크기 3822 → 3800 B · 명령 828 → 813
- 상수 변화 181종:
    - `0x3a8`(936) 1 → 0회
    - `0x3b0`(944) 2 → 0회
    - `0x3e0`(992) 0 → 1회
    - `0x3e8`(1000) 2 → 4회
    - `0x578`(1400) 2 → 0회
    - `0x5a8`(1448) 0 → 2회
    - `0x1748`(5960) 1 → 0회
    - `0x1898`(6296) 0 → 1회
    - `0x5d20`(23840) 1 → 0회
    - `0x6260`(25184) 0 → 1회
    - `0x140fddd06`(5385346310) 0 → 1회
    - `0x140fddd3d`(5385346365) 0 → 1회
    - `0x140fddd49`(5385346377) 0 → 1회
    - `0x140fddd50`(5385346384) 0 → 1회
    - `0x140fddd54`(5385346388) 0 → 2회
    - `0x140fddd90`(5385346448) 0 → 2회
    - `0x140fdddbd`(5385346493) 0 → 1회
    - `0x140fdde53`(5385346643) 0 → 1회

### game-ai\src\plan\big_plan\fight_model.rs — `0x12140e0` → `0x104a4c0`   **SHIFTED(-987)**

- 크기 1358 → 1431 B · 명령 302 → 306
- 상수 변화 78종:
    - `0x188`(392) 2 → 0회
    - `0x198`(408) 0 → 2회
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x1401f9a00`(5370780160) 1 → 0회
    - `0x1401ff190`(5370802576) 0 → 1회
    - `0x140f4c030`(5384749104) 1 → 0회
    - `0x140f5a890`(5384808592) 1 → 0회
    - `0x140ffa090`(5385461904) 0 → 1회
    - `0x14104a51f`(5385790751) 0 → 1회
    - `0x14104a524`(5385790756) 0 → 1회
    - `0x14104a5c1`(5385790913) 0 → 2회
    - `0x14104a5f0`(5385790960) 0 → 8회
    - `0x14104a664`(5385791076) 0 → 1회
    - `0x14104a6e7`(5385791207) 0 → 1회
    - `0x14104a6f8`(5385791224) 0 → 2회
    - `0x14104a754`(5385791316) 0 → 1회
    - `0x14104a760`(5385791328) 0 → 1회

### game-ai\src\plan\big_plan\fight_model.rs — `0x1222330` → `0x1051e40`   **SHIFTED(-975)**

- 크기 585 → 560 B · 명령 145 → 145
- 상수 변화 22종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x14104a0c0`(5385789632) 0 → 5회
    - `0x141051ee7`(5385821927) 0 → 5회
    - `0x141051f40`(5385822016) 0 → 4회
    - `0x141051f99`(5385822105) 0 → 4회
    - `0x141051fee`(5385822190) 0 → 4회
    - `0x141052043`(5385822275) 0 → 4회
    - `0x14105204b`(5385822283) 0 → 5회
    - `0x14105204d`(5385822285) 0 → 1회
    - `0x14105205d`(5385822301) 0 → 1회
    - `0x141213ce0`(5387664608) 5 → 0회
    - `0x1412223dc`(5387723740) 5 → 0회
    - `0x14122243a`(5387723834) 4 → 0회
    - `0x141222498`(5387723928) 4 → 0회
    - `0x1412224f2`(5387724018) 4 → 0회
    - `0x14122254c`(5387724108) 4 → 0회
    - `0x141222554`(5387724116) 5 → 0회

### game-ai\src\plan\big_plan\fight_model.rs — `0x1214a50` → `0x104ae80`   **SHIFTED(+3)**

- 크기 1039 → 1392 B · 명령 273 → 366
- 상수 변화 46종:
    - `0x38`(56) 0 → 2회
    - `0x48`(72) 2 → 0회
    - `0x102`(258) 5 → 0회
    - `0x210`(528) 2 → 0회
    - `0x2d8`(728) 0 → 2회
    - `0x249f0`(150000) 5 → 0회
    - `0x140f4be00`(5384748544) 5 → 0회
    - `0x14104af4f`(5385793359) 0 → 2회
    - `0x14104af65`(5385793381) 0 → 1회
    - `0x14104af78`(5385793400) 0 → 1회
    - `0x14104af80`(5385793408) 0 → 1회
    - `0x14104afeb`(5385793515) 0 → 5회
    - `0x14104b045`(5385793605) 0 → 2회
    - `0x14104b06a`(5385793642) 0 → 1회
    - `0x14104b072`(5385793650) 0 → 1회
    - `0x14104b0e9`(5385793769) 0 → 4회
    - `0x14104b143`(5385793859) 0 → 2회
    - `0x14104b168`(5385793896) 0 → 1회

### game-ai\src\plan\big_plan\line_gank\ganker.rs — `0x125b860` → `0x12530b0`   **SHIFTED(+34)**

- 크기 258 → 258 B · 명령 63 → 63
- 상수 변화 14종:
    - `0x1412530f0`(5387923696) 0 → 1회
    - `0x141253150`(5387923792) 0 → 1회
    - `0x141253178`(5387923832) 0 → 1회
    - `0x141253189`(5387923849) 0 → 2회
    - `0x14125319f`(5387923871) 0 → 2회
    - `0x14125b8a0`(5387958432) 1 → 0회
    - `0x14125b900`(5387958528) 1 → 0회
    - `0x14125b928`(5387958568) 1 → 0회
    - `0x14125b939`(5387958585) 2 → 0회
    - `0x14125b94f`(5387958607) 2 → 0회
    - `0x144492083`(5440610435) 1 → 0회
    - `0x1444958a3`(5440624803) 2 → 0회
    - `0x144624f33`(5442260787) 0 → 1회
    - `0x144628753`(5442275155) 0 → 2회

### game-ai\src\plan\big_plan\line_gank\ganker.rs — `0x125b970` → `0x12531c0`   **SHIFTED(ganker.rs+34, simulation.rs+86, entity.rs+53)**

- 크기 4323 → 4323 B · 명령 1027 → 1027
- 상수 변화 152종:
    - `0x210`(528) 2 → 0회
    - `0x2d8`(728) 0 → 2회
    - `0x14125329f`(5387924127) 0 → 1회
    - `0x1412532b3`(5387924147) 0 → 1회
    - `0x1412532bd`(5387924157) 0 → 3회
    - `0x141253341`(5387924289) 0 → 1회
    - `0x141253355`(5387924309) 0 → 1회
    - `0x14125335f`(5387924319) 0 → 3회
    - `0x1412533e3`(5387924451) 0 → 1회
    - `0x1412533f7`(5387924471) 0 → 1회
    - `0x141253401`(5387924481) 0 → 3회
    - `0x141253485`(5387924613) 0 → 1회
    - `0x141253499`(5387924633) 0 → 1회
    - `0x1412534a3`(5387924643) 0 → 3회
    - `0x141253533`(5387924787) 0 → 1회
    - `0x141253543`(5387924803) 0 → 4회
    - `0x141253578`(5387924856) 0 → 2회
    - `0x1412535a1`(5387924897) 0 → 1회

### game-ai\src\plan\big_plan\line_gank\ganker.rs — `0x125d1e0` → `0x12550a0`   **SHIFTED(+34)**

- 크기 323 → 323 B · 명령 86 → 86
- 상수 변화 18종:
    - `0x14125511d`(5387931933) 0 → 4회
    - `0x14125511f`(5387931935) 0 → 3회
    - `0x14125512d`(5387931949) 0 → 1회
    - `0x14125517f`(5387932031) 0 → 1회
    - `0x1412551cd`(5387932109) 0 → 1회
    - `0x1412551f0`(5387932144) 0 → 1회
    - `0x141256990`(5387938192) 0 → 1회
    - `0x14125d25d`(5387965021) 4 → 0회
    - `0x14125d25f`(5387965023) 3 → 0회
    - `0x14125d26d`(5387965037) 1 → 0회
    - `0x14125d2bf`(5387965119) 1 → 0회
    - `0x14125d30d`(5387965197) 1 → 0회
    - `0x14125d330`(5387965232) 1 → 0회
    - `0x14125eab0`(5387971248) 1 → 0회
    - `0x14190bce0`(5394971872) 0 → 2회
    - `0x14213bb40`(5403556672) 2 → 0회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x144628753`(5442275155) 0 → 1회

### game-ai\src\plan\big_plan\line_gank\ganker.rs — `0x125e680` → `0x1256560`   **SHIFTED(+34)**

- 크기 996 → 996 B · 명령 257 → 257
- 상수 변화 52종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x1412565f0`(5387937264) 0 → 2회
    - `0x1412565ff`(5387937279) 0 → 1회
    - `0x14125667c`(5387937404) 0 → 1회
    - `0x141256690`(5387937424) 0 → 5회
    - `0x141256705`(5387937541) 0 → 1회
    - `0x14125670d`(5387937549) 0 → 1회
    - `0x141256720`(5387937568) 0 → 5회
    - `0x141256796`(5387937686) 0 → 1회
    - `0x14125679e`(5387937694) 0 → 1회
    - `0x1412567b0`(5387937712) 0 → 5회
    - `0x141256828`(5387937832) 0 → 3회
    - `0x141256830`(5387937840) 0 → 1회
    - `0x141256840`(5387937856) 0 → 5회
    - `0x1412568c0`(5387937984) 0 → 1회
    - `0x1412568d0`(5387938000) 0 → 4회
    - `0x1412568e9`(5387938025) 0 → 11회

### game-ai\src\plan\big_plan\line_gank\ganker.rs — `0x125eab0` → `0x1256990`   **SHIFTED(ganker.rs+34, utils.rs+0)**

- 크기 1270 → 1270 B · 명령 341 → 341
- 상수 변화 60종:
    - `0x1412569e0`(5387938272) 0 → 1회
    - `0x141256a50`(5387938384) 0 → 1회
    - `0x141256b80`(5387938688) 0 → 1회
    - `0x141256b8b`(5387938699) 0 → 1회
    - `0x141256bab`(5387938731) 0 → 1회
    - `0x141256bcc`(5387938764) 0 → 1회
    - `0x141256be1`(5387938785) 0 → 1회
    - `0x141256cb0`(5387938992) 0 → 1회
    - `0x141256cbb`(5387939003) 0 → 1회
    - `0x141256cd7`(5387939031) 0 → 1회
    - `0x141256cf9`(5387939065) 0 → 1회
    - `0x141256d00`(5387939072) 0 → 1회
    - `0x141256d0a`(5387939082) 0 → 1회
    - `0x141256d0f`(5387939087) 0 → 2회
    - `0x141256da0`(5387939232) 0 → 2회
    - `0x141256da3`(5387939235) 0 → 3회
    - `0x141256dd0`(5387939280) 0 → 1회
    - `0x141256ddb`(5387939291) 0 → 1회

### game-ai\src\plan\big_plan\line_gank\ganker.rs — `0x125d5a0` → `0x1255460`   **SHIFTED(free_dist.rs+0, ganker.rs+34, simulation.rs+75, map_def.rs+0)**

- 크기 3530 → 3566 B · 명령 745 → 752
- 상수 변화 144종:
    - `0x938`(2360) 2 → 0회
    - `0x948`(2376) 0 → 2회
    - `0x14013c300`(5370004224) 1 → 0회
    - `0x140155480`(5370107008) 0 → 1회
    - `0x140f77f00`(5384929024) 0 → 2회
    - `0x140f7cbe0`(5384948704) 0 → 1회
    - `0x1410d0cc0`(5386341568) 1 → 0회
    - `0x141110540`(5386601792) 2 → 0회
    - `0x141179ff0`(5387034608) 1 → 0회
    - `0x1412554fe`(5387932926) 0 → 1회
    - `0x141255634`(5387933236) 0 → 2회
    - `0x14125563b`(5387933243) 0 → 2회
    - `0x141255660`(5387933280) 0 → 1회
    - `0x14125567c`(5387933308) 0 → 1회
    - `0x1412556a4`(5387933348) 0 → 1회
    - `0x1412556c0`(5387933376) 0 → 1회
    - `0x1412556dc`(5387933404) 0 → 1회
    - `0x1412556f8`(5387933432) 0 → 1회

### game-ai\src\plan\big_plan\passive_jungle.rs — `0x10983a0` → `0x129ba30`   **SHIFTED(+9)**

- 크기 371 → 371 B · 명령 101 → 101
- 상수 변화 16종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x14109841f`(5386109983) 1 → 0회
    - `0x14109846c`(5386110060) 1 → 0회
    - `0x1410984b5`(5386110133) 1 → 0회
    - `0x1410984f8`(5386110200) 1 → 0회
    - `0x1410984fa`(5386110202) 4 → 0회
    - `0x141098500`(5386110208) 1 → 0회
    - `0x14129baaf`(5388221103) 0 → 1회
    - `0x14129bafc`(5388221180) 0 → 1회
    - `0x14129bb45`(5388221253) 0 → 1회
    - `0x14129bb88`(5388221320) 0 → 1회
    - `0x14129bb8a`(5388221322) 0 → 4회
    - `0x14129bb90`(5388221328) 0 → 1회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x144628753`(5442275155) 0 → 1회

### game-ai\src\plan\big_plan\passive_jungle.rs — `0x10998c0` → `0x129cf20`   **SHIFTED(+9)**

- 크기 624 → 624 B · 명령 160 → 160
- 상수 변화 34종:
    - `0x1410998e6`(5386115302) 2 → 0회
    - `0x1410998f6`(5386115318) 1 → 0회
    - `0x141099914`(5386115348) 1 → 0회
    - `0x1410999bd`(5386115517) 2 → 0회
    - `0x141099a47`(5386115655) 1 → 0회
    - `0x141099a4c`(5386115660) 2 → 0회
    - `0x141099a5d`(5386115677) 1 → 0회
    - `0x141099a66`(5386115686) 2 → 0회
    - `0x141099a7c`(5386115708) 1 → 0회
    - `0x141099aa7`(5386115751) 1 → 0회
    - `0x141099af5`(5386115829) 1 → 0회
    - `0x141099afb`(5386115835) 1 → 0회
    - `0x141099b00`(5386115840) 1 → 0회
    - `0x141099b08`(5386115848) 2 → 0회
    - `0x141099b22`(5386115874) 4 → 0회
    - `0x1411317f0`(5386737648) 0 → 2회
    - `0x14129cf46`(5388226374) 0 → 2회
    - `0x14129cf56`(5388226390) 0 → 1회

### game-ai\src\plan\big_plan\passive_jungle.rs — `0x110ad40` → `0x1094cd0`   **SHIFTED(+9)**

- 크기 375 → 375 B · 명령 99 → 99
- 상수 변화 16종:
    - `0x141094cf4`(5386095860) 0 → 1회
    - `0x141094d30`(5386095920) 0 → 2회
    - `0x141094d40`(5386095936) 0 → 1회
    - `0x141094deb`(5386096107) 0 → 1회
    - `0x141094df6`(5386096118) 0 → 2회
    - `0x141094e0d`(5386096141) 0 → 1회
    - `0x141094e2a`(5386096170) 0 → 1회
    - `0x14110ad64`(5386579300) 1 → 0회
    - `0x14110ada0`(5386579360) 2 → 0회
    - `0x14110adb0`(5386579376) 1 → 0회
    - `0x14110ae5b`(5386579547) 1 → 0회
    - `0x14110ae66`(5386579558) 2 → 0회
    - `0x14110ae7d`(5386579581) 1 → 0회
    - `0x14110ae9a`(5386579610) 1 → 0회
    - `0x1444958a3`(5440624803) 2 → 0회
    - `0x144628753`(5442275155) 0 → 2회

### game-ai\src\plan\big_plan\passive_jungle.rs — `0x110d8f0` → `0x10983c0`   **SHIFTED(passive_jungle.rs+29, jungle.rs-24)**

- 크기 362 → 362 B · 명령 97 → 97
- 상수 변화 20종:
    - `0x1410983f7`(5386109943) 0 → 1회
    - `0x14109840d`(5386109965) 0 → 1회
    - `0x141098420`(5386109984) 0 → 1회
    - `0x141098431`(5386110001) 0 → 8회
    - `0x14109844b`(5386110027) 0 → 1회
    - `0x1410984a0`(5386110112) 0 → 1회
    - `0x141098502`(5386110210) 0 → 1회
    - `0x141098510`(5386110224) 0 → 3회
    - `0x14110d927`(5386590503) 1 → 0회
    - `0x14110d93d`(5386590525) 1 → 0회
    - `0x14110d950`(5386590544) 1 → 0회
    - `0x14110d961`(5386590561) 8 → 0회
    - `0x14110d97b`(5386590587) 1 → 0회
    - `0x14110d9d0`(5386590672) 1 → 0회
    - `0x14110da32`(5386590770) 1 → 0회
    - `0x14110da40`(5386590784) 3 → 0회
    - `0x144495800`(5440624640) 1 → 0회
    - `0x144495a80`(5440625280) 1 → 0회

### game-ai\src\plan\big_plan\passive_jungle.rs — `0x11a16e0` → `0x10f0b50`   **SHIFTED(passive_jungle.rs+5, blackboard.rs-5)**

- 크기 1193 → 1193 B · 명령 296 → 296
- 상수 변화 54종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140ffa090`(5385461904) 0 → 1회
    - `0x1410f0bd0`(5386472400) 0 → 1회
    - `0x1410f0bd4`(5386472404) 0 → 1회
    - `0x1410f0bf0`(5386472432) 0 → 1회
    - `0x1410f0cad`(5386472621) 0 → 1회
    - `0x1410f0cc0`(5386472640) 0 → 4회
    - `0x1410f0d4a`(5386472778) 0 → 1회
    - `0x1410f0d52`(5386472786) 0 → 1회
    - `0x1410f0d60`(5386472800) 0 → 4회
    - `0x1410f0dea`(5386472938) 0 → 1회
    - `0x1410f0df2`(5386472946) 0 → 1회
    - `0x1410f0e00`(5386472960) 0 → 4회
    - `0x1410f0e8d`(5386473101) 0 → 3회
    - `0x1410f0e95`(5386473109) 0 → 1회
    - `0x1410f0ea0`(5386473120) 0 → 4회
    - `0x1410f0f40`(5386473280) 0 → 1회

### game-ai\src\plan\big_plan\passive_jungle.rs — `0x11a1be0` → `0x10f1050`   **SHIFTED(passive_jungle.rs+5, blackboard.rs-5)**

- 크기 1193 → 1193 B · 명령 296 → 296
- 상수 변화 54종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140ffa090`(5385461904) 0 → 1회
    - `0x1410f10d0`(5386473680) 0 → 1회
    - `0x1410f10d4`(5386473684) 0 → 1회
    - `0x1410f10f0`(5386473712) 0 → 1회
    - `0x1410f11ad`(5386473901) 0 → 1회
    - `0x1410f11c0`(5386473920) 0 → 4회
    - `0x1410f124a`(5386474058) 0 → 1회
    - `0x1410f1252`(5386474066) 0 → 1회
    - `0x1410f1260`(5386474080) 0 → 4회
    - `0x1410f12ea`(5386474218) 0 → 1회
    - `0x1410f12f2`(5386474226) 0 → 1회
    - `0x1410f1300`(5386474240) 0 → 4회
    - `0x1410f138d`(5386474381) 0 → 3회
    - `0x1410f1395`(5386474389) 0 → 1회
    - `0x1410f13a0`(5386474400) 0 → 4회
    - `0x1410f1440`(5386474560) 0 → 1회

### game-ai\src\plan\big_plan\passive_jungle.rs — `0x11a2410` → `0x10f1550`   **SHIFTED(passive_jungle.rs+9, blackboard.rs-5)**

- 크기 1193 → 1193 B · 명령 296 → 296
- 상수 변화 54종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140ffa090`(5385461904) 0 → 1회
    - `0x1410f15d0`(5386474960) 0 → 1회
    - `0x1410f15d4`(5386474964) 0 → 1회
    - `0x1410f15f0`(5386474992) 0 → 1회
    - `0x1410f16ad`(5386475181) 0 → 1회
    - `0x1410f16c0`(5386475200) 0 → 4회
    - `0x1410f174a`(5386475338) 0 → 1회
    - `0x1410f1752`(5386475346) 0 → 1회
    - `0x1410f1760`(5386475360) 0 → 4회
    - `0x1410f17ea`(5386475498) 0 → 1회
    - `0x1410f17f2`(5386475506) 0 → 1회
    - `0x1410f1800`(5386475520) 0 → 4회
    - `0x1410f188d`(5386475661) 0 → 3회
    - `0x1410f1895`(5386475669) 0 → 1회
    - `0x1410f18a0`(5386475680) 0 → 4회
    - `0x1410f1940`(5386475840) 0 → 1회

### game-ai\src\plan\big_plan\passive_line.rs — `0x11fa1e0` → `0x12414d0`   **SHIFTED(+3)**

- 크기 1483 → 1483 B · 명령 323 → 323
- 상수 변화 60종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140f482d0`(5384733392) 5 → 0회
    - `0x140f59240`(5384802880) 0 → 5회
    - `0x1410c94e0`(5386310880) 0 → 10회
    - `0x141180440`(5387060288) 10 → 0회
    - `0x1411fa2de`(5387559646) 3 → 0회
    - `0x1411fa2f7`(5387559671) 2 → 0회
    - `0x1411fa386`(5387559814) 3 → 0회
    - `0x1411fa3a7`(5387559847) 2 → 0회
    - `0x1411fa436`(5387559990) 3 → 0회
    - `0x1411fa457`(5387560023) 2 → 0회
    - `0x1411fa4e6`(5387560166) 3 → 0회
    - `0x1411fa507`(5387560199) 2 → 0회
    - `0x1411fa596`(5387560342) 3 → 0회
    - `0x1411fa5b7`(5387560375) 2 → 0회
    - `0x1411fa5c8`(5387560392) 2 → 0회
    - `0x1411fa5d6`(5387560406) 1 → 0회

### game-ai\src\plan\big_plan\passive_line.rs — `0x11fb320` → `0x1248f80`   **SHIFTED(+8)**

- 크기 809 → 809 B · 명령 188 → 188
- 상수 변화 38종:
    - `0xcb0`(3248) 0 → 1회
    - `0xd00`(3328) 1 → 0회
    - `0x1411fb36e`(5387563886) 1 → 0회
    - `0x1411fb377`(5387563895) 1 → 0회
    - `0x1411fb385`(5387563909) 1 → 0회
    - `0x1411fb3b8`(5387563960) 3 → 0회
    - `0x1411fb3c5`(5387563973) 2 → 0회
    - `0x1411fb400`(5387564032) 2 → 0회
    - `0x1411fb409`(5387564041) 1 → 0회
    - `0x1411fb45a`(5387564122) 1 → 0회
    - `0x1411fb45f`(5387564127) 1 → 0회
    - `0x1411fb469`(5387564137) 3 → 0회
    - `0x1411fb5f9`(5387564537) 4 → 0회
    - `0x1411fb60d`(5387564557) 1 → 0회
    - `0x1411fb633`(5387564595) 1 → 0회
    - `0x141228a00`(5387749888) 1 → 0회
    - `0x14122b390`(5387760528) 1 → 0회
    - `0x141248fce`(5387882446) 0 → 1회

### game-ai\src\plan\big_plan\passive_line.rs — `0x1228a00` → `0x1250580`   **SHIFTED(passive_line.rs+3, simulation.rs+86, utils.rs+0)**

- 크기 3309 → 3309 B · 명령 773 → 773
- 상수 변화 162종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x14013c300`(5370004224) 2 → 0회
    - `0x140155480`(5370107008) 0 → 2회
    - `0x140f1b3a0`(5384549280) 1 → 0회
    - `0x140f482d0`(5384733392) 4 → 0회
    - `0x140f59240`(5384802880) 0 → 4회
    - `0x140f59ae0`(5384805088) 1 → 0회
    - `0x140ff8d90`(5385457040) 0 → 1회
    - `0x140ffa090`(5385461904) 0 → 2회
    - `0x141030590`(5385684368) 1 → 0회
    - `0x1410c94e0`(5386310880) 0 → 3회
    - `0x1410cac10`(5386316816) 0 → 1회
    - `0x141156e30`(5386890800) 0 → 1회
    - `0x1411650f0`(5386948848) 1 → 0회
    - `0x141180440`(5387060288) 3 → 0회
    - `0x141181dd0`(5387066832) 1 → 0회
    - `0x141197140`(5387153728) 0 → 1회

### game-ai\src\plan\big_plan\passive_line.rs — `0x12297f0` → `0x1251370`   **SHIFTED(+3)**

- 크기 447 → 447 B · 명령 120 → 120
- 상수 변화 30종:
    - `0x140f482d0`(5384733392) 1 → 0회
    - `0x140f59240`(5384802880) 0 → 1회
    - `0x1412298e5`(5387753701) 8 → 0회
    - `0x141229901`(5387753729) 9 → 0회
    - `0x141229911`(5387753745) 1 → 0회
    - `0x141229931`(5387753777) 4 → 0회
    - `0x141229949`(5387753801) 1 → 0회
    - `0x14122995b`(5387753819) 3 → 0회
    - `0x141229967`(5387753831) 1 → 0회
    - `0x14122998e`(5387753870) 1 → 0회
    - `0x14122999c`(5387753884) 1 → 0회
    - `0x141251465`(5387916389) 0 → 8회
    - `0x141251481`(5387916417) 0 → 9회
    - `0x141251491`(5387916433) 0 → 1회
    - `0x1412514b1`(5387916465) 0 → 4회
    - `0x1412514c9`(5387916489) 0 → 1회
    - `0x1412514db`(5387916507) 0 → 3회
    - `0x1412514e7`(5387916519) 0 → 1회

### game-ai\src\plan\handler.rs — `0xff7800` → `0xfd4aa0`   **SHIFTED(handler.rs-3, utils.rs+0)**

- 크기 1737 → 1719 B · 명령 413 → 415
- 상수 변화 70종:
    - `0x14015ade0`(5370129888) 1 → 0회
    - `0x140fd4b7e`(5385309054) 0 → 1회
    - `0x140fd4b8a`(5385309066) 0 → 1회
    - `0x140fd4b8c`(5385309068) 0 → 2회
    - `0x140fd4c02`(5385309186) 0 → 1회
    - `0x140fd4c13`(5385309203) 0 → 1회
    - `0x140fd4cc0`(5385309376) 0 → 2회
    - `0x140fd4cf0`(5385309424) 0 → 3회
    - `0x140fd4d23`(5385309475) 0 → 1회
    - `0x140fd4d58`(5385309528) 0 → 5회
    - `0x140fd4d9c`(5385309596) 0 → 1회
    - `0x140fd4dde`(5385309662) 0 → 2회
    - `0x140fd4e61`(5385309793) 0 → 1회
    - `0x140fd4e7e`(5385309822) 0 → 1회
    - `0x140fd4e99`(5385309849) 0 → 1회
    - `0x140fd4ead`(5385309869) 0 → 4회
    - `0x140fd4f5f`(5385310047) 0 → 2회
    - `0x140fd5025`(5385310245) 0 → 2회

### game-ai\src\plan\handler.rs — `0xff7f50` → `0xfd51e0`   **SHIFTED(handler.rs-3, utils.rs+0)**

- 크기 1359 → 1343 B · 명령 320 → 318
- 상수 변화 57종:
    - `0x14015ade0`(5370129888) 1 → 0회
    - `0x140fd52a4`(5385310884) 0 → 1회
    - `0x140fd52b0`(5385310896) 0 → 1회
    - `0x140fd530c`(5385310988) 0 → 2회
    - `0x140fd5362`(5385311074) 0 → 1회
    - `0x140fd539c`(5385311132) 0 → 1회
    - `0x140fd543a`(5385311290) 0 → 1회
    - `0x140fd5457`(5385311319) 0 → 2회
    - `0x140fd54a2`(5385311394) 0 → 2회
    - `0x140fd54e2`(5385311458) 0 → 4회
    - `0x140fd559c`(5385311644) 0 → 2회
    - `0x140fd55c0`(5385311680) 0 → 1회
    - `0x140fd55cb`(5385311691) 0 → 1회
    - `0x140fd55e7`(5385311719) 0 → 1회
    - `0x140fd5609`(5385311753) 0 → 1회
    - `0x140fd560b`(5385311755) 0 → 1회
    - `0x140fd569a`(5385311898) 0 → 2회
    - `0x140fd56b1`(5385311921) 0 → 1회

### game-ai\src\plan\handler.rs — `0xfc6340` → `0xf93ce0`   **SHIFTED(-3)**

- 크기 1751 → 1719 B · 명령 369 → 366
- 상수 변화 86종:
    - `0xa88`(2696) 0 → 2회
    - `0xa98`(2712) 2 → 0회
    - `0x140f87bd0`(5384993744) 0 → 1회
    - `0x140f8be90`(5385010832) 0 → 1회
    - `0x140f93d71`(5385043313) 0 → 2회
    - `0x140f93db3`(5385043379) 0 → 2회
    - `0x140f93df9`(5385043449) 0 → 2회
    - `0x140f93e1c`(5385043484) 0 → 2회
    - `0x140f93e23`(5385043491) 0 → 1회
    - `0x140f93e38`(5385043512) 0 → 1회
    - `0x140f93e53`(5385043539) 0 → 1회
    - `0x140f93e63`(5385043555) 0 → 1회
    - `0x140f93ec4`(5385043652) 0 → 1회
    - `0x140f93f6b`(5385043819) 0 → 2회
    - `0x140f94008`(5385043976) 0 → 1회
    - `0x140f9404b`(5385044043) 0 → 2회
    - `0x140f94170`(5385044336) 0 → 1회
    - `0x140f941b0`(5385044400) 0 → 2회

### game-ai\src\plan\handler.rs — `0xfc7810` → `0xfa5a80`   **SHIFTED(+4)**

- 크기 881 → 913 B · 명령 210 → 223
- 상수 변화 52종:
    - `0xf8`(248) 0 → 1회
    - `0xf9`(249) 2 → 3회
    - `0x540`(1344) 2 → 3회
    - `0x25b0`(9648) 0 → 1회
    - `0x2600`(9728) 1 → 0회
    - `0x140f8be90`(5385010832) 0 → 1회
    - `0x140fa5ab0`(5385116336) 0 → 1회
    - `0x140fa5b6c`(5385116524) 0 → 2회
    - `0x140fa5b9c`(5385116572) 0 → 1회
    - `0x140fa5bb2`(5385116594) 0 → 1회
    - `0x140fa5bc5`(5385116613) 0 → 9회
    - `0x140fa5c67`(5385116775) 0 → 2회
    - `0x140fa5c97`(5385116823) 0 → 8회
    - `0x140fa5cc0`(5385116864) 0 → 1회
    - `0x140fa5cdf`(5385116895) 0 → 1회
    - `0x140fa5ceb`(5385116907) 0 → 1회
    - `0x140fa5d00`(5385116928) 0 → 1회
    - `0x140fa5d20`(5385116960) 0 → 3회

### game-ai\src\plan\handler\assign.rs — `0x118b2d0` → `0x109bc80`   **SHIFTED(+33)**

- 크기 83 → 83 B · 명령 23 → 23
- 상수 변화 10종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x14109bca4`(5386124452) 0 → 1회
    - `0x14109bca9`(5386124457) 0 → 1회
    - `0x14109bcbd`(5386124477) 0 → 1회
    - `0x14118b2f4`(5387105012) 1 → 0회
    - `0x14118b2f9`(5387105017) 1 → 0회
    - `0x14118b30d`(5387105037) 1 → 0회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x144628753`(5442275155) 0 → 1회

### game-ai\src\plan\handler\assign.rs — `0x118b680` → `0x109c030`   **SHIFTED(+13)**

- 크기 249 → 249 B · 명령 67 → 67
- 상수 변화 18종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x14109c094`(5386125460) 0 → 1회
    - `0x14109c099`(5386125465) 0 → 1회
    - `0x14109c0c9`(5386125513) 0 → 2회
    - `0x14109c0cf`(5386125519) 0 → 1회
    - `0x14109c107`(5386125575) 0 → 2회
    - `0x14109c109`(5386125577) 0 → 9회
    - `0x14109c113`(5386125587) 0 → 1회
    - `0x14118b6e4`(5387106020) 1 → 0회
    - `0x14118b6e9`(5387106025) 1 → 0회
    - `0x14118b719`(5387106073) 2 → 0회
    - `0x14118b71f`(5387106079) 1 → 0회
    - `0x14118b757`(5387106135) 2 → 0회
    - `0x14118b759`(5387106137) 9 → 0회
    - `0x14118b763`(5387106147) 1 → 0회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x144628753`(5442275155) 0 → 1회

### game-ai\src\plan\handler\assign.rs — `0x118b780` → `0x109c130`   **SHIFTED(+33)**

- 크기 1020 → 1020 B · 명령 252 → 252
- 상수 변화 30종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x14109c240`(5386125888) 0 → 3회
    - `0x14109c24a`(5386125898) 0 → 1회
    - `0x14109c2f5`(5386126069) 0 → 3회
    - `0x14109c2ff`(5386126079) 0 → 1회
    - `0x14109c3aa`(5386126250) 0 → 3회
    - `0x14109c3b4`(5386126260) 0 → 1회
    - `0x14109c45f`(5386126431) 0 → 3회
    - `0x14109c469`(5386126441) 0 → 1회
    - `0x14109c4eb`(5386126571) 0 → 5회
    - `0x14109c4ed`(5386126573) 0 → 10회
    - `0x14109c4fd`(5386126589) 0 → 1회
    - `0x14109c516`(5386126614) 0 → 1회
    - `0x14109c530`(5386126640) 0 → 5회
    - `0x14118b890`(5387106448) 3 → 0회
    - `0x14118b89a`(5387106458) 1 → 0회
    - `0x14118b945`(5387106629) 3 → 0회

### game-ai\src\plan\handler\assign.rs — `0x118be20` → `0x109c8b0`   **SHIFTED(+33)**

- 크기 258 → 258 B · 명령 72 → 72
- 상수 변화 16종:
    - `0x140f898e0`(5385001184) 1 → 0회
    - `0x140f8a250`(5385003600) 1 → 0회
    - `0x14109c91b`(5386127643) 0 → 2회
    - `0x14109c91d`(5386127645) 0 → 7회
    - `0x14109c984`(5386127748) 0 → 1회
    - `0x14109c98b`(5386127755) 0 → 2회
    - `0x14109c99c`(5386127772) 0 → 1회
    - `0x14118be8b`(5387107979) 2 → 0회
    - `0x14118be8d`(5387107981) 7 → 0회
    - `0x14118bef4`(5387108084) 1 → 0회
    - `0x14118befb`(5387108091) 2 → 0회
    - `0x14118bf0c`(5387108108) 1 → 0회
    - `0x141226510`(5387740432) 0 → 1회
    - `0x141226e30`(5387742768) 0 → 1회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x144628753`(5442275155) 0 → 1회

### game-ai\src\plan\handler\assign.rs — `0x118c540` → `0x109cfc0`   **SHIFTED(+13)**

- 크기 194 → 194 B · 명령 53 → 53
- 상수 변화 20종:
    - `0x14109cff0`(5386129392) 0 → 5회
    - `0x14109cff5`(5386129397) 0 → 1회
    - `0x14109d009`(5386129417) 0 → 1회
    - `0x14109d01b`(5386129435) 0 → 2회
    - `0x14109d042`(5386129474) 0 → 1회
    - `0x14109d04c`(5386129484) 0 → 1회
    - `0x14109d058`(5386129496) 0 → 1회
    - `0x14109d068`(5386129512) 0 → 1회
    - `0x14109d06f`(5386129519) 0 → 1회
    - `0x14118c570`(5387109744) 5 → 0회
    - `0x14118c575`(5387109749) 1 → 0회
    - `0x14118c589`(5387109769) 1 → 0회
    - `0x14118c59b`(5387109787) 2 → 0회
    - `0x14118c5c2`(5387109826) 1 → 0회
    - `0x14118c5cc`(5387109836) 1 → 0회
    - `0x14118c5d8`(5387109848) 1 → 0회
    - `0x14118c5e8`(5387109864) 1 → 0회
    - `0x14118c5ef`(5387109871) 1 → 0회

### game-ai\src\plan\handler\assign.rs — `0x118bf30` → `0x109c9c0`   **SHIFTED(+13)**

- 크기 1312 → 1306 B · 명령 343 → 343
- 상수 변화 82종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x14109ca13`(5386127891) 0 → 1회
    - `0x14109ca2f`(5386127919) 0 → 1회
    - `0x14109ca4b`(5386127947) 0 → 2회
    - `0x14109caeb`(5386128107) 0 → 2회
    - `0x14109cafc`(5386128124) 0 → 2회
    - `0x14109cb27`(5386128167) 0 → 1회
    - `0x14109cb74`(5386128244) 0 → 1회
    - `0x14109cb78`(5386128248) 0 → 2회
    - `0x14109cb99`(5386128281) 0 → 1회
    - `0x14109cb9c`(5386128284) 0 → 2회
    - `0x14109cbf2`(5386128370) 0 → 1회
    - `0x14109cbf6`(5386128374) 0 → 2회
    - `0x14109cc17`(5386128407) 0 → 1회
    - `0x14109cc1a`(5386128410) 0 → 1회
    - `0x14109cc70`(5386128496) 0 → 1회
    - `0x14109cc74`(5386128500) 0 → 2회

### game-ai\src\plan\handler\assign.rs — `0xfd14c0` → `0xfaf5f0`   **SHIFTED(assign.rs+13, game.rs+0)**

- 크기 1636 → 1602 B · 명령 342 → 341
- 상수 변화 85종:
    - `0x38`(56) 0 → 2회
    - `0x48`(72) 2 → 0회
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140f87bd0`(5384993744) 0 → 3회
    - `0x140fa7b30`(5385124656) 3 → 0회
    - `0x140faed90`(5385153936) 0 → 1회
    - `0x140faf64e`(5385156174) 0 → 1회
    - `0x140faf699`(5385156249) 0 → 1회
    - `0x140faf6a0`(5385156256) 0 → 1회
    - `0x140faf6a5`(5385156261) 0 → 1회
    - `0x140faf6ac`(5385156268) 0 → 1회
    - `0x140faf6af`(5385156271) 0 → 1회
    - `0x140faf6ec`(5385156332) 0 → 1회
    - `0x140faf773`(5385156467) 0 → 1회
    - `0x140faf77a`(5385156474) 0 → 1회
    - `0x140faf784`(5385156484) 0 → 2회
    - `0x140faf78b`(5385156491) 0 → 3회

### game-ai\src\plan\handler\assign.rs — `0x1103c60` → `0x108f8f0`   **SHIFTED(+33)**

- 크기 961 → 961 B · 명령 209 → 209
- 상수 변화 43종:
    - `0x1798`(6040) 0 → 1회
    - `0x140fbdb40`(5385214784) 0 → 1회
    - `0x140fbe5c0`(5385217472) 0 → 1회
    - `0x140fbe7f0`(5385218032) 0 → 1회
    - `0x140fbed50`(5385219408) 0 → 1회
    - `0x140fc05e0`(5385225696) 0 → 3회
    - `0x140fe02b0`(5385355952) 1 → 0회
    - `0x140fe0640`(5385356864) 1 → 0회
    - `0x140fe0870`(5385357424) 1 → 0회
    - `0x140fe0dd0`(5385358800) 1 → 0회
    - `0x140fe2560`(5385364832) 3 → 0회
    - `0x14108f9ea`(5386074602) 0 → 1회
    - `0x14108fa05`(5386074629) 0 → 1회
    - `0x14108fa4a`(5386074698) 0 → 2회
    - `0x14108fa4e`(5386074702) 0 → 1회
    - `0x14108fa60`(5386074720) 0 → 12회
    - `0x14108fa68`(5386074728) 0 → 1회
    - `0x14108faa0`(5386074784) 0 → 1회

### game-ai\src\plan\handler\engage.rs — `0xfa87f0` → `0xf88880`   **SHIFTED(-55)**

- 크기 1024 → 1024 B · 명령 252 → 252
- 상수 변화 54종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140f888fa`(5384997114) 0 → 1회
    - `0x140f88905`(5384997125) 0 → 1회
    - `0x140f88955`(5384997205) 0 → 1회
    - `0x140f88963`(5384997219) 0 → 4회
    - `0x140f88970`(5384997232) 0 → 1회
    - `0x140f889c3`(5384997315) 0 → 1회
    - `0x140f889cd`(5384997325) 0 → 1회
    - `0x140f88a1d`(5384997405) 0 → 2회
    - `0x140f88a21`(5384997409) 0 → 4회
    - `0x140f88a27`(5384997415) 0 → 1회
    - `0x140f88a30`(5384997424) 0 → 1회
    - `0x140f88a83`(5384997507) 0 → 1회
    - `0x140f88a8d`(5384997517) 0 → 1회
    - `0x140f88ae1`(5384997601) 0 → 4회
    - `0x140f88ae7`(5384997607) 0 → 1회
    - `0x140f88af0`(5384997616) 0 → 1회

### game-ai\src\plan\handler\engage.rs — `0xfd3330` → `0xfb1370`   **SHIFTED(+12)**

- 크기 161 → 161 B · 명령 42 → 42
- 상수 변화 12종:
    - `0x140fb13a4`(5385163684) 0 → 1회
    - `0x140fb13ac`(5385163692) 0 → 1회
    - `0x140fb13ca`(5385163722) 0 → 1회
    - `0x140fb13e5`(5385163749) 0 → 2회
    - `0x140fb13fb`(5385163771) 0 → 1회
    - `0x140fd3364`(5385302884) 1 → 0회
    - `0x140fd336c`(5385302892) 1 → 0회
    - `0x140fd338a`(5385302922) 1 → 0회
    - `0x140fd33a5`(5385302949) 2 → 0회
    - `0x140fd33bb`(5385302971) 1 → 0회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x144628753`(5442275155) 0 → 1회

### game-ai\src\plan\handler\engage.rs — `0x11a6700` → `0x10f4520`   **SHIFTED(-9)**

- 크기 378 → 378 B · 명령 106 → 106
- 상수 변화 18종:
    - `0x140ffa090`(5385461904) 0 → 1회
    - `0x1410f4580`(5386487168) 0 → 2회
    - `0x1410f4600`(5386487296) 0 → 3회
    - `0x1410f460f`(5386487311) 0 → 1회
    - `0x1410f4619`(5386487321) 0 → 1회
    - `0x1410f4638`(5386487352) 0 → 1회
    - `0x1410f4658`(5386487384) 0 → 2회
    - `0x1410f468b`(5386487435) 0 → 1회
    - `0x1411a6760`(5387216736) 2 → 0회
    - `0x1411a67e0`(5387216864) 3 → 0회
    - `0x1411a67ef`(5387216879) 1 → 0회
    - `0x1411a67f9`(5387216889) 1 → 0회
    - `0x1411a6818`(5387216920) 1 → 0회
    - `0x1411a6838`(5387216952) 2 → 0회
    - `0x1411a686b`(5387217003) 1 → 0회
    - `0x141b37fa0`(5397249952) 1 → 0회
    - `0x144495bb0`(5440625584) 1 → 0회
    - `0x144628a60`(5442275936) 0 → 1회

### game-ai\src\plan\handler\engage.rs — `0x126eb90` → `0xfe07a0`   **SHIFTED(local.rs+0, engage.rs+3)**

- 크기 216 → 216 B · 명령 64 → 64
- 상수 변화 18종:
    - `0x140fe07fb`(5385357307) 0 → 5회
    - `0x140fe07ff`(5385357311) 0 → 1회
    - `0x140fe083a`(5385357370) 0 → 1회
    - `0x140fe0844`(5385357380) 0 → 1회
    - `0x140fe0852`(5385357394) 0 → 1회
    - `0x140fe0860`(5385357408) 0 → 1회
    - `0x14126ebeb`(5388037099) 5 → 0회
    - `0x14126ebef`(5388037103) 1 → 0회
    - `0x14126ec2a`(5388037162) 1 → 0회
    - `0x14126ec34`(5388037172) 1 → 0회
    - `0x14126ec42`(5388037186) 1 → 0회
    - `0x14126ec50`(5388037200) 1 → 0회
    - `0x144495780`(5440624512) 1 → 0회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회
    - `0x144628630`(5442274864) 0 → 1회
    - `0x144628753`(5442275155) 0 → 1회
    - `0x1447573d0`(5443515344) 0 → 1회

### game-ai\src\plan\handler\engage.rs — `0xfd33e0` → `0xfb1420`   **SHIFTED(vec.rs+0, engage.rs-52, team_plan.rs+33, simulation.rs+86)**

- 크기 1365 → 1349 B · 명령 327 → 327
- 상수 변화 78종:
    - `0x938`(2360) 0 → 1회
    - `0x968`(2408) 1 → 0회
    - `0x140fb15b0`(5385164208) 0 → 1회
    - `0x140fb15bd`(5385164221) 0 → 1회
    - `0x140fb15cc`(5385164236) 0 → 1회
    - `0x140fb15d4`(5385164244) 0 → 1회
    - `0x140fb1600`(5385164288) 0 → 1회
    - `0x140fb1620`(5385164320) 0 → 1회
    - `0x140fb1640`(5385164352) 0 → 1회
    - `0x140fb1643`(5385164355) 0 → 1회
    - `0x140fb1660`(5385164384) 0 → 1회
    - `0x140fb1680`(5385164416) 0 → 1회
    - `0x140fb1685`(5385164421) 0 → 1회
    - `0x140fb1689`(5385164425) 0 → 1회
    - `0x140fb1693`(5385164435) 0 → 2회
    - `0x140fb16a1`(5385164449) 0 → 1회
    - `0x140fb16e0`(5385164512) 0 → 5회
    - `0x140fb16f2`(5385164530) 0 → 2회

### game-ai\src\plan\handler\engage.rs — `0x118e6c0` → `0x1220e00`   **SHIFTED(engage.rs-61, game.rs+0)**

- 크기 1265 → 1263 B · 명령 327 → 327
- 상수 변화 74종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140ffa090`(5385461904) 0 → 1회
    - `0x14100b2e0`(5385532128) 1 → 0회
    - `0x1410145c0`(5385569728) 1 → 0회
    - `0x141017100`(5385580800) 1 → 0회
    - `0x141019590`(5385590160) 1 → 0회
    - `0x141040ef0`(5385752304) 0 → 1회
    - `0x14105a0b0`(5385855152) 0 → 1회
    - `0x14105c520`(5385864480) 0 → 1회
    - `0x14105ef30`(5385875248) 0 → 1회
    - `0x14118e70c`(5387118348) 1 → 0회
    - `0x14118e73e`(5387118398) 2 → 0회
    - `0x14118e740`(5387118400) 1 → 0회
    - `0x14118e754`(5387118420) 1 → 0회
    - `0x14118e78f`(5387118479) 1 → 0회
    - `0x14118e7fa`(5387118586) 2 → 0회
    - `0x14118e7ff`(5387118591) 1 → 0회

### game-ai\src\plan\handler\engage.rs — `0x1192b90` → `0x1231120`   **SHIFTED(ai_utils.rs+29, engage.rs-52, entity.rs+53)**

- 크기 1104 → 1094 B · 명령 260 → 260
- 상수 변화 41종:
    - `0x140f482d0`(5384733392) 2 → 0회
    - `0x140f4e9d0`(5384759760) 1 → 0회
    - `0x140f59240`(5384802880) 0 → 1회
    - `0x141053db0`(5385829808) 0 → 1회
    - `0x1410c94e0`(5386310880) 0 → 1회
    - `0x14115c190`(5386912144) 1 → 0회
    - `0x141180440`(5387060288) 1 → 0회
    - `0x141192bd8`(5387135960) 1 → 0회
    - `0x141192bef`(5387135983) 1 → 0회
    - `0x141192c2b`(5387136043) 1 → 0회
    - `0x141192cb9`(5387136185) 3 → 0회
    - `0x141192d08`(5387136264) 1 → 0회
    - `0x141192d89`(5387136393) 1 → 0회
    - `0x141192dcf`(5387136463) 5 → 0회
    - `0x141192e8f`(5387136655) 1 → 0회
    - `0x141192eeb`(5387136747) 2 → 0회
    - `0x141192f89`(5387136905) 13 → 0회
    - `0x141192f8b`(5387136907) 2 → 0회

### game-ai\src\plan\handler\engage.rs — `0xfd39e0` → `0xfb1a10`   **SHIFTED(engage.rs+3, simulation.rs+86)**

- 크기 569 → 553 B · 명령 140 → 137
- 상수 변화 28종:
    - `0xb0`(176) 0 → 2회
    - `0xc0`(192) 2 → 0회
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140fb1b30`(5385165616) 0 → 1회
    - `0x140fb1b60`(5385165664) 0 → 1회
    - `0x140fb1b87`(5385165703) 0 → 2회
    - `0x140fb1bee`(5385165806) 0 → 1회
    - `0x140fb1c00`(5385165824) 0 → 1회
    - `0x140fb1c0e`(5385165838) 0 → 1회
    - `0x140fb1c21`(5385165857) 0 → 1회
    - `0x140fd3b10`(5385304848) 1 → 0회
    - `0x140fd3b40`(5385304896) 1 → 0회
    - `0x140fd3b67`(5385304935) 2 → 0회
    - `0x140fd3bce`(5385305038) 1 → 0회
    - `0x140fd3be0`(5385305056) 1 → 0회
    - `0x140fd3bee`(5385305070) 1 → 0회
    - `0x140fd3c01`(5385305089) 1 → 0회

### game-ai\src\plan\handler\engage.rs — `0xfd4050` → `0xfb2070`   **SHIFTED(-10)**

- 크기 737 → 713 B · 명령 180 → 177
- 상수 변화 34종:
    - `0x140f482d0`(5384733392) 1 → 0회
    - `0x140fb20c9`(5385167049) 0 → 1회
    - `0x140fb20d6`(5385167062) 0 → 1회
    - `0x140fb217e`(5385167230) 0 → 5회
    - `0x140fb2210`(5385167376) 0 → 2회
    - `0x140fb2243`(5385167427) 0 → 3회
    - `0x140fb2263`(5385167459) 0 → 1회
    - `0x140fb22c3`(5385167555) 0 → 1회
    - `0x140fb22d1`(5385167569) 0 → 7회
    - `0x140fb22d3`(5385167571) 0 → 6회
    - `0x140fb22e2`(5385167586) 0 → 1회
    - `0x140fb22f6`(5385167606) 0 → 2회
    - `0x140fb22fc`(5385167612) 0 → 2회
    - `0x140fb230d`(5385167629) 0 → 1회
    - `0x140fb2323`(5385167651) 0 → 1회
    - `0x140fd1190`(5385294224) 0 → 1회
    - `0x140fd40a9`(5385306281) 1 → 0회
    - `0x140fd40b6`(5385306294) 1 → 0회

### game-ai\src\plan\handler\engage.rs — `0xfd4a50` → `0xfb26c0`   **SHIFTED(+12)**

- 크기 778 → 762 B · 명령 175 → 175
- 상수 변화 26종:
    - `0x140f16e60`(5384531552) 1 → 0회
    - `0x140fb27a3`(5385168803) 0 → 15회
    - `0x140fb27b7`(5385168823) 0 → 1회
    - `0x140fb283d`(5385168957) 0 → 1회
    - `0x140fb28b3`(5385169075) 0 → 1회
    - `0x140fb28f1`(5385169137) 0 → 1회
    - `0x140fb28fe`(5385169150) 0 → 2회
    - `0x140fb2993`(5385169299) 0 → 1회
    - `0x140fb29a4`(5385169316) 0 → 1회
    - `0x140fd4b3d`(5385308989) 15 → 0회
    - `0x140fd4b51`(5385309009) 1 → 0회
    - `0x140fd4bdd`(5385309149) 1 → 0회
    - `0x140fd4c53`(5385309267) 1 → 0회
    - `0x140fd4c91`(5385309329) 1 → 0회
    - `0x140fd4c9e`(5385309342) 2 → 0회
    - `0x140fd4d33`(5385309491) 1 → 0회
    - `0x140fd4d44`(5385309508) 1 → 0회
    - `0x14104a0c0`(5385789632) 0 → 1회

### game-ai\src\plan\handler\engage.rs — `0xfd5340` → `0xfb3fd0`   **SHIFTED(+12)**

- 크기 2024 → 1964 B · 명령 408 → 408
- 상수 변화 80종:
    - `0x140f41ce0`(5384707296) 2 → 0회
    - `0x140f4d3c0`(5384754112) 1 → 0회
    - `0x140f78830`(5384931376) 0 → 1회
    - `0x140fb2400`(5385167872) 0 → 1회
    - `0x140fb4096`(5385175190) 0 → 2회
    - `0x140fb40f1`(5385175281) 0 → 3회
    - `0x140fb412a`(5385175338) 0 → 5회
    - `0x140fb4194`(5385175444) 0 → 1회
    - `0x140fb41b8`(5385175480) 0 → 1회
    - `0x140fb41d4`(5385175508) 0 → 1회
    - `0x140fb422f`(5385175599) 0 → 1회
    - `0x140fb424e`(5385175630) 0 → 1회
    - `0x140fb4258`(5385175640) 0 → 2회
    - `0x140fb4269`(5385175657) 0 → 1회
    - `0x140fb42b5`(5385175733) 0 → 4회
    - `0x140fb42c2`(5385175746) 0 → 4회
    - `0x140fb4314`(5385175828) 0 → 1회
    - `0x140fb435f`(5385175903) 0 → 2회

### game-ai\src\plan\handler\lane_ops.rs — `0xf651c0` → `0x11f15e0`   **SHIFTED(+8)**

- 크기 487 → 487 B · 명령 128 → 128
- 상수 변화 34종:
    - `0x140f651db`(5384851931) 8 → 0회
    - `0x140f651dd`(5384851933) 1 → 0회
    - `0x140f651e3`(5384851939) 1 → 0회
    - `0x140f65208`(5384851976) 1 → 0회
    - `0x140f65216`(5384851990) 2 → 0회
    - `0x140f65241`(5384852033) 1 → 0회
    - `0x140f6524f`(5384852047) 2 → 0회
    - `0x140f6527d`(5384852093) 1 → 0회
    - `0x140f652a4`(5384852132) 2 → 0회
    - `0x140f652c1`(5384852161) 1 → 0회
    - `0x140f65330`(5384852272) 1 → 0회
    - `0x140f6535a`(5384852314) 1 → 0회
    - `0x140f6535e`(5384852318) 1 → 0회
    - `0x140f6536b`(5384852331) 1 → 0회
    - `0x140f65381`(5384852353) 1 → 0회
    - `0x140f65394`(5384852372) 1 → 0회
    - `0x1411f15fb`(5387523579) 0 → 8회
    - `0x1411f15fd`(5387523581) 0 → 1회

### game-ai\src\plan\handler\lane_ops.rs — `0xf85b00` → `0x1222840`   **SHIFTED(+8)**

- 크기 2929 → 2929 B · 명령 715 → 715
- 상수 변화 172종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140f85b7d`(5384985469) 1 → 0회
    - `0x140f85b96`(5384985494) 1 → 0회
    - `0x140f85bc1`(5384985537) 1 → 0회
    - `0x140f85bd7`(5384985559) 1 → 0회
    - `0x140f85bff`(5384985599) 1 → 0회
    - `0x140f85c26`(5384985638) 2 → 0회
    - `0x140f85c29`(5384985641) 4 → 0회
    - `0x140f85c39`(5384985657) 1 → 0회
    - `0x140f85c60`(5384985696) 1 → 0회
    - `0x140f85c86`(5384985734) 2 → 0회
    - `0x140f85c88`(5384985736) 4 → 0회
    - `0x140f85c9b`(5384985755) 1 → 0회
    - `0x140f85ccd`(5384985805) 1 → 0회
    - `0x140f85cf5`(5384985845) 2 → 0회
    - `0x140f85cf7`(5384985847) 4 → 0회
    - `0x140f85d0e`(5384985870) 1 → 0회

### game-ai\src\plan\handler\lane_ops.rs — `0xf8a250` → `0x1226e30`   **SHIFTED(+8)**

- 크기 311 → 311 B · 명령 91 → 91
- 상수 변화 24종:
    - `0x140f8a280`(5385003648) 1 → 0회
    - `0x140f8a28a`(5385003658) 1 → 0회
    - `0x140f8a299`(5385003673) 1 → 0회
    - `0x140f8a2be`(5385003710) 3 → 0회
    - `0x140f8a2c0`(5385003712) 5 → 0회
    - `0x140f8a2cb`(5385003723) 1 → 0회
    - `0x140f8a2ef`(5385003759) 1 → 0회
    - `0x140f8a352`(5385003858) 1 → 0회
    - `0x140f8a36e`(5385003886) 1 → 0회
    - `0x1410caf70`(5386317680) 0 → 1회
    - `0x141182140`(5387067712) 1 → 0회
    - `0x141226e60`(5387742816) 0 → 1회
    - `0x141226e6a`(5387742826) 0 → 1회
    - `0x141226e79`(5387742841) 0 → 1회
    - `0x141226e9e`(5387742878) 0 → 3회
    - `0x141226ea0`(5387742880) 0 → 5회
    - `0x141226eab`(5387742891) 0 → 1회
    - `0x141226ecf`(5387742927) 0 → 1회

### game-ai\src\plan\handler\lane_ops.rs — `0xf9ed90` → `0x1232250`   **SHIFTED(+8)**

- 크기 329 → 329 B · 명령 90 → 90
- 상수 변화 22종:
    - `0x140f9edf6`(5385088502) 1 → 0회
    - `0x140f9ee04`(5385088516) 2 → 0회
    - `0x140f9ee31`(5385088561) 1 → 0회
    - `0x140f9ee3f`(5385088575) 2 → 0회
    - `0x140f9ee64`(5385088612) 4 → 0회
    - `0x140f9ee6b`(5385088619) 1 → 0회
    - `0x140f9ee8d`(5385088653) 2 → 0회
    - `0x140f9eea9`(5385088681) 1 → 0회
    - `0x140f9eeb0`(5385088688) 1 → 0회
    - `0x140f9eec6`(5385088710) 1 → 0회
    - `0x1412322b6`(5387788982) 0 → 1회
    - `0x1412322c4`(5387788996) 0 → 2회
    - `0x1412322f1`(5387789041) 0 → 1회
    - `0x1412322ff`(5387789055) 0 → 2회
    - `0x141232324`(5387789092) 0 → 4회
    - `0x14123232b`(5387789099) 0 → 1회
    - `0x14123234d`(5387789133) 0 → 2회
    - `0x141232369`(5387789161) 0 → 1회

### game-ai\src\plan\handler\lane_ops.rs — `0xfab330` → `0xf8a4d0`   **SHIFTED(-18)**

- 크기 501 → 501 B · 명령 138 → 138
- 상수 변화 24종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140f8a52d`(5385004333) 0 → 1회
    - `0x140f8a533`(5385004339) 0 → 1회
    - `0x140f8a570`(5385004400) 0 → 6회
    - `0x140f8a581`(5385004417) 0 → 1회
    - `0x140f8a5cc`(5385004492) 0 → 1회
    - `0x140f8a5e7`(5385004519) 0 → 2회
    - `0x140f8a670`(5385004656) 0 → 1회
    - `0x140f8a676`(5385004662) 0 → 1회
    - `0x140f8a67e`(5385004670) 0 → 1회
    - `0x140f8a69f`(5385004703) 0 → 1회
    - `0x140fab38d`(5385139085) 1 → 0회
    - `0x140fab393`(5385139091) 1 → 0회
    - `0x140fab3d0`(5385139152) 6 → 0회
    - `0x140fab3e1`(5385139169) 1 → 0회
    - `0x140fab42c`(5385139244) 1 → 0회
    - `0x140fab447`(5385139271) 2 → 0회

### game-ai\src\plan\handler\lane_ops.rs — `0x110a550` → `0x10946d0`   **SHIFTED(lane_ops.rs+8, blackboard.rs-5)**

- 크기 340 → 340 B · 명령 90 → 90
- 상수 변화 18종:
    - `0x140f89190`(5384999312) 1 → 0회
    - `0x141094717`(5386094359) 0 → 2회
    - `0x141094730`(5386094384) 0 → 3회
    - `0x141094740`(5386094400) 0 → 1회
    - `0x1410947ce`(5386094542) 0 → 2회
    - `0x1410947e5`(5386094565) 0 → 1회
    - `0x1410947fb`(5386094587) 0 → 1회
    - `0x141094811`(5386094609) 0 → 1회
    - `0x14110a597`(5386577303) 2 → 0회
    - `0x14110a5b0`(5386577328) 3 → 0회
    - `0x14110a5c0`(5386577344) 1 → 0회
    - `0x14110a64e`(5386577486) 2 → 0회
    - `0x14110a665`(5386577509) 1 → 0회
    - `0x14110a67b`(5386577531) 1 → 0회
    - `0x14110a691`(5386577553) 1 → 0회
    - `0x141225e10`(5387738640) 0 → 1회
    - `0x1444958a3`(5440624803) 3 → 0회
    - `0x144628753`(5442275155) 0 → 3회

### game-ai\src\plan\handler\lane_ops.rs — `0x110d3b0` → `0x1098120`   **SHIFTED(+66)**

- 크기 336 → 336 B · 명령 98 → 98
- 상수 변화 16종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x14109813c`(5386109244) 0 → 1회
    - `0x141098153`(5386109267) 0 → 1회
    - `0x141098190`(5386109328) 0 → 5회
    - `0x141098198`(5386109336) 0 → 1회
    - `0x141098244`(5386109508) 0 → 1회
    - `0x14109825a`(5386109530) 0 → 1회
    - `0x14110d3cc`(5386589132) 1 → 0회
    - `0x14110d3e3`(5386589155) 1 → 0회
    - `0x14110d420`(5386589216) 5 → 0회
    - `0x14110d428`(5386589224) 1 → 0회
    - `0x14110d4d4`(5386589396) 1 → 0회
    - `0x14110d4ea`(5386589418) 1 → 0회
    - `0x1444958a3`(5440624803) 2 → 0회
    - `0x144628753`(5442275155) 0 → 2회

### game-ai\src\plan\handler\lane_ops.rs — `0x110d500` → `0x1098270`   **SHIFTED(+66)**

- 크기 328 → 328 B · 명령 90 → 90
- 상수 변화 18종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x1410982c0`(5386109632) 0 → 3회
    - `0x1410982cc`(5386109644) 0 → 1회
    - `0x141098369`(5386109801) 0 → 1회
    - `0x14109836c`(5386109804) 0 → 1회
    - `0x14109836e`(5386109806) 0 → 1회
    - `0x141098380`(5386109824) 0 → 1회
    - `0x14109839c`(5386109852) 0 → 1회
    - `0x14110d550`(5386589520) 3 → 0회
    - `0x14110d55c`(5386589532) 1 → 0회
    - `0x14110d5f9`(5386589689) 1 → 0회
    - `0x14110d5fc`(5386589692) 1 → 0회
    - `0x14110d5fe`(5386589694) 1 → 0회
    - `0x14110d610`(5386589712) 1 → 0회
    - `0x14110d62c`(5386589740) 1 → 0회
    - `0x1444958a3`(5440624803) 2 → 0회
    - `0x144628753`(5442275155) 0 → 2회

### game-ai\src\plan\handler\lane_ops.rs — `0x1262c10` → `0x125a250`   **SHIFTED(+8)**

- 크기 628 → 628 B · 명령 167 → 167
- 상수 변화 46종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140f9ed90`(5385088400) 1 → 0회
    - `0x141232250`(5387788880) 0 → 1회
    - `0x14125a290`(5387952784) 0 → 1회
    - `0x14125a311`(5387952913) 0 → 1회
    - `0x14125a340`(5387952960) 0 → 7회
    - `0x14125a34d`(5387952973) 0 → 1회
    - `0x14125a36b`(5387953003) 0 → 1회
    - `0x14125a372`(5387953010) 0 → 1회
    - `0x14125a39c`(5387953052) 0 → 1회
    - `0x14125a3aa`(5387953066) 0 → 1회
    - `0x14125a3d6`(5387953110) 0 → 1회
    - `0x14125a3fc`(5387953148) 0 → 2회
    - `0x14125a416`(5387953174) 0 → 1회
    - `0x14125a447`(5387953223) 0 → 1회
    - `0x14125a463`(5387953251) 0 → 2회
    - `0x14125a474`(5387953268) 0 → 1회

### game-ai\src\plan\handler\lane_ops.rs — `0x1262ed0` → `0x125a510`   **SHIFTED(+8)**

- 크기 519 → 519 B · 명령 142 → 142
- 상수 변화 36종:
    - `0x140f651c0`(5384851904) 2 → 0회
    - `0x1411f15e0`(5387523552) 0 → 2회
    - `0x14125a560`(5387953504) 0 → 3회
    - `0x14125a569`(5387953513) 0 → 1회
    - `0x14125a5c8`(5387953608) 0 → 1회
    - `0x14125a5fa`(5387953658) 0 → 1회
    - `0x14125a600`(5387953664) 0 → 3회
    - `0x14125a663`(5387953763) 0 → 1회
    - `0x14125a68f`(5387953807) 0 → 1회
    - `0x14125a69b`(5387953819) 0 → 2회
    - `0x14125a6b8`(5387953848) 0 → 1회
    - `0x14125a6ce`(5387953870) 0 → 1회
    - `0x14125a6df`(5387953887) 0 → 1회
    - `0x14125a6f2`(5387953906) 0 → 1회
    - `0x14125a706`(5387953926) 0 → 1회
    - `0x141262f20`(5387988768) 3 → 0회
    - `0x141262f29`(5387988777) 1 → 0회
    - `0x141262f88`(5387988872) 1 → 0회

### game-ai\src\plan\handler\lane_ops.rs — `0xf872b0` → `0x1223fc0`   **SHIFTED(free_dist.rs+0, lane_ops.rs+8, simulation.rs+75, game.rs+0, blackboard.rs-5, map_def.rs+0)**

- 크기 7593 → 7465 B · 명령 1564 → 1555
- 상수 변화 357종:
    - `0x70`(112) 2 → 3회
    - `0x78`(120) 1 → 2회
    - `0x80`(128) 1 → 0회
    - `0xf0`(240) 2 → 3회
    - `0x130`(304) 0 → 1회
    - `0x268`(616) 0 → 2회
    - `0x278`(632) 2 → 0회
    - `0x14013c300`(5370004224) 1 → 0회
    - `0x140155480`(5370107008) 0 → 1회
    - `0x1401f9a00`(5370780160) 1 → 0회
    - `0x1401ff190`(5370802576) 0 → 1회
    - `0x140f5a890`(5384808592) 1 → 0회
    - `0x140f651c0`(5384851904) 3 → 0회
    - `0x140f8734d`(5384991565) 1 → 0회
    - `0x140f87368`(5384991592) 1 → 0회
    - `0x140f8740a`(5384991754) 1 → 0회
    - `0x140f87423`(5384991779) 1 → 0회
    - `0x140f8743e`(5384991806) 1 → 0회

### game-ai\src\plan\handler\lane_ops.rs — `0xf86680` → `0x12233c0`   **SHIFTED(lane_ops.rs+8, map_def.rs+0)**

- 크기 2387 → 2369 B · 명령 591 → 591
- 상수 변화 148종:
    - `0x140f866eb`(5384988395) 5 → 0회
    - `0x140f8671b`(5384988443) 1 → 0회
    - `0x140f8671d`(5384988445) 2 → 0회
    - `0x140f8672d`(5384988461) 3 → 0회
    - `0x140f8676c`(5384988524) 1 → 0회
    - `0x140f86788`(5384988552) 1 → 0회
    - `0x140f867e4`(5384988644) 1 → 0회
    - `0x140f86802`(5384988674) 1 → 0회
    - `0x140f86829`(5384988713) 1 → 0회
    - `0x140f86857`(5384988759) 1 → 0회
    - `0x140f86863`(5384988771) 1 → 0회
    - `0x140f86866`(5384988774) 1 → 0회
    - `0x140f868da`(5384988890) 1 → 0회
    - `0x140f868f2`(5384988914) 1 → 0회
    - `0x140f86909`(5384988937) 2 → 0회
    - `0x140f86a03`(5384989187) 7 → 0회
    - `0x140f86a17`(5384989207) 1 → 0회
    - `0x140f86a25`(5384989221) 2 → 0회

### game-ai\src\plan\handler\lane_ops.rs — `0xf87190` → `0x109efb0`   **SHIFTED(+8)**

- 크기 275 → 263 B · 명령 77 → 77
- 상수 변화 20종:
    - `0x140f871d6`(5384991190) 1 → 0회
    - `0x140f871dd`(5384991197) 2 → 0회
    - `0x140f8721e`(5384991262) 1 → 0회
    - `0x140f87245`(5384991301) 1 → 0회
    - `0x140f87273`(5384991347) 1 → 0회
    - `0x140f87277`(5384991351) 1 → 0회
    - `0x140f8727e`(5384991358) 4 → 0회
    - `0x140f8728d`(5384991373) 1 → 0회
    - `0x140f89190`(5384999312) 1 → 0회
    - `0x14109eff6`(5386137590) 0 → 1회
    - `0x14109effd`(5386137597) 0 → 2회
    - `0x14109f038`(5386137656) 0 → 1회
    - `0x14109f059`(5386137689) 0 → 1회
    - `0x14109f087`(5386137735) 0 → 1회
    - `0x14109f08b`(5386137739) 0 → 1회
    - `0x14109f092`(5386137746) 0 → 4회
    - `0x14109f0a1`(5386137761) 0 → 1회
    - `0x141225e10`(5387738640) 0 → 1회

### game-ai\src\plan\handler\lane_ops.rs — `0xfd1c00` → `0xfafd10`   **SHIFTED(+8)**

- 크기 373 → 361 B · 명령 105 → 105
- 상수 변화 24종:
    - `0x140f89190`(5384999312) 1 → 0회
    - `0x140f8a250`(5385003600) 1 → 0회
    - `0x140fafd64`(5385157988) 0 → 1회
    - `0x140fafd6b`(5385157995) 0 → 2회
    - `0x140fafda9`(5385158057) 0 → 1회
    - `0x140fafdce`(5385158094) 0 → 1회
    - `0x140fafe02`(5385158146) 0 → 1회
    - `0x140fafe0e`(5385158158) 0 → 2회
    - `0x140fafe4c`(5385158220) 0 → 3회
    - `0x140fafe4f`(5385158223) 0 → 4회
    - `0x140fafe63`(5385158243) 0 → 1회
    - `0x140fd1c54`(5385296980) 1 → 0회
    - `0x140fd1c5b`(5385296987) 2 → 0회
    - `0x140fd1c9f`(5385297055) 1 → 0회
    - `0x140fd1cca`(5385297098) 1 → 0회
    - `0x140fd1cfe`(5385297150) 1 → 0회
    - `0x140fd1d0a`(5385297162) 2 → 0회
    - `0x140fd1d48`(5385297224) 3 → 0회

### game-ai\src\plan\handler\lane_ops.rs — `0xff3e10` → `0xfd0f90`   **SHIFTED(+8)**

- 크기 265 → 259 B · 명령 81 → 81
- 상수 변화 22종:
    - `0x140fd0fc6`(5385293766) 0 → 5회
    - `0x140fd0fe4`(5385293796) 0 → 1회
    - `0x140fd1009`(5385293833) 0 → 1회
    - `0x140fd1015`(5385293845) 0 → 1회
    - `0x140fd101f`(5385293855) 0 → 2회
    - `0x140fd103f`(5385293887) 0 → 1회
    - `0x140fd1067`(5385293927) 0 → 1회
    - `0x140fd106e`(5385293934) 0 → 2회
    - `0x140fd1080`(5385293952) 0 → 1회
    - `0x140ff3e4c`(5385436748) 5 → 0회
    - `0x140ff3e6a`(5385436778) 1 → 0회
    - `0x140ff3e8f`(5385436815) 1 → 0회
    - `0x140ff3e9b`(5385436827) 1 → 0회
    - `0x140ff3ea5`(5385436837) 2 → 0회
    - `0x140ff3ec5`(5385436869) 1 → 0회
    - `0x140ff3eed`(5385436909) 1 → 0회
    - `0x140ff3ef4`(5385436916) 2 → 0회
    - `0x140ff3f06`(5385436934) 1 → 0회

### game-ai\src\plan\handler\lane_ops.rs — `0x1025980` → `0x106a930`   **SHIFTED(+8)**

- 크기 505 → 505 B · 명령 126 → 127
- 상수 변화 26종:
    - `0x140f89190`(5384999312) 2 → 0회
    - `0x1410259f0`(5385640432) 2 → 0회
    - `0x141025a10`(5385640464) 3 → 0회
    - `0x141025a21`(5385640481) 1 → 0회
    - `0x141025a60`(5385640544) 1 → 0회
    - `0x141025a67`(5385640551) 2 → 0회
    - `0x141025aa0`(5385640608) 1 → 0회
    - `0x141025ac2`(5385640642) 1 → 0회
    - `0x141025afb`(5385640699) 1 → 0회
    - `0x141025b10`(5385640720) 3 → 0회
    - `0x141025b46`(5385640774) 2 → 0회
    - `0x141025b63`(5385640803) 1 → 0회
    - `0x14106a9a0`(5385922976) 0 → 2회
    - `0x14106a9c0`(5385923008) 0 → 3회
    - `0x14106a9d1`(5385923025) 0 → 1회
    - `0x14106aa10`(5385923088) 0 → 1회
    - `0x14106aa17`(5385923095) 0 → 2회
    - `0x14106aa50`(5385923152) 0 → 1회

### game-ai\src\plan\handler\lane_ops.rs — `0x11928b0` → `0x1223eb0`   **SHIFTED(+8)**

- 크기 275 → 263 B · 명령 77 → 77
- 상수 변화 20종:
    - `0x140f89190`(5384999312) 1 → 0회
    - `0x1411928f6`(5387135222) 1 → 0회
    - `0x1411928fd`(5387135229) 2 → 0회
    - `0x14119293e`(5387135294) 1 → 0회
    - `0x141192965`(5387135333) 1 → 0회
    - `0x141192993`(5387135379) 1 → 0회
    - `0x141192997`(5387135383) 1 → 0회
    - `0x14119299e`(5387135390) 4 → 0회
    - `0x1411929ad`(5387135405) 1 → 0회
    - `0x141223ef6`(5387730678) 0 → 1회
    - `0x141223efd`(5387730685) 0 → 2회
    - `0x141223f38`(5387730744) 0 → 1회
    - `0x141223f59`(5387730777) 0 → 1회
    - `0x141223f87`(5387730823) 0 → 1회
    - `0x141223f8b`(5387730827) 0 → 1회
    - `0x141223f92`(5387730834) 0 → 4회
    - `0x141223fa1`(5387730849) 0 → 1회
    - `0x141225e10`(5387738640) 0 → 1회

### game-ai\src\plan\handler\lane_ops.rs — `0xf89320` → `0x1225fa0`   **SHIFTED(+8)**

- 크기 713 → 665 B · 명령 194 → 180
- 상수 변화 29종:
    - `0xffffffffffffff80`(-128) 1 → 0회
    - `0xc0`(192) 1 → 0회
    - `0x140f7cbe0`(5384948704) 0 → 1회
    - `0x140f89360`(5384999776) 1 → 0회
    - `0x140f8936d`(5384999789) 1 → 0회
    - `0x140f89380`(5384999808) 1 → 0회
    - `0x140f893b7`(5384999863) 1 → 0회
    - `0x140f893be`(5384999870) 2 → 0회
    - `0x140f89450`(5385000016) 1 → 0회
    - `0x140f894a4`(5385000100) 1 → 0회
    - `0x140f89539`(5385000249) 2 → 0회
    - `0x140f8953b`(5385000251) 5 → 0회
    - `0x140f8954c`(5385000268) 1 → 0회
    - `0x140f89553`(5385000275) 1 → 0회
    - `0x140f89557`(5385000279) 2 → 0회
    - `0x140f89580`(5385000320) 1 → 0회
    - `0x140f895d3`(5385000403) 1 → 0회
    - `0x141179ff0`(5387034608) 1 → 0회

### game-ai\src\plan\handler\lane_ops.rs — `0xf898e0` → `0x1226510`   **SHIFTED(+8)**

- 크기 1419 → 1359 B · 명령 326 → 326
- 상수 변화 44종:
    - `0x140f89923`(5385001251) 1 → 0회
    - `0x140f8992e`(5385001262) 1 → 0회
    - `0x140f8993e`(5385001278) 1 → 0회
    - `0x140f899be`(5385001406) 2 → 0회
    - `0x140f899dc`(5385001436) 4 → 0회
    - `0x140f89a3f`(5385001535) 2 → 0회
    - `0x140f89a5d`(5385001565) 4 → 0회
    - `0x140f89ab5`(5385001653) 2 → 0회
    - `0x140f89ad3`(5385001683) 4 → 0회
    - `0x140f89b2b`(5385001771) 2 → 0회
    - `0x140f89b49`(5385001801) 4 → 0회
    - `0x140f89ba1`(5385001889) 2 → 0회
    - `0x140f89bbf`(5385001919) 6 → 0회
    - `0x140f89bc1`(5385001921) 10 → 0회
    - `0x140f89bd2`(5385001938) 3 → 0회
    - `0x140f89c53`(5385002067) 3 → 0회
    - `0x140f89cd8`(5385002200) 3 → 0회
    - `0x140f89d5d`(5385002333) 3 → 0회

### game-ai\src\plan\handler\obs.rs — `0x10de760` → `0x12ac2d0`   **SHIFTED(obs.rs+0, blackboard.rs-5)**

- 크기 267 → 267 B · 명령 62 → 62
- 상수 변화 8종:
    - `0x1410de83b`(5386397755) 4 → 0회
    - `0x1410de842`(5386397762) 1 → 0회
    - `0x1410de858`(5386397784) 1 → 0회
    - `0x1412ac3ab`(5388288939) 0 → 4회
    - `0x1412ac3b2`(5388288946) 0 → 1회
    - `0x1412ac3c8`(5388288968) 0 → 1회
    - `0x1444958a3`(5440624803) 2 → 0회
    - `0x144628753`(5442275155) 0 → 2회

### game-ai\src\plan\handler\scene_feedback.rs — `0xfab530` → `0xf8ad90`   **SHIFTED(+188)**

- 크기 115 → 115 B · 명령 29 → 29
- 상수 변화 6종:
    - `0x140f8aded`(5385006573) 0 → 1회
    - `0x140fab58d`(5385139597) 1 → 0회
    - `0x141ca7f00`(5398757120) 1 → 0회
    - `0x141f4c030`(5401526320) 0 → 1회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x144628753`(5442275155) 0 → 1회

### game-ai\src\plan\handler\scene_feedback.rs — `0xff1a80` → `0xfceae0`   **SHIFTED(+188)**

- 크기 657 → 657 B · 명령 149 → 149
- 상수 변화 64종:
    - `0x140fceb30`(5385284400) 0 → 1회
    - `0x140fceb49`(5385284425) 0 → 1회
    - `0x140fceb60`(5385284448) 0 → 1회
    - `0x140fceb79`(5385284473) 0 → 1회
    - `0x140fceb90`(5385284496) 0 → 1회
    - `0x140fceba9`(5385284521) 0 → 1회
    - `0x140fcebc0`(5385284544) 0 → 1회
    - `0x140fcebd9`(5385284569) 0 → 1회
    - `0x140fcebf0`(5385284592) 0 → 1회
    - `0x140fcec0d`(5385284621) 0 → 1회
    - `0x140fcec20`(5385284640) 0 → 1회
    - `0x140fcec39`(5385284665) 0 → 1회
    - `0x140fcec52`(5385284690) 0 → 2회
    - `0x140fcec57`(5385284695) 0 → 1회
    - `0x140fcec70`(5385284720) 0 → 1회
    - `0x140fcec82`(5385284738) 0 → 1회
    - `0x140fcec9b`(5385284763) 0 → 2회
    - `0x140fceca0`(5385284768) 0 → 1회

### game-ai\src\plan\handler\scene_feedback.rs — `0x125fd30` → `0x1257e00`   **SHIFTED(+188)**

- 크기 391 → 391 B · 명령 102 → 102
- 상수 변화 30종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x141257e40`(5387943488) 0 → 1회
    - `0x141257ea1`(5387943585) 0 → 1회
    - `0x141257eb0`(5387943600) 0 → 1회
    - `0x141257f0a`(5387943690) 0 → 1회
    - `0x141257f13`(5387943699) 0 → 1회
    - `0x141257f2c`(5387943724) 0 → 1회
    - `0x141257f3b`(5387943739) 0 → 1회
    - `0x141257f4f`(5387943759) 0 → 1회
    - `0x141257f62`(5387943778) 0 → 1회
    - `0x141257f76`(5387943798) 0 → 1회
    - `0x14125fd70`(5387976048) 1 → 0회
    - `0x14125fdd1`(5387976145) 1 → 0회
    - `0x14125fde0`(5387976160) 1 → 0회
    - `0x14125fe3a`(5387976250) 1 → 0회
    - `0x14125fe43`(5387976259) 1 → 0회
    - `0x14125fe5c`(5387976284) 1 → 0회

### game-ai\src\plan\handler\scene_feedback.rs — `0xff16c0` → `0xfce730`   **SHIFTED(lane_ops.rs+8, scene_feedback.rs+188)**

- 크기 945 → 939 B · 명령 225 → 225
- 상수 변화 62종:
    - `0x140fce820`(5385283616) 0 → 6회
    - `0x140fce83b`(5385283643) 0 → 2회
    - `0x140fce867`(5385283687) 0 → 5회
    - `0x140fce889`(5385283721) 0 → 1회
    - `0x140fce892`(5385283730) 0 → 2회
    - `0x140fce917`(5385283863) 0 → 1회
    - `0x140fce921`(5385283873) 0 → 1회
    - `0x140fce942`(5385283906) 0 → 1회
    - `0x140fce969`(5385283945) 0 → 1회
    - `0x140fce970`(5385283952) 0 → 3회
    - `0x140fce989`(5385283977) 0 → 2회
    - `0x140fce9c6`(5385284038) 0 → 1회
    - `0x140fce9d7`(5385284055) 0 → 1회
    - `0x140fce9e6`(5385284070) 0 → 2회
    - `0x140fcea0f`(5385284111) 0 → 1회
    - `0x140fcea3e`(5385284158) 0 → 1회
    - `0x140fcea42`(5385284162) 0 → 1회
    - `0x140fcea69`(5385284201) 0 → 1회

### game-ai\src\plan\handler\scene_feedback.rs — `0xff1ed0` → `0xfcef30`   **SHIFTED(scene_feedback.rs+175, simulation.rs+86)**

- 크기 2072 → 2012 B · 명령 468 → 468
- 상수 변화 114종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140fcefea`(5385285610) 0 → 2회
    - `0x140fcf00a`(5385285642) 0 → 3회
    - `0x140fcf01a`(5385285658) 0 → 1회
    - `0x140fcf027`(5385285671) 0 → 1회
    - `0x140fcf034`(5385285684) 0 → 1회
    - `0x140fcf046`(5385285702) 0 → 1회
    - `0x140fcf04f`(5385285711) 0 → 1회
    - `0x140fcf0d1`(5385285841) 0 → 3회
    - `0x140fcf0e1`(5385285857) 0 → 1회
    - `0x140fcf132`(5385285938) 0 → 3회
    - `0x140fcf199`(5385286041) 0 → 1회
    - `0x140fcf1a6`(5385286054) 0 → 1회
    - `0x140fcf1f9`(5385286137) 0 → 2회
    - `0x140fcf219`(5385286169) 0 → 2회
    - `0x140fcf21b`(5385286171) 0 → 2회
    - `0x140fcf22b`(5385286187) 0 → 1회

### game-ai\src\plan\sub_plan\act_gates.rs — `0x10d3ad0` → `0x129fc90`   **SHIFTED(+69)**

- 크기 316 → 316 B · 명령 84 → 84
- 상수 변화 16종:
    - `0x1410a9ca0`(5386181792) 1 → 0회
    - `0x1410c94e0`(5386310880) 0 → 1회
    - `0x1410d3b50`(5386353488) 3 → 0회
    - `0x1410d3b5d`(5386353501) 1 → 0회
    - `0x1410d3be6`(5386353638) 2 → 0회
    - `0x1410d3be8`(5386353640) 1 → 0회
    - `0x1410d3bf9`(5386353657) 1 → 0회
    - `0x141180440`(5387060288) 1 → 0회
    - `0x14126ccf0`(5388029168) 0 → 1회
    - `0x14129fd10`(5388238096) 0 → 3회
    - `0x14129fd1d`(5388238109) 0 → 1회
    - `0x14129fda6`(5388238246) 0 → 2회
    - `0x14129fda8`(5388238248) 0 → 1회
    - `0x14129fdb9`(5388238265) 0 → 1회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x144628753`(5442275155) 0 → 1회

### game-ai\src\plan\sub_plan\act_gates.rs — `0x1286e50` → `0xfed170`   **SHIFTED(local.rs+0, act_gates.rs+55)**

- 크기 215 → 215 B · 명령 62 → 62
- 상수 변화 10종:
    - `0x140fed21f`(5385409055) 0 → 7회
    - `0x140fed22b`(5385409067) 0 → 1회
    - `0x140fed239`(5385409081) 0 → 1회
    - `0x141286eff`(5388136191) 7 → 0회
    - `0x141286f0b`(5388136203) 1 → 0회
    - `0x141286f19`(5388136217) 1 → 0회
    - `0x144495780`(5440624512) 1 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회
    - `0x144628630`(5442274864) 0 → 1회
    - `0x1447573d0`(5443515344) 0 → 1회

### game-ai\src\plan\sub_plan\act_gates.rs — `0x10d3c10` → `0x129fdd0`   **SHIFTED(local.rs+0, act_gates.rs+55, simulation.rs+86)**

- 크기 1479 → 2308 B · 명령 354 → 542
- 상수 변화 114종:
    - `0x8000000000000003`(-9223372036854775805) 0 → 5회
    - `0xffffffffffffec00`(-5120) 0 → 1회
    - `0xfffffffffffffec8`(-312) 0 → 1회
    - `0x10`(16) 0 → 1회
    - `0xe8`(232) 2 → 0회
    - `0xf8`(248) 0 → 2회
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0xffff`(65535) 0 → 1회
    - `0xe8d4a50`(244140624) 0 → 1회
    - `0xfffffffe`(4294967294) 0 → 5회
    - `0x140f6e9d0`(5384890832) 0 → 1회
    - `0x140f95d40`(5385051456) 1 → 0회
    - `0x140fed170`(5385408880) 0 → 1회
    - `0x1410d09c0`(5386340800) 0 → 1회
    - `0x1410d3ccf`(5386353871) 1 → 0회
    - `0x1410d3d16`(5386353942) 9 → 0회
    - `0x1410d3ddd`(5386354141) 2 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x228` 0 → 1회

### game-ai\src\plan\sub_plan\act_gates.rs — `0x10d1710` → `0x129d300`   **SHIFTED(+29)**

- 크기 265 → 259 B · 명령 66 → 66
- 상수 변화 14종:
    - `0x1410d177c`(5386344316) 2 → 0회
    - `0x1410d177e`(5386344318) 1 → 0회
    - `0x1410d17ad`(5386344365) 1 → 0회
    - `0x1410d17d3`(5386344403) 2 → 0회
    - `0x1410d180b`(5386344459) 3 → 0회
    - `0x14129d366`(5388227430) 0 → 2회
    - `0x14129d368`(5388227432) 0 → 1회
    - `0x14129d397`(5388227479) 0 → 1회
    - `0x14129d3bd`(5388227517) 0 → 2회
    - `0x14129d3f5`(5388227573) 0 → 3회
    - `0x1415a8550`(5391418704) 0 → 1회
    - `0x141fe3e50`(5402148432) 1 → 0회
    - `0x144495800`(5440624640) 1 → 0회
    - `0x1446286b0`(5442274992) 0 → 1회

### game-ai\src\plan\sub_plan\battle.rs — `0x1291f10` → `0xff7630`   **SHIFTED(local.rs+0, battle.rs-53, simulation.rs+86)**

- 크기 1619 → 1613 B · 명령 350 → 350
- 상수 변화 62종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140ff76d3`(5385451219) 0 → 4회
    - `0x140ff77d0`(5385451472) 0 → 14회
    - `0x140ff7852`(5385451602) 0 → 1회
    - `0x140ff7883`(5385451651) 0 → 1회
    - `0x140ff78b3`(5385451699) 0 → 2회
    - `0x140ff78fc`(5385451772) 0 → 1회
    - `0x140ff790a`(5385451786) 0 → 1회
    - `0x140ff7982`(5385451906) 0 → 1회
    - `0x140ff7993`(5385451923) 0 → 1회
    - `0x140ff79a1`(5385451937) 0 → 2회
    - `0x140ff79b9`(5385451961) 0 → 1회
    - `0x140ff79c2`(5385451970) 0 → 1회
    - `0x140ff7a74`(5385452148) 0 → 1회
    - `0x140ff7a7f`(5385452159) 0 → 3회
    - `0x140ff7b2b`(5385452331) 0 → 1회
    - `0x140ff7b32`(5385452338) 0 → 1회

### game-ai\src\plan\sub_plan\battle.rs — `0x11aafe0` → `0x10f8d20`   **SHIFTED(battle.rs-93, player.rs+0)**

- 크기 851 → 835 B · 명령 205 → 205
- 상수 변화 34종:
    - `0x140ff9c60`(5385460832) 0 → 1회
    - `0x141031ab0`(5385689776) 1 → 0회
    - `0x1410f8d90`(5386505616) 0 → 2회
    - `0x1410f8e83`(5386505859) 0 → 1회
    - `0x1410f8ea0`(5386505888) 0 → 9회
    - `0x1410f8ea7`(5386505895) 0 → 1회
    - `0x1410f8ebc`(5386505916) 0 → 1회
    - `0x1410f8f1a`(5386506010) 0 → 1회
    - `0x1410f8f60`(5386506080) 0 → 1회
    - `0x1410f8fc3`(5386506179) 0 → 1회
    - `0x1410f8fee`(5386506222) 0 → 2회
    - `0x1410f9015`(5386506261) 0 → 1회
    - `0x1410f902c`(5386506284) 0 → 1회
    - `0x1410f9040`(5386506304) 0 → 1회
    - `0x1410f9054`(5386506324) 0 → 1회
    - `0x1410f9061`(5386506337) 0 → 3회
    - `0x1411ab050`(5387235408) 2 → 0회
    - `0x1411ab149`(5387235657) 1 → 0회

### game-ai\src\plan\sub_plan\battle.rs — `0xf65a90` → `0x11a9eb0`   **SHIFTED(-104)**

- 크기 62 → 62 B · 명령 16 → 16
- 상수 변화 4종:
    - `0x140f65aba`(5384854202) 1 → 0회
    - `0x1411a9eda`(5387230938) 0 → 1회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x144628753`(5442275155) 0 → 1회

### game-ai\src\plan\sub_plan\battle.rs — `0xf65ad0` → `0x11a9ef0`   **SHIFTED(-104)**

- 크기 62 → 62 B · 명령 16 → 16
- 상수 변화 4종:
    - `0x140f65afa`(5384854266) 1 → 0회
    - `0x1411a9f1a`(5387231002) 0 → 1회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x144628753`(5442275155) 0 → 1회

### game-ai\src\plan\sub_plan\battle_common.rs — `0x101af90` → `0x10d5a80`   **SHIFTED(battle_common.rs+43, simulation.rs+86)**

- 크기 2506 → 2433 B · 명령 627 → 616
- 상수 변화 126종:
    - `0x68`(104) 0 → 2회
    - `0x78`(120) 2 → 0회
    - `0x210`(528) 1 → 0회
    - `0x140f50650`(5384767056) 0 → 1회
    - `0x14101b01e`(5385596958) 1 → 0회
    - `0x14101b060`(5385597024) 1 → 0회
    - `0x14101b087`(5385597063) 1 → 0회
    - `0x14101b130`(5385597232) 1 → 0회
    - `0x14101b1ff`(5385597439) 4 → 0회
    - `0x14101b201`(5385597441) 4 → 0회
    - `0x14101b212`(5385597458) 1 → 0회
    - `0x14101b228`(5385597480) 1 → 0회
    - `0x14101b230`(5385597488) 1 → 0회
    - `0x14101b287`(5385597575) 1 → 0회
    - `0x14101b29d`(5385597597) 1 → 0회
    - `0x14101b2a5`(5385597605) 1 → 0회
    - `0x14101b2b5`(5385597621) 2 → 0회
    - `0x14101b308`(5385597704) 1 → 0회

### game-ai\src\plan\sub_plan\death_battle.rs — `0x11aac20` → `0x10f8970`   **SHIFTED(death_battle.rs-19, player.rs+0)**

- 크기 859 → 843 B · 명령 210 → 210
- 상수 변화 38종:
    - `0x140ff9c60`(5385460832) 0 → 1회
    - `0x141031ab0`(5385689776) 1 → 0회
    - `0x1410f89e0`(5386504672) 0 → 2회
    - `0x1410f8ac6`(5386504902) 0 → 1회
    - `0x1410f8ae0`(5386504928) 0 → 8회
    - `0x1410f8ae7`(5386504935) 0 → 1회
    - `0x1410f8afc`(5386504956) 0 → 1회
    - `0x1410f8b58`(5386505048) 0 → 1회
    - `0x1410f8b9e`(5386505118) 0 → 1회
    - `0x1410f8bd6`(5386505174) 0 → 1회
    - `0x1410f8bdf`(5386505183) 0 → 1회
    - `0x1410f8c14`(5386505236) 0 → 1회
    - `0x1410f8c46`(5386505286) 0 → 2회
    - `0x1410f8c6d`(5386505325) 0 → 1회
    - `0x1410f8c84`(5386505348) 0 → 1회
    - `0x1410f8c98`(5386505368) 0 → 1회
    - `0x1410f8cac`(5386505388) 0 → 1회
    - `0x1410f8cb9`(5386505401) 0 → 3회

### game-ai\src\plan\sub_plan\death_battle.rs — `0xf935d0` → `0x11d56e0`   **SHIFTED(-32)**

- 크기 664 → 646 B · 명령 172 → 172
- 상수 변화 50종:
    - `0x210`(528) 2 → 0회
    - `0x2d8`(728) 0 → 2회
    - `0x140f93684`(5385041540) 1 → 0회
    - `0x140f9369d`(5385041565) 1 → 0회
    - `0x140f936a7`(5385041575) 1 → 0회
    - `0x140f936b2`(5385041586) 3 → 0회
    - `0x140f936b4`(5385041588) 1 → 0회
    - `0x140f936e5`(5385041637) 1 → 0회
    - `0x140f936e7`(5385041639) 4 → 0회
    - `0x140f93727`(5385041703) 1 → 0회
    - `0x140f93732`(5385041714) 2 → 0회
    - `0x140f93746`(5385041734) 1 → 0회
    - `0x140f9375a`(5385041754) 1 → 0회
    - `0x140f93775`(5385041781) 1 → 0회
    - `0x140f9379b`(5385041819) 1 → 0회
    - `0x140f937a6`(5385041830) 2 → 0회
    - `0x140f937ba`(5385041850) 1 → 0회
    - `0x140f937ce`(5385041870) 1 → 0회

### game-ai\src\plan\sub_plan\defense_nexus.rs — `0x11c0020` → `0x10fe660`   **SHIFTED(defense_nexus.rs+34, defense_nexus.rs+0, simulation.rs+86)**

- 크기 1869 → 2597 B · 명령 397 → 594
- 상수 변화 95종:
    - `0x1d0`(464) 0 → 1회
    - `0x210`(528) 2 → 0회
    - `0x2d8`(728) 0 → 2회
    - `0x140ffa090`(5385461904) 0 → 5회
    - `0x141014240`(5385568832) 1 → 0회
    - `0x141018150`(5385584976) 5 → 0회
    - `0x141018cb0`(5385587888) 1 → 0회
    - `0x141059e70`(5385854576) 0 → 1회
    - `0x14105d6d0`(5385869008) 0 → 10회
    - `0x14105e220`(5385871904) 0 → 1회
    - `0x14105e970`(5385873776) 0 → 5회
    - `0x1410990e0`(5386113248) 0 → 1회
    - `0x1410c94e0`(5386310880) 0 → 11회
    - `0x1410f1d90`(5386476944) 0 → 1회
    - `0x1410f6c60`(5386497120) 0 → 1회
    - `0x1410fe723`(5386528547) 0 → 2회
    - `0x1410fe762`(5386528610) 0 → 2회
    - `0x1410fe792`(5386528658) 0 → 2회

### game-ai\src\plan\sub_plan\jungle.rs — `0x1299a70` → `0x1002ec0`   **SHIFTED(+20)**

- 크기 95 → 95 B · 명령 24 → 24
- 상수 변화 6종:
    - `0x140f81080`(5384966272) 1 → 0회
    - `0x141002f11`(5385498385) 0 → 1회
    - `0x1411cd380`(5387375488) 0 → 1회
    - `0x141299ac1`(5388212929) 1 → 0회
    - `0x144495800`(5440624640) 1 → 0회
    - `0x1446286b0`(5442274992) 0 → 1회

### game-ai\src\plan\sub_plan\line_defense.rs — `0x11c2ed0` → `0x100da60`   **SHIFTED(local.rs+0, line_defense.rs-29)**

- 크기 1148 → 1148 B · 명령 253 → 253
- 상수 변화 52종:
    - `0x140fed250`(5385409104) 0 → 1회
    - `0x14100dbe6`(5385542630) 0 → 1회
    - `0x14100dc40`(5385542720) 0 → 1회
    - `0x14100dc64`(5385542756) 0 → 1회
    - `0x14100dc82`(5385542786) 0 → 1회
    - `0x14100dcd0`(5385542864) 0 → 1회
    - `0x14100dd08`(5385542920) 0 → 1회
    - `0x14100dd22`(5385542946) 0 → 1회
    - `0x14100dd2e`(5385542958) 0 → 2회
    - `0x14100dd7a`(5385543034) 0 → 1회
    - `0x14100dd80`(5385543040) 0 → 1회
    - `0x14100dd96`(5385543062) 0 → 1회
    - `0x14100dd9b`(5385543067) 0 → 1회
    - `0x14100ddc5`(5385543109) 0 → 1회
    - `0x14100de72`(5385543282) 0 → 1회
    - `0x14100de89`(5385543305) 0 → 1회
    - `0x14100de8b`(5385543307) 0 → 1회
    - `0x14100de9f`(5385543327) 0 → 1회

### game-ai\src\plan\sub_plan\line_defense.rs — `0x11dade0` → `0x1024f40`   **SHIFTED(-182)**

- 크기 251 → 251 B · 명령 69 → 69
- 상수 변화 20종:
    - `0x140f780b0`(5384929456) 0 → 1회
    - `0x140f79b50`(5384936272) 0 → 1회
    - `0x141024f76`(5385637750) 0 → 1회
    - `0x141024f82`(5385637762) 0 → 1회
    - `0x141024f94`(5385637780) 0 → 1회
    - `0x141024fbc`(5385637820) 0 → 1회
    - `0x141025019`(5385637913) 0 → 7회
    - `0x14102501b`(5385637915) 0 → 1회
    - `0x141025025`(5385637925) 0 → 1회
    - `0x141178450`(5387027536) 1 → 0회
    - `0x14117a1a0`(5387035040) 1 → 0회
    - `0x1411dae16`(5387431446) 1 → 0회
    - `0x1411dae22`(5387431458) 1 → 0회
    - `0x1411dae34`(5387431476) 1 → 0회
    - `0x1411dae5c`(5387431516) 1 → 0회
    - `0x1411daeb9`(5387431609) 7 → 0회
    - `0x1411daebb`(5387431611) 1 → 0회
    - `0x1411daec5`(5387431621) 1 → 0회

### game-ai\src\plan\sub_plan\line_defense.rs — `0x1286c10` → `0xfecf30`   **SHIFTED(local.rs+0, line_defense.rs-18)**

- 크기 258 → 258 B · 명령 75 → 75
- 상수 변화 10종:
    - `0x140fed009`(5385408521) 0 → 13회
    - `0x140fed016`(5385408534) 0 → 1회
    - `0x140fed024`(5385408548) 0 → 1회
    - `0x141286ce9`(5388135657) 13 → 0회
    - `0x141286cf6`(5388135670) 1 → 0회
    - `0x141286d04`(5388135684) 1 → 0회
    - `0x144495780`(5440624512) 1 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회
    - `0x144628630`(5442274864) 0 → 1회
    - `0x1447573d0`(5443515344) 0 → 1회

### game-ai\src\plan\sub_plan\line_defense.rs — `0x1286f30` → `0xfed250`   **SHIFTED(local.rs+0, line_defense.rs-29)**

- 크기 262 → 262 B · 명령 75 → 75
- 상수 변화 10종:
    - `0x140fed320`(5385409312) 0 → 10회
    - `0x140fed33a`(5385409338) 0 → 1회
    - `0x140fed348`(5385409352) 0 → 1회
    - `0x141287000`(5388136448) 10 → 0회
    - `0x14128701a`(5388136474) 1 → 0회
    - `0x141287028`(5388136488) 1 → 0회
    - `0x144495780`(5440624512) 1 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회
    - `0x144628630`(5442274864) 0 → 1회
    - `0x1447573d0`(5443515344) 0 → 1회

### game-ai\src\plan\sub_plan\line_defense.rs — `0x11c3350` → `0x100dee0`   **SHIFTED(local.rs+0, lane_economy.rs+121, line_defense.rs-18, simulation.rs+75)**

- 크기 4875 → 4727 B · 명령 1100 → 1085
- 상수 변화 198종:
    - `0x1c8`(456) 0 → 2회
    - `0x1e8`(488) 2 → 0회
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140f6e9d0`(5384890832) 0 → 1회
    - `0x140fecf30`(5385408304) 0 → 1회
    - `0x14100da60`(5385542240) 0 → 1회
    - `0x14100df4b`(5385543499) 0 → 1회
    - `0x14100df50`(5385543504) 0 → 1회
    - `0x14100e303`(5385544451) 0 → 1회
    - `0x14100e353`(5385544531) 0 → 1회
    - `0x14100e35b`(5385544539) 0 → 2회
    - `0x14100e35d`(5385544541) 0 → 4회
    - `0x14100e390`(5385544592) 0 → 1회
    - `0x14100e3c8`(5385544648) 0 → 1회
    - `0x14100e455`(5385544789) 0 → 1회
    - `0x14100e458`(5385544792) 0 → 1회
    - `0x14100e4c4`(5385544900) 0 → 1회

### game-ai\src\plan\sub_plan\line_defense.rs — `0x1286750` → `0xfed430`   **SHIFTED(local.rs+0, line_defense.rs-465)**

- 크기 219 → 226 B · 명령 64 → 65
- 상수 변화 16종:
    - `0x20`(32) 0 → 2회
    - `0x28`(40) 2 → 0회
    - `0x58`(88) 0 → 1회
    - `0xff`(255) 1 → 0회
    - `0x140fed4e8`(5385409768) 0 → 10회
    - `0x140fed4ea`(5385409770) 0 → 1회
    - `0x140fed4f6`(5385409782) 0 → 1회
    - `0x140fed504`(5385409796) 0 → 1회
    - `0x1412867f9`(5388134393) 6 → 0회
    - `0x1412867fb`(5388134395) 3 → 0회
    - `0x14128680f`(5388134415) 1 → 0회
    - `0x14128681d`(5388134429) 1 → 0회
    - `0x144495780`(5440624512) 1 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회
    - `0x144628630`(5442274864) 0 → 1회
    - `0x1447573d0`(5443515344) 0 → 1회

### game-ai\src\plan\sub_plan\line_defense.rs — `0x1287340` → `0xfed520`   **SHIFTED(local.rs+0, line_defense.rs-323)**

- 크기 226 → 226 B · 명령 65 → 65
- 상수 변화 12종:
    - `0x140fed5d8`(5385410008) 0 → 10회
    - `0x140fed5da`(5385410010) 0 → 1회
    - `0x140fed5e6`(5385410022) 0 → 1회
    - `0x140fed5f4`(5385410036) 0 → 1회
    - `0x1412873f8`(5388137464) 10 → 0회
    - `0x1412873fa`(5388137466) 1 → 0회
    - `0x141287406`(5388137478) 1 → 0회
    - `0x141287414`(5388137492) 1 → 0회
    - `0x144495780`(5440624512) 1 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회
    - `0x144628630`(5442274864) 0 → 1회
    - `0x1447573d0`(5443515344) 0 → 1회

### game-ai\src\plan\sub_plan\objective_hunt.rs — `0x11e3700` → `0x10295f0`   **SHIFTED(-17)**

- 크기 494 → 494 B · 명령 121 → 121
- 상수 변화 22종:
    - `0x141029633`(5385655859) 0 → 1회
    - `0x141029679`(5385655929) 0 → 2회
    - `0x1410296b0`(5385655984) 0 → 2회
    - `0x1410296bc`(5385655996) 0 → 1회
    - `0x1410296eb`(5385656043) 0 → 1회
    - `0x141029707`(5385656071) 0 → 2회
    - `0x14102970a`(5385656074) 0 → 4회
    - `0x14102979b`(5385656219) 0 → 1회
    - `0x1410297a2`(5385656226) 0 → 1회
    - `0x1410297d0`(5385656272) 0 → 1회
    - `0x1411e3743`(5387466563) 1 → 0회
    - `0x1411e3789`(5387466633) 2 → 0회
    - `0x1411e37c0`(5387466688) 2 → 0회
    - `0x1411e37cc`(5387466700) 1 → 0회
    - `0x1411e37fb`(5387466747) 1 → 0회
    - `0x1411e3817`(5387466775) 2 → 0회
    - `0x1411e381a`(5387466778) 4 → 0회
    - `0x1411e38ab`(5387466923) 1 → 0회

### game-ai\src\plan\sub_plan\objective_hunt.rs — `0x11bdda0` → `0x1002e30`   **SHIFTED(-13)**

- 크기 85 → 95 B · 명령 21 → 23
- 상수 변화 8종:
    - `0x38`(56) 2 → 0회
    - `0x58`(88) 0 → 2회
    - `0x141002e81`(5385498241) 0 → 1회
    - `0x141029b70`(5385657200) 0 → 1회
    - `0x1411bdde7`(5387312615) 1 → 0회
    - `0x1411e3ca0`(5387467936) 1 → 0회
    - `0x144495800`(5440624640) 1 → 0회
    - `0x1446286b0`(5442274992) 0 → 1회

### game-ai\src\plan\team_plan.rs — `0x114c980` → `0x121e4a0`   **SHIFTED(+34)**

- 크기 317 → 317 B · 명령 84 → 84
- 상수 변화 26종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x14114c9b9`(5386848697) 1 → 0회
    - `0x14114c9fa`(5386848762) 1 → 0회
    - `0x14114ca33`(5386848819) 3 → 0회
    - `0x14114ca3f`(5386848831) 1 → 0회
    - `0x14114ca4c`(5386848844) 3 → 0회
    - `0x14114ca60`(5386848864) 2 → 0회
    - `0x14114ca72`(5386848882) 2 → 0회
    - `0x14114ca74`(5386848884) 1 → 0회
    - `0x14114ca7c`(5386848892) 1 → 0회
    - `0x14114ca88`(5386848904) 2 → 0회
    - `0x14114caaa`(5386848938) 1 → 0회
    - `0x14121e4d9`(5387707609) 0 → 1회
    - `0x14121e51a`(5387707674) 0 → 1회
    - `0x14121e553`(5387707731) 0 → 3회
    - `0x14121e55f`(5387707743) 0 → 1회
    - `0x14121e56c`(5387707756) 0 → 3회

### game-ai\src\plan\team_plan.rs — `0x114d0a0` → `0x121f030`   **SHIFTED(+12)**

- 크기 54 → 54 B · 명령 13 → 13
- 상수 변화 4종:
    - `0x14114d0bc`(5386850492) 1 → 0회
    - `0x14121f04c`(5387710540) 0 → 1회
    - `0x144495a60`(5440625248) 1 → 0회
    - `0x144628910`(5442275600) 0 → 1회

### game-ai\src\plan\team_plan.rs — `0x12217b0` → `0x1051290`   **SHIFTED(fight_model.rs-981, team_plan.rs+33, simulation.rs+86)**

- 크기 2549 → 2601 B · 명령 511 → 525
- 상수 변화 90종:
    - `0x298`(664) 2 → 0회
    - `0x2a8`(680) 0 → 2회
    - `0x838`(2104) 0 → 1회
    - `0x868`(2152) 1 → 0회
    - `0x140f7c6f0`(5384947440) 0 → 1회
    - `0x140ffa090`(5385461904) 0 → 5회
    - `0x1410318a0`(5385689248) 2 → 0회
    - `0x1410486f0`(5385783024) 0 → 1회
    - `0x14104e7c0`(5385807808) 0 → 2회
    - `0x14104fd50`(5385813328) 0 → 3회
    - `0x141051470`(5385819248) 0 → 6회
    - `0x1410514b5`(5385819317) 0 → 1회
    - `0x1410514fa`(5385819386) 0 → 2회
    - `0x141051560`(5385819488) 0 → 1회
    - `0x141051587`(5385819527) 0 → 3회
    - `0x14105158a`(5385819530) 0 → 2회
    - `0x1410515cb`(5385819595) 0 → 1회
    - `0x1410515d3`(5385819603) 0 → 1회

### game-ai\src\plan\team_plan.rs — `0x12201b0` → `0x104f870`   **SHIFTED(fight_model.rs-981, team_plan.rs+33)**

- 크기 1157 → 1141 B · 명령 271 → 270
- 상수 변화 54종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x838`(2104) 0 → 1회
    - `0x868`(2152) 1 → 0회
    - `0x140f47f30`(5384732464) 0 → 1회
    - `0x140ff93e0`(5385458656) 0 → 2회
    - `0x141030e00`(5385686528) 2 → 0회
    - `0x1410486f0`(5385783024) 0 → 2회
    - `0x14104e7c0`(5385807808) 0 → 1회
    - `0x14104f5e0`(5385811424) 0 → 2회
    - `0x14104f910`(5385812240) 0 → 1회
    - `0x14104f914`(5385812244) 0 → 2회
    - `0x14104f932`(5385812274) 0 → 1회
    - `0x14104f990`(5385812368) 0 → 2회
    - `0x14104f9cf`(5385812431) 0 → 1회
    - `0x14104f9e7`(5385812455) 0 → 1회
    - `0x14104fa3d`(5385812541) 0 → 2회
    - `0x14104fa60`(5385812576) 0 → 13회

### game-ai\src\plan\team_plan.rs — `0xf47ac0` → `0x10c5190`   **SHIFTED(battle.rs+20, team_plan.rs+33)**

- 크기 2050 → 1954 B · 명령 433 → 433
- 상수 변화 98종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140f47af2`(5384731378) 1 → 0회
    - `0x140f47af5`(5384731381) 1 → 0회
    - `0x140f47b61`(5384731489) 1 → 0회
    - `0x140f47b79`(5384731513) 3 → 0회
    - `0x140f47ba1`(5384731553) 2 → 0회
    - `0x140f47c1b`(5384731675) 1 → 0회
    - `0x140f47ca2`(5384731810) 1 → 0회
    - `0x140f47cb9`(5384731833) 2 → 0회
    - `0x140f47d13`(5384731923) 2 → 0회
    - `0x140f47d3b`(5384731963) 6 → 0회
    - `0x140f47d3d`(5384731965) 14 → 0회
    - `0x140f47d50`(5384731984) 1 → 0회
    - `0x140f47d7d`(5384732029) 2 → 0회
    - `0x140f47dba`(5384732090) 1 → 0회
    - `0x140f47deb`(5384732139) 1 → 0회
    - `0x140f47e0e`(5384732174) 4 → 0회

### game-ai\src\plan\team_plan.rs — `0x113b9c0` → `0x1217e10`   **SHIFTED(+24)**

- 크기 352 → 322 B · 명령 109 → 104
- 상수 변화 32종:
    - `0xaa`(170) 0 → 1회
    - `0xb0`(176) 0 → 1회
    - `0xf9`(249) 1 → 2회
    - `0x185`(389) 1 → 0회
    - `0x1a1`(417) 1 → 0회
    - `0x1ab`(427) 1 → 0회
    - `0x1b1`(433) 1 → 0회
    - `0x1410d1610`(5386343952) 2 → 0회
    - `0x141139670`(5386770032) 1 → 0회
    - `0x14113ba1e`(5386779166) 1 → 0회
    - `0x14113ba2f`(5386779183) 1 → 0회
    - `0x14113ba3e`(5386779198) 5 → 0회
    - `0x14113ba4a`(5386779210) 1 → 0회
    - `0x14113ba60`(5386779232) 1 → 0회
    - `0x14113ba7b`(5386779259) 3 → 0회
    - `0x14113ba95`(5386779285) 8 → 0회
    - `0x14113bad0`(5386779344) 1 → 0회
    - `0x14113bae2`(5386779362) 2 → 0회

### game-ai\src\plan\team_plan.rs — `0x11399f0` → `0x1215c80`   **SHIFTED(+33)**

- 크기 1806 → 2045 B · 명령 407 → 449
- 상수 변화 45종:
    - `0xb50`(2896) 0 → 1회
    - `0xba0`(2976) 1 → 0회
    - `0x141139a40`(5386771008) 3 → 0회
    - `0x141139a58`(5386771032) 1 → 0회
    - `0x141139ab3`(5386771123) 2 → 0회
    - `0x141139ad0`(5386771152) 12 → 0회
    - `0x141139ae4`(5386771172) 1 → 0회
    - `0x141139b80`(5386771328) 5 → 0회
    - `0x141139be0`(5386771424) 5 → 0회
    - `0x141139c40`(5386771520) 5 → 0회
    - `0x141139ca0`(5386771616) 5 → 0회
    - `0x141139d10`(5386771728) 1 → 0회
    - `0x141139d7a`(5386771834) 1 → 0회
    - `0x141139dd0`(5386771920) 7 → 0회
    - `0x141139e3a`(5386772026) 1 → 0회
    - `0x141139e90`(5386772112) 7 → 0회
    - `0x141139efa`(5386772218) 1 → 0회
    - `0x141139f50`(5386772304) 7 → 0회

### game-ai\src\plan\team_plan\obj_contest.rs — `0x1119ac0` → `0x11f3f50`   **SHIFTED(-6)**

- 크기 2461 → 2461 B · 명령 603 → 603
- 상수 변화 140종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140f482d0`(5384733392) 5 → 0회
    - `0x140f59240`(5384802880) 0 → 5회
    - `0x1410c94e0`(5386310880) 0 → 5회
    - `0x141119c22`(5386640418) 1 → 0회
    - `0x141119c2a`(5386640426) 3 → 0회
    - `0x141119c31`(5386640433) 2 → 0회
    - `0x141119c63`(5386640483) 1 → 0회
    - `0x141119cb0`(5386640560) 2 → 0회
    - `0x141119ce0`(5386640608) 3 → 0회
    - `0x141119cfe`(5386640638) 1 → 0회
    - `0x141119d0c`(5386640652) 2 → 0회
    - `0x141119d1d`(5386640669) 1 → 0회
    - `0x141119d28`(5386640680) 1 → 0회
    - `0x141119d39`(5386640697) 4 → 0회
    - `0x141119d50`(5386640720) 1 → 0회
    - `0x141119dae`(5386640814) 3 → 0회

### game-ai\src\plan\team_plan\obj_contest.rs — `0x111af30` → `0x11f52a0`   **SHIFTED(-6)**

- 크기 338 → 338 B · 명령 88 → 88
- 상수 변화 18종:
    - `0xb00`(2816) 0 → 1회
    - `0xb50`(2896) 1 → 0회
    - `0x14111afe8`(5386645480) 2 → 0회
    - `0x14111afea`(5386645482) 3 → 0회
    - `0x14111aff6`(5386645494) 1 → 0회
    - `0x14111b040`(5386645568) 1 → 0회
    - `0x14111b053`(5386645587) 1 → 0회
    - `0x14111b06c`(5386645612) 1 → 0회
    - `0x14114c980`(5386848640) 1 → 0회
    - `0x1411f5358`(5387539288) 0 → 2회
    - `0x1411f535a`(5387539290) 0 → 3회
    - `0x1411f5366`(5387539302) 0 → 1회
    - `0x1411f53b0`(5387539376) 0 → 1회
    - `0x1411f53c3`(5387539395) 0 → 1회
    - `0x1411f53dc`(5387539420) 0 → 1회
    - `0x14121e4a0`(5387707552) 0 → 1회
    - `0x1444958a3`(5440624803) 3 → 0회
    - `0x144628753`(5442275155) 0 → 3회

### game-ai\src\plan\team_plan\obj_contest.rs — `0x111c1e0` → `0x11f6460`   **SHIFTED(-54)**

- 크기 1769 → 1769 B · 명령 366 → 366
- 상수 변화 104종:
    - `0x14111c216`(5386650134) 1 → 0회
    - `0x14111c227`(5386650151) 2 → 0회
    - `0x14111c277`(5386650231) 4 → 0회
    - `0x14111c281`(5386650241) 4 → 0회
    - `0x14111c28b`(5386650251) 4 → 0회
    - `0x14111c295`(5386650261) 4 → 0회
    - `0x14111c2e1`(5386650337) 1 → 0회
    - `0x14111c32b`(5386650411) 1 → 0회
    - `0x14111c33a`(5386650426) 1 → 0회
    - `0x14111c350`(5386650448) 1 → 0회
    - `0x14111c35f`(5386650463) 1 → 0회
    - `0x14111c375`(5386650485) 1 → 0회
    - `0x14111c384`(5386650500) 1 → 0회
    - `0x14111c398`(5386650520) 4 → 0회
    - `0x14111c3e3`(5386650595) 1 → 0회
    - `0x14111c3f9`(5386650617) 1 → 0회
    - `0x14111c40f`(5386650639) 1 → 0회
    - `0x14111c423`(5386650659) 4 → 0회

### game-ai\src\plan\team_plan\obj_contest.rs — `0x111cde0` → `0x11f70a0`   **SHIFTED(-6)**

- 크기 479 → 479 B · 명령 115 → 115
- 상수 변화 24종:
    - `0xb00`(2816) 0 → 1회
    - `0xb50`(2896) 1 → 0회
    - `0xe70`(3696) 0 → 1회
    - `0xec0`(3776) 1 → 0회
    - `0x14111cea3`(5386653347) 1 → 0회
    - `0x14111ceb6`(5386653366) 1 → 0회
    - `0x14111cf54`(5386653524) 1 → 0회
    - `0x14111cf70`(5386653552) 4 → 0회
    - `0x14111cf72`(5386653554) 1 → 0회
    - `0x14111cf80`(5386653568) 1 → 0회
    - `0x14111cf96`(5386653590) 1 → 0회
    - `0x14111cfac`(5386653612) 1 → 0회
    - `0x14114c980`(5386848640) 1 → 0회
    - `0x1411f7163`(5387546979) 0 → 1회
    - `0x1411f7176`(5387546998) 0 → 1회
    - `0x1411f7214`(5387547156) 0 → 1회
    - `0x1411f7230`(5387547184) 0 → 4회
    - `0x1411f7232`(5387547186) 0 → 1회

### game-ai\src\plan\team_plan\obj_contest.rs — `0x119ea10` → `0x10ee800`   **SHIFTED(-36)**

- 크기 475 → 475 B · 명령 125 → 125
- 상수 변화 22종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140ffa090`(5385461904) 0 → 1회
    - `0x1410ee890`(5386463376) 0 → 3회
    - `0x1410ee89c`(5386463388) 0 → 2회
    - `0x1410ee969`(5386463593) 0 → 1회
    - `0x1410ee981`(5386463617) 0 → 2회
    - `0x1410ee9b0`(5386463664) 0 → 1회
    - `0x1410ee9c7`(5386463687) 0 → 1회
    - `0x1410ee9d9`(5386463705) 0 → 1회
    - `0x14111a460`(5386642528) 1 → 0회
    - `0x14119eaa0`(5387184800) 3 → 0회
    - `0x14119eaac`(5387184812) 2 → 0회
    - `0x14119eb79`(5387185017) 1 → 0회
    - `0x14119eb91`(5387185041) 2 → 0회
    - `0x14119ebc0`(5387185088) 1 → 0회
    - `0x14119ebd7`(5387185111) 1 → 0회
    - `0x14119ebe9`(5387185129) 1 → 0회

### game-ai\src\plan\team_plan\obj_contest.rs — `0x1235a60` → `0x11a5d50`   **SHIFTED(-24)**

- 크기 650 → 650 B · 명령 168 → 168
- 상수 변화 26종:
    - `0x1411a5e20`(5387214368) 0 → 2회
    - `0x1411a5e50`(5387214416) 0 → 3회
    - `0x1411a5e79`(5387214457) 0 → 1회
    - `0x1411a5e83`(5387214467) 0 → 1회
    - `0x1411a5ea8`(5387214504) 0 → 5회
    - `0x1411a5f1c`(5387214620) 0 → 6회
    - `0x1411a5f1e`(5387214622) 0 → 3회
    - `0x1411a5f2f`(5387214639) 0 → 1회
    - `0x1411a5f34`(5387214644) 0 → 5회
    - `0x1411a5f8a`(5387214730) 0 → 1회
    - `0x1411a5fb1`(5387214769) 0 → 1회
    - `0x1411a5fc4`(5387214788) 0 → 1회
    - `0x141235b30`(5387803440) 2 → 0회
    - `0x141235b60`(5387803488) 3 → 0회
    - `0x141235b89`(5387803529) 1 → 0회
    - `0x141235b93`(5387803539) 1 → 0회
    - `0x141235bb8`(5387803576) 5 → 0회
    - `0x141235c2c`(5387803692) 6 → 0회

### game-ai\src\plan\team_plan\obj_contest.rs — `0x12925c0` → `0xff7cd0`   **SHIFTED(local.rs+0, obj_contest.rs-52)**

- 크기 450 → 450 B · 명령 105 → 105
- 상수 변화 28종:
    - `0x140ff7d3b`(5385452859) 0 → 1회
    - `0x140ff7d78`(5385452920) 0 → 1회
    - `0x140ff7dd5`(5385453013) 0 → 1회
    - `0x140ff7e01`(5385453057) 0 → 1회
    - `0x140ff7e51`(5385453137) 0 → 1회
    - `0x140ff7e5f`(5385453151) 0 → 1회
    - `0x140ff7e6d`(5385453165) 0 → 2회
    - `0x140ff7e7b`(5385453179) 0 → 1회
    - `0x1411a0e50`(5387193936) 0 → 1회
    - `0x14122f8e0`(5387778272) 1 → 0회
    - `0x14129262b`(5388183083) 1 → 0회
    - `0x141292668`(5388183144) 1 → 0회
    - `0x1412926c5`(5388183237) 1 → 0회
    - `0x1412926f1`(5388183281) 1 → 0회
    - `0x141292741`(5388183361) 1 → 0회
    - `0x14129274f`(5388183375) 1 → 0회
    - `0x14129275d`(5388183389) 2 → 0회
    - `0x14129276b`(5388183403) 1 → 0회

### game-ai\src\plan\team_plan\obj_contest.rs — `0x111a460` → `0x11f48f0`   **SHIFTED(-54)**

- 크기 542 → 530 B · 명령 128 → 128
- 상수 변화 28종:
    - `0x141104170`(5386551664) 0 → 1회
    - `0x14111a489`(5386642569) 4 → 0회
    - `0x14111a530`(5386642736) 1 → 0회
    - `0x14111a59c`(5386642844) 2 → 0회
    - `0x14111a5de`(5386642910) 1 → 0회
    - `0x14111a601`(5386642945) 1 → 0회
    - `0x14111a622`(5386642978) 3 → 0회
    - `0x14111a624`(5386642980) 1 → 0회
    - `0x14111a632`(5386642994) 1 → 0회
    - `0x14111a636`(5386642998) 1 → 0회
    - `0x14111a63f`(5386643007) 1 → 0회
    - `0x14111a655`(5386643029) 1 → 0회
    - `0x14111a668`(5386643048) 1 → 0회
    - `0x141191c90`(5387132048) 1 → 0회
    - `0x1411f4919`(5387536665) 0 → 4회
    - `0x1411f49c0`(5387536832) 0 → 1회
    - `0x1411f4a2c`(5387536940) 0 → 2회
    - `0x1411f4a68`(5387537000) 0 → 1회

### game-ai\src\plan\team_plan\obj_contest.rs — `0x1113190` → `0x11f1080`   **SHIFTED(-30)**

- 크기 420 → 408 B · 명령 106 → 106
- 상수 변화 26종:
    - `0x141104170`(5386551664) 0 → 1회
    - `0x1411131b5`(5386613173) 1 → 0회
    - `0x1411131c9`(5386613193) 1 → 0회
    - `0x1411131fd`(5386613245) 2 → 0회
    - `0x1411131ff`(5386613247) 7 → 0회
    - `0x141113209`(5386613257) 1 → 0회
    - `0x141113241`(5386613313) 1 → 0회
    - `0x1411132a5`(5386613413) 2 → 0회
    - `0x1411132d7`(5386613463) 1 → 0회
    - `0x1411132f3`(5386613491) 1 → 0회
    - `0x141113308`(5386613512) 1 → 0회
    - `0x14111331e`(5386613534) 1 → 0회
    - `0x141191c90`(5387132048) 1 → 0회
    - `0x1411f10a4`(5387522212) 0 → 1회
    - `0x1411f10b8`(5387522232) 0 → 1회
    - `0x1411f10ec`(5387522284) 0 → 2회
    - `0x1411f10ee`(5387522286) 0 → 7회
    - `0x1411f10f8`(5387522296) 0 → 1회

### game-ai\src\plan\team_plan\obj_contest.rs — `0x111d8a0` → `0x12112e0`   **SHIFTED(-46)**

- 크기 274 → 838 B · 명령 70 → 184
- 상수 변화 33종:
    - `0x20`(32) 0 → 1회
    - `0x64`(100) 0 → 1회
    - `0x198`(408) 0 → 1회
    - `0x1c8`(456) 1 → 3회
    - `0x2b0`(688) 1 → 0회
    - `0x2d0`(720) 1 → 0회
    - `0x3c8`(968) 0 → 1회
    - `0x3e8`(1000) 0 → 2회
    - `0x140ff7cd0`(5385452752) 0 → 1회
    - `0x14111c8d0`(5386651856) 1 → 0회
    - `0x14111d8e0`(5386655968) 1 → 0회
    - `0x14111d8ef`(5386655983) 1 → 0회
    - `0x14111d987`(5386656135) 2 → 0회
    - `0x14111d99c`(5386656156) 1 → 0회
    - `0x141211376`(5387654006) 0 → 1회
    - `0x141211385`(5387654021) 0 → 1회
    - `0x1412113e5`(5387654117) 0 → 1회
    - `0x1412113ea`(5387654122) 0 → 1회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x40` 0 → 1회
    - `+0x208` 0 → 1회

### game-ai\src\plan\team_plan\obj_contest.rs — `0x111cfc0` → `0x11f7280`   **SHIFTED(-30)**

- 크기 528 → 516 B · 명령 141 → 141
- 상수 변화 32종:
    - `0x141104170`(5386551664) 0 → 1회
    - `0x14111d035`(5386653749) 5 → 0회
    - `0x14111d070`(5386653808) 1 → 0회
    - `0x14111d085`(5386653829) 1 → 0회
    - `0x14111d0a7`(5386653863) 2 → 0회
    - `0x14111d0ae`(5386653870) 1 → 0회
    - `0x14111d0ba`(5386653882) 5 → 0회
    - `0x14111d0bc`(5386653884) 6 → 0회
    - `0x14111d0cd`(5386653901) 1 → 0회
    - `0x14111d0ee`(5386653934) 1 → 0회
    - `0x14111d107`(5386653959) 1 → 0회
    - `0x14111d138`(5386654008) 1 → 0회
    - `0x14111d176`(5386654070) 1 → 0회
    - `0x14111d194`(5386654100) 1 → 0회
    - `0x14111d1ba`(5386654138) 2 → 0회
    - `0x141191c90`(5387132048) 1 → 0회
    - `0x1411f72f5`(5387547381) 0 → 5회
    - `0x1411f7330`(5387547440) 0 → 1회

### game-ai\src\plan\team_plan\obj_contest.rs — `0x111b090` → `0x11f5400`   **SHIFTED(-54)**

- 크기 1690 → 1660 B · 명령 388 → 388
- 상수 변화 36종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140f4c030`(5384749104) 5 → 0회
    - `0x14111b0d1`(5386645713) 1 → 0회
    - `0x14111b1aa`(5386645930) 6 → 0회
    - `0x14111b1f5`(5386646005) 6 → 0회
    - `0x14111b240`(5386646080) 6 → 0회
    - `0x14111b28b`(5386646155) 6 → 0회
    - `0x14111b2d0`(5386646224) 6 → 0회
    - `0x14111b2d2`(5386646226) 5 → 0회
    - `0x14111b2e3`(5386646243) 1 → 0회
    - `0x14111b3bb`(5386646459) 1 → 0회
    - `0x14111b493`(5386646675) 1 → 0회
    - `0x14111b56b`(5386646891) 1 → 0회
    - `0x14111b643`(5386647107) 1 → 0회
    - `0x14111b6fe`(5386647294) 1 → 0회
    - `0x14111b714`(5386647316) 1 → 0회
    - `0x1411a25e0`(5387199968) 0 → 5회

### game-ai\src\plan\team_plan\obj_contest.rs — `0x1118dc0` → `0x11f3290`   **SHIFTED(-48)**

- 크기 1171 → 1133 B · 명령 271 → 270
- 상수 변화 60종:
    - `0x198`(408) 0 → 1회
    - `0x1a0`(416) 1 → 0회
    - `0x1c8`(456) 0 → 1회
    - `0x1d0`(464) 1 → 0회
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x1410a9a50`(5386181200) 1 → 0회
    - `0x141118e77`(5386636919) 1 → 0회
    - `0x141118f15`(5386637077) 1 → 0회
    - `0x141118f30`(5386637104) 1 → 0회
    - `0x141118f36`(5386637110) 4 → 0회
    - `0x141118f41`(5386637121) 1 → 0회
    - `0x141118f4e`(5386637134) 1 → 0회
    - `0x141119027`(5386637351) 2 → 0회
    - `0x141119080`(5386637440) 2 → 0회
    - `0x1411190b0`(5386637488) 3 → 0회
    - `0x1411190d0`(5386637520) 1 → 0회
    - `0x1411190ee`(5386637550) 1 → 0회

### game-ai\src\plan\team_plan\obj_contest.rs — `0x111ca80` → `0x11f6b50`   **SHIFTED(-54)**

- 크기 849 → 1359 B · 명령 202 → 318
- 상수 변화 52종:
    - `0x20`(32) 0 → 2회
    - `0x58`(88) 0 → 2회
    - `0x64`(100) 0 → 2회
    - `0x68`(104) 2 → 0회
    - `0x3e8`(1000) 0 → 2회
    - `0x1410cabb0`(5386316720) 0 → 2회
    - `0x14111bbe0`(5386648544) 2 → 0회
    - `0x14111c8d0`(5386651856) 2 → 0회
    - `0x14111cb65`(5386652517) 1 → 0회
    - `0x14111cb75`(5386652533) 1 → 0회
    - `0x14111cbde`(5386652638) 1 → 0회
    - `0x14111cc1d`(5386652701) 3 → 0회
    - `0x14111cc3e`(5386652734) 1 → 0회
    - `0x14111cc71`(5386652785) 6 → 0회
    - `0x14111ccbd`(5386652861) 1 → 0회
    - `0x14111ccc9`(5386652873) 1 → 0회
    - `0x14111cd26`(5386652966) 1 → 0회
    - `0x14111cd2a`(5386652970) 3 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x40` 1 → 3회

### game-ai\src\plan\team_plan\obj_contest.rs — `0x111c8d0` → `0x11f2610`   **SHIFTED(-12)**

- 크기 419 → 1444 B · 명령 105 → 343
- 상수 변화 46종:
    - `0x28`(40) 2 → 0회
    - `0x64`(100) 1 → 2회
    - `0x90`(144) 0 → 2회
    - `0xc0`(192) 0 → 3회
    - `0x128`(296) 0 → 2회
    - `0x198`(408) 0 → 3회
    - `0x1a0`(416) 1 → 0회
    - `0x1c8`(456) 0 → 3회
    - `0x1d0`(464) 1 → 0회
    - `0x1410ed450`(5386458192) 0 → 1회
    - `0x1410ee800`(5386463232) 0 → 1회
    - `0x14111c920`(5386651936) 5 → 0회
    - `0x14111c931`(5386651953) 1 → 0회
    - `0x14111c947`(5386651975) 1 → 0회
    - `0x14111c956`(5386651990) 1 → 0회
    - `0x14111ca31`(5386652209) 1 → 0회
    - `0x14111ca4e`(5386652238) 1 → 0회
    - `0x14111ca55`(5386652245) 1 → 0회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x40` 1 → 3회
    - `+0x208` 1 → 3회

### game-ai\src\plan\team_plan\objective_handlers.rs — `0x111d9c0` → `0x11f7ba0`   **SHIFTED(+14)**

- 크기 124 → 124 B · 명령 35 → 35
- 상수 변화 10종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x14111d9e5`(5386656229) 1 → 0회
    - `0x14111da1a`(5386656282) 4 → 0회
    - `0x14111da29`(5386656297) 1 → 0회
    - `0x1411f7bc5`(5387549637) 0 → 1회
    - `0x1411f7bfa`(5387549690) 0 → 4회
    - `0x1411f7c09`(5387549705) 0 → 1회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x144628753`(5442275155) 0 → 1회

### game-ai\src\plan\team_plan\objective_helpers.rs — `0x12321d0` → `0x11dd960`   **SHIFTED(objective_helpers.rs+0, simulation.rs+86)**

- 크기 930 → 930 B · 명령 250 → 250
- 상수 변화 58종:
    - `0x210`(528) 2 → 0회
    - `0x2d8`(728) 0 → 2회
    - `0x1411dd9c8`(5387442632) 0 → 2회
    - `0x1411dd9e2`(5387442658) 0 → 1회
    - `0x1411dda18`(5387442712) 0 → 1회
    - `0x1411dda2b`(5387442731) 0 → 1회
    - `0x1411dda34`(5387442740) 0 → 1회
    - `0x1411dda8d`(5387442829) 0 → 1회
    - `0x1411dda9a`(5387442842) 0 → 2회
    - `0x1411ddad0`(5387442896) 0 → 1회
    - `0x1411ddae3`(5387442915) 0 → 1회
    - `0x1411ddaf0`(5387442928) 0 → 1회
    - `0x1411ddb41`(5387443009) 0 → 2회
    - `0x1411ddb4e`(5387443022) 0 → 2회
    - `0x1411ddb84`(5387443076) 0 → 1회
    - `0x1411ddb9b`(5387443099) 0 → 1회
    - `0x1411ddba8`(5387443112) 0 → 1회
    - `0x1411ddbf9`(5387443193) 0 → 2회

### game-ai\src\plan\team_plan\objective_helpers.rs — `0x12327e0` → `0x11ddf70`   **SHIFTED(objective_helpers.rs+0, simulation.rs+86)**

- 크기 1332 → 1363 B · 명령 367 → 372
- 상수 변화 77종:
    - `0x210`(528) 1 → 0회
    - `0x1411ddfd8`(5387444184) 0 → 1회
    - `0x1411ddff4`(5387444212) 0 → 1회
    - `0x1411de010`(5387444240) 0 → 2회
    - `0x1411de030`(5387444272) 0 → 1회
    - `0x1411de0b7`(5387444407) 0 → 1회
    - `0x1411de0c2`(5387444418) 0 → 1회
    - `0x1411de13e`(5387444542) 0 → 4회
    - `0x1411de158`(5387444568) 0 → 1회
    - `0x1411de189`(5387444617) 0 → 1회
    - `0x1411de194`(5387444628) 0 → 1회
    - `0x1411de1f8`(5387444728) 0 → 3회
    - `0x1411de1fa`(5387444730) 0 → 1회
    - `0x1411de1fd`(5387444733) 0 → 2회
    - `0x1411de23b`(5387444795) 0 → 1회
    - `0x1411de246`(5387444806) 0 → 1회
    - `0x1411de2aa`(5387444906) 0 → 3회
    - `0x1411de2ac`(5387444908) 0 → 1회

### game-ai\src\plan\team_plan\objective_helpers.rs — `0x1233010` → `0x11de7c0`   **SHIFTED(objective_helpers.rs+0, simulation.rs+86)**

- 크기 1593 → 1553 B · 명령 407 → 390
- 상수 변화 84종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x1411de85c`(5387446364) 0 → 1회
    - `0x1411de866`(5387446374) 0 → 1회
    - `0x1411de8a8`(5387446440) 0 → 3회
    - `0x1411de8ab`(5387446443) 0 → 2회
    - `0x1411de8f3`(5387446515) 0 → 1회
    - `0x1411de8fd`(5387446525) 0 → 1회
    - `0x1411de93f`(5387446591) 0 → 2회
    - `0x1411de941`(5387446593) 0 → 2회
    - `0x1411de944`(5387446596) 0 → 1회
    - `0x1411de981`(5387446657) 0 → 1회
    - `0x1411de98b`(5387446667) 0 → 1회
    - `0x1411de9cd`(5387446733) 0 → 2회
    - `0x1411de9cf`(5387446735) 0 → 2회
    - `0x1411de9d2`(5387446738) 0 → 1회
    - `0x1411dea0f`(5387446799) 0 → 1회
    - `0x1411dea19`(5387446809) 0 → 1회

### game-ai\src\plan\team_plan\opportunities.rs — `0x1150080` → `0x1067d80`   **SHIFTED(+8)**

- 크기 126 → 126 B · 명령 37 → 37
- 상수 변화 16종:
    - `0x141067da0`(5385911712) 0 → 1회
    - `0x141067da5`(5385911717) 0 → 1회
    - `0x141067dad`(5385911725) 0 → 1회
    - `0x141067db5`(5385911733) 0 → 1회
    - `0x141067de5`(5385911781) 0 → 1회
    - `0x141067de8`(5385911784) 0 → 1회
    - `0x141067df0`(5385911792) 0 → 1회
    - `0x1411500a0`(5386862752) 1 → 0회
    - `0x1411500a5`(5386862757) 1 → 0회
    - `0x1411500ad`(5386862765) 1 → 0회
    - `0x1411500b5`(5386862773) 1 → 0회
    - `0x1411500e5`(5386862821) 1 → 0회
    - `0x1411500e8`(5386862824) 1 → 0회
    - `0x1411500f0`(5386862832) 1 → 0회
    - `0x144495bb0`(5440625584) 1 → 0회
    - `0x144628a60`(5442275936) 0 → 1회

### game-ai\src\plan\team_plan\opportunities.rs — `0x1150760` → `0x1067e00`   **SHIFTED(+8)**

- 크기 606 → 606 B · 명령 159 → 159
- 상수 변화 32종:
    - `0x141067e40`(5385911872) 0 → 3회
    - `0x141067e4e`(5385911886) 0 → 2회
    - `0x141067ec0`(5385912000) 0 → 1회
    - `0x141067ecf`(5385912015) 0 → 1회
    - `0x141067fb2`(5385912242) 0 → 1회
    - `0x141067fd4`(5385912276) 0 → 1회
    - `0x141067ffa`(5385912314) 0 → 1회
    - `0x141068000`(5385912320) 0 → 5회
    - `0x141068011`(5385912337) 0 → 1회
    - `0x141068013`(5385912339) 0 → 2회
    - `0x141068027`(5385912359) 0 → 1회
    - `0x14106803d`(5385912381) 0 → 1회
    - `0x141068050`(5385912400) 0 → 1회
    - `0x1411507a0`(5386864544) 3 → 0회
    - `0x1411507ae`(5386864558) 2 → 0회
    - `0x141150820`(5386864672) 1 → 0회
    - `0x14115082f`(5386864687) 1 → 0회
    - `0x141150912`(5386864914) 1 → 0회

### game-ai\src\plan\team_plan\opportunities.rs — `0x11a8910` → `0x10f5d50`   **SHIFTED(+37)**

- 크기 422 → 422 B · 명령 114 → 114
- 상수 변화 20종:
    - `0x140ffa090`(5385461904) 0 → 1회
    - `0x1410f5dc6`(5386493382) 0 → 1회
    - `0x1410f5dca`(5386493386) 0 → 1회
    - `0x1410f5dd6`(5386493398) 0 → 4회
    - `0x1410f5ddf`(5386493407) 0 → 1회
    - `0x1410f5e65`(5386493541) 0 → 1회
    - `0x1410f5eb3`(5386493619) 0 → 2회
    - `0x1410f5edf`(5386493663) 0 → 1회
    - `0x1411a8986`(5387225478) 1 → 0회
    - `0x1411a898a`(5387225482) 1 → 0회
    - `0x1411a8996`(5387225494) 4 → 0회
    - `0x1411a899f`(5387225503) 1 → 0회
    - `0x1411a8a25`(5387225637) 1 → 0회
    - `0x1411a8a73`(5387225715) 2 → 0회
    - `0x1411a8a9f`(5387225759) 1 → 0회
    - `0x14190bce0`(5394971872) 0 → 1회
    - `0x141b37fa0`(5397249952) 1 → 0회
    - `0x14213bb40`(5403556672) 1 → 0회

### game-ai\src\plan\team_plan\opportunities.rs — `0x114d6f0` → `0x105fc60`   **SHIFTED(opportunities.rs+8, simulation.rs+86)**

- 크기 1757 → 1800 B · 명령 458 → 474
- 상수 변화 124종:
    - `0x48`(72) 2 → 0회
    - `0x58`(88) 0 → 2회
    - `0x210`(528) 2 → 0회
    - `0x2d8`(728) 0 → 2회
    - `0x14105f730`(5385877296) 0 → 1회
    - `0x14105fcb0`(5385878704) 0 → 2회
    - `0x14105fcd5`(5385878741) 0 → 2회
    - `0x14105fd1e`(5385878814) 0 → 2회
    - `0x14105fd2f`(5385878831) 0 → 2회
    - `0x14105fd6a`(5385878890) 0 → 2회
    - `0x14105fd7b`(5385878907) 0 → 2회
    - `0x14105fd9d`(5385878941) 0 → 2회
    - `0x14105fdad`(5385878957) 0 → 2회
    - `0x14105fdc9`(5385878985) 0 → 2회
    - `0x14105fdd9`(5385879001) 0 → 2회
    - `0x14105fde9`(5385879017) 0 → 8회
    - `0x14105fe32`(5385879090) 0 → 1회
    - `0x14105fe49`(5385879113) 0 → 1회

### game-ai\src\position_eval.rs — `0x11aa910` → `0x10f8660`   **SHIFTED(+88)**

- 크기 678 → 678 B · 명령 170 → 170
- 상수 변화 30종:
    - `0x140ff9c60`(5385460832) 0 → 1회
    - `0x141031ab0`(5385689776) 1 → 0회
    - `0x1410f86ee`(5386503918) 0 → 1회
    - `0x1410f8700`(5386503936) 0 → 4회
    - `0x1410f8703`(5386503939) 0 → 1회
    - `0x1410f870f`(5386503951) 0 → 1회
    - `0x1410f87c1`(5386504129) 0 → 1회
    - `0x1410f8867`(5386504295) 0 → 1회
    - `0x1410f888e`(5386504334) 0 → 2회
    - `0x1410f88b5`(5386504373) 0 → 1회
    - `0x1410f88c4`(5386504388) 0 → 1회
    - `0x1410f88db`(5386504411) 0 → 1회
    - `0x1410f88ef`(5386504431) 0 → 1회
    - `0x1410f8904`(5386504452) 0 → 3회
    - `0x1411aa99e`(5387233694) 1 → 0회
    - `0x1411aa9b0`(5387233712) 4 → 0회
    - `0x1411aa9b3`(5387233715) 1 → 0회
    - `0x1411aa9bf`(5387233727) 1 → 0회

### game-ai\src\position_eval.rs — `0x126da40` → `0xfdf090`   **SHIFTED(local.rs+0, position_eval.rs+95)**

- 크기 566 → 566 B · 명령 135 → 135
- 상수 변화 46종:
    - `0x14d8`(5336) 1 → 0회
    - `0x14e8`(5352) 3 → 0회
    - `0x1670`(5744) 0 → 1회
    - `0x1680`(5760) 0 → 3회
    - `0x29f8`(10744) 2 → 0회
    - `0x2d28`(11560) 0 → 2회
    - `0x140f58c30`(5384801328) 0 → 1회
    - `0x140f58ff0`(5384802288) 0 → 1회
    - `0x140fdf160`(5385351520) 0 → 5회
    - `0x140fdf1b8`(5385351608) 0 → 1회
    - `0x140fdf1c0`(5385351616) 0 → 3회
    - `0x140fdf26f`(5385351791) 0 → 2회
    - `0x140fdf272`(5385351794) 0 → 1회
    - `0x140fdf284`(5385351812) 0 → 1회
    - `0x140fdf292`(5385351826) 0 → 1회
    - `0x140fdf2a4`(5385351844) 0 → 1회
    - `0x140fdf2b2`(5385351858) 0 → 1회
    - `0x140fdf2c4`(5385351876) 0 → 4회

### game-ai\src\position_eval.rs — `0x1272fa0` → `0xfe4bb0`   **SHIFTED(local.rs+0, position_eval.rs+127)**

- 크기 1788 → 1788 B · 명령 454 → 454
- 상수 변화 46종:
    - `0x140fe4d14`(5385374996) 0 → 1회
    - `0x140fe4d3a`(5385375034) 0 → 1회
    - `0x140fe4dbc`(5385375164) 0 → 3회
    - `0x140fe4e39`(5385375289) 0 → 3회
    - `0x140fe4eae`(5385375406) 0 → 3회
    - `0x140fe4f23`(5385375523) 0 → 3회
    - `0x140fe4f9f`(5385375647) 0 → 3회
    - `0x140fe5014`(5385375764) 0 → 3회
    - `0x140fe5086`(5385375878) 0 → 3회
    - `0x140fe50f5`(5385375989) 0 → 3회
    - `0x140fe516a`(5385376106) 0 → 3회
    - `0x140fe51e6`(5385376230) 0 → 1회
    - `0x140fe51f8`(5385376248) 0 → 1회
    - `0x140fe51fc`(5385376252) 0 → 4회
    - `0x140fe525e`(5385376350) 0 → 1회
    - `0x140fe526c`(5385376364) 0 → 1회
    - `0x140fe527a`(5385376378) 0 → 1회
    - `0x140fe5293`(5385376403) 0 → 1회

### game-ai\src\position_eval.rs — `0x12765a0` → `0xfe7f40`   **SHIFTED(local.rs+0, position_eval.rs+28)**

- 크기 517 → 517 B · 명령 120 → 120
- 상수 변화 24종:
    - `0x140f5c610`(5384816144) 0 → 1회
    - `0x140fe7fed`(5385388013) 0 → 1회
    - `0x140fe8003`(5385388035) 0 → 4회
    - `0x140fe8016`(5385388054) 0 → 1회
    - `0x140fe8090`(5385388176) 0 → 1회
    - `0x140fe8115`(5385388309) 0 → 1회
    - `0x140fe8123`(5385388323) 0 → 2회
    - `0x140fe8131`(5385388337) 0 → 1회
    - `0x141032100`(5385691392) 1 → 0회
    - `0x14127664d`(5388068429) 1 → 0회
    - `0x141276663`(5388068451) 4 → 0회
    - `0x141276676`(5388068470) 1 → 0회
    - `0x1412766f0`(5388068592) 1 → 0회
    - `0x141276775`(5388068725) 1 → 0회
    - `0x141276783`(5388068739) 2 → 0회
    - `0x141276791`(5388068753) 1 → 0회
    - `0x144492083`(5440610435) 4 → 0회
    - `0x144495740`(5440624448) 1 → 0회

### game-ai\src\position_eval.rs — `0x12c6f40` → `0xf6e3d0`   **SHIFTED(+106)**

- 크기 1533 → 1533 B · 명령 374 → 374
- 상수 변화 84종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140f482d0`(5384733392) 1 → 0회
    - `0x140f59240`(5384802880) 0 → 1회
    - `0x140f6e5bb`(5384889787) 0 → 1회
    - `0x140f6e5ce`(5384889806) 0 → 1회
    - `0x140f6e5f9`(5384889849) 0 → 2회
    - `0x140f6e600`(5384889856) 0 → 1회
    - `0x140f6e603`(5384889859) 0 → 1회
    - `0x140f6e653`(5384889939) 0 → 1회
    - `0x140f6e667`(5384889959) 0 → 1회
    - `0x140f6e68f`(5384889999) 0 → 2회
    - `0x140f6e6d0`(5384890064) 0 → 1회
    - `0x140f6e712`(5384890130) 0 → 1회
    - `0x140f6e736`(5384890166) 0 → 1회
    - `0x140f6e73b`(5384890171) 0 → 1회
    - `0x140f6e746`(5384890182) 0 → 1회
    - `0x140f6e783`(5384890243) 0 → 1회

### game-ai\src\position_eval.rs — `0x12cb470` → `0xf72ba0`   **SHIFTED(local.rs+0, position_eval.rs+28)**

- 크기 663 → 663 B · 명령 162 → 162
- 상수 변화 42종:
    - `0x140f72c0b`(5384907787) 0 → 1회
    - `0x140f72cb7`(5384907959) 0 → 6회
    - `0x140f72ccd`(5384907981) 0 → 1회
    - `0x140f72d3f`(5384908095) 0 → 1회
    - `0x140f72d41`(5384908097) 0 → 1회
    - `0x140f72d4b`(5384908107) 0 → 1회
    - `0x140f72d7c`(5384908156) 0 → 1회
    - `0x140f72db1`(5384908209) 0 → 1회
    - `0x140f72db4`(5384908212) 0 → 2회
    - `0x140f72dc5`(5384908229) 0 → 1회
    - `0x140f72de3`(5384908259) 0 → 1회
    - `0x140f72df1`(5384908273) 0 → 1회
    - `0x140f72dff`(5384908287) 0 → 1회
    - `0x140f72e1b`(5384908315) 0 → 1회
    - `0x140f72e29`(5384908329) 0 → 1회
    - `0x1412cb4db`(5388416219) 1 → 0회
    - `0x1412cb587`(5388416391) 6 → 0회
    - `0x1412cb59d`(5388416413) 1 → 0회

### game-ai\src\position_eval.rs — `0x12c8c50` → `0xf70410`   **SHIFTED(local.rs+0, fight_check.rs-9, position_eval.rs+106)**

- 크기 569 → 551 B · 명령 150 → 144
- 상수 변화 56종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140f6d8e0`(5384886496) 0 → 3회
    - `0x140f70436`(5384897590) 0 → 1회
    - `0x140f7044b`(5384897611) 0 → 1회
    - `0x140f70480`(5384897664) 0 → 1회
    - `0x140f7048a`(5384897674) 0 → 1회
    - `0x140f704bb`(5384897723) 0 → 2회
    - `0x140f704d2`(5384897746) 0 → 1회
    - `0x140f704d7`(5384897751) 0 → 1회
    - `0x140f704df`(5384897759) 0 → 1회
    - `0x140f704e7`(5384897767) 0 → 1회
    - `0x140f704ef`(5384897775) 0 → 1회
    - `0x140f704f5`(5384897781) 0 → 4회
    - `0x140f704f8`(5384897784) 0 → 1회
    - `0x140f70585`(5384897925) 0 → 5회
    - `0x140f705b1`(5384897969) 0 → 1회
    - `0x140f705c5`(5384897989) 0 → 1회

### game-ai\src\position_eval.rs — `0x1289cd0` → `0xfef960`   **SHIFTED(local.rs+0, position_eval.rs+28)**

- 크기 602 → 596 B · 명령 158 → 158
- 상수 변화 36종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140fef9c1`(5385419201) 0 → 2회
    - `0x140fef9dc`(5385419228) 0 → 1회
    - `0x140fefa06`(5385419270) 0 → 1회
    - `0x140fefa60`(5385419360) 0 → 3회
    - `0x140fefae9`(5385419497) 0 → 1회
    - `0x140fefafa`(5385419514) 0 → 1회
    - `0x140fefafe`(5385419518) 0 → 2회
    - `0x140fefb31`(5385419569) 0 → 1회
    - `0x140fefb55`(5385419605) 0 → 1회
    - `0x140fefb6c`(5385419628) 0 → 1회
    - `0x140fefb7a`(5385419642) 0 → 1회
    - `0x140fefb8e`(5385419662) 0 → 1회
    - `0x140fefb9c`(5385419676) 0 → 1회
    - `0x140fefbb2`(5385419698) 0 → 1회
    - `0x141289d31`(5388148017) 2 → 0회
    - `0x141289d4c`(5388148044) 1 → 0회

### game-ai\src\position_eval.rs — `0x128a1e0` → `0xfefe90`   **SHIFTED(local.rs+0, position_eval.rs+32)**

- 크기 326 → 350 B · 명령 81 → 85
- 상수 변화 16종:
    - `0x140feffab`(5385420715) 0 → 2회
    - `0x140feffad`(5385420717) 0 → 1회
    - `0x140feffba`(5385420730) 0 → 1회
    - `0x140feffc8`(5385420744) 0 → 1회
    - `0x140feffd6`(5385420758) 0 → 1회
    - `0x14128a2e3`(5388149475) 2 → 0회
    - `0x14128a2e5`(5388149477) 1 → 0회
    - `0x14128a2f2`(5388149490) 1 → 0회
    - `0x14128a300`(5388149504) 1 → 0회
    - `0x14128a30e`(5388149518) 1 → 0회
    - `0x144495740`(5440624448) 1 → 0회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회
    - `0x1446285f0`(5442274800) 0 → 1회
    - `0x144628753`(5442275155) 0 → 1회
    - `0x1447573d0`(5443515344) 0 → 1회

### game-ai\src\position_eval.rs — `0x12c68c0` → `0xf6dd10`   **SHIFTED(position_eval.rs+110, simulation.rs+86)**

- 크기 1654 → 1721 B · 명령 381 → 376
- 상수 변화 84종:
    - `0x408`(1032) 2 → 0회
    - `0x428`(1064) 0 → 2회
    - `0x140f482d0`(5384733392) 1 → 0회
    - `0x140f59240`(5384802880) 0 → 1회
    - `0x140f6ddeb`(5384887787) 0 → 2회
    - `0x140f6de00`(5384887808) 0 → 1회
    - `0x140f6de60`(5384887904) 0 → 1회
    - `0x140f6df30`(5384888112) 0 → 2회
    - `0x140f6dfef`(5384888303) 0 → 1회
    - `0x140f6e002`(5384888322) 0 → 3회
    - `0x140f6e005`(5384888325) 0 → 5회
    - `0x140f6e030`(5384888368) 0 → 5회
    - `0x140f6e03e`(5384888382) 0 → 2회
    - `0x140f6e0cf`(5384888527) 0 → 1회
    - `0x140f6e0d6`(5384888534) 0 → 2회
    - `0x140f6e0e3`(5384888547) 0 → 1회
    - `0x140f6e100`(5384888576) 0 → 2회
    - `0x140f6e11d`(5384888605) 0 → 2회

### game-ai\src\rl.rs — `0x11d84d0` → `0x101efd0`   **SHIFTED(local.rs+0, rl.rs+0, entity.rs+53)**

- 크기 8181 → 8133 B · 명령 1660 → 1661
- 상수 변화 292종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x1401ce7a0`(5370603424) 1 → 0회
    - `0x1401d3f50`(5370625872) 0 → 1회
    - `0x140f1b8e0`(5384550624) 1 → 0회
    - `0x140f5a580`(5384807808) 1 → 0회
    - `0x140ff0b00`(5385423616) 0 → 1회
    - `0x141012500`(5385561344) 0 → 2회
    - `0x1410127e0`(5385562080) 0 → 3회
    - `0x141016f00`(5385580288) 0 → 1회
    - `0x14101f0e6`(5385613542) 0 → 1회
    - `0x14101f145`(5385613637) 0 → 2회
    - `0x14101f16e`(5385613678) 0 → 1회
    - `0x14101f1b2`(5385613746) 0 → 1회
    - `0x14101f1f0`(5385613808) 0 → 1회
    - `0x14101f1f7`(5385613815) 0 → 1회
    - `0x14101f230`(5385613872) 0 → 2회
    - `0x14101f2d0`(5385614032) 0 → 2회

### game-ai\src\score_parameter.rs — `0x102f940` → `0xf51340`   **SHIFTED(-153)**

- 크기 1298 → 1298 B · 명령 312 → 312
- 상수 변화 38종:
    - `0x140f513c0`(5384770496) 0 → 2회
    - `0x140f513cc`(5384770508) 0 → 1회
    - `0x140f513f9`(5384770553) 0 → 3회
    - `0x140f51400`(5384770560) 0 → 1회
    - `0x140f51409`(5384770569) 0 → 1회
    - `0x140f514c8`(5384770760) 0 → 1회
    - `0x140f5154e`(5384770894) 0 → 8회
    - `0x140f515bb`(5384771003) 0 → 1회
    - `0x140f515cd`(5384771021) 0 → 1회
    - `0x140f515f0`(5384771056) 0 → 3회
    - `0x140f51663`(5384771171) 0 → 1회
    - `0x140f51674`(5384771188) 0 → 1회
    - `0x140f516a4`(5384771236) 0 → 3회
    - `0x140f51703`(5384771331) 0 → 1회
    - `0x140f51709`(5384771337) 0 → 1회
    - `0x140f517b4`(5384771508) 0 → 1회
    - `0x140f517bb`(5384771515) 0 → 1회
    - `0x140f51844`(5384771652) 0 → 1회

### game-ai\src\score_parameter.rs — `0x10412d0` → `0xf73430`   **SHIFTED(-153)**

- 크기 404 → 404 B · 명령 85 → 85
- 상수 변화 12종:
    - `0x140f73583`(5384910211) 0 → 1회
    - `0x140f7358c`(5384910220) 0 → 1회
    - `0x140f7359a`(5384910234) 0 → 1회
    - `0x140f735a8`(5384910248) 0 → 1회
    - `0x140f735b6`(5384910262) 0 → 1회
    - `0x141041423`(5385753635) 1 → 0회
    - `0x14104142c`(5385753644) 1 → 0회
    - `0x14104143a`(5385753658) 1 → 0회
    - `0x141041448`(5385753672) 1 → 0회
    - `0x141041456`(5385753686) 1 → 0회
    - `0x144495800`(5440624640) 4 → 0회
    - `0x1446286b0`(5442274992) 0 → 4회

### game-ai\src\score_parameter.rs — `0x110bcb0` → `0x1095e80`   **SHIFTED(-128)**

- 크기 1412 → 1412 B · 명령 336 → 336
- 상수 변화 46종:
    - `0x141095f8b`(5386100619) 0 → 4회
    - `0x141095f95`(5386100629) 0 → 1회
    - `0x141096053`(5386100819) 0 → 4회
    - `0x14109605d`(5386100829) 0 → 1회
    - `0x141096116`(5386101014) 0 → 4회
    - `0x141096120`(5386101024) 0 → 1회
    - `0x1410961d8`(5386101208) 0 → 1회
    - `0x1410961ea`(5386101226) 0 → 4회
    - `0x1410961f4`(5386101236) 0 → 1회
    - `0x1410962ac`(5386101420) 0 → 1회
    - `0x1410962b3`(5386101427) 0 → 3회
    - `0x1410962cf`(5386101455) 0 → 2회
    - `0x1410962d7`(5386101463) 0 → 4회
    - `0x1410962e1`(5386101473) 0 → 1회
    - `0x14109639a`(5386101658) 0 → 3회
    - `0x14109639d`(5386101661) 0 → 3회
    - `0x1410963a0`(5386101664) 0 → 2회
    - `0x1410963b7`(5386101687) 0 → 4회

### game-ai\src\score_parameter.rs — `0x11ab7a0` → `0x10f97f0`   **SHIFTED(-128)**

- 크기 318 → 318 B · 명령 88 → 88
- 상수 변화 20종:
    - `0x140ffa2a0`(5385462432) 0 → 1회
    - `0x1410307a0`(5385684896) 1 → 0회
    - `0x141095e80`(5386100352) 0 → 1회
    - `0x1410f9860`(5386508384) 0 → 1회
    - `0x1410f9864`(5386508388) 0 → 1회
    - `0x1410f9887`(5386508423) 0 → 1회
    - `0x1410f98e9`(5386508521) 0 → 1회
    - `0x1410f9910`(5386508560) 0 → 1회
    - `0x1410f991f`(5386508575) 0 → 1회
    - `0x1410f992c`(5386508588) 0 → 1회
    - `0x14110bcb0`(5386583216) 1 → 0회
    - `0x1411ab810`(5387237392) 1 → 0회
    - `0x1411ab814`(5387237396) 1 → 0회
    - `0x1411ab837`(5387237431) 1 → 0회
    - `0x1411ab899`(5387237529) 1 → 0회
    - `0x1411ab8c0`(5387237568) 1 → 0회
    - `0x1411ab8cf`(5387237583) 1 → 0회
    - `0x1411ab8dc`(5387237596) 1 → 0회

### game-ai\src\score_parameter.rs — `0x11ab940` → `0x10f94d0`   **SHIFTED(-128)**

- 크기 691 → 691 B · 명령 176 → 176
- 상수 변화 30종:
    - `0x140ffa2a0`(5385462432) 0 → 1회
    - `0x1410307a0`(5385684896) 1 → 0회
    - `0x1410f9556`(5386507606) 0 → 1회
    - `0x1410f9560`(5386507616) 0 → 4회
    - `0x1410f956f`(5386507631) 0 → 2회
    - `0x1410f962c`(5386507820) 0 → 1회
    - `0x1410f96a7`(5386507943) 0 → 1회
    - `0x1410f96df`(5386507999) 0 → 1회
    - `0x1410f970b`(5386508043) 0 → 3회
    - `0x1410f9732`(5386508082) 0 → 1회
    - `0x1410f9741`(5386508097) 0 → 1회
    - `0x1410f9758`(5386508120) 0 → 1회
    - `0x1410f976c`(5386508140) 0 → 1회
    - `0x1410f9781`(5386508161) 0 → 3회
    - `0x1411ab9c6`(5387237830) 1 → 0회
    - `0x1411ab9d0`(5387237840) 4 → 0회
    - `0x1411ab9df`(5387237855) 2 → 0회
    - `0x1411aba9c`(5387238044) 1 → 0회

### game-ai\src\score_parameter.rs — `0x128c700` → `0xff27f0`   **SHIFTED(local.rs+0, score_parameter.rs-128)**

- 크기 272 → 272 B · 명령 76 → 76
- 상수 변화 16종:
    - `0x140ff28a9`(5385431209) 0 → 3회
    - `0x140ff28ab`(5385431211) 0 → 3회
    - `0x140ff28cc`(5385431244) 0 → 1회
    - `0x140ff28da`(5385431258) 0 → 1회
    - `0x140ff28e8`(5385431272) 0 → 1회
    - `0x14128c7b9`(5388158905) 3 → 0회
    - `0x14128c7bb`(5388158907) 3 → 0회
    - `0x14128c7dc`(5388158940) 1 → 0회
    - `0x14128c7ea`(5388158954) 1 → 0회
    - `0x14128c7f8`(5388158968) 1 → 0회
    - `0x144495780`(5440624512) 1 → 0회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회
    - `0x144628630`(5442274864) 0 → 1회
    - `0x144628753`(5442275155) 0 → 1회
    - `0x1447573d0`(5443515344) 0 → 1회

### game-ai\src\score_parameter.rs — `0x128c830` → `0xff2920`   **SHIFTED(local.rs+0, score_parameter.rs-128)**

- 크기 348 → 348 B · 명령 73 → 73
- 상수 변화 18종:
    - `0x140ff296f`(5385431407) 0 → 1회
    - `0x140ff2973`(5385431411) 0 → 1회
    - `0x140ff29e3`(5385431523) 0 → 1회
    - `0x140ff2a48`(5385431624) 0 → 1회
    - `0x140ff2a56`(5385431638) 0 → 1회
    - `0x140ff2a64`(5385431652) 0 → 1회
    - `0x14128c87f`(5388159103) 1 → 0회
    - `0x14128c883`(5388159107) 1 → 0회
    - `0x14128c8f3`(5388159219) 1 → 0회
    - `0x14128c958`(5388159320) 1 → 0회
    - `0x14128c966`(5388159334) 1 → 0회
    - `0x14128c974`(5388159348) 1 → 0회
    - `0x144495740`(5440624448) 1 → 0회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회
    - `0x1446285f0`(5442274800) 0 → 1회
    - `0x144628753`(5442275155) 0 → 1회
    - `0x1447573d0`(5443515344) 0 → 1회

### game-ai\src\score_parameter.rs — `0x102a8b0` → `0xf73fe0`   **SHIFTED(local.rs+0, score_parameter.rs-165)**

- 크기 789 → 630 B · 명령 177 → 150
- 상수 변화 38종:
    - `0x140f74041`(5384912961) 0 → 1회
    - `0x140f740d6`(5384913110) 0 → 6회
    - `0x140f7416d`(5384913261) 0 → 1회
    - `0x140f7419e`(5384913310) 0 → 1회
    - `0x140f741d3`(5384913363) 0 → 1회
    - `0x140f741d6`(5384913366) 0 → 1회
    - `0x140f741e7`(5384913383) 0 → 1회
    - `0x140f74202`(5384913410) 0 → 1회
    - `0x140f74210`(5384913424) 0 → 1회
    - `0x140f7421e`(5384913438) 0 → 1회
    - `0x140f7423a`(5384913466) 0 → 1회
    - `0x140f74248`(5384913480) 0 → 1회
    - `0x14100aa80`(5385529984) 1 → 0회
    - `0x14100ac60`(5385530464) 1 → 0회
    - `0x14102a925`(5385660709) 1 → 0회
    - `0x14102a9d2`(5385660882) 1 → 0회
    - `0x14102aa4a`(5385661002) 6 → 0회
    - `0x14102aadc`(5385661148) 1 → 0회

### game-ai\src\score_parameter.rs — `0x102f540` → `0xf50870`   **SHIFTED(-131)**

- 크기 558 → 542 B · 명령 156 → 155
- 상수 변화 36종:
    - `0x140f508d0`(5384767696) 0 → 2회
    - `0x140f508e1`(5384767713) 0 → 3회
    - `0x140f50911`(5384767761) 0 → 1회
    - `0x140f50927`(5384767783) 0 → 1회
    - `0x140f5092e`(5384767790) 0 → 1회
    - `0x140f50950`(5384767824) 0 → 1회
    - `0x140f50980`(5384767872) 0 → 1회
    - `0x140f509a9`(5384767913) 0 → 1회
    - `0x140f509c3`(5384767939) 0 → 1회
    - `0x140f509ca`(5384767946) 0 → 1회
    - `0x140f509f0`(5384767984) 0 → 1회
    - `0x140f50a2f`(5384768047) 0 → 1회
    - `0x140f50a40`(5384768064) 0 → 1회
    - `0x140f50a4c`(5384768076) 0 → 1회
    - `0x140f50a6e`(5384768110) 0 → 2회
    - `0x140f50a7f`(5384768127) 0 → 1회
    - `0x140ff8d90`(5385457040) 0 → 1회
    - `0x14102f5b0`(5385680304) 2 → 0회

### game-ai\src\small_action\around.rs — `0x1011690` → `0x106cdc0`   **SHIFTED(rng.rs+0, around.rs-126)**

- 크기 636 → 636 B · 명령 163 → 163
- 상수 변화 42종:
    - `0x1410116b9`(5385557689) 1 → 0회
    - `0x1410116d1`(5385557713) 1 → 0회
    - `0x1410116e0`(5385557728) 1 → 0회
    - `0x141011720`(5385557792) 1 → 0회
    - `0x141011770`(5385557872) 2 → 0회
    - `0x14101178a`(5385557898) 1 → 0회
    - `0x1410117b0`(5385557936) 1 → 0회
    - `0x1410117d0`(5385557968) 1 → 0회
    - `0x1410117e2`(5385557986) 2 → 0회
    - `0x1410117ea`(5385557994) 1 → 0회
    - `0x14101181b`(5385558043) 1 → 0회
    - `0x141011860`(5385558112) 1 → 0회
    - `0x141011864`(5385558116) 1 → 0회
    - `0x1410118a7`(5385558183) 1 → 0회
    - `0x1410118b2`(5385558194) 1 → 0회
    - `0x1410118c6`(5385558214) 1 → 0회
    - `0x1410118e0`(5385558240) 1 → 0회
    - `0x1410118f6`(5385558262) 1 → 0회

### game-ai\src\small_action\around.rs — `0x1087360` → `0x100f720`   **SHIFTED(-126)**

- 크기 544 → 544 B · 명령 117 → 117
- 상수 변화 14종:
    - `0x14100f840`(5385549888) 0 → 1회
    - `0x14100f899`(5385549977) 0 → 1회
    - `0x14100f91c`(5385550108) 0 → 1회
    - `0x14100f931`(5385550129) 0 → 1회
    - `0x141087480`(5386040448) 1 → 0회
    - `0x1410874d9`(5386040537) 1 → 0회
    - `0x14108755c`(5386040668) 1 → 0회
    - `0x141087571`(5386040689) 1 → 0회
    - `0x1412587b0`(5387945904) 0 → 1회
    - `0x141260f50`(5387980624) 1 → 0회
    - `0x144492083`(5440610435) 1 → 0회
    - `0x144495800`(5440624640) 1 → 0회
    - `0x144624f33`(5442260787) 0 → 1회
    - `0x1446286b0`(5442274992) 0 → 1회

### game-ai\src\small_action\around.rs — `0x10875c0` → `0x100f980`   **SHIFTED(-126)**

- 크기 369 → 369 B · 명령 81 → 81
- 상수 변화 16종:
    - `0x14100fa2a`(5385550378) 0 → 1회
    - `0x14100facf`(5385550543) 0 → 1회
    - `0x14100fae2`(5385550562) 0 → 1회
    - `0x14108766a`(5386040938) 1 → 0회
    - `0x14108770f`(5386041103) 1 → 0회
    - `0x141087722`(5386041122) 1 → 0회
    - `0x1411f55f0`(5387539952) 1 → 0회
    - `0x14123f750`(5387843408) 0 → 1회
    - `0x141258a90`(5387946640) 0 → 1회
    - `0x141261230`(5387981360) 1 → 0회
    - `0x143ba7500`(5431260416) 1 → 0회
    - `0x143d3a490`(5432910992) 0 → 1회
    - `0x144492083`(5440610435) 1 → 0회
    - `0x144495800`(5440624640) 1 → 0회
    - `0x144624f33`(5442260787) 0 → 1회
    - `0x1446286b0`(5442274992) 0 → 1회

### game-ai\src\small_action\around.rs — `0x1092940` → `0x1022a40`   **SHIFTED(-1)**

- 크기 603 → 603 B · 명령 151 → 151
- 상수 변화 24종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x141022b06`(5385628422) 0 → 1회
    - `0x141022b20`(5385628448) 0 → 5회
    - `0x141022b80`(5385628544) 0 → 1회
    - `0x141022b9a`(5385628570) 0 → 5회
    - `0x141022bfa`(5385628666) 0 → 1회
    - `0x141022c10`(5385628688) 0 → 5회
    - `0x141022c69`(5385628777) 0 → 1회
    - `0x141022c7e`(5385628798) 0 → 9회
    - `0x141022c80`(5385628800) 0 → 8회
    - `0x141022c88`(5385628808) 0 → 1회
    - `0x141092a06`(5386086918) 1 → 0회
    - `0x141092a20`(5386086944) 5 → 0회
    - `0x141092a80`(5386087040) 1 → 0회
    - `0x141092a9a`(5386087066) 5 → 0회
    - `0x141092afa`(5386087162) 1 → 0회
    - `0x141092b10`(5386087184) 5 → 0회

### game-ai\src\small_action\around.rs — `0x1093410` → `0x1023750`   **SHIFTED(-126)**

- 크기 2791 → 2791 B · 명령 675 → 675
- 상수 변화 80종:
    - `0x1410238aa`(5385631914) 0 → 1회
    - `0x1410238d0`(5385631952) 0 → 6회
    - `0x1410238e1`(5385631969) 0 → 1회
    - `0x141023934`(5385632052) 0 → 1회
    - `0x141023943`(5385632067) 0 → 3회
    - `0x141023a92`(5385632402) 0 → 2회
    - `0x141023a99`(5385632409) 0 → 1회
    - `0x141023aa0`(5385632416) 0 → 3회
    - `0x141023ae6`(5385632486) 0 → 1회
    - `0x141023b29`(5385632553) 0 → 1회
    - `0x141023b91`(5385632657) 0 → 1회
    - `0x141023bb0`(5385632688) 0 → 5회
    - `0x141023bc1`(5385632705) 0 → 1회
    - `0x141023c1a`(5385632794) 0 → 4회
    - `0x141023d8e`(5385633166) 0 → 3회
    - `0x141023d93`(5385633171) 0 → 1회
    - `0x141023dd4`(5385633236) 0 → 1회
    - `0x141023e2a`(5385633322) 0 → 1회

### game-ai\src\small_action\around.rs — `0x1286830` → `0xfecb50`   **SHIFTED(local.rs+0, around.rs-1)**

- 크기 400 → 400 B · 명령 107 → 107
- 상수 변화 16종:
    - `0x140fecc74`(5385407604) 0 → 11회
    - `0x140fecc77`(5385407607) 0 → 3회
    - `0x140fecca2`(5385407650) 0 → 1회
    - `0x140feccb0`(5385407664) 0 → 2회
    - `0x140feccd2`(5385407698) 0 → 1회
    - `0x141286954`(5388134740) 11 → 0회
    - `0x141286957`(5388134743) 3 → 0회
    - `0x141286982`(5388134786) 1 → 0회
    - `0x141286990`(5388134800) 2 → 0회
    - `0x1412869b2`(5388134834) 1 → 0회
    - `0x144492083`(5440610435) 2 → 0회
    - `0x144495780`(5440624512) 1 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회
    - `0x144624f33`(5442260787) 0 → 2회
    - `0x144628630`(5442274864) 0 → 1회
    - `0x1447573d0`(5443515344) 0 → 1회

### game-ai\src\small_action\around.rs — `0x12869c0` → `0xfecce0`   **SHIFTED(local.rs+0, around.rs-1)**

- 크기 380 → 380 B · 명령 103 → 103
- 상수 변화 14종:
    - `0x140fece00`(5385408000) 0 → 11회
    - `0x140fece03`(5385408003) 0 → 3회
    - `0x140fece26`(5385408038) 0 → 1회
    - `0x140fece34`(5385408052) 0 → 2회
    - `0x140fece4e`(5385408078) 0 → 1회
    - `0x141286ae0`(5388135136) 11 → 0회
    - `0x141286ae3`(5388135139) 3 → 0회
    - `0x141286b06`(5388135174) 1 → 0회
    - `0x141286b14`(5388135188) 2 → 0회
    - `0x141286b2e`(5388135214) 1 → 0회
    - `0x144495780`(5440624512) 1 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회
    - `0x144628630`(5442274864) 0 → 1회
    - `0x1447573d0`(5443515344) 0 → 1회

### game-ai\src\small_action\around.rs — `0x10909a0` → `0x1021210`   **SHIFTED(around.rs-126, map_def.rs+0)**

- 크기 806 → 879 B · 명령 182 → 198
- 상수 변화 37종:
    - `0x58`(88) 2 → 0회
    - `0x68`(104) 0 → 2회
    - `0x38b8`(14520) 1 → 0회
    - `0x1410213aa`(5385622442) 0 → 1회
    - `0x1410213e8`(5385622504) 0 → 1회
    - `0x141021420`(5385622560) 0 → 1회
    - `0x14102144d`(5385622605) 0 → 1회
    - `0x141021466`(5385622630) 0 → 1회
    - `0x14102149a`(5385622682) 0 → 13회
    - `0x1410214d7`(5385622743) 0 → 2회
    - `0x1410214e8`(5385622760) 0 → 1회
    - `0x1410214fe`(5385622782) 0 → 1회
    - `0x141021514`(5385622804) 0 → 1회
    - `0x14102152a`(5385622826) 0 → 1회
    - `0x141021540`(5385622848) 0 → 1회
    - `0x141021556`(5385622870) 0 → 1회
    - `0x141021569`(5385622889) 0 → 2회
    - `0x14108f150`(5386072400) 1 → 0회

### game-ai\src\small_action\around.rs — `0x1092ba0` → `0x1022f00`   **SHIFTED(around.rs-126, simulation.rs+86)**

- 크기 2151 → 2113 B · 명령 432 → 432
- 상수 변화 42종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x141022fa5`(5385629605) 0 → 3회
    - `0x141022fb0`(5385629616) 0 → 1회
    - `0x14102302a`(5385629738) 0 → 1회
    - `0x141023060`(5385629792) 0 → 1회
    - `0x141023230`(5385630256) 0 → 1회
    - `0x141023263`(5385630307) 0 → 1회
    - `0x141023360`(5385630560) 0 → 1회
    - `0x141023362`(5385630562) 0 → 4회
    - `0x1410233a4`(5385630628) 0 → 1회
    - `0x14102348f`(5385630863) 0 → 1회
    - `0x141023496`(5385630870) 0 → 1회
    - `0x141023585`(5385631109) 0 → 1회
    - `0x1410235b0`(5385631152) 0 → 1회
    - `0x1410235c0`(5385631168) 0 → 1회
    - `0x141023654`(5385631316) 0 → 1회
    - `0x14102372b`(5385631531) 0 → 1회

### game-ai\src\small_action\around.rs — `0x109b380` → `0x102b6c0`   **SHIFTED(-126)**

- 크기 247 → 260 B · 명령 70 → 74
- 상수 변화 14종:
    - `0x14102b753`(5385664339) 0 → 1회
    - `0x14102b761`(5385664353) 0 → 1회
    - `0x14102b78e`(5385664398) 0 → 3회
    - `0x14102b798`(5385664408) 0 → 1회
    - `0x14102b7ae`(5385664430) 0 → 1회
    - `0x14108f150`(5386072400) 1 → 0회
    - `0x14109b406`(5386122246) 1 → 0회
    - `0x14109b414`(5386122260) 1 → 0회
    - `0x14109b441`(5386122305) 3 → 0회
    - `0x14109b44b`(5386122315) 1 → 0회
    - `0x14109b461`(5386122337) 1 → 0회
    - `0x14119f510`(5387187472) 0 → 1회
    - `0x1444958a3`(5440624803) 2 → 0회
    - `0x144628753`(5442275155) 0 → 2회

### game-ai\src\small_action\around.rs — `0x1260f50` → `0x12587b0`   **SHIFTED(-126)**

- 크기 669 → 669 B · 명령 157 → 157
- 상수 변화 42종:
    - `0x141258810`(5387946000) 0 → 1회
    - `0x14125884a`(5387946058) 0 → 1회
    - `0x141258863`(5387946083) 0 → 1회
    - `0x1412588c9`(5387946185) 0 → 2회
    - `0x1412588de`(5387946206) 0 → 1회
    - `0x1412588f5`(5387946229) 0 → 1회
    - `0x141258911`(5387946257) 0 → 1회
    - `0x141258930`(5387946288) 0 → 1회
    - `0x14125896f`(5387946351) 0 → 1회
    - `0x1412589b2`(5387946418) 0 → 1회
    - `0x1412589e2`(5387946466) 0 → 1회
    - `0x1412589f8`(5387946488) 0 → 1회
    - `0x141258a0e`(5387946510) 0 → 1회
    - `0x141258a25`(5387946533) 0 → 1회
    - `0x141258a3a`(5387946554) 0 → 1회
    - `0x141258a3c`(5387946556) 0 → 1회
    - `0x141260fb0`(5387980720) 1 → 0회
    - `0x141260fea`(5387980778) 1 → 0회

### game-ai\src\small_action\around.rs — `0x1261230` → `0x1258a90`   **SHIFTED(-126)**

- 크기 669 → 669 B · 명령 157 → 157
- 상수 변화 42종:
    - `0x141258af0`(5387946736) 0 → 1회
    - `0x141258b2a`(5387946794) 0 → 1회
    - `0x141258b43`(5387946819) 0 → 1회
    - `0x141258ba9`(5387946921) 0 → 2회
    - `0x141258bbe`(5387946942) 0 → 1회
    - `0x141258bd5`(5387946965) 0 → 1회
    - `0x141258bf1`(5387946993) 0 → 1회
    - `0x141258c10`(5387947024) 0 → 1회
    - `0x141258c4f`(5387947087) 0 → 1회
    - `0x141258c92`(5387947154) 0 → 1회
    - `0x141258cc2`(5387947202) 0 → 1회
    - `0x141258cd8`(5387947224) 0 → 1회
    - `0x141258cee`(5387947246) 0 → 1회
    - `0x141258d05`(5387947269) 0 → 1회
    - `0x141258d1a`(5387947290) 0 → 1회
    - `0x141258d1c`(5387947292) 0 → 1회
    - `0x141261290`(5387981456) 1 → 0회
    - `0x1412612ca`(5387981514) 1 → 0회

### game-ai\src\small_action\lane_minion.rs — `0x126ec90` → `0xfe08a0`   **SHIFTED(local.rs+0, lane_minion.rs-26)**

- 크기 192 → 192 B · 명령 56 → 56
- 상수 변화 14종:
    - `0x140fe0936`(5385357622) 0 → 7회
    - `0x140fe0938`(5385357624) 0 → 1회
    - `0x140fe0944`(5385357636) 0 → 1회
    - `0x140fe0950`(5385357648) 0 → 1회
    - `0x140fe0952`(5385357650) 0 → 1회
    - `0x14126ed26`(5388037414) 7 → 0회
    - `0x14126ed28`(5388037416) 1 → 0회
    - `0x14126ed34`(5388037428) 1 → 0회
    - `0x14126ed40`(5388037440) 1 → 0회
    - `0x14126ed42`(5388037442) 1 → 0회
    - `0x144495780`(5440624512) 1 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회
    - `0x144628630`(5442274864) 0 → 1회
    - `0x1447573d0`(5443515344) 0 → 1회

### game-ai\src\small_action\lane_minion.rs — `0x126ed50` → `0xfe0960`   **SHIFTED(local.rs+0, lane_minion.rs-26)**

- 크기 137 → 137 B · 명령 43 → 43
- 상수 변화 14종:
    - `0x140fe09b9`(5385357753) 0 → 2회
    - `0x140fe09c8`(5385357768) 0 → 1회
    - `0x140fe09d9`(5385357785) 0 → 1회
    - `0x140fe09db`(5385357787) 0 → 1회
    - `0x140ffa770`(5385463664) 0 → 1회
    - `0x14126eda9`(5388037545) 2 → 0회
    - `0x14126edb8`(5388037560) 1 → 0회
    - `0x14126edc9`(5388037577) 1 → 0회
    - `0x14126edcb`(5388037579) 1 → 0회
    - `0x1412934d0`(5388186832) 1 → 0회
    - `0x144495740`(5440624448) 1 → 0회
    - `0x1445bda50`(5441837648) 1 → 0회
    - `0x1446285f0`(5442274800) 0 → 1회
    - `0x1447573d0`(5443515344) 0 → 1회

### game-ai\src\small_action\move_actions.rs — `0x124cae0` → `0xf51d20`   **SHIFTED(move_actions.rs+3, map_def.rs+0, utils.rs+0)**

- 크기 2765 → 2765 B · 명령 679 → 679
- 상수 변화 90종:
    - `0x140f51ec4`(5384773316) 0 → 2회
    - `0x140f51f61`(5384773473) 0 → 2회
    - `0x140f51ff8`(5384773624) 0 → 2회
    - `0x140f52050`(5384773712) 0 → 1회
    - `0x140f5205b`(5384773723) 0 → 1회
    - `0x140f5207b`(5384773755) 0 → 1회
    - `0x140f520a0`(5384773792) 0 → 1회
    - `0x140f520ab`(5384773803) 0 → 1회
    - `0x140f520cb`(5384773835) 0 → 1회
    - `0x140f520f0`(5384773872) 0 → 1회
    - `0x140f520fb`(5384773883) 0 → 1회
    - `0x140f5211b`(5384773915) 0 → 1회
    - `0x140f5213d`(5384773949) 0 → 1회
    - `0x140f52148`(5384773960) 0 → 1회
    - `0x140f5215b`(5384773979) 0 → 1회
    - `0x140f52190`(5384774032) 0 → 1회
    - `0x140f521d9`(5384774105) 0 → 2회
    - `0x140f521fb`(5384774139) 0 → 1회

### game-ai\src\tower_discipline.rs — `0x1178450` → `0xf780b0`   **SHIFTED(local.rs+0, tower_discipline.rs+39, simulation.rs+86)**

- 크기 1716 → 1716 B · 명령 374 → 374
- 상수 변화 80종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140f482d0`(5384733392) 1 → 0회
    - `0x140f59240`(5384802880) 0 → 1회
    - `0x140f7816d`(5384929645) 0 → 1회
    - `0x140f7822b`(5384929835) 0 → 1회
    - `0x140f78232`(5384929842) 0 → 6회
    - `0x140f78321`(5384930081) 0 → 1회
    - `0x140f7832a`(5384930090) 0 → 5회
    - `0x140f78358`(5384930136) 0 → 2회
    - `0x140f7835a`(5384930138) 0 → 3회
    - `0x140f78364`(5384930148) 0 → 1회
    - `0x140f78395`(5384930197) 0 → 1회
    - `0x140f78397`(5384930199) 0 → 1회
    - `0x140f783d8`(5384930264) 0 → 1회
    - `0x140f783db`(5384930267) 0 → 4회
    - `0x140f783f2`(5384930290) 0 → 1회
    - `0x140f784f2`(5384930546) 0 → 1회

### game-ai\src\tower_discipline.rs — `0x1179840` → `0xf794a0`   **SHIFTED(fight_check.rs-9, tower_discipline.rs+39, simulation.rs+75)**

- 크기 1137 → 1137 B · 명령 268 → 268
- 상수 변화 70종:
    - `0x210`(528) 1 → 0회
    - `0x2d8`(728) 0 → 1회
    - `0x140f794cd`(5384934605) 0 → 1회
    - `0x140f794e7`(5384934631) 0 → 1회
    - `0x140f79517`(5384934679) 0 → 1회
    - `0x140f79521`(5384934689) 0 → 1회
    - `0x140f79566`(5384934758) 0 → 2회
    - `0x140f795e8`(5384934888) 0 → 6회
    - `0x140f7965e`(5384935006) 0 → 2회
    - `0x140f79665`(5384935013) 0 → 1회
    - `0x140f79667`(5384935015) 0 → 2회
    - `0x140f79676`(5384935030) 0 → 1회
    - `0x140f7967a`(5384935034) 0 → 1회
    - `0x140f79681`(5384935041) 0 → 1회
    - `0x140f79688`(5384935048) 0 → 1회
    - `0x140f7968f`(5384935055) 0 → 1회
    - `0x140f79694`(5384935060) 0 → 5회
    - `0x140f79703`(5384935171) 0 → 2회

### game-ai\src\tower_discipline.rs — `0x117e940` → `0xf7e350`   **SHIFTED(+39)**

- 크기 184 → 184 B · 명령 46 → 46
- 상수 변화 12종:
    - `0x140f7bcc0`(5384944832) 0 → 1회
    - `0x140f7e3d3`(5384954835) 0 → 1회
    - `0x140f7e3e4`(5384954852) 0 → 1회
    - `0x140f7e3ea`(5384954858) 0 → 3회
    - `0x140f7e3f2`(5384954866) 0 → 1회
    - `0x14117c620`(5387044384) 1 → 0회
    - `0x14117e9c3`(5387053507) 1 → 0회
    - `0x14117e9d4`(5387053524) 1 → 0회
    - `0x14117e9da`(5387053530) 3 → 0회
    - `0x14117e9e2`(5387053538) 1 → 0회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x144628753`(5442275155) 0 → 1회

### game-ai\src\tower_discipline.rs — `0x117ea00` → `0xf7e410`   **SHIFTED(+39)**

- 크기 1096 → 1096 B · 명령 227 → 227
- 상수 변화 42종:
    - `0x140f7e5a0`(5384955296) 0 → 3회
    - `0x140f7e5c0`(5384955328) 0 → 1회
    - `0x140f7e5e1`(5384955361) 0 → 1회
    - `0x140f7e5f9`(5384955385) 0 → 1회
    - `0x140f7e60f`(5384955407) 0 → 1회
    - `0x140f7e620`(5384955424) 0 → 1회
    - `0x140f7e629`(5384955433) 0 → 1회
    - `0x140f7e658`(5384955480) 0 → 1회
    - `0x140f7e690`(5384955536) 0 → 2회
    - `0x140f7e69c`(5384955548) 0 → 1회
    - `0x140f7e6d0`(5384955600) 0 → 1회
    - `0x140f7e6d2`(5384955602) 0 → 4회
    - `0x140f7e750`(5384955728) 0 → 1회
    - `0x140f7e757`(5384955735) 0 → 1회
    - `0x140f7e7a0`(5384955808) 0 → 1회
    - `0x140f7e7a7`(5384955815) 0 → 1회
    - `0x140f7e820`(5384955936) 0 → 1회
    - `0x140f7e82f`(5384955951) 0 → 3회

### game-ai\src\tower_discipline.rs — `0x11a64e0` → `0x10f4300`   **SHIFTED(+39)**

- 크기 456 → 456 B · 명령 121 → 121
- 상수 변화 18종:
    - `0x140ffa090`(5385461904) 0 → 1회
    - `0x1410f436e`(5386486638) 0 → 1회
    - `0x1410f4372`(5386486642) 0 → 1회
    - `0x1410f437e`(5386486654) 0 → 4회
    - `0x1410f4387`(5386486663) 0 → 1회
    - `0x1410f4407`(5386486791) 0 → 1회
    - `0x1410f4485`(5386486917) 0 → 2회
    - `0x1410f44b1`(5386486961) 0 → 1회
    - `0x1411a654e`(5387216206) 1 → 0회
    - `0x1411a6552`(5387216210) 1 → 0회
    - `0x1411a655e`(5387216222) 4 → 0회
    - `0x1411a6567`(5387216231) 1 → 0회
    - `0x1411a65e7`(5387216359) 1 → 0회
    - `0x1411a6665`(5387216485) 2 → 0회
    - `0x1411a6691`(5387216529) 1 → 0회
    - `0x141b37fa0`(5397249952) 1 → 0회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x144628753`(5442275155) 0 → 1회

### game-ai\src\tower_discipline.rs — `0x11611d0` → `0xf479b0`   **SHIFTED(+17)**

- 크기 1321 → 1322 B · 명령 276 → 283
- 상수 변화 69종:
    - `0x8000000000000000`(-9223372036854775808) 2 → 1회
    - `0x8000000000000002`(-9223372036854775806) 0 → 1회
    - `0x128`(296) 0 → 2회
    - `0x138`(312) 2 → 0회
    - `0x140f47a22`(5384731170) 0 → 1회
    - `0x140f47a49`(5384731209) 0 → 1회
    - `0x140f47b80`(5384731520) 0 → 3회
    - `0x140f47bae`(5384731566) 0 → 4회
    - `0x140f47bd0`(5384731600) 0 → 1회
    - `0x140f47bf0`(5384731632) 0 → 1회
    - `0x140f47c05`(5384731653) 0 → 1회
    - `0x140f47c22`(5384731682) 0 → 1회
    - `0x140f47c40`(5384731712) 0 → 1회
    - `0x140f47c48`(5384731720) 0 → 1회
    - `0x140f47c76`(5384731766) 0 → 1회
    - `0x140f47cc0`(5384731840) 0 → 1회
    - `0x140f47cd6`(5384731862) 0 → 1회
    - `0x140f47d50`(5384731984) 0 → 2회

### game-ai\src\tower_discipline.rs — `0x117d710` → `0xf7d130`   **SHIFTED(+39)**

- 크기 303 → 297 B · 명령 61 → 61
- 상수 변화 6종:
    - `0x140f7d24b`(5384950347) 0 → 1회
    - `0x140ff48c0`(5385439424) 0 → 1회
    - `0x14117d831`(5387049009) 1 → 0회
    - `0x14128ebf0`(5388168176) 1 → 0회
    - `0x144495800`(5440624640) 1 → 0회
    - `0x1446286b0`(5442274992) 0 → 1회

### game-ai\src\tower_discipline.rs — `0x117ee50` → `0xf7f2c0`   **SHIFTED(-150)**

- 크기 642 → 837 B · 명령 159 → 174
- 상수 변화 41종:
    - `0x10`(16) 1 → 0회
    - `0x88`(136) 2 → 0회
    - `0x100`(256) 1 → 0회
    - `0x128`(296) 0 → 2회
    - `0x1a1`(417) 1 → 0회
    - `0x1000000`(16777216) 1 → 0회
    - `0x140f7f389`(5384958857) 0 → 4회
    - `0x140f7f38b`(5384958859) 0 → 2회
    - `0x140f7f4e6`(5384959206) 0 → 1회
    - `0x140f7f500`(5384959232) 0 → 1회
    - `0x140f7f51a`(5384959258) 0 → 1회
    - `0x140f7f534`(5384959284) 0 → 1회
    - `0x140f7f54e`(5384959310) 0 → 1회
    - `0x140f7f563`(5384959331) 0 → 5회
    - `0x140f7f567`(5384959335) 0 → 1회
    - `0x140f7f574`(5384959348) 0 → 2회
    - `0x140f7f5dc`(5384959452) 0 → 3회
    - `0x140f7f5de`(5384959454) 0 → 2회
- ★vtable 간접호출 슬롯 변화(델타를 가정하지 않고 관측 그대로):
    - `+0x208` 0 → 1회

### game-ai\src\world_gen.rs — `0xf4a690` → `0x1297e50`   **SHIFTED(+1)**

- 크기 419 → 419 B · 명령 112 → 112
- 상수 변화 14종:
    - `0x140f4a6f0`(5384742640) 2 → 0회
    - `0x140f4a6f8`(5384742648) 4 → 0회
    - `0x140f4a71a`(5384742682) 1 → 0회
    - `0x140f4a734`(5384742708) 1 → 0회
    - `0x140f4a7fe`(5384742910) 1 → 0회
    - `0x140f4a81a`(5384742938) 1 → 0회
    - `0x141297eb0`(5388205744) 0 → 2회
    - `0x141297eb8`(5388205752) 0 → 4회
    - `0x141297eda`(5388205786) 0 → 1회
    - `0x141297ef4`(5388205812) 0 → 1회
    - `0x141297fbe`(5388206014) 0 → 1회
    - `0x141297fda`(5388206042) 0 → 1회
    - `0x1444958a3`(5440624803) 1 → 0회
    - `0x144628753`(5442275155) 0 → 1회

### game-ai\src\world_gen.rs — `0x100d450` → `0x1042bd0`   **SHIFTED(+1)**

- 크기 352 → 352 B · 명령 93 → 93
- 상수 변화 40종:
    - `0x14100d490`(5385540752) 1 → 0회
    - `0x14100d4a4`(5385540772) 1 → 0회
    - `0x14100d4a8`(5385540776) 2 → 0회
    - `0x14100d4b0`(5385540784) 1 → 0회
    - `0x14100d4d0`(5385540816) 1 → 0회
    - `0x14100d4ee`(5385540846) 1 → 0회
    - `0x14100d4f0`(5385540848) 1 → 0회
    - `0x14100d500`(5385540864) 2 → 0회
    - `0x14100d508`(5385540872) 1 → 0회
    - `0x14100d526`(5385540902) 1 → 0회
    - `0x14100d52b`(5385540907) 2 → 0회
    - `0x14100d533`(5385540915) 1 → 0회
    - `0x14100d564`(5385540964) 1 → 0회
    - `0x14100d56b`(5385540971) 1 → 0회
    - `0x14100d570`(5385540976) 1 → 0회
    - `0x14100d57f`(5385540991) 1 → 0회
    - `0x14100d586`(5385540998) 2 → 0회
    - `0x14100d59c`(5385541020) 1 → 0회
