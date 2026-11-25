# -*- coding: utf-8 -*-
"""2차 묶음 12·13 공용: _u97 세계 + c91 의 12인자 콜백(rax, rdx) + 호출 기록."""
from _u97 import *
import c91
from c91 import cb
LOG = []


def redirect(rva, py):
    c91.redirect(rva, py)


def call(f, *a):
    try:
        r = f(*a)
    finally:
        if c91.CBERR:
            e = c91.CBERR.pop(); c91.CBERR.clear(); raise e
    return r


def base_vt(slots, al=8):
    """지우지 않는 자리에 만든 가짜 trait vtable"""
    v = S.alloc(0x400); S.q(v + 8, 8); S.q(v + 16, al)
    for o, p in slots.items(): S.q(v + o, cb(p))
    return v


def dynb(data, vt):
    return (data + ((A.gq(vt + 0x10) - 1) & ~15 & M) + 0x10) & M


def noiseh(p, n, *key):
    """인자 해시로 정해지는 잡음으로 채움"""
    out = bytearray(); k = 0
    h = hsh(*key)
    while len(out) < n:
        h = (h * 0xD1342543DE82EF95 + 0x9E3779B97F4A7C15) & M
        out += struct.pack('<Q', h ^ (h >> 31))
    C.memmove(p, bytes(out[:n]), n)


def findc(cache, e, byte=False):
    """챔피언 칸 찾기(명세 공통): (팀, 자리) 또는 None"""
    if (A.gb(e) if byte else A.gq(e)) != 0: return None
    t = A.gq(e + 8)
    if t >= 2: return None
    row = cache + 0x210 + 0x28 * t
    if A.gd(e + 0x68) == 0xF:
        p = A.gd(e + 0xD8)
        if p < 5 and A.gq(row + 8 * p) == e: return (t, p)
    for k in range(5):
        if A.gq(row + 8 * k) == e: return (t, k)
    return None


def champs(r, cache, pnull=.08, fill=None):
    es = []
    for t in (0, 1):
        for k in range(5):
            e = ent(pos(r), pos(r), team=t, eid=10 * t + k + 1, hp=r.randrange(1, 3000), mhp=3000, speed=r.randrange(100, 400))
            A.q(e + 0xD8, k)
            if r.random() >= pnull: A.q(cache + 0x210 + 0x28 * t + 8 * k, e)
            if fill: fill(e)
            es.append(e)
    return es


def finish(rva, gen, orig, impl, mut, dn=6000):
    n, sd = argv(dn)
    run(rva, gen, orig, impl, mut, n, sd)


def w_ent(a1, eid, *_): return W.get('ents', {}).get(eid, 0) if a1 == W['data'] else 0


S.q(WVT + 0x208, cb(w_ent))


def players(r, cache, es, pnull=.05, swap=.03):
    """Cache+0x260 선수 칸(개체와 같은 순번)"""
    ps = []
    for t in (0, 1):
        for k in range(5):
            p = player(t, k if r.random() >= swap else r.randrange(5), 500 + 10 * t + k)
            ps.append(p)
            if r.random() >= pnull: A.q(cache + 0x260 + 0x28 * t + 8 * k, p)
    return ps


def e87(cache, eid):
    for k in range(10):
        e = A.gq(cache + 0x210 + 8 * k)
        if e and A.gq(e + 0x5b8) == eid: return A.gq(cache + 0x260 + 8 * k)
    return 0


def P2(a): return A.gq(a + 0x658), A.gq(a + 0x660)
def D2(a, b): return d2of(*P2(a), *P2(b))


def setmul(r, e):
    A.q(e + 0x678, r.choice([0, 7000, 10000, 12000, r.randrange(30000)])); A.d(e + 0x468, r.choice([0, 0, 0, 10, -10, 50, -100, r.randrange(-100, 200)]))
