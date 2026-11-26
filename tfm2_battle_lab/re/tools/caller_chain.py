"""호출 사슬 위로: 함수 → (직접 call 호출처의 함수) 를 depth 단계까지. 간접 호출(vtable)은 .rdata 포인터 검색으로 보충."""
import sys, struct
sys.path.insert(0, sys.path[0])
from pe import PE
p = PE(sys.argv[1])
root = int(sys.argv[2], 16)
depth = int(sys.argv[3])
cache = {}
def callers(f):
    if f in cache:
        return cache[f]
    out = {}
    for a, ic in p.call_xrefs(f):
        g = p.func_of(a)
        out.setdefault(g[0] if g else a, []).append(a)
    # 포인터로 저장된 곳(.rdata/.data — vtable 등)
    pv = struct.pack('<Q', p.base + f)
    i = p.d.find(pv); ptrs = []
    while i != -1:
        ptrs.append(p.rva_of_off(i)); i = p.d.find(pv, i + 1)
    cache[f] = (out, ptrs)
    return cache[f]
def walk(f, lv, seen):
    out, ptrs = callers(f)
    sz = p.func_of(f)
    pad = '  ' * lv
    print('%s0x%x size=%s callers=%d ptrrefs=%s' % (pad, f, hex(sz[1] - sz[0]) if sz else '?', len(out), [hex(x) for x in ptrs][:4]))
    if lv >= depth:
        return
    for g in list(out)[:8]:
        if g in seen:
            print('%s  (재귀/중복 0x%x)' % (pad, g)); continue
        walk(g, lv + 1, seen | {g})
walk(root, 0, {root})
