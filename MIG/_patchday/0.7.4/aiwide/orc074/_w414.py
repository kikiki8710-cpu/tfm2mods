# -*- coding: utf-8 -*-
"""묶음 4_14 공용: _b3435 틀 + 인자 12개 콜백(c91 꼴)으로 피호출 바꿔치기 + 불량 인자 모으기."""
import sys, struct, ctypes as C
pass
from _b3435 import *          # noqa  (M, P, H, run, ST, world, player, entity, WVT ...)
import _c05 as _c05m

_pg12 = O.k32.VirtualAlloc(None, 0x40000, 0x3000, 0x40); _pp12 = [_pg12]
CB12 = C.CFUNCTYPE(C.c_uint64, *([C.c_uint64] * 12))
CBERR = []


def callback12(py):
    """py(a1..a12) -> int 또는 (rax, rdx). 파이썬 예외는 CBERR 로."""
    p = (_pp12[0] + 15) & ~15; sv = p + 0xC0; _pp12[0] = p + 0xD0

    def w(*a):
        try:
            r = py(*a)
        except BaseException as e:
            CBERR.append(e); r = 0
        if isinstance(r, tuple):
            C.memmove(sv, struct.pack('<Q', int(r[1]) & MASK), 8); return int(r[0]) & MASK
        C.memmove(sv, struct.pack('<Q', 0xD1D1D1D1D1D1D1D1), 8)
        return int(r or 0) & MASK
    c = CB12(w); O._keep.append(c); tgt = C.cast(c, C.c_void_p).value
    code = bytearray(b'\x48\x83\xec\x68')
    for k in range(8):
        code += b'\x48\x8b\x84\x24' + struct.pack('<I', 0x68 + 0x28 + 8 * k) + b'\x48\x89\x44\x24' + bytes([0x20 + 8 * k])
    code += b'\x48\xb8' + struct.pack('<Q', tgt) + b'\xff\xd0'
    code += b'\x48\x8b\x15' + struct.pack('<i', sv - (p + len(code) + 7))
    code += b'\x48\x83\xc4\x68\xc3'
    assert len(code) < 0xC0
    C.memmove(p, bytes(code), len(code))
    return p


def redirect12(rva, py):
    O.patch(rva, b'\x48\xb8' + struct.pack('<Q', callback12(py)) + b'\xff\xe0')


BAD = []


def chk(name, got, want):
    if got != want:
        BAD.append((name, got, want))


def finish():
    """원본 호출 뒤: 콜백 예외 되던지기 · 불량 인자"""
    if CBERR:
        e = CBERR[0]; CBERR.clear(); raise e
    b = tuple(BAD[:2]); BAD.clear()
    return b


def rdq(a): return struct.unpack('<Q', O.rd(a, 8))[0]
def rdd(a): return struct.unpack('<I', O.rd(a, 4))[0]
def rdb(a): return O.rd(a, 1)[0]
def wr(a, b): C.memmove(a, b, len(b))


def bump(size=0x4000):
    """bumpalo Bump(+0x10 → 바닥글 {+0 자료, +0x20 포인터})"""
    b = M.alloc(0x30); d = M.alloc(size); f = M.alloc(0x40)
    M.q(b + 0x10, f); M.q(f, d); M.q(f + 0x20, d + size)
    return b


def dirty(v, *k):
    """al 만 뜻이 있는 값에 윗비트 쓰레기"""
    return (H(77, v, *k) & 0xffffffffffffff00) | (v & 0xff)
