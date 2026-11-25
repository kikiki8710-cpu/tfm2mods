# -*- coding: utf-8 -*-
"""fdc920 우리 넥서스 위협 (명세만 보고 구현).
ABI(호출부 fd8a10 @fd8a7f~fd8a85, 명세 fd8a10 「fdc920(선수, ctx)」): rcx = 선수(+0x820 팀), rdx = ctx{[0] Cache, [1] 설정(+0 bump = Settings[0]), [2] BB} → al.
1652360 은 원본(Cache+0x20×팀 의 +0/+0x80/+0xC0 목록 합), 월드 vtable 은 가짜(+0x28 틱, +0xF8 보임, +0x168 선수)."""
import sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from _o2 import *
from _c3_05 import bump
F = O.fn(0xfdc920)
R2 = 240000 * 240000


def gen(r):
    w = mk_world(r)
    cache, bb = w['cache'], w['bb']
    A.q(w['x'], bump(A, 0x2000))
    W['visp'] = r.choice((0, 10, 40))
    team = r.choice((0, 1) * 20 + (2, M))
    tick = W['tick']
    N = {}
    for t in (0, 1):
        if r.random() < .9:
            nx, ny = pos(r), pos(r)
            n = ent(nx, ny, eid=r.getrandbits(32)); A.q(cache + 0x1A0 + 8 * t, n); N[t] = n
        else:
            A.q(cache + 0x1A0 + 8 * t, 0)
    for t in (0, 1):
        tgt = N.get(1 - t)
        for k in range(5):
            if r.random() < .75:
                eid = r.getrandbits(32)
                if tgt and r.random() < .15:
                    x, y = A.gq(tgt + 0x658) + 240000 * r.choice((1, -1)), A.gq(tgt + 0x660) + r.choice((0, 1, -1, 2))
                elif tgt and r.random() < .6:
                    x, y = near(r, A.gq(tgt + 0x658), A.gq(tgt + 0x660), 240000)
                else:
                    x, y = pos(r), pos(r)
                e = ent(x & M, y & M, eid=eid, hp=r.choice((0, 100)))
                A.q(cache + 0x210 + 0x28 * t + 8 * k, e)
                if r.random() < .8:
                    p = player(t, r.randrange(5)); W['players'][eid] = p
                    lv = r.choice((tick - 120, tick - 121, tick - 119, tick, tick - 5000, r.getrandbits(64))) & M
                    A.q(bb + 0x1010 * t + 0xA08 + 8 * A.gd(p + 0x8b0), lv)
            else:
                A.q(cache + 0x210 + 0x28 * t + 8 * k, 0)
        for off in (0, 0x80, 0xC0):
            n = r.choice((0, 0, 1, 2, 3))
            lst = A.alloc(8 * n + 8); A.q(cache + 0x20 * t + off, lst); A.q(cache + 0x20 * t + off + 0x18, n)
            for i in range(n):
                m = ent(pos(r), pos(r), ty=r.choice((3, 3, 3, 2, 15, 3 | (1 << 16))))
                A.d(m + 0x88, r.choice((1, 1, 1, 0, 1 | (1 << 8)))); A.d(m + 0x8C, r.getrandbits(32))
                nid = A.gq(tgt + 0x5b8) if tgt else r.getrandbits(32)
                A.q(m + 0x90, nid if r.random() < .5 else nid ^ (1 << r.randrange(64)))
                A.q(lst + 8 * i, m)
    P = player(team, r.randrange(5))
    if r.random() < .1:
        nn = r.choice([v for v in N.values()] or [0])
        if nn:
            A.q(nn + 0x658, r.getrandbits(64))
    return dict(P=P, ctx=w['ctx'], cache=cache, bb=bb)


def orig(c):
    return (call(F, c['P'], c['ctx'])[0] & 0xff,)


def impl(c, H):
    team = A.gq(c['P'] + 0x820)
    if team > 1:
        H('팀 패닉'); return PANIC
    ot = 1 - team
    cache, bb = c['cache'], c['bb']
    N = A.gq(cache + 0x1A0 + 8 * team)
    if not N:
        H('넥서스 없음'); return (0,)
    nx, ny = A.gq(N + 0x658), A.gq(N + 0x660)
    for k in range(5):
        e = A.gq(cache + 0x210 + 0x28 * ot + 8 * k)
        if not e:
            continue
        eid = A.gq(e + 0x5b8)
        if vis(team, eid):
            H('보임'); known = True
        else:
            p = W['players'].get(eid, 0)
            if not p:
                H('선수 없음'); known = False
            else:
                lv = A.gq(bb + 0x1010 * ot + 0xA08 + 8 * A.gd(p + 0x8b0))
                known = (lv + 0x78) & M >= W['tick']
                H('최근' if known else '오래됨')
        if known:
            if d2of(A.gq(e + 0x658), A.gq(e + 0x660), nx, ny) < R2 + 1:
                H('챔피언 위협'); return (1,)
            H('아는 적 멂')
    lst = []
    for off in (0, 0x80, 0xC0):
        p = A.gq(cache + 0x20 * ot + off); n = A.gq(cache + 0x20 * ot + off + 0x18)
        lst += [A.gq(p + 8 * i) for i in range(n)]
    nid = A.gq(N + 0x5b8)
    for m in lst:
        if A.gd(m + 0x68) == 3 and A.gd(m + 0x88) == 1 and A.gq(m + 0x90) == nid:
            H('미니언 위협'); return (1,)
    H('위협 없음'); return (0,)


MUT = [('< R2 + 1', '< R2'), ('< R2 + 1', '< R2 + 2'), ('(lv + 0x78) & M >= W', '(lv + 0x77) & M >= W'), ('(lv + 0x78) & M >= W', '(lv + 0x78) & M > W'),
       ('A.gd(m + 0x68) == 3', '(A.gd(m + 0x68) & 0xff) == 3'), ('A.gd(m + 0x88) == 1', 'A.gb(m + 0x88) == 1'), ('A.gq(m + 0x90) == nid', 'A.gd(m + 0x90) == nid & 0xffffffff'),
       ('0x1010 * ot + 0xA08', '0x1010 * team + 0xA08'), ('0x28 * ot + 8 * k', '0x28 * team + 8 * k'), ('0x20 * ot + off)', '0x20 * team + off)'),
       ('if vis(team, eid):', 'if vis(ot, eid):'), ("N = A.gq(cache + 0x1A0 + 8 * team)", "N = A.gq(cache + 0x1A0 + 8 * ot)")]
if __name__ == '__main__':
    n, sd = argv(6000)
    run(0xfdc920, gen, orig, impl, MUT, n, sd)
