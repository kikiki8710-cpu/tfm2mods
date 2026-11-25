# -*- coding: utf-8 -*-
"""orc073.fn 은 호출 덩어리가 되감기 정보를 깨서 AV·패닉(ud2)에서 파이썬째 죽는다 → VEH 로 되돌아오는 호출 덩어리"""
import struct
import orc073 as O
import ctypes as C
P = O.k32.VirtualAlloc(None, 0x4000, 0x3000, 0x40)
D = P + 0x2000            # 자료: 0 active · 8 rsp · 10.. rbx rbp rdi rsi r12..r15 · 50 code · 58 rip · 60.. xmm6-15 · 100 ret · 108 rdx · 110 target
code = bytearray(); lab = {}; fix = []


def e(h): code.extend(bytes.fromhex(h))
def rip(op, dst, tail=''):
    t = bytes.fromhex(tail); e(op)
    code.extend(struct.pack('<i', dst - (P + len(code) + 4 + len(t)))); code.extend(t)
def j8(op, l): e(op); fix.append((len(code), l)); code.append(0)
def L(n): lab[n] = len(code)


GP = [('48895d', 0)]
def gp(store):
    o = '89' if store else '8b'
    for i, (rex, m) in enumerate([('48', '1d'), ('48', '2d'), ('48', '3d'), ('48', '35'), ('4c', '25'), ('4c', '2d'), ('4c', '35'), ('4c', '3d')]):
        rip(rex + o + m, D + 0x10 + 8 * i)
    for k in range(6, 16):
        x = k - 6
        pre = '44' if k >= 8 else ''
        rip(pre + '0f' + ('11' if store else '10') + '%02x' % (((k & 7) << 3) | 5), D + 0x60 + 16 * x)


L('E')
rip('8f05', D + 0x100)
gp(True)
rip('488925', D + 8)
rip('48c705', D, '01000000')
rip('ff15', D + 0x110)
rip('488915', D + 0x108)
L('out')
rip('48c705', D, '00000000')
rip('ff35', D + 0x100)
e('c3')
L('R')
gp(False)
e('31c0'); rip('e9', P + lab['out'])
L('H')
e('488b01'); e('8b10')
for c in (0xC0000005, 0xC000001D, 0xC0000094, 0xC0000095):
    e('81fa'); code.extend(struct.pack('<I', c)); j8('74', 'ok')
j8('eb', 'no')
L('ok')
rip('48833d', D, '00'); j8('74', 'no')
e('488b4010')
e('49b8'); code.extend(struct.pack('<Q', O.BASE))
e('4989c1'); e('4d29c1'); e('4981f9'); code.extend(struct.pack('<I', 0x5000000)); j8('77', 'no')
rip('488915', D + 0x50); rip('488905', D + 0x58)
e('488b4908')
e('48b8'); code.extend(struct.pack('<Q', P + lab['R']))
e('488981f8000000')
rip('488b05', D + 8)
e('48898198000000')
e('b8ffffffff'); e('c3')
L('no')
e('31c0'); e('c3')
for pos, l in fix:
    d = lab[l] - (pos + 1); assert -128 <= d < 128, (l, d); code[pos] = d & 0xff
C.memmove(P, bytes(code), len(code))
O.k32.AddVectoredExceptionHandler.restype = C.c_void_p
O.k32.AddVectoredExceptionHandler.argtypes = [C.c_ulong, C.c_void_p]
O.k32.AddVectoredExceptionHandler(1, P + lab['H'])
_f = C.CFUNCTYPE(C.c_uint64, *([C.c_uint64] * 14))(P + lab['E'])
last = {}


def fn(rva):
    tgt = struct.pack('<Q', O.BASE + O.TR(rva))

    def call(*args):
        args = [int(x) & O.MASK for x in args] + [0] * (14 - len(args))
        C.memmove(D + 0x110, tgt, 8)
        C.memset(D + 0x50, 0, 16)
        r = _f(*args)
        c, rp, = struct.unpack('<QQ', O.rd(D + 0x50, 16))
        if c:
            last['rip'] = rp - O.BASE
            if c == 0xC0000005:
                raise O.AV(hex(rp - O.BASE))
            raise O.Panic(hex(rp - O.BASE))
        return r & O.MASK, struct.unpack('<Q', O.rd(D + 0x108, 8))[0]
    return call
