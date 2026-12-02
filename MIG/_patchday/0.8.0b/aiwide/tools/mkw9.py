# -*- coding: utf-8 -*-
"""game-core 크레이트(시뮬레이션·이적 AI 등) 변경 목록 → lists\\W9.txt(120행 넘으면 W9a·W9b). game-ai 밖이라 aidiff 표에 없는 부분."""
import collections
import os
import pickle
import sys

sys.path.insert(0, r'F:\claude\tfm2mods\MIG')
import aidiff as A

HERE = os.path.dirname(os.path.abspath(__file__))
a = pickle.load(open(os.path.join(HERE, 'full074.pkl'), 'rb'))
b = pickle.load(open(os.path.join(HERE, 'full080b.pkl'), 'rb'))
pf, gf, af = A.pair(a, b)
B = chr(92)
rows = []
for ko, (kn, d, n) in sorted(pf.items()):
    top = a[ko]['top']
    if 'game-core' not in top:
        continue
    v, extra = A.verdict(a[ko], b[kn])
    if v.startswith('EDITED'):
        rows.append('EDITED %#x->%#x %s %dB->%dB' % (ko[0], kn[0], top.split('game-core' + B + 'src' + B)[-1], ko[1] - ko[0], kn[1] - kn[0]))
for k in sorted(gf):
    if 'game-core' in a[k]['top']:
        rows.append('GONE %#x %s %dB' % (k[0], a[k]['top'].split('game-core' + B + 'src' + B)[-1], k[1] - k[0]))
for k in sorted(af):
    if 'game-core' in b[k]['top']:
        rows.append('NEW %#x %s %dB' % (k[0], b[k]['top'].split('game-core' + B + 'src' + B)[-1], k[1] - k[0]))
OUT = os.path.join(HERE, '..', 'lists')
for f in os.listdir(OUT):
    if f.startswith('W9') and f.endswith('.txt'):
        os.remove(os.path.join(OUT, f))   # 이전 실행 산출물(W9 · W9a · W9b)
# 0.8.0b: 묶음 상한(8)과 BRIEF 「game-core 의 AI 관련(시뮬·Blackboard·이적·아이템 구매)」에 맞춰
#   W9a = simulation*(Blackboard·entity·game·item_network 포함) · W9b = transfer* · setting\item*
#   그 밖(banpick·data·setting\champion·perf_slots·utils.rs …)은 묶음에 넣지 않고 lists\gamecore_rest.txt 에 남긴다(빠짐 방지).
AIW = {'W9a': ('simulation',), 'W9b': ('transfer', 'setting' + B + 'item')}
if os.path.exists(os.path.join(OUT, 'gamecore_rest.txt')):
    os.remove(os.path.join(OUT, 'gamecore_rest.txt'))
parts = {'W9a': [], 'W9b': [], 'rest': []}
for x in sorted(rows, key=lambda x: (x.split()[2], x)):
    m = x.split()[2]
    w = next((k for k, pre in AIW.items() if m.startswith(pre)), 'rest')
    parts[w].append(x)
open(os.path.join(OUT, 'gamecore_rest.txt'), 'w', encoding='utf-8', newline='\n').write(
    '# game-core 변경 중 W9 묶음(AI 관련)에 넣지 않은 것 — banpick·data·setting\\champion·utils.rs 등. 0.8.0b mkw9.py\n'
    + '\n'.join(parts.pop('rest')) + '\n')
SPLIT = 10 ** 9   # 0.8.0b: 위 모듈 분할을 쓰므로 크기 분할은 끈다(아래 옛 분기는 남겨 둠)
if False and len(rows) > SPLIT:
    rows = sorted(rows, key=lambda x: x.split()[2])
    mods = [x.split()[2] for x in rows]
    best = None
    for i in range(1, len(rows)):
        if mods[i] != mods[i - 1] and (best is None or abs(i - len(rows) / 2) < abs(best - len(rows) / 2)):
            best = i
    parts = {'W9a': rows[:best], 'W9b': rows[best:]}
for w, rr in parts.items():
    open(os.path.join(OUT, w + '.txt'), 'w', encoding='utf-8', newline='\n').write('\n'.join(rr) + '\n')
    c = collections.Counter(x.split()[0] for x in rr)
    print(w, len(rr), dict(c), rr[0].split()[2], '...', rr[-1].split()[2])
print(len(rows))
