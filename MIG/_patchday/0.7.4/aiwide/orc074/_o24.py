# -*- coding: utf-8 -*-
"""둘째 물결 묶음 04·05 공용 조각: h36 호출 덩어리 + 가짜 월드(vtable)·구조체 만들기."""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import h36 as H
from h36 import O, MASK, hsh, fn, redirect, restore, cb8, Cnt
from math import isqrt
import random, struct

U = MASK
A = O.Arena(8 << 20)
VA = O.Arena(1 << 20)
ST = {}
BAD = []


def vt(slots, align=8, size=0x400):
    v = VA.alloc(size); VA.q(v + 8, 8); VA.q(v + 0x10, align)
    for off, py in slots.items():
        VA.q(v + off, cb8(py))
    return v


def bad(*x):
    BAD.append(x)


def junk(b, *k):
    """al 만 뜻 있는 bool 반환(윗바이트는 쓰레기)"""
    return (b & 1) | ((hsh(77, *k) & 0xffffff) << 8)


def w_vis(d, team, i, *_):
    if d != ST['wd']: bad('vis self')
    return junk(ST['vis'].get((team, i), hsh(team, i, 5) & 1), team, i)


def w_pl(d, i, *_):
    if d != ST['wd']: bad('pl self')
    return ST['pl'].get(i, 0)


def w_now(d, *_):
    if d != ST['wd']: bad('now self')
    return ST['now']


def w_ent(d, i, *_):
    if d != ST['wd']: bad('ent self')
    return ST['ents'].get(i, 0)


WVT = vt({0xF8: w_vis, 0x168: w_pl, 0x28: w_now, 0x208: w_ent})


def world(now=None, tps=30, key=7, rng=None):
    """Cache·BB·설정·문맥을 만든다"""
    A.reset(); ST.clear(); del BAD[:]
    ST['wd'] = A.alloc(0x40)
    ST['cache'] = c = A.alloc(0x3000)
    A.q(c + 0x380, ST['wd']); A.q(c + 0x388, WVT)
    ST['now'] = now if now is not None else 0
    A.q(c + 0x390, ST['now']); A.q(c + 0x398, key)
    ST['bb'] = A.alloc(0x1010 * 3)
    ST['cfg'] = A.alloc(0x1800); A.q(ST['cfg'] + 0x12F8, tps)
    ST['cfgb'] = A.alloc(0x100); A.q(ST['cfgb'] + 8, ST['cfg'])
    ST['ctx'] = A.alloc(0x40)
    A.q(ST['ctx'], c); A.q(ST['ctx'] + 8, ST['cfgb']); A.q(ST['ctx'] + 0x10, ST['bb'])
    ST['vis'] = {}; ST['pl'] = {}; ST['ents'] = {}; ST['seed'] = rng.getrandbits(60) if rng else 1
    ST['nid'] = 100
    return c


def ent(x=0, y=0, team=0, tag=0, ty=15, hp=1, mx=1, speed=0, level=1):
    e = A.alloc(0x700); ST['nid'] += 7
    A.b(e, tag); A.q(e + 8, team); A.d(e + 0x68, ty)
    A.q(e + 0x5b8, ST['nid']); A.q(e + 0x658, x); A.q(e + 0x660, y)
    A.q(e + 0x668, hp); A.q(e + 0x620, mx); A.q(e + 0x638, speed); A.q(e + 0x5c0, level)
    ST['ents'][ST['nid']] = e
    return e


def eid(e): return A.gq(e + 0x5b8)
def xy(e): return A.gq(e + 0x658), A.gq(e + 0x660)


def player(team=0, pos=0):
    p = A.alloc(0x900); A.q(p + 0x820, team); A.d(p + 0x8b0, pos)
    return p


def put_champ(team, pos, e):
    A.q(ST['cache'] + 0x210 + 0x28 * team + 8 * pos, e)


def lv(bt, pos): return ST['bb'] + 0x1010 * bt + 0xA08 + 8 * pos


def adiff(a, b): return a - b if a >= b else b - a


def d2(ax, ay, bx, by):
    dx = adiff(ax, bx); dy = adiff(ay, by)
    return (dx * dx + dy * dy) & U


def d2e(a, b): return d2(*xy(a), *xy(b))


NOWS = [0, 1, 119, 120, 121, 1000, 5000, 100000]


