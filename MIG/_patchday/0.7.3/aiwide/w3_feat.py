# python -X utf8 w3_feat.py [old_rva ...] : SHAPE 함수의 '의미 특징' 다중집합(즉치·구조체오프셋·호출지문·상수·Location·비교/분기 종류) 구↔신 차
import sys, re, collections
sys.path.insert(0, r'F:\claude\tfm2mods\MIG\_patchday\0.7.3\aiwide')
import deep as D
rows = []
for line in open(r'F:\claude\tfm2mods\MIG\_patchday\0.7.3\aiwide\deep_all_cls.txt', encoding='utf-8'):
    m = re.match(r'(\S+)\s+(\S+)\s+old ([0-9a-f]+) new ([0-9a-f]+)', line)
    if m and m.group(1).startswith('SHAPE'):
        rows.append(m.groups())
sel = set(sys.argv[1:])
CMPJ = {'ja', 'jae', 'jb', 'jbe', 'jg', 'jge', 'jl', 'jle', 'seta', 'setae', 'setb', 'setbe', 'setg', 'setge', 'setl', 'setle',
        'cmova', 'cmovae', 'cmovb', 'cmovbe', 'cmovg', 'cmovge', 'cmovl', 'cmovle'}
def feats(img, loc, r):
    f = img.owner(int(r, 16))
    c = collections.Counter()
    for x in D.seq(img, loc, f[0], f[1]):
        mn, ops = x[1], x[2]
        if mn in ('ucomiss', 'comiss', 'ucomisd', 'comisd', 'minss', 'maxss', 'mulss', 'divss', 'addss', 'subss', 'sqrtss', 'cvtsi2ss', 'cvttss2si', 'roundss'):
            c[('fop', mn)] += 1
        for o in ops:
            if o[0] == 'i' and mn not in ('sub', 'add') or (o[0] == 'i' and abs(o[1]) not in (8, 0x10, 0x18, 0x20) and mn in ('add', 'sub') and not any(p[0] == 'r' and p[1] in ('rsp', 'rbp') for p in ops)):
                if not any(p[0] == 'r' and p[1] == 'rsp' for p in ops):
                    c[('imm', mn if mn.startswith('cmp') else '', o[1])] += 1
            elif o[0] == 'm' and o[1] == 'rip':
                t = o[2]
                if t[0] == 'LOC': c[('loc', t[1], t[3])] += 1
                elif t[0] == 'DATA': c[('const', t[1][:16] if mn not in ('lea',) else 'lea')] += 1
                elif t[0] in ('FN', 'PFN'): c[('fnref', t[1])] += 1
                elif t[0] == 'JT': c[('jt', t[1])] += 1
                elif t[0] == 'IMP': c[('imp', t[1])] += 1
            elif o[0] == 'm' and o[1] not in ('rsp', 'rbp') and o[4]:
                c[('off', o[4])] += 1
            elif o[0] == 'fn':
                c[('call',) + tuple(o[1:3])] += 1
    return c
for cls, mod, o, n in rows:
    if sel and o not in sel: continue
    a = feats(D.O, D.LO, o); b = feats(D.N, D.LN, n)
    d = [(k, a[k], b[k]) for k in sorted(set(a) | set(b), key=str) if a[k] != b[k]]
    print('#### %s %s old %s new %s  featdiff %d' % (cls, mod, o, n, len(d)))
    for k, x, y in d[:80]:
        print('   %-60s %d -> %d' % (k, x, y))
