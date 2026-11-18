# -*- coding: utf-8 -*-
# 재링크 정규화 + 상수값·호출대상·Location 까지 보는 구/신 함수 심층 대조
#   python -X utf8 deep.py <old_rva> <new_rva> [-v]      : 한 쌍 (owner 범위 자동)
#   python -X utf8 deep.py --all [out.txt]              : aidiff 짝 전체(931) 훑기
import sys, os, re, pickle, difflib, collections, hashlib
sys.path.insert(0, r'F:\claude\tfm2mods\MIG')
import aidiff as A
from capstone import Cs, CS_ARCH_X86, CS_MODE_64
from capstone.x86 import X86_OP_MEM, X86_OP_IMM, X86_OP_REG, X86_REG_RIP
T = r'F:\claude\tfm2mods\MIG\_patchday\0.7.3\detail_tactics\re\tools'
O = A.Img(r'F:\claude\tfm2\tfm2_0.7.2\TeamfightManager2.exe')
N = A.Img(r'F:\claude\tfm2\tfm2_0.7.3\TeamfightManager2.exe')
LO = pickle.load(open(T + r'\loc_old.pkl', 'rb'))
LN = pickle.load(open(T + r'\loc_new.pkl', 'rb'))
md = Cs(CS_ARCH_X86, CS_MODE_64); md.detail = True
HI = A.BASE + 0x8000000

def isptr(v):
    return A.BASE <= v < HI

_sk = {}
def fsig(img, r):
    """함수 지문 = (크기, 니모닉 md5). r 이 함수 시작이 아니면 오프셋 포함."""
    f = img.owner(r)
    if not f:
        return ('nofn', )
    k = (id(img), f)
    if k not in _sk:
        mn = [x.mnemonic for x in md.disasm(img.code(f[0], f[1] - f[0]), A.BASE + f[0])]
        _sk[k] = (f[1] - f[0], hashlib.md5(' '.join(mn).encode()).hexdigest()[:10])
    return _sk[k] + (r - f[0],)

def secname(img, r):
    for nm, va, sz, pr in img.secs:
        if va <= r < va + sz:
            return nm
    return None

def isexec(img, r):
    for nm, va, sz, pr in img.secs:
        if va <= r < va + sz:
            return nm == '.text'
    return False

def tval(img, loc, t, size):
    """rip 상대 대상의 '의미값'."""
    L = loc.get(t)
    if L:
        return ('LOC', L[0].split(chr(92))[-1], L[1], L[2])
    if isexec(img, t):
        return ('FN',) + fsig(img, t)
    if secname(img, t) == '.data':
        return ('GLB',)                      # 가변 전역(카운터·once 플래그) — 값 무의미
    b = img.code(t, max(size, 8))
    if len(b) >= 8:
        q = int.from_bytes(b[:8], 'little')
        # IAT 슬롯 = hint/name RVA
        if 0x1000 <= q < 0x8000000 and not isexec(img, q):
            nm = img.code(q + 2, 64).split(b'\0')[0]
            if nm and all(32 < c < 127 for c in nm):
                return ('IMP', nm.decode())
        # 점프 테이블(int32 상대 엔트리)
        v = int.from_bytes(b[:4], 'little', signed=True)
        if v < 0 and isexec(img, t + v):
            f = img.owner(t + v)
            ent = []
            k = 0
            while k < 512:
                w = int.from_bytes(img.code(t + 4 * k, 4), 'little', signed=True)
                if not f or not (f[0] <= t + w < f[1]):
                    break
                ent.append(t + w - f[0]); k += 1
            if ent:
                return ('JT', len(ent), tuple(ent))
        q = int.from_bytes(b[:8], 'little')
        if isptr(q):
            # 데이터 안의 포인터(문자열/vtable) — 대상 바이트 16B 로 비교
            tb = img.code(q - A.BASE, 16)
            if isexec(img, q - A.BASE):
                return ('PFN',) + fsig(img, q - A.BASE)
            return ('PDATA', tb.hex())
    return ('DATA', b[:max(size, 4)].hex())

