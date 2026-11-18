# python -X utf8 w3_regmask.py : SHAPE 함수들을 레지스터·스택오프셋·호출지문까지 가린 꼴로 다시 대조
import sys, re, difflib
sys.path.insert(0, r'F:\claude\tfm2mods\MIG\_patchday\0.7.3\aiwide')
import deep as D
rows = []
for line in open(r'F:\claude\tfm2mods\MIG\_patchday\0.7.3\aiwide\deep_all_cls.txt', encoding='utf-8'):
    m = re.match(r'(\S+)\s+(\S+)\s+old ([0-9a-f]+) new ([0-9a-f]+)', line)
    if m and m.group(1).startswith('SHAPE'):
        rows.append(m.groups())
show = sys.argv[1:]  # 상세 출력할 old rva
for cls, mod, o, n in rows:
    fo = D.O.owner(int(o, 16)); fn = D.N.owner(int(n, 16))
    a = D.seq(D.O, D.LO, fo[0], fo[1]); b = D.seq(D.N, D.LN, fn[0], fn[1])
    ka = [D.keyof(x, mask_reg=True, mask_fn=True) for x in a]
    kb = [D.keyof(x, mask_reg=True, mask_fn=True) for x in b]
    # mov 레지스터-레지스터 는 레지스터 할당 잡음 → 제외
    fa = [i for i, x in enumerate(a) if not (x[1] == 'mov' and all(op[0] == 'r' for op in x[2]))]
    fb = [i for i, x in enumerate(b) if not (x[1] == 'mov' and all(op[0] == 'r' for op in x[2]))]
    sm = difflib.SequenceMatcher(None, [ka[i] for i in fa], [kb[i] for i in fb], autojunk=False)
    ops = [op for op in sm.get_opcodes() if op[0] != 'equal']
    nd = sum(max(i2 - i1, j2 - j1) for t, i1, i2, j1, j2 in ops)
    print('%-11s %-24s %s->%s  regmask-nd %d  ratio %.3f' % (cls, mod, o, n, nd, sm.ratio()))
    if o in show:
        for t, i1, i2, j1, j2 in ops:
            print('  ---', t)
            for i in fa[i1:i2][:30]: print('    - %s' % D.fmt(a[i]), [op for op in a[i][2] if op[0] in ('i', 'ia', 'fn') or (op[0] == 'm' and op[1] == 'rip')])
            for j in fb[j1:j2][:30]: print('    + %s' % D.fmt(b[j]), [op for op in b[j][2] if op[0] in ('i', 'ia', 'fn') or (op[0] == 'm' and op[1] == 'rip')])
