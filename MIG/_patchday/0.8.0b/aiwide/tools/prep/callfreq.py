# -*- coding: utf-8 -*-
"""0.8.0b: 주어진 토큰이 사라진(또는 생긴) 함수들에서 새로 생긴/사라진 호출 대상 빈도 — 아웃라인 헬퍼 찾기.
  python -X utf8 prep\\callfreq.py <종류> <값> [old|new = 그 토큰이 사라진 쪽이면 old]
"""
import collections
import os
import pickle
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from common import *  # noqa

HERE = os.path.dirname(os.path.abspath(__file__))
X = pickle.load(open(os.path.join(HERE, '..', 'rev', 'sweep080b.pkl'), 'rb'))
t, v = sys.argv[1], sys.argv[2]
side = sys.argv[3] if len(sys.argv) > 3 else 'old'
items = [(ko, kn, d) for ko, (cat, kn, d, j) in X['R'].items()] + [(ko, kn, d) for ko, (kn, d, j) in X['H'].items()]
ad = collections.Counter()
rm = collections.Counter()
nf = 0
for ko, kn, d in items:
    hit = any(tt == t and vv == v and ((a > b) if side == 'old' else (b > a)) for (tt, vv), a, b, _, _ in d)
    if not hit:
        continue
    nf += 1
    for (tt, vv), a, b, _, _ in d:
        if tt in ('call', 'call?'):
            if b > a:
                ad[vv] += 1
            elif a > b:
                rm[vv] += 1
print('대상 함수', nf)


def desc(vv):
    if vv.startswith('o'):
        t_ = int(vv[1:], 16)
        k = io_.owner(t_)
        return 'o%#x %dB' % (t_, (k[1] - k[0]) if k else -1)
    t_ = int(vv[1:] if vv.startswith('n') else vv, 16)
    k = inn.owner(t_)
    F = full()[1]
    return 'n%#x %dB %s' % (t_, (k[1] - k[0]) if k else -1, short(F[k]['top']) if k in F else 'no-loc')


print('-- 새로 생긴 호출 상위')
for vv, c in ad.most_common(15):
    print('%4d %s' % (c, desc(vv)))
print('-- 사라진 호출 상위')
for vv, c in rm.most_common(10):
    print('%4d %s' % (c, desc(vv)))
