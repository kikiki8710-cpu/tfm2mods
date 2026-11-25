# -*- coding: utf-8 -*-
"""0.7.3 실행 대조 도구: 게임을 켜지 않고 exe 사본을 메모리에 얹어(진입점 실행 안 함) 원본 함수를 직접 부른다.

    import orc073 as O
    f = O.fn(0x11995f0)                 # 원본 함수
    rax, rdx = f(a1, a2, ...)           # 정수 인자(64비트 패턴, 최대 14개). 부호 없는 64비트로 돌려줌
    # 접근 위반 → O.AV 예외 · 패닉(범위 초과·0 나눗셈 등) → O.Panic 예외
    A = O.Arena(1 << 20)                # 작업 메모리
    p = A.alloc(0x700); A.q(p + 0x658, 1234); A.gq(p + 0x658); A.d/.w/.b (쓰기) · A.gd/.gw/.gb (읽기)
    O.vtable(A, {0x40: py_func, ...}, size=0x400)   # 가짜 vtable. py_func(a1..a6) -> int 또는 (rax, rdx)
    O.reset()                            # 스레드 저장소(TLS 캐시)·전역 초기화 — **케이스마다** 부른다(안 부르면 캐시가 옛 값을 돌려준다)
"""
import ctypes as C
import struct, sys, os

EXE = r'F:\claude\tfm2\tfm2_0.7.4\TeamfightManager2.exe'
k32 = C.WinDLL('kernel32', use_last_error=True)
k32.LoadLibraryExW.restype = C.c_void_p; k32.LoadLibraryExW.argtypes = [C.c_wchar_p, C.c_void_p, C.c_uint32]
k32.VirtualProtect.argtypes = [C.c_void_p, C.c_size_t, C.c_uint32, C.POINTER(C.c_uint32)]
k32.VirtualAlloc.restype = C.c_void_p; k32.VirtualAlloc.argtypes = [C.c_void_p, C.c_size_t, C.c_uint32, C.c_uint32]
k32.GetProcAddress.restype = C.c_void_p; k32.GetProcAddress.argtypes = [C.c_void_p, C.c_char_p]
k32.LoadLibraryW.restype = C.c_void_p; k32.LoadLibraryW.argtypes = [C.c_wchar_p]


class AV(Exception):
    pass


class Panic(Exception):
    pass


BASE = k32.LoadLibraryExW(EXE, None, 0x1)
if not BASE:
    raise SystemExit('LoadLibraryExW 실패 %d' % C.get_last_error())
BASE &= ~3


import json as _js
_PM = {int(k, 16): int(v, 16) for k, v in _js.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'pairs.json'))).items()}
USED = {}


def TR(rva):
    """0.7.3 코드 RVA → 0.7.4"""
    if rva >= 0x4000000:
        return rva
    if 0x3f59000 <= rva < 0x3f5d000 and rva not in _PM:
        return rva - 0x7ee0
    n = _PM[rva]
    USED[rva] = n
    return n


def rd(a, n):
    return C.string_at(a, n)


def patch(rva, data):
    return _rawpatch(TR(rva), data)


def _rawpatch(rva, data):
    old = C.c_uint32()
    assert k32.VirtualProtect(BASE + rva, len(data), 0x40, C.byref(old))
    C.memmove(BASE + rva, data, len(data))
    k32.VirtualProtect(BASE + rva, len(data), old.value, C.byref(old))


for l in open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'panics_073.txt')):
    patch(int(l.split()[0], 16), b'\x0f\x0b')          # 패닉 → ud2

# ---- 임포트 채우기(시스템 DLL 만) ----
pe = struct.unpack('<I', rd(BASE + 0x3c, 4))[0]
opt = BASE + pe + 24
imp_rva, imp_sz = struct.unpack('<II', rd(opt + 112 + 8, 8))
tls_rva, tls_sz = struct.unpack('<II', rd(opt + 112 + 9 * 8, 8))
SKIP_DLL = ('steam', 'd3d', 'dxgi', 'opengl', 'xinput', 'ws2', 'crypt32', 'secur32', 'winhttp', 'wininet')
a = BASE + imp_rva
while True:
    ilt, ts, fc, nm, iat = struct.unpack('<IIIII', rd(a, 20))
    if not nm:
        break
    dll = C.string_at(BASE + nm).decode()
    h = None
    if not dll.lower().startswith(SKIP_DLL):
        h = k32.LoadLibraryW(dll)
    if h:
        t = BASE + (ilt or iat); s = BASE + iat; k = 0
        while True:
            v = struct.unpack('<Q', rd(t + 8 * k, 8))[0]
            if not v:
                break
            p = k32.GetProcAddress(h, C.cast(v & 0xffff, C.c_char_p) if v >> 63 else C.string_at(BASE + (v & 0x7fffffff) + 2))
            if p:
                _rawpatch(iat + 8 * k, struct.pack('<Q', p))
            k += 1
    a += 20

