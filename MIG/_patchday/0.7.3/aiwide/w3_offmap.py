# python -X utf8 w3_offmap.py : 931쌍에서 같은 자리 명령의 구조체 오프셋(비 rsp/rbp) 구→신 변화 집계
import sys, re, difflib, collections
sys.path.insert(0, r'F:\claude\tfm2mods\MIG\_patchday\0.7.3\aiwide')
import deep as D
rows = []
for line in open(r'F:\claude\tfm2mods\MIG\_patchday\0.7.3\aiwide\deep_all_cls.txt', encoding='utf-8'):
    m = re.match(r'(\S+)\s+(\S+)\s+old ([0-9a-f]+) new ([0-9a-f]+)', line)
    if m: rows.append(m.groups())
mp = collections.defaultdict(collections.Counter)
where = collections.defaultdict(set)
for cls, mod, o, n in rows:
    fo = D.O.owner(int(o, 16)); fn = D.N.owner(int(n, 16))
    a = D.seq(D.O, D.LO, fo[0], fo[1]); b = D.seq(D.N, D.LN, fn[0], fn[1])
    ka = [D.keyof(x, mask_disp=True, mask_fn=True, mask_reg=True) for x in a]
    kb = [D.keyof(x, mask_disp=True, mask_fn=True, mask_reg=True) for x in b]
    sm = difflib.SequenceMatcher(None, ka, kb, autojunk=False)
    for t, i1, i2, j1, j2 in sm.get_opcodes():
        if t != 'equal': continue
        for x, y in zip(a[i1:i2], b[j1:j2]):
            for p, q in zip(x[2], y[2]):
                if p[0] == 'm' and p[1] not in ('rip', 'rsp', 'rbp') and q[0] == 'm' and p[4] != q[4]:
                    mp[p[4]][q[4]] += 1; where[(p[4], q[4])].add(mod)
for k in sorted(mp, key=lambda k: -sum(mp[k].values())):
    if sum(mp[k].values()) < 2: continue
    print('%#x -> %s' % (k, ', '.join('%#x(%d, %s)' % (v, c, '/'.join(sorted(where[(k, v)]))[:80]) for v, c in mp[k].most_common(3))))
