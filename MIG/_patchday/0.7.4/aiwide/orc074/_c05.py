# -*- coding: utf-8 -*-
"""묶음 05 공용: 메모리·비교·변이·갈래 카운터 틀"""
import sys, struct, random, math, collections, inspect, textwrap, ctypes as C
pass
import orc073 as O
MASK = (1 << 64) - 1
s64 = O.s64
BASE = O.BASE

# orc073 의 호출 덩어리는 되감기(unwind) 정보가 없어 원본이 AV/패닉을 내면 프로세스가 죽는다.
# → 스택 인자를 복사해 다시 부르는 덩어리 + RtlAddFunctionTable 로 바꿔 끼운다.
O.k32.RtlAddFunctionTable.argtypes = [C.c_void_p, C.c_uint32, C.c_uint64]


def _thunk(target):
    p = O._ex[0]
    code = bytearray(bytes([0x48, 0x83, 0xEC, 0x78]))                       # sub rsp,0x78
    for i in range(10):
        code += bytes([0x48, 0x8B, 0x84, 0x24]) + struct.pack('<I', 0x78 + 0x28 + 8 * i)
        code += bytes([0x48, 0x89, 0x84, 0x24]) + struct.pack('<I', 0x20 + 8 * i)
    code += bytes([0x48, 0xB8]) + struct.pack('<Q', target) + bytes([0xFF, 0xD0])
    q = p + len(code)
    code += bytes([0x48, 0x89, 0x15]) + bytes(4)
    code += bytes([0x48, 0x83, 0xC4, 0x78, 0xC3])
    assert len(code) <= 0xF0
    sv2 = p + 0x100; ui = p + 0x108; rf = p + 0x118
    code[q - p + 3:q - p + 7] = struct.pack('<i', sv2 - (q + 7))
    C.memmove(p, bytes(code), len(code))
    C.memmove(ui, bytes([1, 4, 1, 0, 4, 0xE2, 0, 0]), 8)
    C.memmove(rf, struct.pack('<III', p - O.EXEC, p - O.EXEC + len(code), ui - O.EXEC), 12)
    O._ex[0] += 0x140
    assert O.k32.RtlAddFunctionTable(rf, 1, O.EXEC)
    return p, sv2


O._thunk = _thunk


def s32(x):
    x &= 0xffffffff
    return x - (1 << 32) if x >> 31 else x


class Mem:
    def __init__(s, size=1 << 20):
        s.size = size
        s.base = O.k32.VirtualAlloc(None, size, 0x3000, 0x04)
        s.buf = (C.c_ubyte * size).from_address(s.base)
        s.p = 64

    def alloc(s, n, align=16):
        s.p = (s.p + align - 1) & ~(align - 1); r = s.p; s.p += n
        assert s.p <= s.size, '메모리 부족'
        return s.base + r

    def reset(s):
        C.memset(s.base, 0, s.p); s.p = 64

    def q(s, a, v): struct.pack_into('<Q', s.buf, a - s.base, int(v) & MASK)
    def d(s, a, v): struct.pack_into('<I', s.buf, a - s.base, int(v) & 0xffffffff)
    def b(s, a, v): s.buf[a - s.base] = int(v) & 0xff
    def put(s, a, data): s.buf[a - s.base:a - s.base + len(data)] = data
    def gq(s, a): return struct.unpack_from('<Q', s.buf, a - s.base)[0]
    def gi(s, a): return struct.unpack_from('<q', s.buf, a - s.base)[0]
    def gd(s, a): return struct.unpack_from('<I', s.buf, a - s.base)[0]
    def gb(s, a): return s.buf[a - s.base]
    def get(s, a, n): return bytes(s.buf[a - s.base:a - s.base + n])


M = Mem()           # 케이스마다 비움
P = Mem(1 << 18)    # 안 비움(가짜 vtable)


class Pan(Exception):
    pass


def H(*a):
    x = 0x9E3779B97F4A7C15
    for v in a:
        x = (x ^ (int(v) & MASK)) * 0xBF58476D1CE4E5B9 & MASK
        x ^= x >> 29
    x = x * 0x94D049BB133111EB & MASK
    return x ^ (x >> 31)


def vtable(slots, size=0x400):
    v = P.alloc(size)
    P.q(v + 8, 8); P.q(v + 16, 8)
    for off, py in slots.items():
        P.q(v + off, py if isinstance(py, int) else O.callback(py))
    return v


def redirect(rva, py):
    O.patch(rva, b'\x48\xb8' + struct.pack('<Q', O.callback(py)) + b'\xff\xe0')


def mutants(func, reps):
    src = textwrap.dedent(inspect.getsource(func)); out = []
    for nm, a, b in reps:
        assert src.count(a) >= 1, ('변이 자리 없음', nm, a)
        g = dict(func.__globals__); exec(src.replace(a, b, 1), g)
        out.append((nm, g[func.__name__]))
    return out


def run(rva, gen, orig, impl, muts, need, n=6000, seed=1, unreach=()):
    """gen(R) -> case · orig(case) -> tuple · impl(case, B) -> tuple"""
    if len(sys.argv) > 1: n = int(sys.argv[1])
    if len(sys.argv) > 2: seed = int(sys.argv[2])
    ms = mutants(impl, muts); hit = [0] * len(ms)
    cnt = collections.Counter(); av = mis = ok = pan = 0; first = []
    for i in range(n):
        R = random.Random(seed * 1000003 + i)
        M.reset(); O.reset()
        c = gen(R)
        loc = collections.Counter()

        def B(k): loc[k] += 1
        try:
            e = orig(c)
        except O.AV:
            av += 1; continue
        except O.Panic:
            e = ('panic',); pan += 1
        try:
            g = impl(c, B)
        except Pan:
            g = ('panic',)
        except O.AV:
            g = ('av',)
        ok += 1
        cnt.update(loc.keys())
        if g != e:
            mis += 1
            if len(first) < 6: first.append((i, e, g, dict(loc)))
        for k, (nm, f) in enumerate(ms):
            if hit[k] >= 5: continue
            try:
                x = f(c, lambda k: None)
            except Pan:
                x = ('panic',)
            except O.AV:
                x = ('av',)
            except (ZeroDivisionError, KeyError, struct.error, IndexError, ValueError):
                x = ('err',)
            if x != e: hit[k] += 1
    for k, v in sorted(cnt.items()): print('  갈래 %-34s %d' % (k, v))
    for (nm, _), h in zip(ms, hit): print('  변이 %-34s %s' % (nm, '잡힘' if h else '**못 잡음**'))
    for f in first: print('  불일치', f)
    low = [k for k in need if cnt[k] < 20]
    if low: print('  부족한 갈래', low)
    if unreach: print('  도달 불가', unreach)
    print('%s %s cases=%d av=%d panic=%d branches=%d/%d mutants=%d/%d mism=%d' % (
        'OK' if not mis and not low else 'NG', rva, ok, av, pan, sum(cnt[k] >= 20 for k in need), len(need),
        sum(h > 0 for h in hit), len(ms), mis))
