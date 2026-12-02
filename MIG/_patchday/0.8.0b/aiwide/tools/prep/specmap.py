# -*- coding: utf-8 -*-
"""0.8.0b: 명세_074 함수목록.csv(2,015행) → aiwide\\spec074_map.csv (0.8.0b 짝·판정·의미토큰·묶음).

짝 출처(우선순):
  ① game-ai Location 짝(s1.pkl = aidiff) → aidiff판정 EDITED/SHIFTED/IDENTICAL · 사라짐 = GONE
  ② 다른 크레이트 Location 짝(full074/full080b A.pair) → 같은 Location 판정(열 `짝출처`=loc-full)
  ③ Location 없는 함수 → gmap 해시 짝 · unk 투표 짝(sweep080b.pkl 의 G) → aidiff판정 = 위치정보없음
의미토큰: triage080b 결과(clean/H-clean·해시 짝=차이없음 · noise/H-noise=잡음 · EDITED/review/weak/H-review=재검).
  triage 에 없는 짝(②·투표 짝 중 함수 시작이 안 맞는 것 등)은 여기서 semlib.delta + triage080b.classify 로 바로 판정.
묶음: lists\\W*.txt 에 구 RVA 가 나오는 묶음(없으면 빈칸).
"""
import collections
import csv
import os
import pickle
import re
import sys

PHERE = os.path.dirname(os.path.abspath(__file__))  # common.py 의 HERE 와 겹치지 않게
REV = os.path.normpath(os.path.join(PHERE, '..', 'rev'))
sys.path.insert(0, REV)
import semlib  # noqa
from semlib import *  # noqa
import triage080b as TR  # noqa  (main() 은 __main__ 일 때만 돈다)

SPEC = r'F:\claude\tfm2\.claude\worktrees\teamfarmacy2-decompile-c7ab05\mods_report\tfm2_judge_verify\명세_074\함수목록.csv'
AW = os.path.normpath(os.path.join(PHERE, '..', '..'))  # aiwide
OUTP = os.path.join(AW, 'spec074_map.csv')

X = pickle.load(open(os.path.join(REV, 'sweep080b.pkl'), 'rb'))
G = X['G']
T = pickle.load(open(os.path.join(REV, 'triage080b.pkl'), 'rb'))
gm = pickle.load(open(os.path.join(REV, 'gmap.pkl'), 'rb'))
hashpair = set()
for h, lo in gm['ho'].items():
    ln = gm['hn'].get(h)
    if ln and len(lo) == 1 and len(ln) == 1:
        hashpair.add(lo[0])
FO, FN = full()
pf, gf, af = A.pair(FO, FN)
gfs = {k[0] for k in gf}

# 의미토큰 판정(구 시작 RVA 기준)
SEM = {}
for key, lab in (('clean', '차이없음'), ('H-clean', '차이없음'), ('noise', '잡음'), ('H-noise', '잡음')):
    for ko, kn in T.get(key, []):
        SEM[ko[0]] = lab
for key in ('EDITED', 'review', 'weak', 'H-review', 'common', 'H-common'):   # 0.8.0b: 공통 진짜 변화(G·E)·약함도 재검
    for ko, kn, cat, rest, j in T.get(key, []):
        SEM[ko[0]] = '재검'
# 0.8.0b: aidiff 표 밖 짝(extra080b.pkl) — Location 짝(out)·.pdata 없는 잎 함수(leaf)
EX = pickle.load(open(os.path.join(REV, 'extra080b.pkl'), 'rb'))
LAB = {'clean': '차이없음', 'noise': '잡음', 'review': '재검', 'weak': '재검', 'common': '재검'}
for ko, e in EX['out'].items():
    SEM.setdefault(ko[0], LAB[e['lab']])
LEAF = {o: LAB[e['lab']] for o, e in EX['leaf'].items()}
V2 = EX.get('v2', {})   # prep\unk2.py 2차 투표 짝
for o, e in V2.items():
    SEM.setdefault(o, LAB[e['lab']])


