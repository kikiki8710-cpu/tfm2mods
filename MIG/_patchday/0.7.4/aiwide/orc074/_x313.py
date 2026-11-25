# -*- coding: utf-8 -*-
"""셋째 물결 묶음 3_13·3_14 공용: _o24 틀(가짜 월드·개체) + seh20 실행기(BRIEF_orc 도구 주의) + 피호출 기록 콜백."""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
pass
from _o24 import *
import _o24
import seh20
import h36
from h36 import CBERR

LOG = []          # 원본이 부른 피호출 기록


def fn(rva):
    """seh20 호출(AV·패닉에서 되돌아옴) + 콜백 안 파이썬 예외 다시 올림"""
    f = seh20.fn(rva)

    def call(*a):
        del CBERR[:]
        r = f(*a)
        if CBERR:
            raise CBERR.pop()
        return r
    return call


_o24.fn = fn

RDXBOX = O.k32.VirtualAlloc(None, 0x1000, 0x3000, 0x40)


def cb_rdx(py):
    """py(...) -> (rax, rdx) 를 돌려주는 콜백 주소(인자 8개)"""
    def inner(*a):
        r = py(*a)
        if isinstance(r, tuple):
            O.C.memmove(RDXBOX, struct.pack('<Q', r[1] & U), 8); return r[0] & U
        O.C.memmove(RDXBOX, struct.pack('<Q', 0), 8); return r & U
    p = cb8(inner)
    code = bytearray(b'\x48\x83\xec\x58')
    for k in range(4):   # 스택 인자 5..8 을 다시 쌓는다
        code += b'\x48\x8b\x84\x24' + struct.pack('<I', 0x58 + 0x28 + 8 * k) + b'\x48\x89\x44\x24' + bytes([0x20 + 8 * k])
    code += b'\x48\xb8' + H.q8(p) + b'\xff\xd0\x48\xba' + H.q8(RDXBOX) + b'\x48\x8b\x12\x48\x83\xc4\x58\xc3'
    return H._put(code)


def redirect2(rva, py):
    """(rax, rdx) 를 돌려주는 피호출 바꿔치기"""
    O.patch(rva, b'\x48\xb8' + H.q8(cb_rdx(py)) + b'\xff\xe0')


def stk(sp, k):
    """콜백 안에서는 쓰지 않음(자리 표시)"""
    return 0


def go(fn_call):
    """원본 호출: 패닉이면 'PANIC', AV 면 'AV'(자리 기록)"""
    try:
        return fn_call()
    except O.Panic:
        return 'PANIC'
    except O.AV as e:
        AVR[str(e)] = AVR.get(str(e), 0) + 1
        return 'AV'


AVR = {}
_o24.go = go


def world(now=None, tps=30, key=7, rng=None, bumpsz=0x20000):
    """_o24.world + 모델(ctx[1])+0 에 bump 할당기, TLS 초기화"""
    c = _o24.world(now=now, tps=tps, key=key, rng=rng)
    ST['bump'] = H.bump(A, bumpsz)
    A.q(ST['cfgb'], ST['bump'])
    return c
