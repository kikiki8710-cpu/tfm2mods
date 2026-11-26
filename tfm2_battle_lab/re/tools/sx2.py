import sys, os, struct
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from rr import p, refs, refs_range
needle = sys.argv[1].encode('utf-8')
mx = int(sys.argv[2]) if len(sys.argv) > 2 else 10
i = p.d.find(needle); hits = 0
while i != -1 and hits < mx:
    r = p.rva_of_off(i)
    print('str @rva %s : %r' % (hex(r) if r else None, p.d[max(0,i-8):i+len(needle)+16]))
    if r:
        # 직접 참조(문자열 시작 부근 -64..0)
        for tg, s in refs_range(r - 64, r + 1):
            f = p.func_of(s)
            print('   direct ref 0x%x (str%+d) at ~0x%x func %s' % (tg, tg - r, s - 3, hex(f[0]) if f else '?'))
        # &str 디스크립터(ptr==base+r..)
        for k in range(r - 64, r + 1):
            pv = struct.pack('<Q', p.base + k)
            j = p.d.find(pv)
            while j != -1:
                dr = p.rva_of_off(j)
                ln = struct.unpack_from('<Q', p.d, j + 8)[0]
                print('   descr @0x%x -> 0x%x len %d' % (dr, k, ln))
                for s in refs(dr):
                    f = p.func_of(s)
                    print('      ref at ~0x%x func %s' % (s - 3, hex(f[0]) if f else '?'))
                j = p.d.find(pv, j + 1)
    hits += 1
    i = p.d.find(needle, i + 1)
