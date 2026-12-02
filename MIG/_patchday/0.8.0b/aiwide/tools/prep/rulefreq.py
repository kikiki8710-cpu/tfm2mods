# -*- coding: utf-8 -*-
"""0.8.0b: triage080b 규칙별 적용 빈도(함수 수) — 공통원인.md 표의 「빈도」 칸 근거.
NORM 은 sweep 전에 걸리므로 정규화 전 값(구 쪽 즉치 0x1010·0x4d8)을 가진 짝 수로 센다.
"""
import collections
import os
import pickle
import sys

PHERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.normpath(os.path.join(PHERE, '..', 'rev')))
from semlib import *  # noqa
import triage080b as TR  # noqa

X = pickle.load(open(os.path.join(os.path.normpath(os.path.join(PHERE, '..', 'rev')), 'sweep080b.pkl'), 'rb'))
items = [(ko, kn, d) for ko, (cat, kn, d, j) in X['R'].items()] + [(ko, kn, d) for ko, (kn, d, j) in X['H'].items()]
slot = collections.Counter()
lay = collections.Counter()
grp = collections.Counter()
gob = 0
eff = 0
for ko, kn, d in items:
    d2, tags = TR.common_tags(d)
    gob += any(t[0] == '공통:G' for t in tags)
    eff += any(t[0] == '공통:E' for t in tags)
    vrm = collections.Counter()
    vad = collections.Counter()
    irm = collections.Counter()
    iad = collections.Counter()
    for (t, v), a, b, oa, na in d2:
        if t == 'vcall':
            (vad if b > a else vrm)[int(v[1:], 16)] += abs(b - a)
        if t == 'imm' and v.startswith('op '):
            (iad if b > a else irm)[int(v[3:], 16)] += abs(b - a)
    for s in TR.cancel(vrm, vad, TR.SLOT):
        slot[s] += 1
    for s in TR.cancel(irm, iad, TR.LAYOUT):
        lay[s] += 1
    for s in TR.cancel_group(irm, iad):
        grp[s] += 1
print('대상 짝', len(items))
print('slot 사상 적용(구 슬롯: 함수 수)', ', '.join('+%#x:%d' % kv for kv in sorted(slot.items())), '| 함수 합', sum(1 for _ in slot))
print('LAYOUT 적용', ', '.join('%#x:%d' % kv for kv in sorted(lay.items())))
print('LAYOUT_GROUP 적용', ', '.join('%#x:%d' % kv for kv in sorted(grp.items())))
print('공통:G 함수', gob, '공통:E 함수', eff)
# slot 사상이 적용된 함수 수(중복 제거)
nf = 0
for ko, kn, d in items:
    d2, _ = TR.common_tags(d)
    vrm = collections.Counter()
    vad = collections.Counter()
    for (t, v), a, b, oa, na in d2:
        if t == 'vcall':
            (vad if b > a else vrm)[int(v[1:], 16)] += abs(b - a)
    nf += bool(TR.cancel(vrm, vad, TR.SLOT))
print('slot 사상이 걸린 함수', nf)
# NORM 근거: 구 쪽에 0x1010 / 0x4d8 즉치가 있는 짝 수
n1 = n2 = 0
for ko, kn, d in items:
    o = [i for i in dis(io_, ko) if any(op.type == X86_OP_IMM and (op.imm & 0xffffffffffffffff) in (0x1010, (-0x1010) & 0xffffffffffffffff) for op in i.operands)]
    n1 += bool(o)
    o2 = [i for i in dis(io_, ko) if any(op.type == X86_OP_IMM and op.imm == 0x4d8 for op in i.operands)]
    n2 += bool(o2)
print('NORM 0x1010 을 가진 구 함수', n1, '· 0x4d8', n2)
