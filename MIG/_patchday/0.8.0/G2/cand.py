from h import *
import pickle, difflib, sys
FN = pickle.load(open('map.pkl', 'rb'))['fn']
def sig(v, f):
    return [i.mnemonic for i in dis(v, f)]
def cand(o):
    so = size('O', o); sgo = sig('O', o)
    res = {}
    for c in callers('O', o):
        nc = FN.get(c)
        if not nc: continue
        # position index of call in old caller
        for x in callees('N', nc):
            if x in res: continue
            sn = size('N', x)
            if not sn or not so or sn < so * 0.5 or sn > so * 2: continue
            r = difflib.SequenceMatcher(None, sgo, sig('N', x), autojunk=False).ratio()
            res[x] = r
    best = sorted(res.items(), key=lambda t: -t[1])[:4]
    print(hex(o), so, 'callers', len(callers('O', o)), [(hex(a), size('N', a), round(r, 3)) for a, r in best])
for a in sys.argv[1:]:
    cand(int(a, 16))
