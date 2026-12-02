# -*- coding: utf-8 -*-
"""0.8.0b: 즉치(op) 이동량 Δ 히스토그램 — 같은 Δ 로 함께 움직인 값 무리(구조체 배치 이동) 찾기.
  python -X utf8 prep\\dhist.py [Δhex ...]   (Δ 를 주면 그 Δ 의 구값별 함수 수와 표본)
"""
import collections
import os
import pickle
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
X = pickle.load(open(os.path.join(HERE, '..', 'rev', 'sweep080b.pkl'), 'rb'))
items = [(ko, kn, d) for ko, (cat, kn, d, j) in X['R'].items()] + [(ko, kn, d) for ko, (kn, d, j) in X['H'].items()]
DH = collections.Counter()
BY = collections.defaultdict(collections.Counter)
SM = collections.defaultdict(list)
for ko, kn, d in items:
    rm = {}
    ad = {}
    for (t, v), a, b, oa, na in d:
        if t == 'imm' and v.startswith('op '):
            x = int(v[3:], 16)
            if not (0x20 <= x < 0x4000):
                continue
            if a > b:
                rm[x] = (a - b, oa)
            else:
                ad[x] = (b - a, na)
    seen = set()
    for x, (c, oa) in rm.items():
        for y, (c2, na) in ad.items():
            if c2 == c:
                dd = y - x
                if dd not in seen:
                    DH[dd] += 1
                    seen.add(dd)
                BY[dd][(x, y)] += 1
                if len(SM[(dd, x)]) < 2:
                    SM[(dd, x)].append('%#x->%#x o@%x n@%x' % (ko[0], kn[0], oa[0], na[0]))
want = [int(a, 16) if not a.startswith('-') else -int(a[1:], 16) for a in sys.argv[1:]]
if not want:
    for dd, c in DH.most_common(30):
        top = ', '.join('%#x→%#x(%d)' % (x, y, n) for (x, y), n in BY[dd].most_common(8))
        print('Δ%+#x  함수 %d  | %s' % (dd, c, top))
for dd in want:
    print('== Δ%+#x' % dd)
    for (x, y), n in sorted(BY[dd].items()):
        print('  %#x→%#x  %d  %s' % (x, y, n, ' ; '.join(SM[(dd, x)])))
