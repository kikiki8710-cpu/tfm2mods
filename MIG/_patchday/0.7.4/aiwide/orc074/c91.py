# -*- coding: utf-8 -*-
"""묶음 91/57/48 공용: 실행기 + 12인자 콜백(rax, rdx) + 피호출 바꿔치기. 원본 호출 = seh20.fn"""
import sys, os, random, collections, struct
pass
import orc073 as O
import seh20 as H
import ctypes as C
from orc073 import s64, MASK
U = MASK
BASE = O.BASE
_pg = O.k32.VirtualAlloc(None, 0x20000, 0x3000, 0x40); _pp = [_pg]
_keep = []; CBERR = []
CB12 = C.CFUNCTYPE(C.c_uint64, *([C.c_uint64] * 12))


def cb(py):
    """py(a1..a12) -> int 또는 (rax, rdx). 파이썬 예외는 CBERR 로."""
    p = (_pp[0] + 15) & ~15; sv = p + 0xC0; _pp[0] = p + 0xD0

    def w(*a):
        try:
            r = py(*a)
        except BaseException as e:
            CBERR.append(e); r = 0
        if isinstance(r, tuple):
            C.memmove(sv, struct.pack('<Q', int(r[1]) & MASK), 8); return int(r[0]) & MASK
        C.memmove(sv, struct.pack('<Q', 0xD1D1D1D1D1D1D1D1), 8)
        return int(r or 0) & MASK
    c = CB12(w); _keep.append(c); tgt = C.cast(c, C.c_void_p).value
    code = bytearray(b'\x48\x83\xec\x68')
    for k in range(8):
        code += b'\x48\x8b\x84\x24' + struct.pack('<I', 0x68 + 0x28 + 8 * k) + b'\x48\x89\x44\x24' + bytes([0x20 + 8 * k])
    code += b'\x48\xb8' + struct.pack('<Q', tgt) + b'\xff\xd0'
    code += b'\x48\x8b\x15'; code += struct.pack('<i', sv - (p + len(code) + 4))
    code += b'\x48\x83\xc4\x68\xc3'
    assert len(code) < 0xC0
    C.memmove(p, bytes(code), len(code))
    return p


def redirect(rva, py):
    a = cb(py); O.patch(rva, b'\x48\xb8' + struct.pack('<Q', a) + b'\xff\xe0')


def hsh(*a):
    h = 0x9E3779B97F4A7C15
    for x in a:
        h = ((h ^ (int(x) & MASK)) * 0xBF58476D1CE4E5B9) & MASK
        h ^= h >> 29
        h = (h * 0x94D049BB133111EB) & MASK
        h ^= h >> 32
    return h


def body(A, data, vt):
    """Box<dyn Effect> 의 본체 = data + ((align-1)&~0xf) + 0x10"""
    return data + ((A.gq(vt + 0x10) - 1) & ~0xf & MASK) + 0x10


def ad(a, b):
    return a - b if a >= b else b - a


def d2(ax, ay, bx, by):
    return (ad(ax, bx) ** 2 + ad(ay, by) ** 2) & U


def tdiv(a, b):
    """부호 있는 0쪽 버림"""
    q = abs(a) // abs(b)
    return q if (a < 0) == (b < 0) else -q


def bump(A, size):
    b = A.alloc(0x30); d = A.alloc(size); f = A.alloc(0x40)
    A.q(b + 0x10, f); A.q(f, d); A.q(f + 0x20, d + size)
    return b


def run(rva, gen, call, impl, branches, mutants, size=1 << 20, ncase=5000, verbose=5):
    """gen(A,R)->case · impl(A,case,m,B)->비교값(입력은 읽기만) · call(A,case)->비교값. m=변이 이름('' = 원형)."""
    av_args = [a for a in sys.argv[1:] if a.isdigit()]
    n = int(av_args[0]) if av_args else ncase
    seed = int(av_args[1]) if len(av_args) > 1 else 1
    R = random.Random(seed); A = O.Arena(size)
    B = collections.Counter(); av = 0; mism = 0; pan = 0
    killed = collections.Counter(); outs = collections.Counter(); avrip = collections.Counter()
    for k in range(n):
        A.reset(); O.reset()
        case = gen(A, R)
        B1 = collections.Counter()
        pre = impl(A, case, '', B1)
        mv = {}
        for m in mutants:
            if killed[m] < 3:
                try:
                    mv[m] = impl(A, case, m, collections.Counter())
                except Exception as e:
                    mv[m] = 'EXC ' + type(e).__name__
        O.reset()
        try:
            got = call(A, case)
        except O.AV as e:
            av += 1; avrip[str(e)] += 1; CBERR.clear(); continue
        except O.Panic as e:
            got = 'PANIC'; pan += 1
        if CBERR:
            raise CBERR[0]
        B.update(B1)
        if got != pre:
            mism += 1
            if mism <= verbose:
                print('MISM', k, 'got', got, 'mine', pre, case.get('note', ''), dict(B1))
        for m, v in mv.items():
            if v != got:
                killed[m] += 1
        outs[str(got)[:24]] += 1
    miss = {b: B[b] for b in branches if B[b] < 20}
    print('갈래:', dict(B))
    print('출력 분포(위 6):', outs.most_common(6))
    print('변이(잡은 케이스 수, 3에서 멈춤):', {m: killed[m] for m in mutants})
    surv = [m for m in mutants if not killed[m]]
    if miss:
        print('20회 미만 갈래:', miss)
    print('AV %d/%d %s PANIC %d  변이 %d/%d 잡음 살아남음=%s' % (av, n, dict(avrip.most_common(3)), pan, len(mutants) - len(surv), len(mutants), surv))
    ok = not mism and not miss and not surv
    print('%s %s cases=%d branches=%d/%d av=%d mutants=%d/%d mism=%d' % ('OK' if ok else 'NG', rva, n - av, len(branches) - len(miss), len(branches), av, len(mutants) - len(surv), len(mutants), mism))
