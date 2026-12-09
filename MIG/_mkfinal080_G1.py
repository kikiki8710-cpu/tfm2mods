# 0.8.0 G1 묶음(comptest_unlock · elemental_serpen) 수동 판정 반영 → repin_map_080_G1.final.json
# 근거 = MIG\_patchday\0.8.0\judge_G1_comptest.json · judge_G1_serpen.json (2026-12-09 G1 판정 · 0.8.0b→0.8.0)
#   RE 원문 = REPORT\<MOD>\RE\2026-12-09_0.8.0-재핀판정.md (counterparty-swap-mechanics 워크트리)
# _mkfinal080b_G1.py 꼴. 판정 JSON 이 모드 엔트리 전부를 담으므로 모든 엔트리의 new 를 판정값으로 덮는다.
# 판정값 null(미판정) = new 를 지워 apply 가 그 자리를 건드리지 않게 한다.
import json, os
HERE = os.path.dirname(os.path.abspath(__file__))
SRC = os.path.join(HERE, '_patchday', '0.8.0', 'repin_map.aligned.json')
DST = os.path.join(HERE, 'repin_map_080_G1.final.json')
MODS = ('tfm2_comptest_unlock', 'tfm2_elemental_serpen')
JUDGE = [os.path.join(HERE, '_patchday', '0.8.0', f) for f in ('judge_G1_comptest.json', 'judge_G1_serpen.json')]

full = json.load(open(SRC, encoding='utf-8'))
m = {k: full[k] for k in MODS}
judged = {}
for p in JUDGE:
    for mod, ents in json.load(open(p, encoding='utf-8')).items():
        judged.setdefault(mod, {}).update(ents)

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
extra = [(mod, o) for mod, jm in judged.items() for o in jm if o not in m.get(mod, {})]
json.dump(m, open(DST, 'w', encoding='utf-8', newline='\n'), ensure_ascii=False, indent=1)
print(f'판정 반영 {n} · 엔진값과 달라진 것 {changed} · 판정 누락 {len(missing)} · 맵에 없는 판정 키 {len(extra)} -> {DST}')
for x in missing: print('  누락', x)
for x in extra: print('  맵 밖 판정 키(무시)', x)
nulls = [(mod, o, e.get('name')) for mod, ents in m.items() for o, e in ents.items() if not e.get('new')]
for x in nulls: print('  new 없음(미판정)', x)
