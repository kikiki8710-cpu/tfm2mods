# -*- coding: utf-8 -*-
r"""전술 이름·설명 문구만 교체 (2026-11-25 · 근거 = REPORT 27_명세검토_전술정의 · 창/값/저장 ID 불변)

    python -X utf8 text_074.py          # 검사만
    python -X utf8 text_074.py --write  # tactics.rs(기존 32) · targets/extra_*_0.7.4.json · i18n/tactics_en.json 에 적용
적용 뒤 gen_sites(카탈로그 재생성) → gen_lang_en. T[id] = (새 이름|None, 새 설명, 새 영어 이름|None, 새 영어 설명)
"""
import json, os, re, sys
M = r'F:\claude\tfm2mods\tfm2_detail_tactics'
T = {
 # A. 방향이 글과 반대였던 것
 'line_defense_approval_profile': ('라인 공격 위험 허용치(%)', '미니언·포탑을 칠 후보를 위험 때문에 버리는 기준(100 = 자리 위험 25·10, 받을 피해 35%). 높을수록 위험을 무릅쓰고 친다',
   'Lane Attack Risk Tolerance (%)', 'How risky hitting minions/towers may be before it is dropped (100 = spot risk 25/10, damage 35%). Higher = takes more risk.'),
 'skill_arrival_prediction_margin': ('투사체 도달 예측 단축(틱)', '투사체 비행 시간 예측에서 빼는 값(틱). 높을수록 멀리서 일찍 쏜다. 적 챔피언에게 쏘는 판단에는 거의 쓰이지 않는다',
   'Projectile Arrival Discount (ticks)', 'Ticks subtracted from predicted flight time. Higher = fires earlier from farther. Rarely applies to shots at enemy champions.'),
 'purchase_recall_walk_ticks': ('구매 귀환 최소 도보시간(틱)', '기지까지 걸어가는 시간이 이 값보다 짧으면 구매 귀환을 하지 않는다. 높을수록 멀리 있을 때만 귀환한다',
   'Shopping Recall Min Walk Time (ticks)', 'No shopping recall if walking to base takes less than this. Higher = recalls only from farther away.'),
 # B. 값을 바꿔도 거의 안 듣는 것 (동작은 그대로 — 글에 사실대로)
 'push_sustain_min_healthy': ('교전 뒤 푸시 시작 최소 인원(명)', '교전 뒤 8초 안에 새 푸시를 시작할 때 필요한 건강한 아군 수. 뒤의 다른 인원 조건 때문에 4 이하는 차이가 거의 없다',
   'Post-Fight Push Min Allies (players)', 'Healthy allies needed to start a new push within 8s after a fight. Another rule needs 4, so values up to 4 barely differ.'),
 'push_sustain_margin': ('교전 뒤 푸시 시작 인원 여유(명)', '교전 뒤 8초 안에 새 푸시를 시작하려면 건강한 아군이 적보다 이만큼 많아야 한다. 1은 원래 조건에 이미 들어 있다',
   'Post-Fight Push Margin (players)', 'To start a new push within 8s after a fight, healthy allies must exceed enemies by this. 1 is already required elsewhere.'),
 'base_defense_hold_dmg_ratio': ('기지 방어 미니언 피해율 문턱(%)', '기지 방어 중 2초 동안 미니언에게 받을 피해율이 이 값을 넘으면 위험으로 본다. 다음 단계 조건 때문에 29 이상은 모두 같다',
   'Base Defense Minion Damage Threshold (%)', 'While defending, minion damage over 2s above this is danger. The next step catches 29+, so values of 29 and up act the same.'),
 'enemy_approach_engage_range': (None, '체력 60% 이상일 때 보이는 적이 이 거리 안이면 교전을 검토한다(100 = 25만). 낮추면 덜 건다. 100 위는 뒤의 거리 조건 때문에 효과가 없다',
   None, 'At 60%+ HP, considers a fight if a seen enemy is in range (100 = 250000). Lower = fights less. Above 100 a later check cancels it.'),
 'pre_gank_enemy_check_range': ('솔로킬 시도 시 적 확인 거리(%)', '전투 중이 아닐 때 보이는 적이 이 거리 안에 있어야 솔로킬을 검토한다(100 = 25만). 낮추면 덜 시도한다. 100 위는 효과가 없다',
   'Solo Kill Enemy Check Range (%)', 'Outside fights, a solo kill is considered only with a seen enemy in range (100 = 250000). Lower = tries less. Above 100 no effect.'),
 'gank_abort_tower': ('로밍 중 내 라인 포탑 공격받으면 중단', '로밍 갱 중 떠나온 라인의 우리 포탑이 미니언과 싸우면 그만둔다. 끄면 계속 간다. 라인 개입 특성 선수의 로밍에만 적용',
   'Stop Roam When Own Tower Is Hit', 'Stops a roam gank when the tower of the lane left behind fights minions. Off = keeps going. Lane-intervention trait roams only.'),
 'mia_notice_caution_profile': (None, '실종 알림을 띄우는 조건만 바꾼다(100 = 대기 1·4초, 체력 60%, 거리 170000). 높을수록 까다롭다. 동료의 판단은 바꾸지 않는다',
   None, 'Only changes when MIA alerts are sent (100 = wait 1/4s, HP 60, distance 170000). Higher = stricter. Teammates do not act on it.'),
 # C. 이름·설명이 다른 판단을 가리키던 것
 'combat_retreat_hp': ('본진 위협 중 후퇴 체력(%)', '본진이 공격받는 동안에는 체력이 이 값 이하여야 교전에서 물러난다. 높을수록 일찍 빠진다. 본진 위협이 없으면 영향 없다',
   'Retreat HP Under Base Threat (%)', 'While the base is threatened, leaves a fight only at or below this HP. Higher = retreats earlier. No effect without a base threat.'),
 'self_risk_ignore_hp': ('본진 위협 중 위험 무시 체력(%)', '본진이 공격받을 때 체력이 이 값보다 높으면 주변 위험을 무시하고 싸운다. 본진 위협이 없으면 영향 없다',
   'Ignore Danger HP Under Base Threat (%)', 'While the base is threatened, fights ignoring danger above this HP. No effect without a base threat.'),
 'line_chase_retreat_hp': ('포탑 위험 피하기 체력(%)', '체력이 이 값 이하면 이동·추격 길이 적 포탑 위험 자리인지 항상 확인해 피한다. 높을수록 조심한다',
   'Tower Danger Avoidance HP (%)', 'At or below this HP, always checks whether a move or chase enters enemy tower danger and avoids it. Higher = more cautious.'),
 'line_chase_target_guard_hp': ('포탑에 맞은 뒤 위험 피하기 체력(%)', '방금 적 포탑에 맞았고 체력이 이 값 이하면 적 포탑 위험 자리를 피한다. 높을수록 조심한다',
   'Tower Danger HP After Tower Hit (%)', 'If just hit by an enemy tower and at or below this HP, avoids enemy tower danger. Higher = more cautious.'),
 'combat_avoid_hp': ('도주 중 궁극기 사용 체력(%)', '이미 도망치는 중 체력이 이 값보다 낮으면 도주에 쓸 수 있는 궁극기도 쓴다. 높을수록 잘 쓴다',
   'Escape Ultimate HP (%)', 'While already fleeing, also uses an escape-capable Ultimate when HP is below this. Higher = uses it more readily.'),
 'combat_avoid_count_margin': ('도주 중 궁극기 사용 인원 차(명)', '이미 도망치는 중 적이 아군보다 이만큼 많으면 도주에 쓸 수 있는 궁극기도 쓴다. 작을수록 잘 쓴다',
   'Escape Ultimate Margin (players)', 'While already fleeing, also uses an escape-capable Ultimate when enemies outnumber allies by this. Lower = more readily.'),
 'jg_gank_hp_floor': ('갱 출발 최소 체력(%)', '정글러 체력이 이 값 이하면 갱을 새로 잡지 않는다. 갱 도중에 그만두는 체력은 「갱 포기 체력」에서 정한다',
   'Gank Departure Min HP (%)', 'The jungler does not pick a new gank at or below this HP. Quitting mid-gank is set by Gank Abort HP.'),
 'lowhp_ult_bonus_low': ('도주 중 저체력 군중제어 가산점', '도망치는 중 체력 45% 미만일 때 군중제어 기술(스킬·궁극기) 점수에 더하는 값. 높을수록 그냥 도망치기보다 기술을 쓴다',
   'Low HP Escape CC Bonus', 'Added to CC skill scores (skills and Ultimate) while fleeing below 45% HP. Higher = uses CC rather than just running.'),
 'shared_battle_role_markers': ('집중 대상 따르기 최소 인원(명)', '6초 안에 합류할 우리 편이 이 수 이상인 교전이면 그 교전의 집중 대상을 따른다. 높을수록 덜 따른다. 교전 제안·콜에 적용',
   'Focus Target Follow Min Allies (players)', 'Follows a fight\'s focus target if this many allies can join within 6s. Higher = follows less. Used for fight offers and calls.'),
 'battle_reposition_distance_scale': (None, '교전 중 재배치·카이팅 거리와 포탑 평타 사거리 여유를 함께 조정한다. 높으면 적에게 조금 더 붙고, 막히면 더 멀리서 자리를 찾는다',
   None, 'Scales reposition and kiting distances plus the tower basic attack margin. Higher = steps closer first, then searches farther.'),
 'battle_move_candidate_penalty': ('압박 유지 시 도망 감점', '거들 대상 곁에 적이 있고 내가 안전할 때 도망·귀환 후보에서 빼는 점수. 높을수록 물러나지 않고 버틴다',
   'Pressure Hold Retreat Penalty', 'Subtracted from flee/recall options when safe and an enemy is near the target being helped. Higher = holds ground more.'),
 'ambush_wait_accept_radius': ('강 건너 매복 경유 거리', '매복할 수풀이 강 건너편일 때 경유점(모르가드·세르펜 자리)에 이 거리 안으로 오면 바로 수풀로 간다. 높을수록 일찍 질러간다',
   'Cross-River Ambush Waypoint Range', 'For an ambush bush across the river, heads to it once this close to the Epic/Serpen waypoint. Higher = cuts over earlier.'),
 # D. 한쪽 사본만 듣는 것 (사본을 묶지 않은 지금 사실대로)
 'tower_tank_hits': (None, '적 포탑을 대신 맞아 줄 아군에게 필요한 체력(포탑 몇 타). 팀 공통이며 낮을수록 위험을 감수한다. 순서상 첫 후보에만 적용',
   None, 'HP (in tower hits) an ally needs to tank an enemy tower. Team-wide, lower = riskier. Applies to the first candidate only.'),
 'movement_skill_period_margin': ('이동기 절약 보행 여유(틱)', '이동기 절약 모드에서 걷는 시간과 기술 주기를 비교할 때 더하는 여유. 높을수록 이동기를 아낀다. 맴돌기 등 일부 이동은 제외',
   'Mobility Skill Saving Margin (ticks)', 'Margin added when comparing walk time with skill cycle in saving mode. Higher = saves mobility more. Some moves are excluded.'),
 'candidate_move_budget_margin': ('챔피언 공격 후보 이동 여유(틱)', '교전 밖(라인·정글·보스·넥서스)에서 적 챔피언을 노릴 때 사거리에 더하는 이동 여유. 높을수록 먼 적도 노린다',
   'Champion Attack Move Margin (ticks)', 'Move margin added to range when targeting enemy champions outside fights (lane, jungle, boss). Higher = farther targets.'),
 'base_defense_hold_nexus_hp': (None, '넥서스가 위협받고 체력이 이 값 이하면 기지 방어에서 미니언 피해가 커도 버틴다. 회복 귀환 같은 다른 판단은 50 그대로',
   None, 'If the Relic is threatened at or below this HP, defenders hold despite minion damage. Other checks such as recall keep 50.'),
 'minion_damage_ratio': ('챔피언 공격 시 미니언 피해 민감도(%)', '라인전 단계 뒤 적 챔피언을 칠 자리의 미니언 예상 피해율이 이 값을 넘으면 위험으로 본다. 낮을수록 조심한다',
   'Minion Damage Limit vs Champions (%)', 'After laning, a spot to hit a champion is danger if expected minion damage exceeds this. Lower = more cautious.'),
 'enemy_base_allies_radius': ('넥서스 끝내기 아군 집결 반경', '살아 있는 아군 전원이 적 넥서스에서 이 거리 안이어야 끝내기 공격을 허용한다. 높을수록 쉽게 허용. 공격적 마무리 전술은 제외',
   'Relic Finish Gathering Radius', 'All living allies must be this close to the enemy Relic to allow a finish. Higher = easier. Not used by the aggressive finish tactic.'),
 'nexus_finish_start_range': ('넥서스 직행 거리(%)', '집중 공성 중 적 넥서스·넥서스 포탑이 이 거리 안이면 싸움을 접고 넥서스로 간다(100 = 25만). 높을수록 멀리서도 직행한다',
   'Relic Rush Range (%)', 'In a focused siege, skips fights and goes for the Relic if it or its towers are in range (100 = 250000). Higher = from farther.'),
 'support_cap_multiplier': (None, '회복은 잃은 체력+피해평가×이 값, 보호막은 피해평가×(이 값+1)까지 가치로 센다. 광역 보호막의 주변 아군 몫은 제외',
   None, 'Heals count up to lost HP + damage estimate x this; shields up to estimate x (this+1). Nearby allies\' share of area shields excluded.'),
 'lane_attack_move_allowance': ('라인 공격 접근 여유(틱)', '라인 미니언·구조물을 칠 때 사거리에 더하는 이동 여유. 높을수록 먼 대상도 검토한다',
   'Lane Attack Approach Margin (ticks)', 'Move margin added to range when hitting lane minions or structures. Higher = considers farther targets.'),
 # E. 뜻은 맞고 글이 덜 정확하던 것
 'lane_retreat_final': (None, '라인 후퇴 점수가 이 값 이상이면 후퇴한다. 낮을수록 잘 빠진다. 낮은 체력 같은 즉시 후퇴 이유는 따로 판단한다',
   None, 'Retreats when the lane retreat score is at or above this. Lower = retreats more easily. Instant reasons such as low HP are separate.'),
 'jg_gank_hp_start': ('눈에 띈 적 갱 시작 체력(%)', '정글러 체력이 이 값 이상이면 눈에 띈 적을 바로 노리는 갱까지 본다. 낮아도 일정에 따른 갱은 갈 수 있다',
   'Direct Gank Start HP (%)', 'At or above this HP the jungler also looks for direct ganks on spotted enemies. Below it, scheduled ganks are still possible.'),
 'jungle_safe_radius': ('상대 정글 매복 안전 반경', '상대 정글 캠프에 매복할 때 이 거리 안에 적 라이너·서포터가 있으면 매복하지 않는다. 높을수록 조심한다',
   'Enemy Jungle Ambush Safety Radius', 'Skips an enemy jungle camp ambush if an enemy laner or support is within this distance. Higher = more cautious.'),
 'jungle_stop_hp': (None, '정글러 체력이 이 값 아래면 정글링을 멈춘다. 회복 수단이 있으면 20 낮은 값을 쓴다. 갱 출발 판단에도 쓰인다',
   None, 'The jungler stops jungling below this HP (20 lower with self-healing). Also used when deciding to start a gank.'),
 'lane_assign_hp': (None, '라인 첫 포탑이 하나라도 무너진 뒤 라인 담당을 뽑을 때 탑·미드·원딜에게 필요한 체력. 정글·서폿은 제외',
   None, 'HP a Top, Mid or Bottom player needs to be assigned a lane after its first tower falls. Jungle and Support are excluded.'),
 'lane_opportunity_own_min': (None, '라인 영역에 체력 50% 이상 아군이 이만큼 있어야 푸시 기회로 본다. 팀 전체 인원 조건은 따로 있다',
   None, 'Needs this many allies at 50%+ HP in the lane area to open a push. A team-wide headcount rule still applies.'),
 'support_minion_block': (None, '끄면 서폿도 라인 미니언을 치러 자리를 옮긴다. 사거리 안의 미니언은 켜 두어도 친다',
   None, 'When off, the Support also moves to hit lane minions. Minions already in range are hit either way.'),
 'bot_duo_partner': (None, '끄면 원딜·서폿이 다른 라인 갱에 합류할 때 짝의 상태를 확인하지 않는다',
   None, 'When off, Bottom and Support join ganks in other lanes without checking their partner.'),
 'liner_roam_lane_healthy_hp': (None, '라인 개입 특성 선수가 로밍 갈 라인을 고를 때 이 체력 이상인 그 라인 아군만 센다. 높을수록 덜 간다',
   None, 'For lane-intervention trait players choosing a roam lane: counts only allies there at or above this HP. Higher = roams less.'),
 'hazard_avoid_padding': (None, '적 투사체·장판을 이만큼 더 넓게 피해 걷는다. 회피 능력치가 낮은 선수는 효과가 작다',
   None, 'Walks around enemy projectiles and areas with this extra clearance. Smaller effect for players with low avoidance.'),
 'base_defense_min_enemies': ('기지 방어 출동 기준 적 미니언 수', '포탑이 모두 무너진 라인에서 넥서스 가까이 온 적 미니언이 이 수 이상이면 방어하러 간다',
   'Base Defense Trigger Enemy Minions', 'Goes to defend when this many enemy minions near the Relic come from lanes with no towers left.'),
 'base_defense_hold_retreat_hp': (None, '기지 방어 중 미니언에게 큰 피해를 받을 자리이고 체력이 이 값 이하면 물러난다',
   None, 'While defending the base, backs off at or below this HP when the spot would take heavy minion damage.'),
 'gank_reevaluate_seconds': ('갱·매복 결정 뒤 쉬는 시간(초)', '정글러가 갱이나 매복을 결정한 뒤 이 초 동안 새 갱을 판단하지 않는다. 높을수록 뜸해진다',
   'Pause After Gank/Ambush Decision (s)', 'After deciding on a gank or ambush, the jungler considers no new gank for this many seconds. Higher = less often.'),
 'position_isolation_risk_percent': (None, '주변에 아군이 없고 적이 2명 이상이면 적 1명당(4명까지) 챔피언 위험을 이 %만큼 더한다. 높을수록 혼자 들어가지 않는다',
   None, 'With no allies nearby and 2+ enemies, adds this % of champion risk per enemy (up to 4). Higher = avoids going in alone.'),
 'battle_risk_retreat_threshold': (None, '적 스킬·투사체·돌진에 걸려 있고 위치 위험이 이 값 이상이면 후퇴를 후보에 넣는다. 관련 문턱도 함께 움직인다. 낮을수록 잘 물러난다',
   None, 'If targeted by a skill, projectile or dash and position risk is at least this, adds a retreat option. Lower = retreats more.'),
 'lane_wait_front_minion_distance': (None, '선두 아군 미니언이 우리 포탑에서 이 거리 안이면 포탑 곁에서, 아니면 그 미니언보다 이 거리만큼 뒤에서 기다린다',
   None, 'Waits by our tower if the lead allied minion is within this distance of it; otherwise waits this far behind that minion.'),
 'purchase_recall_threat_radius': (None, '이 반경 안에 적 챔피언·미니언·포탑 등이 하나라도 있으면 구매 귀환을 하지 않는다. 높을수록 덜 귀환한다',
   None, 'No shopping recall if any enemy champion, minion or tower is within this radius. Higher = recalls less.'),
 'same_lane_partner_radius': (None, '같은 라인 동료가 이 거리 안이면 웨이브를 붙잡고 기다리지 않는다. 높을수록 덜 기다린다. 거리 밖의 별도 조건은 그대로다',
   None, 'Does not hold the wave and wait if a same-lane teammate is this close. Higher = waits less. Separate out-of-range rule kept.'),
 'support_zero_net_penalty': ('지원 기술 평가 0 감점', '아군·자신에게 쓰는 회복·보호막·버프 기술의 평가(기술 비용을 뺀 값)가 정확히 0일 때 주는 감점. 높을수록 덜 쓴다',
   'Zero-Value Support Skill Penalty', 'Penalty when a heal, shield or buff skill is worth exactly 0 after its cost. Higher = uses it less.'),
 'camp_deadline_arrival_seconds': ('캠프 재생성 전 갱·귀환 검토 여유(초)', '다음 캠프에 재생성보다 이 초 넘게 일찍 도착할 때만 그사이 갱·구매 귀환을 검토한다. 높을수록 덜 검토한다',
   'Pre-Respawn Gank/Recall Margin (s)', 'Considers a gank or shopping recall only if reaching the next camp more than this before its respawn. Higher = less often.'),
 'weak_team_finish_caution': ('판단력 낮을 때 마무리 신중도(%)', '팀 평균 판단력이 낮을수록 넥서스 마무리 시작을 더 조심한다(100 = 원본 · 최대 1.9배). 0이면 판단력과 상관없이 시도한다',
   'Low Judgement Finish Caution (%)', 'Lower team judgement = more careful to start a Relic finish (100 = game default, up to 1.9x). 0 = ignores judgement.'),
 # 숨김: 사실과 다른 글·이름 참조
 'pre_gank_engage_profile': (None, '100이 원본 HP35·거리200000입니다. 높을수록 선공 허용 범위가 넓습니다. 0.7.2부터는 근처에 보이는 적 챔피언이 있을 때만 선공을 검토합니다(그 거리는 「솔로킬 시도 시 적 확인 거리」).',
   None, None),
 'structure_retreat_keep_hp': ('추격 중 포탑에 맞았을 때 후퇴 체력(%)', '적을 쫓다 적 포탑에 맞았고 길이 포탑 사정권을 지나면, 체력이 이 값 이하일 때 잠시 물러난다. 높을수록 잘 물러난다',
   'Chase Retreat HP After Tower Hit (%)', 'When hit by an enemy tower in a chase whose path crosses tower range, briefly backs off at or below this HP.'),
 'chase_speed_ratio': (None, '적 이동속도×10과 내 속도×이 값을 비교한다. 낮을수록 추격을 멈추기 쉽다. 일반 5대5 경기에는 쓰이지 않는다',
   None, 'Compares enemy speed x10 with own speed x this value. Lower = stops chasing more easily. Not used in normal 5v5 games.'),
 'ally_spacing_radius': (None, '가까운 아군끼리 벌어지는 반경. 높을수록 서로 넓게 선다. 데스매치 전용(일반 5대5 경기에는 쓰이지 않는다)',
   None, 'Radius at which nearby allies spread out. Higher = stands farther apart. Deathmatch only; not used in normal 5v5 games.'),
 'battle_skill_safety_margin': (None, '적 사거리에 더하는 안전 여유. 높을수록 더 떨어진 위치를 안전하다고 본다. 일반 5대5 경기에는 쓰이지 않는다',
   None, 'Safety margin added to enemy range. Higher = only farther spots count as safe. Not used in normal 5v5 games.'),
}