def seq(img, loc, b, e):
    out = []
    for x in md.disasm(img.code(b, e - b), A.BASE + b):
        ops = []
        for op in x.operands:
            if op.type == X86_OP_REG:
                ops.append(('r', x.reg_name(op.reg)))
            elif op.type == X86_OP_IMM:
                v = op.imm
                if isptr(v):
                    if x.mnemonic.startswith('j') or x.mnemonic == 'call':
                        t = v - A.BASE
                        if b <= t < e:
                            ops.append(('rel', t - b))      # 함수 내부 점프 = 상대 오프셋
                        else:
                            ops.append(('fn',) + fsig(img, t))
                    else:
                        ops.append(('ia', tval(img, loc, v - A.BASE, 8)))
                else:
                    ops.append(('i', v))
            elif op.type == X86_OP_MEM:
                m = op.mem
                if m.base == X86_REG_RIP:
                    t = x.address + x.size + m.disp - A.BASE
                    ops.append(('m', 'rip', tval(img, loc, t, op.size)))
                else:
                    ops.append(('m', x.reg_name(m.base) if m.base else '', x.reg_name(m.index) if m.index else '', m.scale, m.disp, op.size))
        out.append((x.address - A.BASE, x.mnemonic, tuple(ops), x.op_str))
    return out

def keyof(ins, loose_loc=True, mask_disp=False, mask_fn=False, mask_reg=False):
    mn, ops = ins[1], ins[2]
    k = []
    for o in ops:
        if mask_reg and o[0] == 'r':
            k.append(('r', 'R' + str(len(o[1]) if not o[1].startswith('xmm') else 'x')))
        elif mask_reg and o[0] == 'm' and o[1] != 'rip':
            k.append(('m', o[4] if (o[1] not in ('rsp', 'rbp') and not mask_disp) else 'D', o[3], o[5]))
        elif mask_disp and o[0] == 'm' and o[1] != 'rip':
            k.append(('m', o[1], o[2], o[3], o[5]))       # 구조체 오프셋 무시
        elif mask_fn and o[0] == 'fn':
            k.append(('fn',))
        elif mask_fn and o[0] == 'm' and o[1] == 'rip' and o[2][0] in ('FN', 'PFN'):
            k.append(('m', 'FN'))
        elif loose_loc and o[0] == 'm' and o[1] == 'rip' and o[2][0] == 'LOC':
            k.append(('m', 'LOC', o[2][1], o[2][3]))   # 행 번호는 시프트 허용
        elif o[0] == 'm' and o[1] == 'rip' and o[2][0] == 'JT':
            k.append(('m', 'JT', o[2][1]))              # 점프 테이블은 엔트리 수만
        elif o[0] == 'rel':
            k.append(('rel',))                          # 내부 점프는 형태만
        else:
            k.append(o)
    return (mn, tuple(k))

def compare(ob, oe, nb, ne):
    a = seq(O, LO, ob, oe); b = seq(N, LN, nb, ne)
    ka = [keyof(x) for x in a]; kb = [keyof(x) for x in b]
    sm = difflib.SequenceMatcher(None, ka, kb, autojunk=False)
    diffs = []
    for tag, i1, i2, j1, j2 in sm.get_opcodes():
        if tag != 'equal':
            diffs.append((tag, a[i1:i2], b[j1:j2]))
    # 같은 꼴 안에서 Location 행 시프트 집계
    shifts = collections.Counter()
    for tag, i1, i2, j1, j2 in sm.get_opcodes():
        if tag == 'equal':
            for x, y in zip(a[i1:i2], b[j1:j2]):
                for p, q in zip(x[2], y[2]):
                    if p[0] == 'm' and p[1] == 'rip' and p[2][0] == 'LOC':
                        shifts[(p[2][1], q[2][2] - p[2][2])] += 1
    # 내부 점프 상대오프셋이 다른지(구조 동일이면 같아야 함 — 크기가 같을 때만 의미)
    return a, b, diffs, shifts, sm.ratio()

def fmt(ins):
    return '%x  %s %s' % (ins[0], ins[1], ins[3])

def show(ob, nb, verbose):
    fo = O.owner(ob); fn = N.owner(nb)
    a, b, diffs, shifts, r = compare(fo[0], fo[1], fn[0], fn[1])
    print('old %x-%x(%d) new %x-%x(%d) ratio %.4f  diff-blocks %d' % (fo[0], fo[1], len(a), fn[0], fn[1], len(b), r, len(diffs)))
    print('LOC shifts', dict(shifts))
    for tag, xa, xb in diffs[: (999 if verbose else 30)]:
        print('---', tag)
        for x in xa: print('  -', fmt(x), '   ', [o for o in x[2] if o[0] in ('ia', 'fn') or (o[0] == 'm' and o[1] == 'rip')])
        for x in xb: print('  +', fmt(x), '   ', [o for o in x[2] if o[0] in ('ia', 'fn') or (o[0] == 'm' and o[1] == 'rip')])

