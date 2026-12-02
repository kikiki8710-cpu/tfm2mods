# -*- coding: utf-8 -*-
"""0.8.0b: 특정 토큰 차이가 있는 함수 목록(공통 원인 표본 찾기).
  python -X utf8 prep\\find.py <종류 imm|vcall|f|d|x> <값(sweep 표기, 예 'op 0x120' · '+2b8')> [최대=20]
"""
import os
import pickle
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
X = pickle.load(open(os.path.join(HERE, '..', 'rev', 'sweep080b.pkl'), 'rb'))
t, v = sys.argv[1], sys.argv[2]
mx = int(sys.argv[3]) if len(sys.argv) > 3 else 20
items = [(ko, kn, d, cat) for ko, (cat, kn, d, j) in X['R'].items()] + [(ko, kn, d, 'H') for ko, (kn, d, j) in X['H'].items()]
n = 0
for ko, kn, d, cat in sorted(items):
    for (tt, vv), a, b, oa, na in d:
        if tt == t and vv == v:
            n += 1
            if n <= mx:
                print('%s %#x->%#x %dB->%dB  %d->%d  o@%s n@%s' % (cat, ko[0], kn[0], ko[1] - ko[0], kn[1] - kn[0], a, b,
                                                              ','.join('%x' % q for q in oa), ','.join('%x' % q for q in na)))
print('합', n)
