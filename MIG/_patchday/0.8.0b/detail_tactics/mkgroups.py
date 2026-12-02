# 0.8.0b 창판정 묶음 배정: 0.7.2 회차 묶음(G1~G6)을 전술 id 로 이어받고, 그 뒤 추가된 전술은 탭 기준으로 넣는다.
import json, os
from collections import Counter
HERE = os.path.dirname(os.path.abspath(__file__))
BS = chr(92)
OLD = os.path.join('F:' + BS, 'claude', 'tfm2mods', 'MIG', '_patchday', '0.7.2', 'detail_tactics', 're', 'groups.json')
prev = json.load(open(OLD, encoding='utf-8'))
gid = {e['id']: g for g, lst in prev.items() for e in lst}
t = json.load(open(os.path.join(HERE, 'track.json'), encoding='utf-8'))
cl = {r['id']: r for r in json.load(open(os.path.join(HERE, 'classify.json'), encoding='utf-8'))}
TAB = {'전투·생존': 'G1', '위치·기술': 'G2', '라인·이동': 'G3', '갱·로밍': 'G4', '정글': 'G5', '푸시·타워': 'G6', '기지 방어': 'G3'}
groups = {g: [] for g in ('G1', 'G2', 'G3', 'G4', 'G5', 'G6')}
for tac in t['tactics']:
    wins = [w for w in t['windows'] if w['tactic'] == tac['index']]
    g = gid.get(tac['id']) or TAB.get(tac['tab'] or '', 'G6')
    groups[g].append({'index': tac['index'], 'id': tac['id'], 'name': tac['name'], 'verdict': tac['verdict'], 'worst': tac['worst'],
                      'nwin': len(wins), 'nrev': sum(1 for w in wins if not w['auto']), 'inherited': tac['id'] in gid,
                      'cls': cl[tac['id']]['cls'], 'ai_refs': cl[tac['id']]['beh'] or cl[tac['id']]['refs'][:6]})
json.dump(groups, open(os.path.join(HERE, 're', 'groups.json'), 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
for g, lst in groups.items():
    print(g, '전술', len(lst), 'REVIEW', sum(1 for e in lst if e['verdict'] == 'REVIEW'), '검토창', sum(e['nrev'] for e in lst),
          '새로 배정', [e['id'] for e in lst if not e['inherited']])