# ---- TLS ----
start, end, idxp, cb, zf = struct.unpack('<QQQQI', rd(BASE + tls_rva, 36))
TPL = rd(start, end - start) + b'\0' * zf
TLSBLK = k32.VirtualAlloc(None, len(TPL) + 0x1000, 0x3000, 0x04)
C.memmove(TLSBLK, TPL, len(TPL))
TLSIDX = 1500
ntdll = C.WinDLL('ntdll')


def _teb():
    class TBI(C.Structure):
        _fields_ = [('ExitStatus', C.c_long), ('pad', C.c_long), ('Teb', C.c_void_p), ('r', C.c_void_p * 4)]
    t = TBI(); ntdll.NtQueryInformationThread.argtypes = [C.c_void_p, C.c_int, C.c_void_p, C.c_ulong, C.c_void_p]
    ntdll.NtQueryInformationThread(C.c_void_p(-2 & 0xffffffffffffffff), 0, C.byref(t), C.sizeof(t), None)
    return t.Teb


TEB = _teb()
oldarr = struct.unpack('<Q', rd(TEB + 0x58, 8))[0]
NEWARR = k32.VirtualAlloc(None, 0x8000, 0x3000, 0x04)
if oldarr:
    n_old = 1088
    for nn in (1088, 512, 128, 64):
        try:
            C.memmove(NEWARR, oldarr, nn * 8); break
        except OSError:
            continue
C.memmove(NEWARR + 8 * TLSIDX, struct.pack('<Q', TLSBLK), 8)
C.memmove(TEB + 0x58, struct.pack('<Q', NEWARR), 8)
_rawpatch(idxp - BASE, struct.pack('<I', TLSIDX))
# 쓰기 가능한 전역(.data) 원본 저장 → reset 에서 되돌림
_secs = []
nsec = struct.unpack('<H', rd(BASE + pe + 6, 2))[0]; so = opt + struct.unpack('<H', rd(BASE + pe + 20, 2))[0]
for i in range(nsec):
    name = rd(so + 40 * i, 8).rstrip(b'\0'); vs, va = struct.unpack('<II', rd(so + 40 * i + 8, 8)); ch = struct.unpack('<I', rd(so + 40 * i + 36, 4))[0]
    if name == b'.data':
        _secs.append((BASE + va, vs, rd(BASE + va, vs)))


def reset(globals_too=False):
    C.memmove(TLSBLK, TPL, len(TPL))
    if globals_too:
        for p, n, b in _secs:
            C.memmove(p, b, n)


# ---- 호출 덩어리: pop [ret]; call target; mov [rdxsave],rdx; push [ret]; ret (스택 인자 그대로) ----
EXEC = k32.VirtualAlloc(None, 0x100000, 0x3000, 0x40); _ex = [EXEC]
MASK = (1 << 64) - 1


def _thunk(target):
    p = _ex[0]; sv_ret, sv_rdx = p + 0x40, p + 0x48
    code = bytearray()

    def rip(op, dst):
        code.extend(op); code.extend(struct.pack('<i', dst - (p + len(code) + 4)))
    rip(b'\x8f\x05', sv_ret)                         # pop [ret]
    code += b'\x48\xb8' + struct.pack('<Q', target) + b'\xff\xd0'
    rip(b'\x48\x89\x15', sv_rdx)                     # mov [rdx],rdx
    rip(b'\xff\x35', sv_ret)                         # push [ret]
    code += b'\xc3'
    C.memmove(p, bytes(code), len(code)); _ex[0] += 0x50
    return p, sv_rdx


_cache = {}


