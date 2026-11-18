# python -X utf8 w1_locs.py : ai_utils.rs Location 행 집합 대조 + EDITED 함수 lmods
import sys, pickle, collections
sys.path.insert(0, r'F:\claude\tfm2mods\MIG')
T = r'F:\claude\tfm2mods\MIG\_patchday\0.7.3\detail_tactics\re\tools'
lo = pickle.load(open(T + r'\loc_old.pkl', 'rb'))
ln = pickle.load(open(T + r'\loc_new.pkl', 'rb'))
def files(loc):
    c = collections.Counter(v[0] for v in loc.values())
    return c
def lines(loc, key):
    s = collections.defaultdict(list)
    for a, (f, l, c) in loc.items():
        if f.endswith(key):
            s[(l, c)].append(a)
    return s
key = sys.argv[1] if len(sys.argv) > 1 else 'ai_utils.rs'
so, sn = lines(lo, key), lines(ln, key)
fo = sorted(set(v[0] for v in lo.values() if v[0].endswith(key)))
fn = sorted(set(v[0] for v in ln.values() if v[0].endswith(key)))
print('files old', fo); print('files new', fn)
print('old n', len(so), 'new n', len(sn))
LO = sorted(so); LN = sorted(sn)
print('old lines', [l for l in LO])
print('new lines', [l for l in LN])
# 행 매핑: 같은 순서 위치로 짝(개수 같으면)
if len(LO) == len(LN):
    for a, b in zip(LO, LN):
        print('%s -> %s  d=%+d  cnt %d->%d' % (a, b, b[0] - a[0], len(so[a]), len(sn[b])))
