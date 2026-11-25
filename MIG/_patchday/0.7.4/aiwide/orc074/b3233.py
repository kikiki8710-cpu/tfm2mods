# -*- coding: utf-8 -*-
"""묶음 32·33 시험 공용: seh20 호출(AV·패닉에서 되돌아옴) + 인자 8개 콜백(rdx 반환 지원) + 실행기(갈래·변이)."""
import sys, random, collections, struct, math
pass
import orc073 as O
import seh20 as H
import ctypes as C

U = O.MASK
s64 = O.s64

_pg = O.k32.VirtualAlloc(None, 0x40000, 0x3000, 0x40)
_pp = [_pg]
CBERR = []
_keep = []
CB8 = C.CFUNCTYPE(C.c_uint64, *([C.c_uint64] * 8))


def _put(code):
    p = _pp[0]
    C.memmove(p, bytes(code), len(code))
    _pp[0] = (p + len(code) + 15) & ~15
    return p


def cb(py):
    """인자 8개 콜백 주소. py(a1..a8) -> int 또는 (rax, rdx)."""
    sv = _put(b'\0' * 16)

    def w(*a):
        try:
            r = py(*a)
        except BaseException as e:
            CBERR.append(e); r = 0
        if isinstance(r, tuple):
            C.memmove(sv, struct.pack('<Q', int(r[1]) & U), 8); return int(r[0]) & U
        C.memmove(sv, struct.pack('<Q', 0), 8)
        return int(r or 0) & U
    c = CB8(w); _keep.append(c); t = C.cast(c, C.c_void_p).value
    code = bytearray(b'\x48\x83\xec\x48')
    for k in range(4):
        code += b'\x48\x8b\x84\x24' + struct.pack('<I', 0x48 + 0x28 + 8 * k) + b'\x48\x89\x44\x24' + bytes([0x20 + 8 * k])
    code += b'\x48\xb8' + struct.pack('<Q', t) + b'\xff\xd0'
    code += b'\x48\xba' + struct.pack('<Q', sv) + b'\x48\x8b\x12'      # mov rdx, sv; mov rdx,[rdx]
    code += b'\x48\x83\xc4\x48\xc3'
    return _put(code)


def redirect(rva, py):
    """피호출 진입부를 파이썬으로 돌린다."""
    a = cb(py)
    O.patch(rva, b'\x48\xb8' + struct.pack('<Q', a) + b'\xff\xe0')


def vtable(A, slots, size=0x400):
    v = A.alloc(size)
    for off, py in slots.items():
        A.q(v + off, py if isinstance(py, int) else cb(py))
    return v


def call(rva, *a):
    CBERR.clear()
    r = H.fn(rva)(*a)
    if CBERR:
        raise CBERR[0]
    return r


def hsh(*a):
    h = 0x9E3779B97F4A7C15
    for x in a:
        h = ((h ^ (int(x) & U)) * 0xBF58476D1CE4E5B9) & U
        h ^= h >> 29
        h = (h * 0x94D049BB133111EB) & U
        h ^= h >> 32
    return h


def absdiff(a, b):
    a &= U; b &= U
    return a - b if a >= b else b - a


def d2(ax, ay, bx, by):
    dx = absdiff(ax, bx); dy = absdiff(ay, by)
    return (dx * dx + dy * dy) & U


def isqrt(v):
    return math.isqrt(v & U)


def pick(R, *vals):
    return vals[R.randrange(len(vals))]


def run(rva, gen, callf, impl, branches, mutants, ncase=5000, size=1 << 20, verbose=6, minhit=20):
    """gen(A,R)->case · callf(A,case)->비교값 · impl(A,case,m,B)->비교값(원본보다 먼저, 읽기만)."""
    av_args = [a for a in sys.argv[1:] if a.isdigit()]
    n = int(av_args[0]) if av_args else ncase
    seed = int(av_args[1]) if len(av_args) > 1 else 1
    R = random.Random(seed); A = O.Arena(size)
    B = collections.Counter(); av = 0; mism = 0; pan = 0
    killed = collections.Counter(); outs = collections.Counter()
    for k in range(n):
        A.reset(); O.reset()
        case = gen(A, R)
        B1 = collections.Counter()
        try:
            pre = impl(A, case, '', B1)
        except O.Panic:
            pre = 'PANIC'
        mv = {}
        for m in mutants:
            if killed[m] < 3:
                try:
                    mv[m] = impl(A, case, m, collections.Counter())
                except O.Panic:
                    mv[m] = 'PANIC'
                except Exception as e:
                    mv[m] = 'EXC ' + type(e).__name__
        try:
            got = callf(A, case)
        except O.AV:
            av += 1; continue
        except O.Panic:
            got = 'PANIC'; pan += 1
        B.update(B1)
        if got != pre:
            mism += 1
            if mism <= verbose:
                print('MISM', k, 'got', got, 'mine', pre, case.get('note', ''), dict(B1))
        for m, v in mv.items():
            if v != got:
                killed[m] += 1
        outs[str(got)[:30]] += 1
    miss = [b for b in branches if B[b] < minhit]
    print('갈래:', dict(sorted(B.items())))
    print('출력 분포(위 6):', outs.most_common(6))
    surv = [m for m in mutants if not killed[m]]
    if miss:
        print('20회 미만 갈래:', {b: B[b] for b in miss})
    print('AV %d/%d (%.2f%%)  PANIC %d  변이 %d/%d 살아남음=%s' % (av, n, 100.0 * av / max(n, 1), pan, len(mutants) - len(surv), len(mutants), surv))
    ok = not mism and not miss and not surv
    print('%s %s cases=%d branches=%d/%d mism=%d' % ('OK' if ok else 'NG', rva, n - av, len(branches) - len(miss), len(branches), mism))
    return mism


def panic_if(c):
    if c:
        raise O.Panic('spec')
