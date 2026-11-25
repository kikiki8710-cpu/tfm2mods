# -*- coding: utf-8 -*-
"""둘째 물결 묶음 10·11 공용: seh20 실행기 + 인자 12개 콜백(rax,rdx) + 갈래·변이 실행기 + 월드 조각"""
import sys, random, collections, struct
pass
import orc073 as O
import seh20 as H
import ctypes as C
MASK = (1 << 64) - 1
s64 = O.s64
BAD = []
_keep = []
NCB = 12
CBT = C.CFUNCTYPE(C.c_uint64, *([C.c_uint64] * NCB))


def cb(py):
    """py(a1..a12) -> int 또는 (rax, rdx). 파이썬 예외는 BAD 에 모은다."""
    n = py.__code__.co_argcount
    p = (O._ex[0] + 15) & ~15; sv = p + 0xa0; O._ex[0] = p + 0xb0
    def w(*a):
        try:
            r = py(*a[:n])
        except BaseException as e:
            BAD.append(e); r = 0
        if isinstance(r, tuple):
            C.memmove(sv, struct.pack('<Q', int(r[1]) & MASK), 8); return int(r[0]) & MASK
        C.memmove(sv, b'\0' * 8, 8)
        return int(r or 0) & MASK
    c = CBT(w); _keep.append(c); t = C.cast(c, C.c_void_p).value
    code = bytearray(b'\x48\x81\xec\x68\0\0\0')
    for k in range(NCB - 4):
        code += b'\x48\x8b\x84\x24' + struct.pack('<I', 0x68 + 0x28 + 8 * k) + b'\x48\x89\x44\x24' + bytes([0x20 + 8 * k])
    code += b'\x48\xb8' + struct.pack('<Q', t) + b'\xff\xd0'
    code += b'\x48\x8b\x15'; code += struct.pack('<i', sv - (p + len(code) + 4))
    code += b'\x48\x81\xc4\x68\0\0\0\xc3'
    assert len(code) <= 0xa0, len(code)
    C.memmove(p, bytes(code), len(code))
    return p


_orig = {}


def redirect(rva, py):
    a = cb(py)
    if rva not in _orig:
        _orig[rva] = O.rd(O.BASE + rva, 12)
    O.patch(rva, b'\x48\xb8' + struct.pack('<Q', a) + b'\xff\xe0')


def restore(rva):
    O.patch(rva, _orig[rva])


V = O.Arena(1 << 20)     # 살아남는 vtable 용


def vt(slots, size=0x400):
    v = V.alloc(size)
    V.q(v + 8, 8); V.q(v + 16, 8)
    for off in range(0x18, size, 8):
        V.q(v + off, cb(slots[off]) if off in slots else _trap(off))
    return v


_traps = {}


def _trap(off):
    if off not in _traps:
        def g(a):
            BAD.append(RuntimeError('안 만든 vt 칸 +%#x' % off)); return 0
        _traps[off] = cb(g)
    return _traps[off]


def hsh(*a):
    h = 0x9E3779B97F4A7C15
    for x in a:
        h = ((h ^ (int(x) & MASK)) * 0xBF58476D1CE4E5B9) & MASK
        h ^= h >> 29
        h = (h * 0x94D049BB133111EB) & MASK
        h ^= h >> 32
    return h


def ad(a, b):
    return a - b if a >= b else b - a


def d2(ax, ay, bx, by):
    """u64 절댓값 차 제곱 합(래핑)"""
    dx = ad(ax, bx); dy = ad(ay, by)
    return (dx * dx + dy * dy) & MASK


def tdiv(a, b):
    q = abs(a) // abs(b)
    return q if (a >= 0) == (b >= 0) else -q


class Env:
    """impl 안에서 쓰는 변이·갈래 도구"""
    def __init__(s, m, B):
        s.m = m; s.B = B

    def v(s, key, val, alt):
        return alt if s.m == key else val

    def hit(s, k):
        s.B[k] += 1


def run(rva, gen, call, impl, branches, mutants, size=1 << 20, ncase=5000, verbose=4, kill=3, cap_mut=None):
    """gen(A,R)->case · impl(A,case,E)->값 · call(A,case)->값. E.v(변이이름, 값, 변이값)"""
    av_args = [a for a in sys.argv[1:] if a.isdigit()]
    n = int(av_args[0]) if av_args else ncase
    seed = int(av_args[1]) if len(av_args) > 1 else 1
    R = random.Random(seed); A = O.Arena(size)
    B = collections.Counter(); av = 0; mism = 0; pan = 0
    killed = collections.Counter(); outs = collections.Counter(); avrip = collections.Counter()
    for k in range(n):
        A.reset(); O.reset(); del BAD[:]
        case = gen(A, R)
        B1 = collections.Counter()
        pre = impl(A, case, Env('', B1))
        mv = {}
        for m in mutants:
            if killed[m] < kill:
                try:
                    mv[m] = impl(A, case, Env(m, collections.Counter()))
                except Exception as e:
                    mv[m] = 'EXC ' + type(e).__name__
        del BAD[:]
        try:
            got = call(A, case)
        except O.AV as e:
            av += 1; avrip[str(e)] += 1; continue
        except O.Panic as e:
            got = 'PANIC'; pan += 1
        if BAD:
            raise BAD[0]
        B.update(B1)
        if got != pre:
            mism += 1
            if mism <= verbose:
                print('MISM', k, 'got', got, 'mine', pre, case.get('note', '') if isinstance(case, dict) else '', dict(B1))
        for m, v in mv.items():
            if v != got:
                killed[m] += 1
        outs[str(got)[:30]] += 1
    miss = [b for b in branches if B[b] < 20]
    print('갈래:', dict(sorted(B.items())))
    print('출력 분포(위 8):', outs.most_common(8))
    print('변이(잡은 케이스 수, %d에서 멈춤):' % kill, {m: killed[m] for m in mutants})
    surv = [m for m in mutants if not killed[m]]
    if miss:
        print('20회 미만 갈래:', {b: B[b] for b in miss})
    if av:
        print('AV 자리', avrip.most_common(5))
    print('AV %d/%d  PANIC %d  변이 %d/%d 잡음 살아남음=%s' % (av, n, pan, len(mutants) - len(surv), len(mutants), surv))
    ok = not mism and not miss and not surv and av * 20 <= n
    print('%s %s cases=%d branches=%d/%d mism=%d' % ('OK' if ok else 'NG', rva, n - av, len(branches) - len(miss), len(branches), mism))


_bd = V.alloc(0x40000); _bf = V.alloc(0x40); _bb = V.alloc(0x30)


def bump():
    """bumpalo Bump(케이스마다 되감기): +0x10 = 바닥글(+0 자료 시작, +0x20 = 현재, 아래로)"""
    V.q(_bb + 0x10, _bf); V.q(_bf, _bd); V.q(_bf + 0x20, _bd + 0x40000)
    return _bb