def fn(rva, nargs=14):
    if rva not in _cache:
        p, s = _thunk(BASE + TR(rva))
        _cache[rva] = (C.CFUNCTYPE(C.c_uint64, *([C.c_uint64] * nargs))(p), s)
    f, s = _cache[rva]

    def call(*args):
        args = [int(x) & MASK for x in args] + [0] * (nargs - len(args))
        try:
            r = f(*args)
        except OSError as e:
            m = str(e).lower()
            if 'access violation' in m:
                raise AV(str(e))
            if 'illegal' in m or 'c000001d' in m:
                raise Panic(str(e))
            raise
        return r & MASK, struct.unpack('<Q', rd(s, 8))[0]
    return call


class Arena:
    def __init__(s, size=1 << 20):
        s.size = size; s.base = k32.VirtualAlloc(None, size, 0x3000, 0x04); s.p = s.base

    def reset(s):
        C.memset(s.base, 0, s.p - s.base); s.p = s.base

    def alloc(s, n, align=16):
        s.p = (s.p + align - 1) & ~(align - 1); r = s.p; s.p += n
        assert s.p <= s.base + s.size, 'arena 부족'
        return r

    def q(s, a, v): C.memmove(a, struct.pack('<Q', int(v) & MASK), 8)
    def d(s, a, v): C.memmove(a, struct.pack('<I', int(v) & 0xffffffff), 4)
    def w(s, a, v): C.memmove(a, struct.pack('<H', int(v) & 0xffff), 2)
    def b(s, a, v): C.memmove(a, struct.pack('<B', int(v) & 0xff), 1)
    def gq(s, a): return struct.unpack('<Q', rd(a, 8))[0]
    def gi(s, a): return struct.unpack('<q', rd(a, 8))[0]
    def gd(s, a): return struct.unpack('<I', rd(a, 4))[0]
    def gw(s, a): return struct.unpack('<H', rd(a, 2))[0]
    def gb(s, a): return rd(a, 1)[0]


_keep = []
CB = C.CFUNCTYPE(C.c_uint64, *([C.c_uint64] * 6))


def callback(py):
    """py(a1..a6) -> int 또는 (rax, rdx). 원본이 부를 수 있는 함수 주소."""
    p = _ex[0]; sv = p + 0x50; _ex[0] += 0x60
    box = {'rdx': 0}

    def w(*a):
        r = py(*a)
        if isinstance(r, tuple):
            C.memmove(sv, struct.pack('<Q', int(r[1]) & MASK), 8); return int(r[0]) & MASK
        C.memmove(sv, struct.pack('<Q', 0), 8)
        return int(r or 0) & MASK
    c = CB(w); _keep.append(c); tgt = C.cast(c, C.c_void_p).value
    # sub rsp,0x38; 스택 인자 5·6 복사; call; mov rdx,[sv]; add rsp,0x38; ret
    code = bytearray(b'\x48\x83\xec\x38')
    code += b'\x48\x8b\x44\x24\x60\x48\x89\x44\x24\x20'     # mov rax,[rsp+60]; mov [rsp+20],rax
    code += b'\x48\x8b\x44\x24\x68\x48\x89\x44\x24\x28'
    code += b'\x48\xb8' + struct.pack('<Q', tgt) + b'\xff\xd0'
    code += b'\x48\x8b\x15'; code += struct.pack('<i', sv - (p + len(code) + 4))
    code += b'\x48\x83\xc4\x38\xc3'
    C.memmove(p, bytes(code), len(code))
    return p


def vtable(A, slots, size=0x400):
    v = A.alloc(size)
    A.q(v + 8, 8); A.q(v + 16, 8)
    for off, py in slots.items():
        A.q(v + off, py if isinstance(py, int) else callback(py))
    return v


def s64(x):
    x &= MASK
    return x - (1 << 64) if x >> 63 else x


if __name__ == '__main__':
    A = Arena()
    e = A.alloc(0x700); A.q(e + 0x610, 5)
    print('base', hex(BASE), 'tls', hex(len(TPL)))
    # isqrt 류가 없는 간단한 함수로 시험: 1ea7500 (스킬 회피·조준 식)
    out = A.alloc(0x40)
    try:
        print(fn(0x1ea7500)(out, 50, 50, 50, 50), A.gi(out), A.gi(out + 8), A.gi(out + 16))
    except Exception as x:
        print('시험', type(x).__name__, x)
