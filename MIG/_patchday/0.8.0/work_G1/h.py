# G1(comptest·serpen) 0.8.0b -> 0.8.0 재핀 판정 보조 (0.7.4 work_comptest/h.py + work_serpen/h.py 이식)
import pickle, struct, bisect, capstone, collections, re, os
ROOT = 'F:/claude/tfm2mods'
B = 0x140000000
def load(p):
    d = open(p, 'rb').read(); pe = struct.unpack_from('<I', d, 0x3c)[0]; ns = struct.unpack_from('<H', d, pe + 6)[0]; oh = struct.unpack_from('<H', d, pe + 20)[0]
    secs = []; o = pe + 24 + oh
    for i in range(ns):
        name = d[o:o + 8].rstrip(b'\0'); vs, va, rs, ro = struct.unpack_from('<IIII', d, o + 8); secs.append((name, va, vs, ro, rs)); o += 40
    return d, secs
def rd(img, rva, k):
    d, secs = img
    for name, va, vs, ro, rs in secs:
        if va <= rva < va + vs: return d[ro + rva - va:ro + rva - va + k]
def sec(img, name):
    for s in img[1]:
        if s[0] == name: return s
O = load('F:/claude/tfm2/tfm2_0.8.0b/TeamfightManager2.exe')
N = load('F:/claude/tfm2/tfm2_0.8.0/TeamfightManager2.exe')
PO = pickle.load(open(ROOT + '/_fnidx_080b.pkl', 'rb')); PN = pickle.load(open(ROOT + '/_fnidx_080.pkl', 'rb'))
IO = PO['idx']; IN = PN['idx']
for I in (IO, IN):
    for k, v in I.items():
        if isinstance(v.get('size'), str): v['size'] = int(v['size'])
CO = pickle.load(open(ROOT + '/_cg_080b.pkl', 'rb')); CN = pickle.load(open(ROOT + '/_cg_080.pkl', 'rb'))
SO = sorted(IO); SN = sorted(IN)
cs = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_64)
def owner(S, r): i = bisect.bisect_right(S, r) - 1; return S[i] if i >= 0 else None
def insns(img, start, size): return list(cs.disasm(rd(img, start, size), B + start))
def dis(img, a, n=20, before=0):
    out = []
    for i in cs.disasm(rd(img, a - before, before + n * 15), B + a - before):
        out.append('%x: %-8s %s' % (i.address - B, i.mnemonic, i.op_str))
        if len(out) >= n + before // 3: break
    return '\n'.join(out)
def fdis(img, f, size): return ['%x(+%x): %s %s' % (i.address - B, i.address - B - f, i.mnemonic, i.op_str) for i in insns(img, f, size)]
def calls_in(img, f, size):
    r = []
    for i in insns(img, f, size):
        if i.mnemonic == 'call' and i.op_str.startswith('0x'): r.append((i.address - B, int(i.op_str, 16) - B))
    return r
def findall(img, pat, secname=b'.text'):
    d, secs = img; s = sec(img, secname); _, va, vs, ro, rs = s
    blob = d[ro:ro + min(vs, rs)]; r = []; i = blob.find(pat)
    while i >= 0: r.append(va + i); i = blob.find(pat, i + 1)
    return r
def callers(C, f): return C['caller'].get(f, [])
def callees(C, f): return C['callee'].get(f, [])
def build_gm():
    GM = {}
    for rva, f in IO.items():
        c = PN['by_skel'].get(f['skel'], [])
        if len(c) == 1: GM[rva] = c[0]; continue
        if len(c) == 0:
            hh = PN['by_head'].get(f['head'], [])
            if len(hh) == 1: GM[rva] = hh[0]
            continue
        same = [x for x in c if IN[x]['size'] == f['size']]
        if len(same) == 1: GM[rva] = same[0]
    return GM
