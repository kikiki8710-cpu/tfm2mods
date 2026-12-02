# 0.8.0b 묶음 G2 (tfm2_battle_lab · tfm2_summoner_spells · tfm2_ingame_lab) 수동 판정 → repin_map_080b_G2.final.json
# 꼴 = _mkfinal074.py. 판정 원문 = REPORT(워크트리 counterparty-swap-mechanics-341dd8) <MOD>\RE\2026-12-02_0.8.0b-재핀판정.md
# 네 모드만 담는다(다른 묶음 엔트리 없음). 값 = (신 RVA | None=미판정, 근거). 'E' = 엔진(repin new) 값 채택.
import json, os
HERE = os.path.dirname(os.path.abspath(__file__))
SRC = os.path.join(HERE, '_patchday', '0.8.0b', 'repin_map.aligned.json')
DST = os.path.join(HERE, 'repin_map_080b_G2.final.json')
MODS = ('tfm2_battle_lab', 'tfm2_summoner_spells', 'tfm2_ingame_lab')
E = 'E'
CAST = {'0x1be33f0': ('0x1ca75f0', '스킬1 시전 개시: 4디스패처 공통 콜리 묶음 신 {0x1c978e0,0x1c979a0,0x1ca68e0,0x1ca75f0} · ent+0xd0=4 기록(구 +0x70=4) · 쿨 +0x118(구 +0xb8)'),
        '0x1bd3560': ('0x1c979a0', '스킬2 시전 개시: ent+0xd0=5 · 쿨 +0x120(구 +0xc0) · 레벨 ≥3 검사 · 이웃 177B 짝(구 0x1bd3400 296B)'),
        '0x1be1e80': ('0x1ca68e0', '궁 시전 개시: ent+0xd0=6 · 쿨 +0x128(구 +0xc8) · 레벨 ≥5 · 궁 헤이스트 +0x4dc(구 +0x464)')}
AI = {'0xe76400': ('0xfdff00', 'spec074 IDENTICAL · skel 같음 · 입구 19B 같음'),
      '0xf26450': ('0x118ccb0', '★정정: aiwide W1 #10 f26450→118ccb0(engage.rs 코드젠+공통원인) · 콜리 투표 12 · 인자 배치 같음(r9=Player · Player+0x820→0x880) — 엔진 0x1601110(크기 0.24)은 오답'),
      '0x10365d0': ('0x117a580', 'spec074 SHIFTED · 입구·인자 배치(r8·r9) 같음'),
      '0x116b920': ('0x1222580', 'aiwide W2 짝정정(116b920→1222580 · goblin 고리 G) · 엔진값과 같음'),
      '0x1b68e60': ('0x17f1750', 'SLOT_RANGE_OK: 같은 점프표 디스패치·비교 꼴(개체 +0x698→+0x750 · +0x6b1→+0x784 · +0x68→+0xc8) · mig_map 짝 · 콜러 87→302(인라인 증가)')}
