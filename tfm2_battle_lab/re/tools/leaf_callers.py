import sys
sys.path.insert(0, sys.path[0])
from pe import PE
p = PE(sys.argv[1])
def leaf_start(rva):
    o = p.off(rva)
    while not (p.d[o - 1] == 0xcc and p.d[o - 2] == 0xcc):
        o -= 1
    return p.rva_of_off(o)
for probe in [int(x, 16) for x in sys.argv[2:]]:
    s = leaf_start(probe)
    cs = p.call_xrefs(s)
    print('probe 0x%x -> leaf start 0x%x callers %d' % (probe, s, len(cs)))
    seen = {}
    for a, ic in cs:
        f = p.func_of(a)
        k = f[0] if f else 0
        seen.setdefault(k, []).append(a)
    for k, v in seen.items():
        print('   func 0x%x  (%d sites, size %s)' % (k, len(v), hex(p.func_of(v[0])[1] - k) if k else '?'))