_gp = 'F:/claude/tfm2mods/MIG/_patchday/0.8.0/work_G1/gm.pkl'
if os.path.exists(_gp): GM = pickle.load(open(_gp, 'rb'))
else: GM = build_gm(); pickle.dump(GM, open(_gp, 'wb'))
GMR = collections.defaultdict(list)
for k, v in GM.items(): GMR[v].append(k)
def cand(f, top=6):
    """콜러·콜리 GM 사상 투표로 신 함수 후보"""
    v = collections.Counter()
    for c in callers(CO, f):
        if c in GM:
            for x in callees(CN, GM[c]): v[x] += 1
    for g in callees(CO, f):
        if g in GM:
            for x in callers(CN, GM[g]): v[x] += 1
    nr = len(callers(CO, f)); ne = len(callees(CO, f))
    out = []
    for x, n in v.most_common(top):
        out.append((hex(x), n, IN[x]['size'] if x in IN else None, len(callers(CN, x)), len(callees(CN, x))))
    return (nr, ne, IO[f]['size'] if f in IO else None), out
def riprefs(img, target, secname=b'.text'):
    d, secs = img; s = sec(img, secname); _, va, vs, ro, rs = s; blob = d[ro:ro + min(vs, rs)]; out = []
    for m in re.finditer(rb'[\x48\x4c][\x8d\x8b\x89\x3b\x39]([\x05\x0d\x15\x1d\x25\x2d\x35\x3d])', blob):
        i = m.start(); end = va + i + 7
        disp = struct.unpack_from('<i', blob, i + 3)[0]
        if end + disp == target: out.append(va + i)
    return out
def strs(img, f, size):
    out = []
    for i in insns(img, f, size):
        m = re.search(r'\[rip \+ (0x[0-9a-f]+)\]', i.op_str)
        if m:
            t = i.address + i.size + int(m.group(1), 16) - B
            b = rd(img, t, 48) or b''
            s = b.split(b'\0')[0]
            if len(s) >= 4 and all(32 <= c < 127 for c in s[:min(len(s), 20)]): out.append(s[:40].decode('latin1'))
    return out
def e8fast(img, tgt):
    import numpy as np
    s = sec(img, b'.text'); _, va, vs, ro, rs = s; blob = img[0][ro:ro + min(vs, rs)]
    a = np.frombuffer(blob, dtype=np.uint8)
    idx = np.nonzero(a[:-4] == 0xe8)[0]
    rel = (a[idx + 1].astype(np.int64) | (a[idx + 2].astype(np.int64) << 8) | (a[idx + 3].astype(np.int64) << 16) | (a[idx + 4].astype(np.int64) << 24))
    rel = np.where(rel >= 2 ** 31, rel - 2 ** 32, rel)
    hit = idx[(va + idx + 5 + rel) == tgt]
    return [int(va + h) for h in hit]
def ncallees(img, f, I): return [t for s, t in calls_in(img, f, I[f]['size'])]
def prof(o_fn, n_fn):
    co = ncallees(O, o_fn, IO); cn = ncallees(N, n_fn, IN)
    mo = collections.Counter(GM[x] for x in co if x in GM); mn = collections.Counter(cn)
    inter = sum((mo & mn).values())
    so = collections.Counter(strs(O, o_fn, IO[o_fn]['size'])); sn = collections.Counter(strs(N, n_fn, IN[n_fn]['size']))
    return dict(osz=IO[o_fn]['size'], nsz=IN[n_fn]['size'], nco=len(co), ncn=len(cn), mapped=sum(mo.values()), inter=inter,
                s_o=sum(so.values()), s_n=sum(sn.values()), s_int=sum((so & sn).values()),
                cr_o=len(callers(CO, o_fn)), cr_n=len(callers(CN, n_fn)))
def mnem_seq(img, f, I): return [i.mnemonic for i in insns(img, f, I[f]['size'])]
def align(o_fn, n_fn):
    import difflib
    a = mnem_seq(O, o_fn, IO); b = mnem_seq(N, n_fn, IN)
    return difflib.SequenceMatcher(None, a, b, autojunk=False).ratio()
