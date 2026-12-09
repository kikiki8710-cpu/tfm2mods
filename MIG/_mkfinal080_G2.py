# 0.8.0 정식 묶음 G2 (tfm2_battle_lab · tfm2_ingame_lab) 수동 판정 -> repin_map_080_G2.final.json
# 꼴 = _mkfinal080b_G2.py. 판정 원문 = REPORT(워크트리 counterparty-swap-mechanics-341dd8) <MOD>/RE/2026-12-09_0.8.0-재핀판정.md
# 두 모드만 담는다(다른 묶음 엔트리 없음). 값 = (신 RVA | None=미판정, 근거). 'E' = 엔진(repin new) 값 채택.
# EXTRA = 매니페스트 미등록 리터럴(coverage) — 소스 치환만 한다(매니페스트 엔트리는 안 생김).
# 도구 = MIG/_patchday/0.8.0/G2/{h.py, mig_map.py -> map.pkl, cand.py, cand2.py, guards.py}
import json, os
HERE = os.path.dirname(os.path.abspath(__file__))
SRC = os.path.join(HERE, '_patchday', '0.8.0', 'repin_map.aligned.json')
DST = os.path.join(HERE, 'repin_map_080_G2.final.json')
MODS = ('tfm2_battle_lab', 'tfm2_ingame_lab')
E = 'E'
J = {
 'tfm2_ingame_lab': {
  '0x293210': (E, 'REMOVE_PICKED: mig_map fn 짝 · 입구 32B 같음'),
  '0x2d7c60': (E, 'BUILD_DEMO: 8160B 같음 · fdiff = 변위만(스택 0x1c2a8->0x1c378 · 그리기 상태 0x440->0x458 · sim +0x440->+0x460)'),
  '0x2d8316': (E, 'GAME_LAUNCH_CALL: 신 BUILD_DEMO 안 call 0x15b71b0(e8 05 84 2d 01)'),
  '0x2d8517': (E, 'BASE_ROSTER_CALL: call 0x1981710(e8 64 27 6a 01)'),
  '0x2d8b93': (E, 'BLUE_LOOP_TARGET: 명령 대조'),
  '0x2d8bce': (E, 'PICK_BLUE_CALL: call 0x3c30b0(e8 4d 3a 0e 00)'),
  '0x2d8cb7': (E, 'REMOVE_BLUE_CALL: call 0x298fc0(e8 74 98 fb ff)'),
  '0x2d8fb2': (E, 'BLUE_LOOP_BRANCH: 49 83 fc 04 0f 86 d7 fb ff ff 그대로'),
  '0x2d9006': (E, 'SKIP_EMPTY_RED_BRANCH: 45 31 e4 49 83 fc 04 그대로'),
  '0x2d9013': (E, 'RED_LOOP_TARGET: 명령 대조'),
  '0x2d904e': (E, 'PICK_RED_CALL: call 0x3c30b0(e8 cd 35 0e 00)'),
  '0x2d910d': (E, 'REMOVE_RED_CALL: call 0x298fc0(e8 1e 94 fb ff)'),
  '0x2d9413': (E, 'RED_LOOP_BRANCH: 49 83 fc 04 0f 86 f6 fb ff ff 그대로'),
  '0x2d9467': (E, 'SKIP_EMPTY_RED_TARGET: 명령 대조'),
  '0x3b9d30': (E, 'CHOOSE_AT_RANDOM: FN_UNIQUE'),
  '0xd07800': ('0x973cf0', 'TITLE_UPDATE: SIM_STEP 0x15af8d0 과 DRAW_UPDATE 0xd2f130 을 둘 다 부르는 유일 함수 · 타이틀 상태 변위 사용 횟수 1:1(0x590->0x4120 · 0x4aa8->0x4100 · 0x9b0->0x4558 · 0x2c50->0x30)'),
  '0xc75ba9': ('0x9f8fe0', 'TITLE_UPDATE_CALL: 신 0x9f8f00(636B · 콜러 0xc69d40) 안 call 0x973cf0(e8 0b ad f7 ff) · 7인자 준비 같음'),
  '0xcf7e80': ('0x9578e0', 'DROP_SIM: 886B · 명령 비 0.984 · 콜리 5/7 정렬 · 신 TITLE_UPDATE 가 9회 호출 · 입구 14B 같음'),
  '0xcef5f0': ('0x953f70', 'DROP_DRAW_STATE: 1069B · 입구 sub rsp 0x48->0x58 · 필드 >=0x340 전부 +0x18(그리기 상태 0x440->0x458 와 일치)'),
  '0x98bcb0': (E, 'DRAW_UPDATE: offsets_shifts 짝(view 변위 Δ+0x18 18쌍)'),
  '0xd0b922': ('0x979297', 'SIM_STEP_CALL: 신 TITLE_UPDATE 안 call 0x15af8d0(e8 34 66 c3 00)'),
  '0xd0bba4': ('0x979506', 'DRAW_UPDATE_CALL: call 0xd2f130(e8 25 5c 3b 00)'),
  '0xd0bbb5': ('0x979517', 'KEEP_ARENA_VIEW_BRANCH: DRAW_UPDATE_CALL 바로 뒤 재생 한도 읽기 · 신 mov rax,[r12+0x4100](49 8b 84 24 00 41 00 00 · 8B SIB)'),
  '0xd11105': ('0x97e506', 'KEEP_ARENA_VIEW_TARGET: 그 읽기 뒤 jb/je 두 갈래가 모이는 곳(je 경로 0x97e4fa 가 한도 0 기록)'),
  '0x1feba80': (E, 'SIM_STEP: FN_HEAD_UNIQUE · 컨트롤러 변위 0x1b40~0x1e00 31종 전부 같음'),
  '0x1ff3220': (E, 'GAME_LAUNCH: fdiff = 크기 상수만(World 0x14798->0x147b0)'),
  '0x1b68d60': (E, 'EXPERIENCE: 436명령 같음 · 인자 꼴 같음 · Player 필드 Δ+0xc0 균일'),
  '0x1ea9770': (E, 'BASE_ROSTER: ChampionInfo 보폭 0xf38->0xf50'),
  '0x1eb91f0': (E, 'MODDED_ROSTER: 인자 r8 보관 꼴 같음 · 스택 0x1d88->0x1dc8'),
  '0x23fd640': (E, 'REPLAY_PLAY_HANDLER: FN_HEAD_UNIQUE · .rdata 클로저 0x4abc240/248 · +0x554 에서 PREPARE 0x2761cc0 호출'),
  '0x4493f30': (E, 'GROW_PAUSE_STACK: 64B 같음'),
  '0x483ed80': ('0x48ec848', 'MOBA World vtable: 신 GAME_LAUNCH 0x15b71b0·MOBATICK 0x1c0da30 lea · +0x20/+0x28 게터 = 시드/틱(0x143e0/0x143e8)'),
  '0x479dc50': ('0x49557a8', 'TITLE_PREFETCH World vtable: ref 39 · 슬롯 꼴 대조'),
 },
 'tfm2_battle_lab': {
  '0x3e5f70': (E, 'FN_UNIQUE · 이웃 Δ0x9420'), '0x3e7160': (E, 'FN_UNIQUE · Δ0x9420'), '0x3e7320': (E, 'FN_UNIQUE · Δ0x9420'),
  '0x3e78a0': ('0x3f0cc0', 'PARSE_DC: 322B 명령 비 1.000 · 이웃 3개와 같은 Δ0x9420'),
  '0xfdff00': ('0xfbd7f0', 'engage 보조(AI_FLEE_DECIDE): 구 콜러 0xfd7970->신 0xfb6700(aidiff EDITED) 의 콜리 · 941->847B 명령 비 0.935 · 입구 push 6개 같음(sub rsp 0x128->0xf8) · aidiff 는 파일 이동(ai_utils.rs)이라 사라짐/새로 생김으로 셈'),
  '0x110ffa0': (E, 'BYTES_UNIQUE(48B)'), '0x10d0cc0': (E, 'FN_UNIQUE'),
  '0x118ccb0': ('0x121f070', 'AI_KILL_TARGET: aidiff engage.rs EDITED 짝 · 구 콜러 3 매핑 콜리 · 명령 비 0.78'),
  '0x117a580': ('0xf79e40', 'AI_ESCAPE_DMG: 구 콜러 매핑 콜리 · 2497->2523B 명령 비 0.945'),
  '0xf23650': ('0x118f760', '형제 0xf23820->0x118f940(엔진) 바로 앞 · 461->466B 명령 비 0.751 · 입구 꼴 같음(sub rsp,0x40 · mov ebx,edx · mov rsi,rcx)'),
  '0xf23820': (E, 'BYTES_UNIQUE(32B)'),
  '0xf4b5e0': ('0x1299700', 'single_battle 보조: 926->953B 명령 비 0.990 · 입구 16B 같음'),
  '0xf4e9d0': (E, 'BYTES_UNIQUE(20B) · offsets_shifts Δ+0xc8'),
  '0x10d4230': (None, '미판정: 구 콜러 2곳(0x10d3c10->0x129fdd0 · 0x11e9220->0x1034130) 의 신 공통 콜리에 없음(인라인 추정) · AI 구역 전역 유사도 최고 0.47 — 3가지 접근 실패'),
  '0x10d7f60': (E, 'AI think = 신 VT_AI 0x48c0d90 +0x78 슬롯 값 0x12a2a20(285->279B)'),
  '0x10fecf0': (E, 'AI_FACTORY: FN_UNIQUE · lea 0x48c0d90'),
  '0x1222580': (E, 'BYTES_UNIQUE(32B)'),
  '0x14ba0b0': (E, 'SAVE_DECODE BYTES_UNIQUE(48B)'), '0x14c0be0': (E, 'DB_DECODE FN_UNIQUE · DB 변위 Δ+0x50 16쌍'),
  '0x14f7f60': (E, 'PAST_DC FN_UNIQUE'), '0x151f400': (E, 'PATCH_VER BYTES_UNIQUE(64B)'),
  '0x1feba80': (E, 'ORACLE = SIM_STEP FN_HEAD_UNIQUE · ORACLE_SENTINEL·OBSERVER_FLAG 참조 문맥 같음'),
  '0x1b68d60': (E, 'EXPERIENCE BYTES_UNIQUE(32B)'),
  '0x17f1750': (E, 'SLOT_RANGE_OK: 185명령 같음'),
  '0x1c979a0': (E, '시전 개시 스킬2: 290명령 같음(변위 포함)'), '0x1ca68e0': (E, '궁: 306명령 같음'), '0x1ca75f0': (E, '스킬1: 281명령 같음'),
  '0x1ea60a0': (E, 'CHAMP_LOOKUP'), '0x1eb9e20': (E, 'PATCH_ONE'), '0x1ebb000': (E, 'CONV_DC'), '0x1ebc150': (E, 'FILL_DC'),
  '0x24e9db0': ('0x34fe940', '★정정: FRAME_DROP — 299B 동형 2개(0x2e97f20·0x34fe940) 콜리 3/3 매핑 일치(0x2a8e90·0x3eadf0·0x224dad0) · 엔진 0xd51690 은 셋째 콜리가 0xdb9420 이라 오답 · mig_map 표 쪽 채택(두 후보 명령 동일)'),
  '0x3a9ceb0': (E, 'BYTES_UNIQUE(48B)'), '0x3a41840': (E, 'FIELD_VISIT_LEAF'), '0x3a02940': (E, 'BYTES_UNIQUE(48B)'),
  '0x3a0b850': ('0x3c26ef0', 'SimVtableV1 tick 슬롯 값 = 신 SIMVT 0x4b52f68 +8'),
  '0x3a0bd10': (E, 'FN_HEAD_UNIQUE'), '0x44c87f0': (E, 'GROW_DC'),
  '0x46ffa50': ('0x48c0d90', 'VT_AI: 신 AI_FACTORY 0x12cc5d0 의 유일 lea · 슬롯 크기 대조(+0x10 16/16 · +0x20 116/116 · +0x70 51/51)'),
  '0x483ed80': ('0x48ec848', 'MOBA World vtable(ingame_lab 과 같음)'),
  '0x4810358': ('0x4934310', 'VT_DC: 슬롯 +0x40~+0x70 크기 118/121/121/148/56/56/56 동일 · ⚠DC 크기 0xe08->0xe20'),
  '0x499c078': ('0x4b52f68', 'SIMVT: +0 = 0x2d0 같음 · +8 tick 썽크 0x3c26ef0'),
  '0x5dfc008': ('0x5fd0008', 'ORACLE_SENTINEL: 신 ORACLE RIP 참조(.data 머리 +8 그대로)'),
  '0x5dfc620': ('0x5fd05d0', 'AI 팩토리 fn 슬롯: 신 BUILD_DEMO 0x2df9c1·0x2dfe2e mov(구 0x2d8f31·0x2d939e 와 같은 자리)'),
  '0x5dfc628': ('0x5fd05d8', 'AI 팩토리 상태: 신 BUILD_DEMO 0x2df9b3·0x2dfe20(fn 슬롯 +8)'),
  '0x260d6d0': (E, 'PREPARE_REPLAY: 신 핸들러 +0x554 의 콜리 0x2761cc0'),
  '0x1ce7a0': (E, 'HASH_KEY FN_UNIQUE'),
 },
}
EXTRA = {
 'tfm2_battle_lab': {
  '0x5ee9f88': ('0x60bb148', 'OBSERVER_FLAG: 신 ORACLE 0x15b050a/0x15b10a4 movzx byte(구 0x1fec6ba/0x1fed224 와 앞뒤 명령 같음)'),
  '0xfca570': ('0xfa8780', '큰 플랜 태그 전환(12-09 probe): 4471->4385B 명령 비 0.943 · ⚠인자 계약 미검증'),
  '0x115c240': ('0x1071870', 'finish_race(12-09): aidiff EDITED 짝 · 명령 비 0.961 · ⚠인자 계약 미검증'),
  '0x115c500': ('0x1086140', 'finish_race(12-09): 748->762B 명령 비 0.979 · ⚠인자 계약 미검증'),
  '0x11678a0': ('0x10784f0', '넥서스 마무리 시뮬(12-09): 유일 콜러 매핑 콜리 · 38988->42995B 명령 비 0.607(EDITED) · ⚠fin_inject 인자 계약 미검증'),
  '0x1193cd0': ('0xfb4800', 'finish_race(12-09): aidiff EDITED 짝(Location) · ⚠인자 계약 미검증'),
  '0x1218240': ('0x104e7c0', '내 도착틱(12-09): 644B 명령 비 1.000'),
  '0x12217b0': ('0x1051290', '합류 이득(12-09): aidiff team_plan.rs SHIFTED 짝'),
  '0x1221cae': ('0x10517da', '0x12217b0 안 둘째 call 0x1218240 의 복귀 주소 -> 신 0x1051290 안 둘째 call 0x104e7c0(0x10517d5) 복귀'),
 },
 'tfm2_ingame_lab': {
  '0x23fdb94': ('0x32eb1f4', 'native_replay valid_layout 가드 = 핸들러 +0x554 call PREPARE(기대 바이트 별도 수정)'),
 },
}