def known_setup(rng, team, e, bbteam=None):
    """e 를 team 이 아는지 여부를 고르게 흔든다(보임/선수/120틱 경계)."""
    i = eid(e); now = ST['now']
    v = 1 if rng.random() < .35 else 0
    ST['vis'][(team, i)] = v
    ST['vis'][(1 - team, i)] = 1 - v if team < 2 else 0
    bt = (1 - team) if bbteam is None else bbteam
    for pos in range(5):
        for t in (0, 1):
            A.q(lv(t, pos), rng.choice([0, now, max(0, now - 121), max(0, now - 500)]))
    if rng.random() < .8:
        pos = rng.randrange(5)
        ST['pl'][i] = player(rng.choice([0, 1, 2]), pos)
        if 0 <= bt < 2:
            A.q(lv(bt, pos), rng.choice([now - 120, now - 119, now - 121, now, now + 5, now - 600, 0, 1, U - 50, now - 60, now - 10]) & U)


def known(team, e, bt=None, hit=None, m=None, win=120):
    """명세: 보임 ∨ (선수 ∧ last_visible+120 ≥ 지금)"""
    i = eid(e)
    if ST['vis'].get((team, i), hsh(team, i, 5) & 1):
        hit and hit('보임'); return True
    p = ST['pl'].get(i, 0)
    if not p:
        hit and hit('선수없음'); return False
    if m == '내BB': bt = (1 - bt)
    v = A.gq(lv(bt, A.gd(p + 0x8b0)))
    if m == '포지션0': v = A.gq(lv(bt, 0))
    s = (v + win) & U
    ok = s >= ST['now'] if m != '초과' else s > ST['now']
    if m == '틱래핑없음': ok = v + win >= ST['now']
    hit and hit('최근' if ok else '오래됨')
    return ok


def well(team, x, y, m=None):
    """team(내 팀)의 상대 우물 띠 안인가(명세: 팀1 → (x≤64000 ∧ 800000≤y≤960000) ∨ (x≤160000 ∧ 896000≤y≤960000), 팀0 → x·y 교환)"""
    if team == 0: x, y = y, x
    a = 64000; b = 160000; c = 800000; d = 896000; e = 960000
    if m == '우물a': a -= 1
    if m == '우물b': b += 1
    if m == '우물c': c += 1
    if m == '우물d': d -= 1
    if m == '우물e': e += 1
    if m == '우물바꿈': x, y = y, x
    return (x <= a and c <= y <= e) or (x <= b and d <= y <= e)


WX = [0, 1, 63999, 64000, 64001, 159999, 160000, 160001, 300000]
WY = [799999, 800000, 800001, 895999, 896000, 896001, 959999, 960000, 960001, 970000]


def well_xy(rng):
    x = rng.choice(WX) if rng.random() < .8 else rng.randrange(0, 200000)
    y = rng.choice(WY) if rng.random() < .8 else rng.randrange(790000, 970000)
    return (x, y) if rng.random() < .5 else (y, x)


def pos_xy(rng):
    return rng.randrange(0, 960001), rng.randrange(0, 960001)


def near_xy(rng, x, y, r, spread=3):
    """(x,y) 에서 거리 ≈ r 인 점(축 방향이면 정확히 r+δ). 음수 좌표는 피한다"""
    r = max(0, r)
    k = rng.random()
    if k < .5:
        d = max(0, r + rng.choice([-1, 0, 0, 1, -spread, spread]))
        o = [(x + d, y), (x, y + d)]
        if x >= d: o.append((x - d, y))
        if y >= d: o.append((x, y - d))
        return rng.choice(o)
    if k < .75:
        # 3-4-5 직각
        d = max(0, r // 5)
        e = rng.choice([0, 0, 1, -1])
        return x + 3 * d, y + max(0, 4 * d + e)
    f = rng.random() * 2
    d = int(r * f)
    a = rng.randrange(0, d + 1)
    b = isqrt(max(0, d * d - a * a))
    return x + a, (y + b if rng.random() < .5 or y < b else y - b)


def go(fn_call):
    """원본 호출: 패닉이면 'PANIC', AV 면 'AV'"""
    try:
        return fn_call()
    except O.Panic:
        return 'PANIC'
    except O.AV:
        return 'AV'


def check(want, got, extra=None):
    if want == 'AV': return 'AV'
    if BAD:
        return 'BAD %s' % (BAD[:3],)
    if want != got:
        return 'orig %s mine %s %s' % (want, got, extra or '')
    return None


class PAN(Exception):
    pass


def vecptr(p, n): return [A.gq(p + 8 * i) for i in range(n)]


def ptrlist(L):
    p = A.alloc(8 * max(1, len(L)))
    for i, x in enumerate(L): A.q(p + 8 * i, x)
    return p


def main(rva, one, branches, muts, n=5000):
    cases = int(sys.argv[1]) if len(sys.argv) > 1 else n
    seed = int(sys.argv[2]) if len(sys.argv) > 2 else 1
    return H.run(rva, one, branches, muts, cases, seed)
