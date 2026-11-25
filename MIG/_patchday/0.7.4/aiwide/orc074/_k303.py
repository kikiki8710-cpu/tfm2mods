# -*- coding: utf-8 -*-
"""묶음 3_03 공용: _c05 틀(Mem·run·변이) + seh20 호출 + 인자 8개 콜백."""
import struct, ctypes as C
from _c05 import *          # noqa  (Mem M/P, H, s32, run, mutants, Pan, vtable, redirect)
import seh20
F = seh20.fn

CB8 = C.CFUNCTYPE(C.c_uint64, *([C.c_uint64] * 8))


def callback8(py):
    """인자 8개(스택 4개)까지 받는 콜백. py(a1..a8) -> int 또는 (rax, rdx)."""
    p = O._ex[0]; sv = p + 0x70; O._ex[0] += 0x80

    def w(*a):
        r = py(*a)
        if isinstance(r, tuple):
            C.memmove(sv, struct.pack('<Q', int(r[1]) & MASK), 8); return int(r[0]) & MASK
        C.memmove(sv, struct.pack('<Q', 0), 8)
        return int(r or 0) & MASK
    c = CB8(w); O._keep.append(c); tgt = C.cast(c, C.c_void_p).value
    code = bytearray(b'\x48\x83\xec\x58')                       # sub rsp,0x58
    for i in range(4):
        code += b'\x48\x8b\x84\x24' + struct.pack('<i', 0x58 + 0x28 + 8 * i)
        code += b'\x48\x89\x84\x24' + struct.pack('<i', 0x20 + 8 * i)
    code += b'\x48\xb8' + struct.pack('<Q', tgt) + b'\xff\xd0'
    code += b'\x48\x8b\x15'; code += struct.pack('<i', sv - (p + len(code) + 4))
    code += b'\x48\x83\xc4\x58\xc3'
    assert len(code) <= 0x70
    C.memmove(p, bytes(code), len(code))
    return p


def redirect8(rva, py):
    O.patch(rva, b'\x48\xb8' + struct.pack('<Q', callback8(py)) + b'\xff\xe0')


def absd(a, b):
    a &= MASK; b &= MASK
    return a - b if a >= b else b - a


def d2(ax, ay, bx, by):
    dx = absd(ax, bx); dy = absd(ay, by)
    return (dx * dx + dy * dy) & MASK


_rpm = C.windll.kernel32.ReadProcessMemory
_rpm.argtypes = [C.c_void_p, C.c_void_p, C.c_void_p, C.c_size_t, C.POINTER(C.c_size_t)]
_cur = C.c_void_p(-1)


def safe_q(a):
    """읽을 수 없으면 None."""
    if not (0x10000 <= a < (1 << 47)): return None
    b = C.c_uint64(); n = C.c_size_t()
    if not _rpm(_cur, C.c_void_p(a), C.byref(b), 8, C.byref(n)) or n.value != 8: return None
    return b.value
