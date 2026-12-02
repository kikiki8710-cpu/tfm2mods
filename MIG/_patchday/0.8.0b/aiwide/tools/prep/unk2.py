# -*- coding: utf-8 -*-
"""0.8.0b: 명세_074 의 짝없음(위치정보 없음 · 해시/투표 짝 없음) 함수를 「호출자 짝의 호출 순서 정렬」 투표로 2차 짝짓기.

unk.py 는 game-ai Location 함수(R)의 호출 순서만 본다. 여기선 피호출자 o 를 부르는 **모든** 구 호출자 c 중
짝(G)이 있는 것의 신 짝 c' 와 호출 순서를 맞춰 o 자리에 오는 신 함수에 표를 준다(겉 호출자까지 2단계).
채택: 득표 ≥ max(2, 0.6×총표) 이고 그 신 함수가 아직 어떤 짝에도 안 쓰였을 때. → prep\\unk2.pkl {구 rva: (신 rva, 표, 총표)}
"""
import collections
import csv
import difflib
import os
import pickle
import sys

PHERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.normpath(os.path.join(PHERE, '..', 'rev')))
from semlib import *  # noqa

SPEC = r'F:\claude\tfm2\.claude\worktrees\teamfarmacy2-decompile-c7ab05\mods_report\tfm2_judge_verify\명세_074\함수목록.csv'
X = pickle.load(open(os.path.join(os.path.normpath(os.path.join(PHERE, '..', 'rev')), 'sweep080b.pkl'), 'rb'))
GG = dict(X['G'])
FO, FN = full()
pf, gf, af = A.pair(FO, FN)
for ko, (kn, d, n) in pf.items():
    GG.setdefault(ko[0], kn[0])
GIN = {v: k for k, v in GG.items()}


def calls(img, k):
    out = []
    for i in dis(img, k):
        if i.mnemonic in ('call', 'jmp') and i.operands and i.operands[0].type == X86_OP_IMM:
            t = i.operands[0].imm - BASE
            if not (k[0] <= t < k[1]):
                out.append(t)
    return out


spec = list(csv.DictReader(open(SPEC, encoding='utf-8-sig')))
want = set()
for r in spec:
    o = int(r['rva_0.7.4'], 16)
    ko = io_.owner(o)
    if ko is None or ko[0] != o:
        continue
    if ko in FO or o in GG:
        continue
    want.add(o)
print('대상(명세 짝없음 · 함수 시작)', len(want))
votes = collections.defaultdict(collections.Counter)
for rnd in range(2):
    for o in sorted(want):
        if o in GG:
            continue
        for c in cgo['caller'].get(o, []):
            cn = GG.get(c)
            if cn is None:
                continue
            kc = io_.owner(c)
            kcn = inn.owner(cn)
            if not kc or not kcn:
                continue
            so = calls(io_, kc)
            sn = calls(inn, kcn)
            ao = [('%x' % GG[t]) if t in GG else ('?' if t != o else '!') for t in so]
            an = [('%x' % t) if t in GIN else '?' for t in sn]
            sm = difflib.SequenceMatcher(None, [x if x != '!' else '?' for x in ao], an, autojunk=False)
            for tag, i1, i2, j1, j2 in sm.get_opcodes():
                if tag in ('equal', 'replace') and i2 - i1 == j2 - j1:
                    for x, y in zip(range(i1, i2), range(j1, j2)):
                        if so[x] == o and an[y] == '?':
                            votes[o][sn[y]] += 1
    used = set(GIN)
    add = 0
    for o, cn in votes.items():
        if o in GG:
            continue
        n, v = cn.most_common(1)[0]
        tot = sum(cn.values())
        if v >= max(2, 0.6 * tot) and n not in used:
            GG[o] = n
            GIN[n] = o
            used.add(n)
            add += 1
    print('라운드', rnd, '짝 추가', add)
P = {o: (GG[o],) + tuple(votes[o].most_common(1)[0][1:]) + (sum(votes[o].values()),) for o in want if o in GG}
pickle.dump(P, open(os.path.join(PHERE, 'unk2.pkl'), 'wb'))
print('짝 찾음', len(P), '/', len(want))
for o, (n, v, tot) in sorted(P.items())[:15]:
    ko = io_.owner(o)
    kn = inn.owner(n)
    print('%#x(%dB) -> %#x(%dB) 표 %d/%d' % (o, ko[1] - ko[0], n, (kn[1] - kn[0]) if kn else -1, v, tot))
