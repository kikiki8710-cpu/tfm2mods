# python -X utf8 w3_callee.py <old_rva> <new_rva> : 두 함수의 호출 대상 중 지문(크기·골격)이 짝 안 맞는 것 + 그 대상끼리 심층 대조
import sys, collections
sys.path.insert(0, r'F:\claude\tfm2mods\MIG\_patchday\0.7.3\aiwide')
import deep as D
from capstone.x86 import X86_OP_IMM
def callees(img, r):
    f = img.owner(r)
    out = collections.OrderedDict()
    for x in D.md.disasm(img.code(f[0], f[1] - f[0]), D.A.BASE + f[0]):
        if (x.mnemonic == 'call' or x.mnemonic == 'jmp') and x.operands and x.operands[0].type == X86_OP_IMM:
            t = x.operands[0].imm - D.A.BASE
            if f[0] <= t < f[1]: continue
            g = img.owner(t)
            if g: out.setdefault(g, []).append(x.address - D.A.BASE)
    return out
a = callees(D.O, int(sys.argv[1], 16)); b = callees(D.N, int(sys.argv[2], 16))
sa = {k: D.fsig(D.O, k[0])[:2] for k in a}; sb = {k: D.fsig(D.N, k[0])[:2] for k in b}
oa = [k for k in a if sa[k] not in set(sb.values())]
nb = [k for k in b if sb[k] not in set(sa.values())]
print('old-only callees', [(hex(k[0]), sa[k], [hex(s) for s in a[k]]) for k in oa])
print('new-only callees', [(hex(k[0]), sb[k], [hex(s) for s in b[k]]) for k in nb])
# 크기 근접으로 짝지어 심층 대조
for k in oa:
    best = min(nb, key=lambda q: abs((q[1] - q[0]) - (k[1] - k[0])), default=None)
    if best:
        print('== pair old %x(%d) new %x(%d)' % (k[0], k[1] - k[0], best[0], best[1] - best[0]))
        D.show(k[0], best[0], False)
