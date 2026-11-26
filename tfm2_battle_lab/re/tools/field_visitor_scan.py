"""필드 식별자 방문자(visit_str) 찾기: .text 에서 8바이트 필드명 조각을 movabs 즉치로 비교하는 곳.
고유 필드 조각이 나오는 leaf 함수 → 그 호출처(next_key_seed 류) → 사슬 위로."""
import sys, struct
sys.path.insert(0, sys.path[0])
from pe import PE
p = PE(sys.argv[1])
_, va, vs, rp, rs = p.sec('.text')
t = p.d[rp:rp + rs]
def leaf_start(rva):
    o = p.off(rva)
    while not (p.d[o - 1] == 0xcc and p.d[o - 2] == 0xcc):
        o -= 1
    return p.rva_of_off(o)
for word in sys.argv[2:]:
    w = word.encode()[:8]
    if len(w) < 8:
        print('skip', word); continue
    imm = w  # little-endian movabs imm64 bytes == the string bytes
    hits = []
    i = t.find(imm)
    while i != -1:
        # movabs r64, imm64 = REX.W(48/49) B8+r imm64 → imm 은 i 에서 시작, opcode 는 i-2..i-1
        if i >= 2 and t[i - 2] in (0x48, 0x49) and 0xb8 <= t[i - 1] <= 0xbf:
            hits.append(va + i - 2)
        i = t.find(imm, i + 1)
    print('%s: movabs %d' % (word, len(hits)))
    for h in hits[:10]:
        f = p.func_of(h)
        start = f[0] if f else leaf_start(h)
        cs = p.call_xrefs(start)
        cf = []
        for a, ic in cs[:6]:
            g = p.func_of(a)
            cf.append(hex(g[0]) if g else hex(a))
        print('   at 0x%x  func 0x%x %s  callers=%s' % (h, start, '(pdata)' if f else '(leaf)', cf))
