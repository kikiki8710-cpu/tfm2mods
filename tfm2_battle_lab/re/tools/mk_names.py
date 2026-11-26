"""아이템·팀 전술 이름표(assets/names.json)를 만들고, 전술 값은 실험실에서 게임이 받아 주는지 확인해 통과한 것만 남긴다."""
import json, os, re, subprocess
A = 'F:/claude/tfm2mods/tfm2_battle_lab/assets/'
T = 'F:/claude/tfm2mods/tfm2_battle_lab/_tmp/lab/'
it = json.load(open(A + 'setting_src/setting__item_setting.item_setting', encoding='utf-8'))
tx = json.load(open(A + 'text_src/text__item.i18n', encoding='utf-8'))['ko']
st = json.load(open(A + 'text_src/text__strategy.i18n', encoding='utf-8'))['ko']['team']


def find(o, k):
    if isinstance(o, dict):
        if k in o:
            return o[k]
        for v in o.values():
            r = find(v, k)
            if r is not None:
                return r
    return None


def ko(k, v):
    for c in (k, v.get('key')):
        r = find(tx, c) if c else None
        if isinstance(r, str):
            return r
        if isinstance(r, dict) and isinstance(r.get('name'), str):
            return r['name']
    return k


items = [{'id': i, 'key': k, 'ko': ko(k, v), 'tier': v.get('tier')} for i, (k, v) in enumerate((k, v) for k, v in it.items() if isinstance(v, dict) and 'tier' in v)]
camel = lambda s: ''.join(p.capitalize() for p in s.split('_'))
L = ['key 0', 'until 5', 'out %sst_try.ndjson' % T]
cand = []
for f, d in st.items():
    if not isinstance(d, dict):
        continue
    for v, x in d.items():
        if v != 'name' and isinstance(x, dict) and 'name' in x:
            cand.append((f, camel(v), x['name'], d.get('name', f)))
            L.append('at 1 strat 0 %s %s' % (f, json.dumps(camel(v))))
# 글자 자료에 다른 이름으로 있는 항목
for f, vs in (('morgard_defense', [('Gather', '밀리는 라인 방어'), ('Battle', '교전 유도')]), ('object_battle', [('Poking', '견제'), ('Initiating', '빠른 이니시')])):
    for v, n in vs:
        L.append('at 1 strat 0 %s %s' % (f, json.dumps(v)))
        cand.append((f, v, n, {'morgard_defense': '모르가드 방어', 'object_battle': '오브젝트 전투'}[f]))
# 위치를 받는 값(스플릿) 후보
for f, vs in (('morgard_use', ['Split14', 'Split131']), ('object_buildup', ['Split'])):
    for v in vs:
        for pos in ('Top', 'Jungle', 'Mid', 'Bottom', 'Support'):
            for body in ({v: {'position': pos}}, {v: {'position1': pos, 'position2': 'Top'}}):
                L.append('at 1 strat 0 %s %s' % (f, json.dumps(body, separators=(',', ':'))))
                cand.append((f, body, '%s %s' % (v, pos), f))
open(T + 'st_try.txt', 'w', encoding='utf-8').write('\n'.join(L) + '\n')
env = {k: v for k, v in os.environ.items() if not k.startswith('LAB_')}
env['LAB_SCENARIO'] = T + 'st_try.txt'
subprocess.run(['F:/cache/bl_lab/release/battle_lab_host.exe', T + '../subpc_saves/save_20261123_055607.data'], env=env, capture_output=True, timeout=120)
res = [json.loads(x) for x in open(T + 'st_try.ndjson', encoding='utf-8') if '"t":"cmd"' in x]
print(len(cand), len(res), '받아 준 값', sum(r['r'] == 'ok' for r in res))
strat = {}
for (f, v, name, fn), r in zip(cand, res):
    if r['r'] == 'ok':
        strat.setdefault(f, {'name': fn if fn != f else st.get(f, {}).get('name', f), 'values': []})['values'].append({'v': v, 'name': name})
    else:
        print('  거절', f, v if isinstance(v, str) else json.dumps(v))
json.dump({'items': items, 'strat': strat}, open(A + 'names.json', 'w', encoding='utf-8'), ensure_ascii=False)
print(len(items), [i['ko'] for i in items][:8], {k: len(v['values']) for k, v in strat.items()})