def run_all(outp):
    M = r'F:\claude\tfm2mods\MIG'
    co = pickle.load(open(M + r'\_aidiff_4b324f3127953a67_8fabeb_v6.pkl', 'rb'))
    cn = pickle.load(open(M + r'\_aidiff_629609b59ba96a91_8fabeb_v6.pkl', 'rb'))
    pairs, gone, added = A.pair(co, cn)
    rows = []
    for ko, (kn, d, n) in sorted(pairs.items()):
        a, b, diffs, shifts, r = compare(ko[0], ko[1], kn[0], kn[1])
        nd = sum(max(len(x), len(y)) for _, x, y in diffs)
        rows.append((nd, ko, kn, co[ko]['top'].split(chr(92))[-1], len(a), len(b), r, diffs, shifts))
    # 등급: shape(오프셋·호출대상 지문 무시) 차이 / 오프셋만 / 호출대상만
    cls = {}
    for row in rows:
        nd, ko, kn = row[0], row[1], row[2]
        if not nd:
            cls[ko] = 'IDENT'; continue
        a = seq(O, LO, ko[0], ko[1]); b = seq(N, LN, kn[0], kn[1])
        def ndiff(**kw):
            ka = [keyof(x, **kw) for x in a]; kb = [keyof(x, **kw) for x in b]
            sm = difflib.SequenceMatcher(None, ka, kb, autojunk=False)
            return sum(max(i2 - i1, j2 - j1) for t, i1, i2, j1, j2 in sm.get_opcodes() if t != 'equal')
        s_all = ndiff(mask_disp=True, mask_fn=True)
        s_d = ndiff(mask_disp=True)
        s_f = ndiff(mask_fn=True)
        if s_all:
            cls[ko] = 'SHAPE(%d)' % s_all
        elif s_d == 0:
            cls[ko] = 'OFFSET-ONLY'
        elif s_f == 0:
            cls[ko] = 'CALLEE-ONLY'
        else:
            cls[ko] = 'OFFSET+CALLEE'
    rows = [r[:3] + (cls[r[1]] + ' ' + r[3],) + r[4:] for r in rows]
    rows.sort(key=lambda x: (not x[3].startswith('SHAPE'), -x[0]))
    with open(outp.replace('.txt', '_cls.txt'), 'w', encoding='utf-8') as f:
        c = collections.Counter(v.split('(')[0] for v in cls.values())
        f.write('%s\n' % dict(c))
        for r in rows:
            if r[0]:
                f.write('%-16s %-26s old %x new %x  n %d->%d nd %d\n' % (r[3].split(' ')[0], r[3].split(' ')[1], r[1][0], r[2][0], r[4], r[5], r[0]))
    with open(outp, 'w', encoding='utf-8') as f:
        f.write('pairs %d gone %d added %d\n' % (len(pairs), len(gone), len(added)))
        f.write('changed(nd>0) %d\n' % sum(1 for x in rows if x[0]))
        for nd, ko, kn, top, la, lb, r, diffs, shifts in rows:
            f.write('%5d  %-22s old %x-%x(%d) new %x-%x(%d) ratio %.4f shifts %s\n' % (nd, top, ko[0], ko[1], la, kn[0], kn[1], lb, r, dict(shifts)))
        f.write('\n\n==== details (nd>0)\n')
        for nd, ko, kn, top, la, lb, r, diffs, shifts in rows:
            if not nd:
                continue
            f.write('\n#### %s old %x new %x nd %d\n' % (top, ko[0], kn[0], nd))
            for tag, xa, xb in diffs[:40]:
                f.write('--- %s\n' % tag)
                for x in xa[:25]: f.write('  - %s   %s\n' % (fmt(x), [o for o in x[2] if o[0] in ('ia', 'fn', 'i') or (o[0] == 'm' and o[1] == 'rip')]))
                for x in xb[:25]: f.write('  + %s   %s\n' % (fmt(x), [o for o in x[2] if o[0] in ('ia', 'fn', 'i') or (o[0] == 'm' and o[1] == 'rip')]))
    print('wrote', outp, 'changed', sum(1 for x in rows if x[0]))

if __name__ == '__main__':
    if sys.argv[1] == '--all':
        run_all(sys.argv[2] if len(sys.argv) > 2 else os.path.join(os.path.dirname(os.path.abspath(__file__)), 'deep_all.txt'))
    else:
        show(int(sys.argv[1], 16), int(sys.argv[2], 16), '-v' in sys.argv)
