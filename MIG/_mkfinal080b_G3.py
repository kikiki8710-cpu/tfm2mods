# 0.8.0b 묶음 G3 수동 판정 반영 → repin_map_080b_G3.final.json (G3 모드 엔트리만)
# 근거 = MIG\_patchday\0.8.0b\judge_G3.json (2026-12-02 G3 에이전트 · 원문 = REPORT\<MOD>\RE\2026-12-02_0.8.0b-재핀판정.md)
# 꼴 = _mkfinal074.py. 판정 JSON 은 그 모드의 엔트리 전부(엔진값 채택분 포함)를 담는다.
# 사용: python -X utf8 MIG\_mkfinal080b_G3.py [MOD,...]   (인자 없으면 G3 전부)
import json, os, sys
HERE = os.path.dirname(os.path.abspath(__file__))
SRC = os.path.join(HERE, '_patchday', '0.8.0b', 'repin_map.aligned.json')
JUDGE = os.path.join(HERE, '_patchday', '0.8.0b', 'judge_G3.json')
DST = os.path.join(HERE, 'repin_map_080b_G3.final.json')
G3 = ['ui_kit', 'training_view_plus', 'facility_view_plus', 'custom_tier_assignment', 'banpick_view_plus',
      'tfm2_level_cap', 'tfm2_champion_exclude', 'tfm2_champ_pos_lock', 'tfm2_custom_playoffs']
MODS = sys.argv[1].split(',') if len(sys.argv) > 1 else G3
assert all(x in G3 for x in MODS), MODS

src = json.load(open(SRC, encoding='utf-8'))
judged = json.load(open(JUDGE, encoding='utf-8'))
m = {mod: src.get(mod, {}) for mod in MODS}
n = changed = 0
missing = []
for mod, ents in m.items():
    jm = judged.get(mod, {})
    for old, e in ents.items():
        if old not in jm:
            missing.append((mod, old, e.get('name')))
            continue
        new, why = jm[old]
        if new is not None:
            new = hex(int(new, 16))
        if e.get('new') != new:
            e['new_repin'] = e.get('new')
            changed += 1
        e['manual'] = why
        if new is None:
            e.pop('new', None)
        else:
            e['new'] = new
        n += 1
# 판정이 맵 밖 키를 확정한 경우(check PASS 가 거짓이던 엔트리 — ui_kit RVA_CLONE 0x21e78a0) → 맵에 넣어 apply 가 치환하게 한다.
extra = [(mod, o) for mod in MODS for o in judged.get(mod, {}) if o not in m.get(mod, {})]
for mod, o in extra:
    new, why = judged[mod][o]
    row = {'name': '(판정 추가 — check PASS 였으나 판정이 확정)', 'manual': why, 'added_by_judge': True}
    if new is not None:
        row['new'] = hex(int(new, 16))
    m.setdefault(mod, {})[o] = row
# 기존 결과 파일이 있으면 다른 모드 행은 보존(모드별로 나눠 apply 하기 위해)
if os.path.exists(DST) and len(MODS) < len(G3):
    old = json.load(open(DST, encoding='utf-8'))
    old.update(m)
    m = old
json.dump(m, open(DST, 'w', encoding='utf-8', newline='\n'), ensure_ascii=False, indent=1)
print(f'판정 반영 {n} · 엔진값과 달라진 것 {changed} · 판정 누락 {len(missing)} · 맵에 없는 판정 키 {len(extra)} -> {DST}')
for x in missing: print('  누락', x)
for x in extra: print('  맵 밖 판정 키 → 맵에 추가', x, judged[x[0]][x[1]][0])
nulls = [(mod, o, e.get('name')) for mod, ents in m.items() for o, e in ents.items() if not e.get('new')]
for x in nulls: print('  new 없음(null)', x)
