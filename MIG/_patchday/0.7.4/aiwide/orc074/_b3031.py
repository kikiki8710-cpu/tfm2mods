# -*- coding: utf-8 -*-
"""3차 묶음 30·31 공용: _o2 틀 + 가짜 월드(vt 0x28/0x40/0xE8/0x108/0xF8/0x168/0x208) + rdx 를 돌려주는 바꿔치기."""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from _o2 import *

WD = {'data': 0, 'tick': 0, 'fail': 0, 'tbl': 0, 'solo': 0, 'strat': {}, 'vs': 0, 'visp': 50, 'pl': {}, 'ents': {}}
BAD = 0x5A5A0000DEAD


def _ok(a1):
    return (a1 & M) == WD['data']


def v28(a1, *_):
    return WD['tick'] if _ok(a1) else BAD


def v40(a1, *_):
    return (WD['fail'], WD['tbl']) if _ok(a1) else (BAD, BAD)


def vE8(a1, *_):
    return WD['solo'] if _ok(a1) else BAD


def v108(a1, a2, a3=0, *_):
    """팀 전략: sret — (rcx=&출력 24B, rdx=월드 자료, r8=팀) 에 Strategy 24B 를 쓴다(ea9190 기계어 ea930f~ea932c 로 확인)"""
    if not _ok(a2):
        return BAD
    b = WD['strat'].get(a3 & M, bytes(24))
    C.memmove(a1, b, 24)
    return a1


def visv(team, eid):
    h = hsh(WD['vs'], team & M, eid & M)
    return (h & 0xffffffffffffff00) | (1 if (h >> 8) % 100 < WD['visp'] else 0)


def vF8(a1, team, eid, *_):
    return visv(team, eid) if _ok(a1) else BAD


def v168(a1, eid, *_):
    return WD['pl'].get(eid & M, 0) if _ok(a1) else BAD


def v208(a1, eid, *_):
    return WD['ents'].get(eid & M, 0) if _ok(a1) else BAD


WV = O.vtable(S, {0x28: v28, 0x40: v40, 0xE8: vE8, 0x108: v108, 0xF8: vF8, 0x168: v168, 0x208: v208}, size=0x400)


def world(r):
    """가짜 월드 자료 + Cache(+0x380 자료, +0x388 vt)"""
    WD['data'] = A.alloc(0x40); WD['strat'] = {}; WD['pl'] = {}; WD['ents'] = {}
    WD['vs'] = r.getrandbits(60); WD['fail'] = 0; WD['tbl'] = 0; WD['solo'] = 0
    WD['tick'] = r.choice([0, 1, 120, 500, r.randrange(1 << 20)])
    cache = A.alloc(0x500)
    A.q(cache + 0x380, WD['data']); A.q(cache + 0x388, WV)
    return cache


_keep2 = []


def redirect2(rva, py):
    """원본 진입부를 O.callback 으로(6 인자, (rax, rdx) 튜플 반환 가능)"""
    p = O.callback(py); _keep2.append(p)
    O.patch(rva, b'\x48\xb8' + O.struct.pack('<Q', p) + b'\xff\xe0')


def u8(x): return x & 0xff


def i128(x):
    """u64 → 128비트 부호 있는 수(0 확장)"""
    return x & M


def garb(r, v, p=.15):
    """작은 값 v 의 위쪽 바이트에 쓰레기(확률 p)"""
    return (v | (r.getrandbits(56) << 8)) if r.random() < p else v
