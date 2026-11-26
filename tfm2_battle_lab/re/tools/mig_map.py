"""버전 간 주소 대응(함수·vtable·전역·함수 중간) — 짝 함수의 명령을 나란히 놓고 rip/분기 대상을 투표한다.
사용: python mig_map.py <구exe> <구pkl> <신exe> <신pkl> <출력.pkl>
 출력 = {'fn': {구 함수: 신 함수}, 'ref': {구 RVA: {신 RVA: 표수}}}
"""
import sys, pickle, collections, re, time
sys.path.insert(0, 'F:/claude/tfm2mods/MIG')
from repin import Img
import capstone
from capstone.x86 import X86_OP_IMM, X86_OP_MEM, X86_REG_RIP

md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_64)
md.detail = True


def ins(img, f, cache={}):
    k = (id(img), f)
    if k in cache: return cache[k]
    sz = img.fn[f]['size']
    out = []
    b = img.read(f, sz) or b''
    for i in md.disasm(b, f):
        refs = []
        for o in i.operands:
            if o.type == X86_OP_MEM and o.mem.base == X86_REG_RIP: refs.append(i.address + i.size + o.mem.disp)
            elif o.type == X86_OP_IMM and (i.group(capstone.CS_GRP_CALL) or i.group(capstone.CS_GRP_JUMP)): refs.append(o.imm)
        t = i.mnemonic + ' ' + i.op_str
        if refs: t = re.sub(r'0x[0-9a-f]+|\b\d+\b', '#', t)
        out.append((i.address, t, refs))
    cache[k] = out
    return out


def main(oe, op, ne, np_, outp):
    O, N = Img(oe, op), Img(ne, np_)
    t0 = time.time()
    M = {}
    for r, f in O.fn.items():
        c = N.by_skel.get(f['skel'], [])
        o = O.by_skel.get(f['skel'], [])
        if len(c) == 1 and len(o) == 1: M[r] = c[0]
    print('유일 짝', len(M), flush=True)
    ref = collections.defaultdict(collections.Counter)
    done = set()
    work = list(M.items())
    rnd = 0
    while work and rnd < 12:
        rnd += 1
        newv = collections.defaultdict(collections.Counter)
        for a, b in work:
            done.add(a)
            x, y = ins(O, a), ins(N, b)
            if len(x) != len(y): continue
            if sum(p[1].split(' ')[0] != q[1].split(' ')[0] for p, q in zip(x, y)) > max(2, len(x) // 50): continue
            for p, q in zip(x, y):
                if len(p[2]) == len(q[2]):
                    for s, t in zip(p[2], q[2]):
                        if a <= s < a + O.fn[a]['size']: continue
                        ref[s][t] += 1
                        if s in O.fn and t in N.fn: newv[s][t] += 1
        work = []
        for s, c in ref.items():
            if s in O.fn and s not in done:
                (t, n), = c.most_common(1)
                if t in N.fn and n >= sum(c.values()) * 0.8 and O.fn[s]['skel'] == N.fn[t]['skel']:
                    M.setdefault(s, t); work.append((s, M[s]))
                elif t in N.fn and n >= sum(c.values()) * 0.8 and s not in M:
                    M[s] = t; done.add(s)  # 내용은 바뀜 — 짝만 기록
        print('회차', rnd, '짝', len(M), '다음', len(work), '%.0fs' % (time.time() - t0), flush=True)
    pickle.dump({'fn': M, 'ref': {k: dict(v) for k, v in ref.items()}}, open(outp, 'wb'))


if __name__ == '__main__':
    main(*sys.argv[1:6])