J = {
 'tfm2_battle_lab': {
  '0x3cd060': (E, 'FN_UNIQUE · skel 같음 · 이웃 Δ0x18f10'), '0x3ce250': (E, 'FN_UNIQUE · diff 0'), '0x3ce410': (E, 'FN_UNIQUE · diff 0'),
  '0x3ce990': ('0x3e78a0', 'PARSE_DC: 동형 2개 중 이웃(0x3cd060·0x3ce250·0x3ce410)과 같은 Δ0x18f10 쪽(0.7.4 규칙 그대로) · 변위 0x9f0→0xe00 대조(포크 B)'),
  '0xe76400': AI['0xe76400'], '0xef5810': (E, 'spec074 110ffa0'), '0xf25c30': (E, 'spec074 10d0cc0 IDENTICAL'),
  '0xf26450': AI['0xf26450'], '0x10365d0': AI['0x10365d0'],
  '0x1057a20': (E, 'spec074 f23650'), '0x1057bf0': (E, 'spec074 f23820'), '0x107f4a0': (E, 'spec074 f4b5e0 IDENTICAL'),
  '0x1082a90': (E, 'aiwide W2 짝정정 1082a90→f4e9d0(호출자 투표 38) · 엔진값과 같음'),
  '0x10e82d0': (E, 'spec074 10d4230'),
  '0x10ea500': ('0x10d7f60', 'AI think: 신 VT_AI 0x46ffa50 +0x78 슬롯 값(구 슬롯 = 0x10ea500 jmp 썽크 → 신은 285B 래퍼, 0x10b6df0(observe 구 0x10d6370) 호출 · out 첫 i64 -1 비교 같음)'),
  '0x110d490': (E, 'AI_FACTORY skel 같음 · lea VT_AI 0x46ffa50'),
  '0x116b920': AI['0x116b920'],
  '0x137b580': (E, 'SAVE_DECODE skel 같음 · mig_map 짝'),
  '0x1380490': ('0x14c0be0', 'DB_DECODE: 콜러 3 대응(구 0x137ce90 계열) · 콜리 Jaccard 0.667 · 1347→1353B · 끝 memcpy 블록 = DB 크기 0x19ac8(포크 B)'),
  '0x13b5280': (E, 'PAST_DC FN_UNIQUE'), '0x13dbf30': (E, 'PATCH_VER mig_map diff 4'),
  '0x199bb30': (E, 'ORACLE: mig_map 짝 · ORACLE_SENTINEL·OBSERVER_FLAG 참조 일치'),
  '0x19a3370': (E, 'LAUNCHER: 콜러·콜리 투표 18 · 인자 8개 꼴 같음'),
  '0x19a5ed0': (None, '미판정: ADD_PART 가 신 리플레이 본체 0x260d6d0 에 인라인(0x260e6c4~0x260e730 · 팩토리 edx 1→0xd · part 0x8b8→0x918) — 독립 함수 없음'),
  '0x19e6980': ('0x1b68d60', '★정정: EXPERIENCE 콜리 8/8 · 콜러 = 신 MOBATICK 0x1ba2ab0 등 3곳(구 3곳 대응) · 인자 8개로 바뀜 — 엔진 0x3556b10(크기 9.5배 WEAK)은 오답'),
  '0x1b68e60': AI['0x1b68e60'],
  '0x1bd3560': CAST['0x1bd3560'], '0x1be1e80': CAST['0x1be1e80'], '0x1be33f0': CAST['0x1be33f0'],
  '0x1dc1a30': (E, 'CHAMP_LOOKUP 투표 9'), '0x1dd57b0': (E, 'PATCH_ONE'),
  '0x1dd65d0': ('0x1ebb000', 'CONV_DC: 콜러 2 = 신 DB 해독 0x1494c80·PAST_DC 0x14f7f60(구 대응 그대로) · 콜리 5/5 · 2690→2696B · PATCH_ONE 이웃'),
  '0x1dd7720': ('0x1ebc150', '★정정: FILL_DC 콜러 3 대응 · 콜리 8/8 · 2585B 같음 — 엔진 0x1d6dce0(콜러 무관·사영 0)은 오답'),
  '0x2045060': (E, 'FRAME_DROP: mig_map 짝 diff 0 · 투표 5:1'),
  '0x2c26bf0': (None, '미판정: PART_ASSEMBLE 가 신 0x260d6d0 에 인라인(조립 단계가 CD 선수 맵 조회로 바뀜) — 독립 함수 없음'),
  '0x34a6080': (E, '모드 로더: 콜리 투표 14'),
  '0x3503580': (E, 'FIELD_VISIT_LEAF: 잎 함수 명령 동일(점프표·cmp word 0x7363) · mig_map ref 1'),
  '0x3508780': (E, 'mig_map diff 2'),
  '0x35119f0': ('0x3a0b850', 'SimVtableV1 tick 슬롯 값: 신 SIMVT 0x499c078 +8 = 0x3a0b850(jmp 0x3a71f10 썽크 · 본체 명령 구 0x35119f0 과 동일) — main.rs 가 슬롯 값을 비교하므로 썽크 주소'),
  '0x3513c90': (E, 'FN_UNIQUE · mig_map 투표 5'),
  '0x3fb4a20': (E, 'GROW_DC: mig_map 짝 diff 2 · 투표 5'),
  '0x3fdca8d': (None, '미판정: 게임 버전 Once 설정 함수가 신 모드 로더 0x3a43db0 에 인라인(셀 0x5dffa90 · 0x3a44718 Once::call 0x45b57ca) — 독립 함수 없음'),
  '0x4138fa8': ('0x46ffa50', 'VT_AI: AI_FACTORY(신 0x10fecf0)가 lea 하는 vtable · 크기 372B drop·슬롯 +0x18/+0x20/+0x70 짝'),
  '0x41cd8b8': ('0x483ed80', 'MOBA World vtable: 신 LAUNCHER·MOBATICK 이 참조(포크 A 판정)'),
  '0x42440d0': ('0x4810358', 'VT_DC: mig_map ref 2 · 슬롯 +0x40~+0x70 크기 118/121/121/56/56/56 동일 · drop 첫 32B 동일'),
  '0x4385b90': ('0x499c078', 'SIMVT: ref 19 · +0 = 720(크기) 같음 · +8 tick 썽크 → 동일 본체'),
  '0x5716008': ('0x5dfc008', 'ORACLE_SENTINEL: RIP 참조 56곳 · 신 ORACLE 0x1feba80 lea'),
  '0x57166e0': ('0x5dfc620', '★정정: AI 팩토리 fn 슬롯 — 구·신 RIP 참조 각 18곳 같은 꼴(BUILD_DEMO 0x2d0850↔0x2d7c60 포함) · 엔진 0x5dfc478(0 바이트 BYTES_UNIQUE)은 오답'),
  '0x57166e8': ('0x5dfc628', '★정정: AI 팩토리 상태 u32 — 참조 18곳 · fn 슬롯 +8 · 엔진 0x5dfc170 은 오답'),
 },
 'tfm2_summoner_spells': {
  '0xe76400': AI['0xe76400'], '0xf26450': AI['0xf26450'], '0x10365d0': AI['0x10365d0'], '0x116b920': AI['0x116b920'],
  '0x1b68e60': AI['0x1b68e60'],
  '0x1bd3560': CAST['0x1bd3560'], '0x1be1e80': CAST['0x1be1e80'], '0x1be33f0': CAST['0x1be33f0'],
 },
 'tfm2_ingame_lab': {
  # 포크 A 판정(REPORT tfm2_ingame_lab\RE\2026-12-02_0.8.0b-재핀판정.md)
  '0x2907a0': (E, 'REMOVE_PICKED'), '0x2d0850': (E, 'BUILD_DEMO 8160B 같음'),
  '0x2d0f06': (E, '중간 사이트 · 바이트·call 대상 확인'), '0x2d1107': (E, '중간 사이트'), '0x2d1783': (E, '분기 대상'),
  '0x2d17be': (E, '중간 사이트'), '0x2d18a7': (E, '중간 사이트'), '0x2d1ba2': (E, '분기'), '0x2d1bf6': (E, '분기'),
  '0x2d1c03': (E, '분기 대상'), '0x2d1c3e': (E, '중간 사이트'), '0x2d1cfd': (E, '중간 사이트'), '0x2d2003': (E, '분기'), '0x2d2057': (E, '분기 대상'),
  '0x39c520': (E, 'CHOOSE_AT_RANDOM'),
  '0x96e9f9': ('0xc75ba9', '★정정: 0xc75a60 안 call 0xd07800 유일 지점 — 엔진 0xc75b79 오답'),
  '0xa2e1b0': ('0xcf7e80', '★정정: DROP_SIM — 신 TITLE_UPDATE 가 7번 부르는 쪽(구 7번) · 엔진 0xedc470 은 동형 클론'),
  '0xd24e80': (E, 'DRAW_UPDATE'),
  '0xde0ad0': ('0xcef5f0', '★정정: DROP_DRAW_STATE — 신 TITLE_UPDATE 가 6번 부르는 쪽(구 6번)'),
  '0xdf5fa0': ('0xd07800', 'TITLE_UPDATE: 유일 콜러 0x96e8e0→0xc75a60 짝 · 콜리 Jaccard 0.572/187'),
  '0xdf92f7': ('0xd0b922', 'sitealign 정렬값 · 바이트·분기 대상 대조'), '0xdf9d90': ('0xd0bba4', 'sitealign 정렬값'),
  '0xdf9da1': ('0xd0bbb5', 'sitealign 정렬값'), '0xdfedc5': ('0xd11105', 'sitealign 정렬값'),
  '0x199bb30': (E, 'SIM_STEP = ORACLE'), '0x19a3370': (E, 'GAME_LAUNCH = LAUNCHER'),
  '0x19e6980': ('0x1b68d60', '★정정: EXPERIENCE(위 battle_lab 과 같음)'),
  '0x1dc5100': (E, 'BASE_ROSTER'), '0x1dd4b80': (E, 'MODDED_ROSTER'),
  '0x2d70330': ('0x23fd640', '리플레이 핸들러: .rdata 클로저 표 0x487e970/978 · 복제 호출 없음(가드 실패로 A/R1 기능 꺼짐)'),
  '0x3f53360': (E, 'GROW_PAUSE_STACK 107B 바이트 동일'),
  '0x41cd8b8': ('0x483ed80', 'MOBA World vtable — 신 LAUNCHER·MOBATICK 참조'),
  '0x42213f0': ('0x479dc50', 'TITLE_PREFETCH World vtable — ref 6'),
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
json.dump(out, open(DST, 'w', encoding='utf-8', newline='\n'), ensure_ascii=False, indent=1)
print(f'판정 반영 {n} · 엔진값과 달라진 것 {changed} · 누락/여분 {len(missing)} -> {DST}')
for x in missing: print('  ', x)
for mod, ents in out.items():
    for o, e in ents.items():
        if not e.get('new'): print('  미판정(new 없음)', mod, o, e.get('name'))
