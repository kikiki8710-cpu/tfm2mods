from h import *
import difflib, sys
def sig(v, f): return [i.mnemonic for i in dis(v, f)]
lo, hi = int(sys.argv[1], 16), int(sys.argv[2], 16)
for a in sys.argv[3:]:
    o = int(a, 16); so = size('O', o); sgo = sig('O', o)
    res = []
    for x, m in N.fn.items():
        if not (lo <= x < hi): continue
        sn = m.get('size') or 0
        if sn < so * 0.8 or sn > so * 1.25: continue
        sm = difflib.SequenceMatcher(None, sgo, sig('N', x), autojunk=False)
        if sm.real_quick_ratio() < 0.6 or sm.quick_ratio() < 0.6: continue
        res.append((sm.ratio(), x, sn))
    res.sort(reverse=True)
    print(hex(o), so, [(hex(x), s, round(r, 3)) for r, x, s in res[:4]])
