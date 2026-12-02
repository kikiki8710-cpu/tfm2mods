# -*- coding: utf-8 -*-
"""0.8.0b 신설: aidiff(game-ai 최다 Location) 표 밖에 있는 판단 관련 짝의 의미 토큰 대조 → extra080b.pkl.

왜: aidiff·sweep 는 「참조 Location 최다 모듈이 game-ai」인 함수만 본다. 그런데
  ① game-ai Location 을 참조하지만 인라인된 game-core·std 코드의 Location 이 더 많아 최다 모듈이 밖으로 나간 함수(136쌍 · EDITED 40)
  ② 명세_074 함수목록.csv 에 있지만 최다 모듈이 game-ai 밖인 Location 함수(공용 헬퍼 등)
  ③ 명세_074 의 위치정보 없는 함수 중 .pdata 경계가 없는 잎 함수(투표 짝은 있으나 owner 가 없어 sweep 가 못 본 것)
  ④ 명세 짝없음 함수 중 prep\\unk2.py(호출자 짝 호출 순서 투표)로 새로 짝을 찾은 것
는 사각지대였다. 여기서 같은 semlib.delta + triage080b.classify 로 판정해 묶음에 `X` 행으로 붙인다(bucket080b).
순서: triage080b.py → prep\\unk2.py → 이 파일 → bucket080b.py.
"""
import collections
import csv
import os
import pickle
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from semlib import *  # noqa
import triage080b as TR  # noqa

SPEC = r'F:\claude\tfm2\.claude\worktrees\teamfarmacy2-decompile-c7ab05\mods_report\tfm2_judge_verify\명세_074\함수목록.csv'
FO, FN = full()
pf, gf, af = A.pair(FO, FN)
B = chr(92)
X = pickle.load(open(os.path.join(HERE2, 'sweep080b.pkl'), 'rb'))
GG = X['G']


def aimod(F, k):
    """그 함수가 참조하는 game-ai Location 모듈 중 최다(없으면 None)."""
    ms = [(c, m) for m, c in F[k]['mods'].items() if 'game-ai' in m]
    return short(max(ms)[1]) if ms else None


def spec_mod(r):
    """명세 「파일」 → 'spec:<game-ai 모듈>'(game-ai/src/ 경로일 때) · 아니면 'spec?:<원문>'(묶음은 호출자로 정한다)."""
    f = r['파일'].replace('(공용 헬퍼) ', '')
    if f.startswith('game-ai/src/'):
        return 'spec:' + f[len('game-ai/src/'):].replace('/', B)
    return 'spec?:' + f.replace('/', B)


spec = list(csv.DictReader(open(SPEC, encoding='utf-8-sig')))
spec_rva = {int(r['rva_0.7.4'], 16): r for r in spec}
cand = {}
for ko, (kn, d, n) in pf.items():
    if 'game-ai' in FO[ko]['top']:
        continue
    m = aimod(FO, ko)
    if m or ko[0] in spec_rva:
        cand[ko] = (kn, m, 'mix' if m else 'spec')
out = {}
st = collections.Counter()
for ko, (kn, m, why) in sorted(cand.items()):
    v = A.verdict(FO[ko], FN[kn])[0].split('(')[0]
    d, j = delta(ko, kn)
    rest = TR.classify(d)
    if not d and j[0] == j[1]:
        lab = 'clean'
    elif all(x[0] in TR.NOISE for x in rest) and j[0] == j[1]:
        lab = 'noise'
    elif TR.common_only(rest):
        lab = 'common'
    elif TR.weak_only(rest) and j[0] == j[1]:
        lab = 'weak'
    else:
        lab = 'review'
    if m is None:
        r = spec_rva.get(ko[0])
        m = spec_mod(r) if r else 'spec?:' + short(FO[ko]['top'])
    out[ko] = dict(kn=kn, verdict=v, lab=lab, rest=rest, j=j, mod=m, why=why, top=short(FO[ko]['top']))
    st[(why, v, lab)] += 1
# ③ .pdata 경계 없는 명세 함수(투표/해시 짝만 있는 것) — 명세 「바이트」 길이로 양쪽을 자른다.
leaf = {}
for o, r in spec_rva.items():
    if io_.owner(o) is not None or o not in GG:
        continue
    n = GG[o]
    ln = int(r['바이트'] or 0)
    if ln <= 0:
        continue
    ko = (o, o + ln)
    kn = (n, n + ln)
    d, j = delta(ko, kn)
    rest = TR.classify(d)
    lab = 'clean' if not d and j[0] == j[1] else ('noise' if all(x[0] in TR.NOISE for x in rest) and j[0] == j[1] else 'review')
    leaf[o] = dict(kn=kn, lab=lab, rest=rest, j=j, mod=spec_mod(r))
    st[('leaf', '위치정보없음', lab)] += 1
# ④ 명세 짝없음 함수의 2차 투표 짝(prep\unk2.py → prep\unk2.pkl) — 함수 경계(.pdata) 있는 것만.
v2 = {}
p2 = os.path.join(HERE2, '..', 'prep', 'unk2.pkl')
if os.path.exists(p2):
    for o, (n, v, tot) in pickle.load(open(p2, 'rb')).items():
        ko = io_.owner(o)
        kn = inn.owner(n)
        if not ko or not kn or kn[0] != n:
            continue
        d, j = delta(ko, kn)
        rest = TR.classify(d)
        lab = 'clean' if not d and j[0] == j[1] else ('noise' if all(x[0] in TR.NOISE for x in rest) and j[0] == j[1] else 'review')
        v2[o] = dict(kn=kn, lab=lab, rest=rest, j=j, mod=spec_mod(spec_rva[o]), votes='%d/%d' % (v, tot))
        st[('vote2', '위치정보없음', lab)] += 1
added_mix = [k for k in af if 'game-ai' not in FN[k]['top'] and aimod(FN, k)]
pickle.dump(dict(out=out, leaf=leaf, v2=v2, added=[(k, aimod(FN, k), short(FN[k]['top'])) for k in added_mix],
                 gone=[(k, aimod(FO, k), short(FO[k]['top'])) for k in gf if 'game-ai' not in FO[k]['top'] and aimod(FO, k)]),
            open(os.path.join(HERE2, 'extra080b.pkl'), 'wb'))
for k in sorted(st):
    print(k, st[k])
print('후보', len(cand), '잎', len(leaf), '2차 투표 짝', len(v2), '새로 생김(mix)', len(added_mix))
