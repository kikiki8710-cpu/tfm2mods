# -*- coding: utf-8 -*-
r"""명세 2,015함수가 직접 부르는 「명세 밖」 함수의 0.7.3↔0.7.4 대조 (읽기 전용 · 2026-11-25)
짝은 호출 자리로 정한다: 짝 함수 안에서 정렬로 같은 call 명령의 대상끼리. 비교 = 레지스터·즉치·변위까지(rip 변위·절대 주소만 지움)."""
import sys, os, re, json, csv, collections, difflib
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'detail_tactics', 're', 'tools'))
from h import *      # noqa
HERE = os.path.dirname(os.path.abspath(__file__))
PM = {int(k, 16): int(v, 16) for k, v in json.load(open(os.path.join(HERE, 'pairs.json'))).items()}
spec = {int(r['rva_0.7.3'], 16): r for r in csv.DictReader(open(os.path.join(HERE, 'spec_final.csv'), encoding='utf-8-sig'))}
LEAF = {}


def body(v, a):
    f = fn(v, a)
    if f and f[0] == a:
        return rows(v, a, f[1])
    return None if f else rows(v, a, a + 0x200)[:60]


def calls(l):
    return [(i, x.operands[0].imm - A.BASE) for i, x in enumerate(l) if x.mnemonic in ('call', 'jmp') and x.operands and x.operands[0].type == X86_OP_IMM]


votes = collections.defaultdict(collections.Counter); users = collections.defaultdict(set)
for o in spec:
    n = PM.get(o)
    if n is None or fn('o', o) is None or fn('n', n) is None: continue
    a, b = rows('o', *fn('o', o)), rows('n', *fn('n', n))
    fo, fnn = fn('o', o), fn('n', n)
    if [x.mnemonic for x in a] == [x.mnemonic for x in b]:
        pr = list(zip(a, b))
    else:
        pr = []
        for t, i1, i2, j1, j2 in difflib.SequenceMatcher(None, [x.mnemonic for x in a], [x.mnemonic for x in b], autojunk=False).get_opcodes():
            if t == 'equal' and i2 - i1 >= 8: pr += list(zip(a[i1:i2], b[j1:j2]))
    for x, y in pr:
        if x.mnemonic in ('call', 'jmp') and x.operands and x.operands[0].type == X86_OP_IMM and y.operands and y.operands[0].type == X86_OP_IMM:
            s, t = x.operands[0].imm - A.BASE, y.operands[0].imm - A.BASE
            if fo[0] <= s < fo[1] or s in spec: continue
            votes[s][t] += 1; users[s].add(o)


def norm(l):
    return [x.mnemonic + ' ' + re.sub(r'rip [+-] 0x[0-9a-f]+', 'rip', re.sub(r'0x14[0-9a-f]{7}', 'A', x.op_str)) for x in l if not x.mnemonic.startswith('nop')]


res = collections.Counter(); out = []
for s, c in sorted(votes.items()):
    t, k = c.most_common(1)[0]
    amb = len(c) > 1
    a, b = body('o', s), body('n', t)
    if a is None or b is None:
        res['청크·꼬리'] += 1; continue
    na, nb = norm(a), norm(b)
    if fn('o', s) is None:
        m = min(len(na), len(nb)); e = next((i for i in range(m) if a[i].mnemonic == 'ret' or a[i].mnemonic == 'int3'), m)
        na, nb = na[:e + 1], nb[:e + 1]
    if na == nb:
        res['같음'] += 1; continue
    r = difflib.SequenceMatcher(None, na, nb, autojunk=False).ratio() if len(na) + len(nb) < 12000 else -1
    res['다름'] += 1
    d = [l for l in difflib.unified_diff(na, nb, n=0, lineterm='') if l[:2] not in ('--', '++', '@@')]
    out.append((r, s, t, len(na), len(nb), len(users[s]), amb, d))
print('명세 밖 직접 피호출', len(votes), dict(res))
for r, s, t, x, y, u, amb, d in sorted(out):
    L = [l for (z, l) in locs_in('o', s)[:1]] if fn('o', s) else []
    print('%.3f %x→%x 명령 %d→%d 쓰는 명세함수 %d%s %s | %s' % (r, s, t, x, y, u, ' 투표갈림' if amb else '', L, ' ; '.join(d[:10])[:400]))
