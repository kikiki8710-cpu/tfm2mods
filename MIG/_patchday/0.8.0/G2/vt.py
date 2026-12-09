"""vtable 대조: python vt.py <구 vt rva> [<신 후보>] [슬롯 수] — 구 슬롯을 mig_map fn 으로 사영해 신 .rdata 에서 투표"""
import sys, pickle, struct, collections
from h import *
P = pickle.load(open('map.pkl', 'rb')); FN = P['fn']
def slots(v, a, n):
    I = img(v); out = []
    for k in range(n):
        q = I.read(a + 8 * k, 8)
        x = struct.unpack('<Q', q)[0] if q else 0
        out.append(x - IB if IB <= x < IB + 0x7000000 else None)
    return out
def vote(a, n=40):
    os_ = slots('O', a, n)
    sec = [s for s in N.secs if s[0] == '.rdata'][0]
    nm, va, vsz, rr, rs = sec
    blob = N.raw[rr:rr + rs]
    votes = collections.Counter()
    for k, s in enumerate(os_):
        if s is None or s not in FN: continue
        pat = struct.pack('<Q', IB + FN[s]); j = 0
        while True:
            j = blob.find(pat, j)
            if j < 0: break
            if j % 8 == 0: votes[va + j - 8 * k] += 1
            j += 8
    return os_, votes
if __name__ == '__main__':
    a = int(sys.argv[1], 16); n = int(sys.argv[3]) if len(sys.argv) > 3 else 40
    os_, votes = vote(a, n)
    print('mapped', sum(1 for s in os_ if s in FN), 'of', n, 'top', [(hex(x), c) for x, c in votes.most_common(4)])
    cand = int(sys.argv[2], 16) if len(sys.argv) > 2 and sys.argv[2] != '-' else (votes.most_common(1)[0][0] if votes else None)
    if cand:
        ns = slots('N', cand, n)
        same = sum(1 for o, x in zip(os_, ns) if o in FN and FN[o] == x)
        print('cand', hex(cand), 'slots agree', same)
        for k, (o, x) in enumerate(zip(os_, ns)):
            print('  +0x%03x %-10s %-10s %s %s' % (8 * k, hex(o) if o else o, hex(x) if x else x, 'OK' if (o in FN and FN[o] == x) else ('?' if o not in FN else 'XX'), (size('O', o), size('N', x)) if o and x else ''))
