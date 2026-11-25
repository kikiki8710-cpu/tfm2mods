# -*- coding: utf-8 -*-
"""묶음 36 시험 공용: 예외(접근 위반·패닉 ud2·0 나눗셈)를 되감기 없이 되돌아오는 호출 덩어리 + 인자 8개 콜백.
orc073.fn 은 정리 처리기가 있는 함수(__wind)에서 예외가 나면 프로세스가 죽으므로(되감기 정보 없음) 여기서는 벡터 예외 처리기로 저장해 둔 자리로 바로 돌아온다.
"""
import sys
pass
import orc073 as O
import ctypes as C, struct, random

MASK = (1 << 64) - 1
k32 = O.k32
_pg = k32.VirtualAlloc(None, 0x40000, 0x3000, 0x40)
S = _pg                    # +0 rsp · +8 켜짐 · +0x10 코드 · +0x18 rdx · +0x28 예외 주소 · +0x30 복귀 주소
_p = [_pg + 0x100]


def _put(code):
    p = _p[0]
    C.memmove(p, bytes(code), len(code))
    _p[0] = (p + len(code) + 15) & ~15
    return p


def q8(v):
    return struct.pack('<Q', v & MASK)


# 복귀: rsp 는 처리기가 되돌려 둠
_rest = bytearray()
for i in range(10):
    _rest += (b'\x0f\x28' if i + 6 < 8 else b'\x44\x0f\x28') + bytes([0x84 | (((i + 6) & 7) << 3), 0x24]) + struct.pack('<I', 0x70 + 16 * i)
_rest += b'\x48\x81\xc4' + struct.pack('<I', 0x118)
_rest += b'\x41\x5f\x41\x5e\x41\x5d\x41\x5c\x5e\x5f\x5d\x5b\xc3'
_recover = _put(_rest)

_veh = bytearray()
_veh += b'\x48\x8b\x11\x8b\x02\x49\xb8' + q8(S)            # mov rdx,[rcx]; mov eax,[rdx]; mov r8,S
_veh += b'\x49\x83\x78\x08\x00'                              # cmp qword [r8+8],0
_veh += b'\x74'; _j0 = len(_veh); _veh += b'\0'
_oks = []
for c in (0xC0000005, 0xC000001D, 0xC0000094):
    _veh += b'\x3d' + struct.pack('<I', c) + b'\x74'; _oks.append(len(_veh)); _veh += b'\0'
_pass = len(_veh); _veh += b'\x31\xc0\xc3'
_ok = len(_veh)
_veh[_j0] = _pass - _j0 - 1
for o in _oks:
    _veh[o] = _ok - o - 1
_veh += b'\x49\x89\x40\x10\x4c\x8b\x4a\x10\x4d\x89\x48\x28'  # [r8+10]=rax; r9=[rdx+10]; [r8+28]=r9
_veh += b'\x49\xc7\x40\x08\0\0\0\0'                          # [r8+8]=0
_veh += b'\x48\x8b\x51\x08\x4d\x8b\x08\x4c\x89\x8a\x98\0\0\0'  # rdx=[rcx+8]; r9=[r8]; [rdx+98]=r9
_veh += b'\x4d\x8b\x48\x30\x4c\x89\x8a\xf8\0\0\0'            # r9=[r8+30]; [rdx+f8]=r9
_veh += b'\xb8\xff\xff\xff\xff\xc3'
_vehp = _put(_veh)
C.memmove(S + 0x30, q8(_recover), 8)
k32.AddVectoredExceptionHandler.restype = C.c_void_p
k32.AddVectoredExceptionHandler.argtypes = [C.c_ulong, C.c_void_p]
assert k32.AddVectoredExceptionHandler(1, _vehp)


def _mk(target):
    c = bytearray(b'\x53\x55\x57\x56\x41\x54\x41\x55\x41\x56\x41\x57')
    c += b'\x48\x81\xec' + struct.pack('<I', 0x118)
    for i in range(10):
        c += (b'\x0f\x29' if i + 6 < 8 else b'\x44\x0f\x29') + bytes([0x84 | (((i + 6) & 7) << 3), 0x24]) + struct.pack('<I', 0x70 + 16 * i)
    for k in range(10):
        c += b'\x48\x8b\x84\x24' + struct.pack('<I', 0x158 + 0x28 + 8 * k)
        c += b'\x48\x89\x84\x24' + struct.pack('<I', 0x20 + 8 * k)
    c += b'\x48\xb8' + q8(S) + b'\x48\x89\x20\x48\xc7\x40\x08\x01\0\0\0'
    c += b'\x48\xb8' + q8(target) + b'\xff\xd0'
    c += b'\x48\xb9' + q8(S) + b'\x48\x89\x51\x18\x48\xc7\x41\x08\0\0\0\0'
    c += _rest
    return C.CFUNCTYPE(C.c_uint64, *([C.c_uint64] * 14))(_put(c))


