# -*- coding: utf-8 -*-
"""묶음 97·69·68 공용: orc20 틀 + h36 의 피호출 돌리기."""
from orc20 import *
import h36
hsh = h36.hsh
CK = {'bad': []}


def redirect(rva, py):
    h36.redirect(rva, py)


def call(f, *a):
    """원본을 부르고 콜백 안 파이썬 예외를 올린다."""
    try:
        r = f(*a)
    finally:
        if h36.CBERR:
            e = h36.CBERR.pop(); h36.CBERR.clear(); raise e
    return r


def mk_world(r, tps=None):
    """ctx(+0 Cache, +8 x, +0x10 BB) · Cache+0x380/+0x388 = 월드 dyn · x+8 → Config(+0x12F8 TPS)"""
    A.alloc(16 * r.randrange(1, 200)); ctx = A.alloc(0x40); cache = A.alloc(0x500); x = A.alloc(0x20); cfg = A.alloc(0x1500); bb = A.alloc(0x1010 * 2)
    W['data'] = A.alloc(0x40)
    A.q(ctx, cache); A.q(ctx + 8, x); A.q(ctx + 0x10, bb); A.q(x + 8, cfg)
    A.q(cache + 0x380, W['data']); A.q(cache + 0x388, WVT)
    T = tps if tps is not None else r.choice([60, 60, 30, 1, 0, 100])
    A.q(cfg + 0x12F8, T)
    W['seed'] = r.getrandbits(60); W['tick'] = r.choice([0, 1, 120, 119, 121, 500, r.randrange(100000)]); W['players'] = {}; W['visp'] = 50
    return dict(ctx=ctx, cache=cache, x=x, cfg=cfg, bb=bb, T=T)


def ent(x=0, y=0, tag=0, team=0, ty=15, eid=0, hp=0, mhp=0, speed=0):
    e = A.alloc(0x700)
    A.q(e, tag); A.q(e + 8, team); A.d(e + 0x68, ty); A.q(e + 0x5b8, eid); A.q(e + 0x620, mhp); A.q(e + 0x668, hp)
    A.q(e + 0x638, speed); A.q(e + 0x658, x); A.q(e + 0x660, y)
    return e


def player(team=0, pos=0, pid=0):
    p = A.alloc(0x900)
    A.q(p + 0x820, team); A.d(p + 0x8b0, pos); A.q(p + 0x818, pid)
    return p


def pos(r, lim=960000):
    return r.choice([r.randrange(lim), r.randrange(lim), r.randrange(0, 2000), lim - r.randrange(2000)])


def near(r, x, y, d):
    """거리 d 근처(같음·±1·축 방향)"""
    if r.random() < .5:
        dx = d + r.choice([-1, 0, 1, 0]); dy = 0
        if r.random() < .5: dx, dy = dy, dx
        return (x + dx * r.choice([-1, 1])) , (y + dy * r.choice([-1, 1]))
    import math as m
    t = r.random() * 6.283; dd = d * r.choice([.2, .9, .99, 1.01, 1.1, 1.5])
    return int(x + dd * m.cos(t)), int(y + dd * m.sin(t))
