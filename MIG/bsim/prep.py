# BSim 시범 준비물: 두 exe 의 AI 범위 함수 시작(비-chained pdata) + aidiff 짝 정답표
import struct, sys, json, os
sys.path.insert(0, r"C:/tfm2mods/MIG")
import aidiff
sys.stdout.reconfigure(encoding='utf-8')
OLD = sys.argv[1] if len(sys.argv) > 2 else r"C:/Users/jungs/Desktop/claude/tfm2/tfm2_0.6.1/TeamfightManager2.exe"
NEW = sys.argv[2] if len(sys.argv) > 2 else r"C:/Users/jungs/Desktop/claude/tfm2/tfm2_0.6.2/TeamfightManager2.exe"
HERE = os.path.dirname(os.path.abspath(__file__))

def pdata_funcs(path):
    d = open(path, 'rb').read()
    e = struct.unpack_from('<I', d, 0x3c)[0]
    n = struct.unpack_from('<H', d, e + 6)[0]
    opt = e + 24
    ss = opt + struct.unpack_from('<H', d, e + 20)[0]
    secs = []
    for i in range(n):
        o = ss + i * 40
        secs.append(struct.unpack_from('<IIII', d, o + 8))
    def r2o(rva):
        for vs, va, rs, ro in secs:
            if va <= rva < va + max(vs, rs): return rva - va + ro
    exc_rva, exc_sz = struct.unpack_from('<II', d, opt + 112 + 3 * 8)
    o = r2o(exc_rva)
    out = {}
    for i in range(exc_sz // 12):
        b, en, u = struct.unpack_from('<III', d, o + i * 12)
        uo = r2o(u & ~1)
        flags = d[uo] >> 3 if uo is not None else 0
        if flags & 4:      # UNW_FLAG_CHAININFO = 함수 본체가 아닌 분할 청크
            continue
        out.setdefault(b, en)
    return out

_, fo = aidiff.load(OLD, 'game-ai')
_, fn = aidiff.load(NEW, 'game-ai')
pairs, gone, added = aidiff.pair(fo, fn)
truth = {}
for ko, (kn, dd, nn) in pairs.items():
    truth[hex(ko[0])] = {'new': hex(kn[0]), 'verdict': aidiff.verdict(fo[ko], fn[kn])[0] if isinstance(aidiff.verdict(fo[ko], fn[kn]), tuple) else str(aidiff.verdict(fo[ko], fn[kn])),
                         'mod': fo[ko]['top'], 'size': ko[1] - ko[0]}
json.dump({'pairs': truth, 'gone': [hex(k[0]) for k in gone], 'added': [hex(k[0]) for k in added],
           'loc_old': sorted(hex(k[0]) for k in fo), 'loc_new': sorted(hex(k[0]) for k in fn)},
          open(os.path.join(HERE, 'truth.json'), 'w'), indent=0)
for tag, path, f in (('061', OLD, fo), ('062', NEW, fn)):
    ks = sorted(f)
    lo, hi = ks[0][0] - 0x10000, ks[-1][1] + 0x10000
    pf = pdata_funcs(path)
    sel = sorted(s for s in pf if lo <= s < hi)
    open(os.path.join(HERE, 'funcs%s.txt' % tag), 'w').write('\n'.join('%x' % s for s in sel))
    print(tag, 'AI범위', hex(lo), hex(hi), '함수', len(sel), '(Location 보유', len(f), ')')
print('정답 짝', len(pairs), '사라짐', len(gone), '새로', len(added))
import collections
print(collections.Counter(v['verdict'] for v in truth.values()))