def width(s):   # desc 칸 = 640px × 2줄 · 글자 14px (한글 14, 그 밖 8 로 넉넉히 잡음)
    return sum(14 if ord(c) > 0x2000 else 8 for c in s)


def q(s):
    return json.dumps(s, ensure_ascii=False)


def main(write):
    tp = os.path.join(M, 'src', 'tactics.rs'); ts = open(tp, encoding='utf-8', newline='').read()
    jp = {n: os.path.join(M, 'tools', 'targets', 'extra_%s_0.7.4.json' % n) for n in ('lane', 'combat', 'ops', 'verified')}
    js = {n: open(p, encoding='utf-8', newline='').read() for n, p in jp.items()}
    jd = {n: json.loads(s) for n, s in js.items()}
    ep = os.path.join(M, 'tools', 'i18n', 'tactics_en.json'); es = open(ep, encoding='utf-8', newline='').read(); ed = json.loads(es)['tactics']
    cut = ts.index('    // BEGIN GENERATED EXTRAS')
    head, tail = ts[:cut], ts[cut:]
    out = []; bad = []
    for k, (nk, dk, ne, de) in T.items():
        rec = next(((n, t) for n, d in jd.items() for t in d['tactics'] if t['id'] == k), None)
        if rec:
            n, t = rec; on, od = t['name'], t['desc']; i = js[n].index('"id": ' + q(k))
            j = js[n].index('"name": ' + q(on), i); assert j - i < 200, k
            s = js[n]
            s = s[:j] + '"name": ' + q(nk or on) + s[j + len('"name": ' + q(on)):]
            j = s.index('"desc": ' + q(od), i); assert j - i < 400, k
            js[n] = s[:j] + '"desc": ' + q(dk) + s[j + len('"desc": ' + q(od)):]
        else:
            m = re.search(r'    [vt]\(%s, "[^"]*", ("(?:[^"\\]|\\.)*"), ("(?:[^"\\]|\\.)*"),' % re.escape(q(k)), head); assert m, k
            on, od = json.loads(m.group(1)), json.loads(m.group(2))
            head = head[:m.start(1)] + q(nk or on) + ', ' + q(dk) + head[m.end(2):]
        e = ed[k]; oen, oed = e['name'], e['desc']
        fe = dict(name=ne or oen, desc=de or oed)
        i = es.index(q(k) + ':'); old = es[i:es.index('}', i) + 1]
        new = old.replace(json.dumps(oen), json.dumps(fe['name']), 1).replace(json.dumps(oed), json.dumps(fe['desc']), 1)
        assert json.dumps(fe['name']) in new and json.dumps(fe['desc']) in new, (k, old)
        es = es[:i] + new + es[i + len(old):]
        if width(dk) > 1240 and k != 'pre_gank_engage_profile': bad.append((k, 'ko 폭', width(dk)))
        if sum(17 if ord(c) > 0x2000 else 10 for c in (nk or on)) > 620: bad.append((k, 'ko 이름 폭'))
        if len(fe['name']) > 40 or len(fe['desc']) > 140 or not (fe['name'] + fe['desc']).isascii(): bad.append((k, 'en', len(fe['name']), len(fe['desc'])))
        out.append((k, on, nk or on, od, dk, oen, fe['name'], oed, fe['desc']))
    print('전술', len(T), '이름 바뀜', sum(a[1] != a[2] for a in out), '문제', bad)
    for n in js:
        a, b = jd[n], json.loads(js[n])
        for x, y in zip(a['tactics'], b['tactics']):
            dif = [z for z in x if x[z] != y[z]]; assert set(dif) <= {'name', 'desc'}, (x['id'], dif)
    json.dump([dict(zip(('id', 'name_old', 'name', 'desc_old', 'desc', 'en_name_old', 'en_name', 'en_desc_old', 'en_desc'), a)) for a in out],
              open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'text_074.json'), 'w', encoding='utf-8'), ensure_ascii=False, indent=1) if write and not bad else None
    if write and not bad:
        open(tp, 'w', encoding='utf-8', newline='').write(head + tail)
        for n in js: open(jp[n], 'w', encoding='utf-8', newline='').write(js[n])
        open(ep, 'w', encoding='utf-8', newline='').write(es)
        print('씀')


main('--write' in sys.argv)