m = json.load(open(SRC, encoding='utf-8'))
out = {}
n = changed = 0
missing = []
for mod in MODS:
    ents = m.get(mod, {})
    jm = J[mod]
    om = out.setdefault(mod, {})
    for old, e in ents.items():
        e = dict(e)
        if old not in jm:
            missing.append((mod, old, e.get('name'))); continue
        new, why = jm[old]
        if new == E:
            new = e.get('new')
            if not new: raise SystemExit('엔진값 없음: %s %s' % (mod, old))
        if new is not None:
            new = hex(int(new, 16))
        if e.get('new') != new:
            e['new_repin'] = e.get('new'); changed += 1
        e['manual'] = why
        if new is None: e.pop('new', None)
        else: e['new'] = new
        om[old] = e; n += 1
    extra = [o for o in jm if o not in ents]
    for o in extra: missing.append((mod, o, '판정 키가 맵에 없음'))
    for old, (new, why) in EXTRA.get(mod, {}).items():
        om[old] = {'name': 'UNREGISTERED', 'new': hex(int(new, 16)), 'manual': why, 'unregistered': True}
json.dump(out, open(DST, 'w', encoding='utf-8', newline='\n'), ensure_ascii=False, indent=1)
print(f'판정 반영 {n} · 엔진값과 달라진 것 {changed} · 누락/여분 {len(missing)} -> {DST}')
for x in missing: print('  ', x)
for mod, ents in out.items():
    for o, e in ents.items():
        if not e.get('new'): print('  미판정(new 없음)', mod, o, e.get('name'))
