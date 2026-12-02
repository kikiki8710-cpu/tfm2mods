# -*- coding: utf-8 -*-
"""0.8.0b: 1차 sweep 토큰 차이 빈도 — 공통 원인 후보 찾기(0.7.2 회차 scratchpad ana.py 의 재작성).

sweep080b.pkl 의 함수별 토큰 차이에서 「구에서 사라진 값 ↔ 신에서 생긴 값, 개수 같음」 짝을 함수 수로 센다.
  python -X utf8 prep\\ana.py [top]
출력: 종류별(vcall / imm op / imm cmp / f / d) 짝 빈도 상위 + 각 짝의 표본 (구 함수 → 신 함수).
"""
import collections
import os
import pickle
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
REV = os.path.join(HERE, '..', 'rev')
X = pickle.load(open(os.path.join(REV, 'sweep080b.pkl'), 'rb'))
R, H = X['R'], X['H']
TOP = int(sys.argv[1]) if len(sys.argv) > 1 else 40


def kind(t, v):
    if t == 'imm':
        return 'imm ' + v.split()[0]
    return t


pair = collections.Counter()
pair_u = collections.Counter()   # 그 함수 안에서 같은 개수의 후보가 하나뿐인 짝
samp = collections.defaultdict(list)
single_rm = collections.Counter()
single_ad = collections.Counter()
items = [(ko, kn, d) for ko, (cat, kn, d, j) in R.items()] + [(ko, kn, d) for ko, (kn, d, j) in H.items()]
for ko, kn, d in items:
    rm = collections.defaultdict(list)
    ad = collections.defaultdict(list)
    for (t, v), a, b, oa, na in d:
        if t not in ('vcall', 'imm', 'f', 'd', 'x'):
            continue
        k = kind(t, v)
        val = v.split()[-1] if t == 'imm' else v
        if a > b:
            rm[k].append((val, a - b, oa))
            single_rm[(k, val)] += 1
        else:
            ad[k].append((val, b - a, na))
            single_ad[(k, val)] += 1
    for k in rm:
        for v1, c1, oa in rm[k]:
            cands = [(v2, na) for v2, c2, na in ad.get(k, []) if c2 == c1]
            for v2, na in cands:
                key = (k, v1, v2)
                pair[key] += 1
                if len(cands) == 1:
                    pair_u[key] += 1
                if len(samp[key]) < 3:
                    samp[key].append((ko[0], kn[0], oa[:2], na[:2], c1))
by = collections.defaultdict(list)
for key, c in pair.items():
    by[key[0]].append((c, pair_u[key], key))
for k in sorted(by):
    print('=====', k)
    for c, u, key in sorted(by[k], reverse=True)[:TOP]:
        s = '; '.join('%#x->%#x o@%s n@%s x%d' % (a, b, ','.join('%x' % q for q in oa), ','.join('%x' % q for q in na), cc) for a, b, oa, na, cc in samp[key])
        print('%4d (유일 %3d)  %s -> %s   | %s' % (c, u, key[1], key[2], s))
print('===== 한쪽만(사라짐) 상위')
for (k, v), c in single_rm.most_common(TOP):
    print('%4d %s %s' % (c, k, v))
print('===== 한쪽만(생김) 상위')
for (k, v), c in single_ad.most_common(TOP):
    print('%4d %s %s' % (c, k, v))
