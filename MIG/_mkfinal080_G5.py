# 0.8.0 정식 묶음 G5 수동 판정 반영 → repin_map_080_G5.final.json (G5 모드 엔트리만)
# 근거 = MIG\_patchday\0.8.0\judge_G5.json (2026-12-09 G5 에이전트 · 원문 = REPORT\<MOD>\RE\2026-12-09_0.8.0-재핀판정.md)
# 꼴 = _mkfinal080b_G3.py. 판정 JSON 은 그 모드의 엔트리 전부(엔진값 채택분 포함)를 담는다. new=null = 지점 없음(apply 안 함).
# 사용: python -X utf8 MIG\_mkfinal080_G5.py
import json, os, sys
HERE = os.path.dirname(os.path.abspath(__file__))
SRC = os.path.join(HERE, '_patchday', '0.8.0', 'repin_map.aligned.json')
JUDGE = os.path.join(HERE, '_patchday', '0.8.0', 'judge_G5.json')
DST = os.path.join(HERE, 'repin_map_080_G5.final.json')
G5 = ['tfm2_custom_playoffs']
MODS = sys.argv[1].split(',') if len(sys.argv) > 1 else G5
assert all(x in G5 for x in MODS), MODS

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
extra = [(mod, o) for mod in MODS for o in judged.get(mod, {}) if o not in m.get(mod, {})]
for mod, o in extra:
    new, why = judged[mod][o]
    row = {'name': '(판정 추가 — check PASS 였으나 판정이 확정)', 'manual': why, 'added_by_judge': True}
    if new is not None:
        row['new'] = hex(int(new, 16))
    m.setdefault(mod, {})[o] = row
json.dump(m, open(DST, 'w', encoding='utf-8', newline='\n'), ensure_ascii=False, indent=1)
print(f'판정 반영 {n} · 엔진값과 달라진 것 {changed} · 판정 누락 {len(missing)} · 맵에 없는 판정 키 {len(extra)} -> {DST}')
for x in missing: print('  누락', x)
nulls = [(mod, o, e.get('name')) for mod, ents in m.items() for o, e in ents.items() if not e.get('new')]
for x in nulls: print('  new 없음(null)', x)
