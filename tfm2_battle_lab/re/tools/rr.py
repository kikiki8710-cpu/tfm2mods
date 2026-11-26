import sys, os
sys.path.insert(0, r'F:/claude/tfm2mods/tfm2_battle_lab/re/tools')
import numpy as np
from pe import PE
EXE = r'C:/Program Files (x86)/Steam/steamapps/common/Teamfight Manager2/TeamfightManager2.exe'
CACHE = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'riprefs.npz')
p = PE(EXE)
_, va, vs, rp, rs = p.sec('.text')
if not os.path.exists(CACHE):
    t = np.frombuffer(p.d[rp:rp + rs], dtype=np.uint8)
    n = len(t) - 4
    i32 = np.frombuffer(p.d[rp:rp + rs], dtype=np.uint8)
    w = np.lib.stride_tricks.sliding_window_view(t, 4)[:n].copy().view('<i4').reshape(-1).astype(np.int64)
    tg = (va + np.arange(n, dtype=np.int64) + 4 + w).astype(np.int64)
    # 데이터 범위(.rdata/.data)만 남겨 크기 축소
    lo = min(s[1] for s in p.secs if s[0] != '.text'); hi = max(s[1] + s[2] for s in p.secs)
    m = (tg >= lo) & (tg < hi)
    src = np.nonzero(m)[0].astype(np.int64) + va
    tg = tg[m]
    o = np.argsort(tg, kind='stable')
    np.savez(CACHE, tg=tg[o], src=src[o])
z = np.load(CACHE)
TG = z['tg']; SRC = z['src']
def refs(c):
    lo = np.searchsorted(TG, c); hi = np.searchsorted(TG, c, side='right')
    return [int(x) for x in SRC[lo:hi]]
def refs_range(a, b):
    lo = np.searchsorted(TG, a); hi = np.searchsorted(TG, b)
    return [(int(TG[k]), int(SRC[k])) for k in range(lo, hi)]
