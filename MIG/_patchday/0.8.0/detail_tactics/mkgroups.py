# 0.8.0 정식 창판정 묶음 배정 (2026-12-09): 0.8.0b 회차 묶음(G1~G6)을 전술 id 로 이어받고,
# v0.3.1 에서 추가된 E005/E006 은 탭 기준으로 넣는다. 전술마다 owner 구→신·aidiff 절 줄번호를 붙인다.
import json, os, re
HERE = os.path.dirname(os.path.abspath(__file__))
BS = chr(92)
OLD = os.path.join('F:' + BS, 'claude', 'tfm2mods', 'MIG', '_patchday', '0.8.0b', 'detail_tactics', 're', 'groups.json')
AID = os.path.join(HERE, '..', 'aidiff.md')
prev = json.load(open(OLD, encoding='utf-8'))
gid = {e['id']: g for g, lst in prev.items() for e in lst}
t = json.load(open(os.path.join(HERE, 'track.json'), encoding='utf-8'))
TAB = {'전투·생존': 'G1', '위치·기술': 'G2', '라인·이동': 'G3', '갱·로밍': 'G4', '정글': 'G5', '푸시·타워': 'G6', '기지 방어': 'G3'}
# aidiff 함수별 절: "### <file> — `0xOLD` → `0xNEW`   **VERDICT**"
sec = {}
for i, line in enumerate(open(AID, encoding='utf-8'), 1):
    m = re.match(r'^### (\S+) — `(0x[0-9a-f]+)` → `(0x[0-9a-f]+)`\s+\*\*(\w+)\*\*', line)
    if m:
        sec[int(m.group(2), 16)] = (i, m.group(1), m.group(3), m.group(4))
groups = {g: [] for g in ('G1', 'G2', 'G3', 'G4', 'G5', 'G6')}
for tac in t['tactics']:
    wins = [w for w in t['windows'] if w['tactic'] == tac['index']]
    g = gid.get(tac['id']) or TAB.get(tac['tab'] or '', 'G6')
    owners = []
    for w in wins:
        o = (w.get('detail') or {}).get('owner') or {}
        old = o.get('old'); new = o.get('new')
        if not old:
            continue
        s = sec.get(old[0])
        item = {'old': hex(old[0]), 'new': hex(new[0]) if new else None, 'loc': o.get('loc_verdict'),
                'aidiff': ('aidiff.md:%d %s %s' % (s[0], s[1], s[3])) if s else None}
        if item not in owners:
            owners.append(item)
    groups[g].append({'index': tac['index'], 'id': tac['id'], 'name': tac['name'], 'tab': tac['tab'], 'verdict': tac['verdict'],
                      'worst': tac['worst'], 'nwin': len(wins), 'nrev': sum(1 for w in wins if not w['auto']),
                      'codes': sorted({w['code'] for w in wins}), 'inherited': tac['id'] in gid, 'owners': owners})
os.makedirs(os.path.join(HERE, 're'), exist_ok=True)
json.dump(groups, open(os.path.join(HERE, 're', 'groups.json'), 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
for g, lst in groups.items():
    print(g, '전술', len(lst), 'REVIEW', sum(1 for e in lst if e['verdict'] == 'REVIEW'), '창', sum(e['nwin'] for e in lst),
          '검토창', sum(e['nrev'] for e in lst), '새로 배정', [e['id'] for e in lst if not e['inherited']])