_fc = {}


def fn(rva):
    if rva not in _fc:
        _fc[rva] = _mk(O.BASE + rva)
    f = _fc[rva]

    def call(*a):
        a = [int(x) & MASK for x in a] + [0] * (14 - len(a))
        C.memmove(S + 0x10, b'\0' * 8, 8)
        r = f(*a)
        code, rdx = struct.unpack('<QQ', O.rd(S + 0x10, 16))
        if code == 0xC0000005:
            raise O.AV(hex(struct.unpack('<Q', O.rd(S + 0x28, 8))[0] - O.BASE))
        if code:
            raise O.Panic(hex(struct.unpack('<Q', O.rd(S + 0x28, 8))[0] - O.BASE))
        if CBERR:
            raise CBERR.pop()
        return r & MASK, rdx
    return call


CBERR = []
_keep = []
CB8 = C.CFUNCTYPE(C.c_uint64, *([C.c_uint64] * 8))


def cb8(py):
    """인자 8개 콜백(파이썬 예외는 CBERR 에 모아 호출 뒤 다시 올림). rdx = 더럽힘."""
    def w(*a):
        try:
            return int(py(*a) or 0) & MASK
        except BaseException as e:
            CBERR.append(e); return 0
    c = CB8(w); _keep.append(c); t = C.cast(c, C.c_void_p).value
    code = bytearray(b'\x48\x83\xec\x48')
    for k in range(4):
        code += b'\x48\x8b\x84\x24' + struct.pack('<I', 0x48 + 0x28 + 8 * k) + b'\x48\x89\x44\x24' + bytes([0x20 + 8 * k])
    code += b'\x48\xb8' + q8(t) + b'\xff\xd0\x48\x83\xc4\x48\xc3'
    return _put(code)


_orig = {}


def redirect(rva, py):
    a = cb8(py)
    _orig[rva] = O.rd(O.BASE + rva, 12)
    O.patch(rva, b'\x48\xb8' + q8(a) + b'\xff\xe0')


def restore(rva):
    O.patch(rva, _orig[rva])


def hsh(*a):
    """인자의 순수 함수(섞기)"""
    h = 0x9E3779B97F4A7C15
    for x in a:
        h = ((h ^ (int(x) & MASK)) * 0xBF58476D1CE4E5B9) & MASK
        h ^= h >> 29
        h = (h * 0x94D049BB133111EB) & MASK
        h ^= h >> 32
    return h


def bump(A, size):
    """bumpalo Bump: +0x10 = 바닥글(+0 자료 시작, +0x20 = 현재 포인터, 아래로 내려감)"""
    b = A.alloc(0x30); d = A.alloc(size); f = A.alloc(0x40)
    A.q(b + 0x10, f); A.q(f, d); A.q(f + 0x20, d + size)
    return b


class Cnt(dict):
    def hit(s, k):
        s[k] = s.get(k, 0) + 1


class Mis(Exception):
    pass


def run(rva, gen_and_check, branches, muts, cases, seed, minhit=20):
    """gen_and_check(rng, cnt, mut) -> 어긋났으면 설명 글, 아니면 None. cnt=갈래 셈."""
    cnt = Cnt(); rng = random.Random(seed); mism = 0; first = []; av = 0
    for i in range(cases):
        r = gen_and_check(random.Random(rng.getrandbits(64)), cnt, None)
        if r == 'AV':
            av += 1
        elif r:
            mism += 1
            if len(first) < 5:
                first.append((i, r))
    for x in first:
        print('어긋남', x)
    low = [b for b in branches if cnt.get(b, 0) < minhit]
    print('갈래', {b: cnt.get(b, 0) for b in branches}, '모자람' if low else '', low or '')
    ex = [k for k in cnt if k not in branches]
    if ex:
        print('그밖 셈', {k: cnt[k] for k in ex})
    caught = 0; missed = []
    for m in muts:
        rng = random.Random(seed + 1); dummy = Cnt(); hit = 0
        for i in range(min(cases, 3000)):
            r = gen_and_check(random.Random(rng.getrandbits(64)), dummy, m)
            if r and r != 'AV':
                hit = i + 1; break
        if hit:
            caught += 1
        else:
            missed.append(m)
    print('변이 %d/%d' % (caught, len(muts)), '놓침' if missed else '', missed or '')
    print('%s %s cases=%d branches=%d/%d av=%d mutants=%d/%d mism=%d' % ('OK' if not mism and not low and not missed else 'NG', rva, cases, len(branches) - len(low), len(branches), av, caught, len(muts), mism))
    return mism
