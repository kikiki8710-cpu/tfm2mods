# re/G*.json 수합: 처리 제안·창 판정 분포·calc_fix·add_windows·사람 결정 필요(GONE/UNSURE/CHANGED)·new_paths 를 한눈에.
import glob, json, os
from collections import Counter
HERE = os.path.dirname(os.path.abspath(__file__))
V = Counter(); A = Counter(); G = Counter()
need, calc, adds, redef, newp, newc = [], [], [], [], [], []
for p in sorted(glob.glob(os.path.join(HERE, 're', 'G[1-9].json'))):
    g = os.path.basename(p)[:-5]
    d = json.load(open(p, encoding='utf-8'))
    for tid, t in d['tactics'].items():
        A[t.get('proposal', {}).get('action', '?')] += 1
        G[t.get('grade', '?')] += 1
        if t.get('proposal', {}).get('action') not in (None, 'PORT'):
            redef.append((g, tid, t['proposal']['action'], t.get('spec'), t['proposal'].get('user_text', '')))
        for wn, w in (t.get('windows') or {}).items():
            V[w['verdict']] += 1
            if w['verdict'] in ('GONE', 'UNSURE', 'CHANGED'):
                need.append((g, tid, wn, w['verdict'], json.dumps(w.get('fix') or {}, ensure_ascii=False)[:120]))
        for c in t.get('calc_fix') or []:
            calc.append((g, tid, c))
        for a in t.get('add_windows') or []:
            adds.append((g, tid, a))
        for n in t.get('new_paths') or []:
            newp.append((g, tid, n))
        newc += [(g, tid, c) for c in (t.get('new_candidates') or [])]
print('묶음 전술 처리', dict(A), '등급', dict(G), '창', dict(V))
print('\n[PORT 아님]'); [print(' ', *r) for r in redef]
print('\n[사람 결정 필요 창]'); [print(' ', *r) for r in need]
print('\n[calc_fix]'); [print(' ', g, tid, json.dumps(c, ensure_ascii=False)) for g, tid, c in calc]
print('\n[add_windows]'); [print(' ', g, tid, json.dumps(a, ensure_ascii=False)[:400]) for g, tid, a in adds]
print('\n[new_paths]', len(newp)); [print(' ', g, tid, str(n)[:200]) for g, tid, n in newp]
print('\n[new_candidates]', len(newc))