def sem_direct(o, n):
    ko = io_.owner(o)
    kn = inn.owner(n)
    if not ko or not kn:
        return LEAF.get(o, '재검(경계없음)')
    d, j = delta(ko, kn)
    rest = TR.classify(d)
    if not d and j[0] == j[1]:
        return '차이없음'
    if all(x[0] in TR.NOISE for x in rest) and j[0] == j[1]:
        return '잡음'
    return '재검'


# 묶음
W = {}
LD = os.path.join(AW, 'lists')
for f in sorted(os.listdir(LD)):
    if not (f.startswith('W') and f.endswith('.txt')):
        continue
    w = f[:-4]
    for line in open(os.path.join(LD, f), encoding='utf-8'):
        p = line.split()
        if len(p) < 2:
            continue
        if p[0] == 'ORPH':
            if p[1] == 'o':
                W.setdefault(int(p[2], 16), w)
            continue
        m = re.match(r'(0x[0-9a-f]+)', p[1])
        if m:
            W.setdefault(int(m.group(1), 16), w)

rows = list(csv.DictReader(open(SPEC, encoding='utf-8-sig')))
fields = list(rows[0].keys()) + ['rva_0.8.0b', 'aidiff판정', '의미토큰', '묶음', '짝출처']
st = collections.Counter()
for r in rows:
    o = int(r['rva_0.7.4'], 16)
    ko = io_.owner(o)
    nrva, ver, sem, src = '', '', '', ''
    if ko is not None and ko[0] != o:
        src = '함수시작아님'
    if ko in fo:
        if ko in pairs:
            kn = pairs[ko][0]
            nrva = kn[0]
            ver = A.verdict(fo[ko], fn[kn])[0].split('(')[0]
            src = 'loc-ai'
        else:
            ver = 'GONE'
            src = 'loc-ai'
    elif ko in FO:
        if ko in pf:
            kn = pf[ko][0]
            nrva = kn[0]
            ver = A.verdict(FO[ko], FN[kn])[0].split('(')[0]
            src = 'loc-full'
        else:
            ver = 'GONE'
            src = 'loc-full'
    else:
        ver = '위치정보없음'
        if o in G:
            nrva = G[o]
            src = 'hash' if o in hashpair else 'vote'
        elif o in V2:
            nrva = V2[o]['kn'][0]
            src = 'vote2'
    if nrva != '':
        if src == 'hash':
            sem = '차이없음'
        else:
            sem = SEM.get(o) or sem_direct(o, nrva)
    else:
        sem = '짝없음' if ver != 'GONE' else '짝없음(사라짐)'
    r['rva_0.8.0b'] = ('%x' % nrva) if nrva != '' else ''
    r['aidiff판정'] = ver
    r['의미토큰'] = sem
    r['묶음'] = W.get(o, '')
    r['짝출처'] = src
    st[(r['구역'], ver, sem)] += 1
with open(OUTP, 'w', encoding='utf-8-sig', newline='') as f:
    w = csv.DictWriter(f, fieldnames=fields)
    w.writeheader()
    w.writerows(rows)
print('행', len(rows), '→', OUTP)
# 요약: 구역별
Z = collections.defaultdict(collections.Counter)
for (z, ver, sem), c in st.items():
    Z[z][sem] += c
    Z[z]['판정:' + ver] += c
    Z['합'][sem] += c
    Z['합']['판정:' + ver] += c
cols = ['차이없음', '잡음', '재검', '짝없음', '짝없음(사라짐)', '판정:EDITED', '판정:SHIFTED', '판정:IDENTICAL', '판정:GONE', '판정:위치정보없음']
print('구역\t' + '\t'.join(cols) + '\t계')
for z in sorted(Z):
    print(z + '\t' + '\t'.join(str(Z[z][c]) for c in cols) + '\t' + str(sum(Z[z][c] for c in cols[:5])))
src = collections.Counter(r['짝출처'] for r in rows)
print('짝출처', dict(src))
print('묶음 붙은 행', sum(1 for r in rows if r['묶음']), collections.Counter(r['묶음'] for r in rows if r['묶음']))
