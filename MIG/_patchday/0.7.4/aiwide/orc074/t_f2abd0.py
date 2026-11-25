# -*- coding: utf-8 -*-
"""f2abd0 지금 잡을 만한 적 고르기(sret, a1 메모, r8 안 씀, 선수, [5]{Cache,ctx,BB}, [6] 안 씀, [7] 로그 통).
콜백: 1ea6c60(실수 굴림)·1172950(추격 가망)·10c4c90(포탑 한 방)·f1e880(먼 적 1초) + vt(+0x90/+0x80 동작, +0x228/+0x220/+0x290/+0xA8).
원본 그대로: fa4100·fa4430·f34f80·fa42d0·f34c90·fa6c60·e87fd0·1e8ec20·1e9eb90·1e8ef20.
비교: sret 앞 0x18B(없음이면 앞 dword), 콜백 호출 순서·인자, 패닉."""
import sys
pass
from _x12 import *
F = O.fn(0xf2abd0); R0 = O.fn(0x1e8ec20); R1 = O.fn(0x1e9eb90); R2 = O.fn(0x1e8ef20)
E14 = {}


def lapse_v(*a): return [0, 0, 1, 1, 5, 0x7f, 0x80, 0xff, 1, 1][hsh(W['seed'], 1, *a) % 10] | (hsh(2, *a) << 8 & M)
def chase_v(*a):
    h = hsh(W['seed'], 3, *a); return (h & 0xffffffffffffff00) | ((h >> 8 & 0xfe) + 1 & 0xff if (h >> 32) % 100 < 50 else 0)
def tow_v(*a): return hsh(W['seed'], 4, *a) % (W['towmax'] + 1)
def far_v(*a):
    T = W['T']; return [T - 1 & M, T, 0, T + 1, M, T - 1 & M][hsh(W['seed'], 5, *a) % 6]


def c_lapse(*a): LOG.append(('lapse',) + a[:7]); return lapse_v(*a[:7])
def c_chase(*a): LOG.append(('chase',) + a[:5]); return chase_v(*a[:5])
def c_tow(*a): LOG.append(('tow',) + a[:5]); return tow_v(*a[:5])


def c_far(a1, ctx, pl, tgt, atk, ba, a7, a8, a9, a10, a11, a12):
    p = A.gq(atk); n = A.gq(atk + 0x18); nb = A.gq(ba + 0x18)
    k = (a1, ctx, pl, tgt, n, A.gq(p) if n else 0, nb, a7 & 255, a8 & 255, a9 & 255, A.gq(a10), a11 & 255, a12 & 255)
    LOG.append(('far',) + k); return far_v(*k)


redirect(0x1ea6c60, c_lapse); redirect(0x1172950, c_chase); redirect(0x10c4c90, c_tow); redirect(0xf1e880, c_far)


def v228(o, e, *_): return hsh(W['seed'], 0x228, o, e) % 4 * 3000
def v220(o, e, t, *_): return hsh(W['seed'], 0x220, o, e, t) % 3 * 2500
def v290(o, *_): return hsh(W['seed'], 0x290, o) & 1
def t90(o, e=0, *_): return hsh(W['seed'], 0x90, o) % [5, 130][hsh(W['seed'], o) & 1]
def t80(o, *_): return hsh(W['seed'], 0x80, o) % 60
def tA8(o, *_): return hsh(W['seed'], 0xA8, o) % 3 + 1


EVT = [base_vt({0x228: v228, 0x220: v220, 0x290: v290}, al) for al in (8, 16, 32)]
TVT = base_vt({0x80: t80, 0x90: t90, 0xA8: tA8})


def eobj(e, o): return dynb(A.gq(e + o), A.gq(e + o + 8))


def rad(e):
    m = s32(A.gd(e + 0x468)); b = A.gq(e + 0x678)
    return b if m == 0 else (b * ((m + 100) & M) & M) // 100


def slots(r, e):
    for o in (0x488, 0x4C0, 0x4F8):
        d = A.alloc(0x40); A.q(e + o, d); A.q(e + o + 8, r.choice(EVT))
        A.d(e + o + 0x30, 0xffffffff if r.random() < .04 else r.choice([0, 0, 1, 2, 3]))
    for o in (0x568, 0x578, 0x588):
        A.q(e + o, A.alloc(0x10)); A.q(e + o + 8, TVT)
    A.d(e + 0x3F4, r.choice([0, 0, 0, 50, -50, -98, -99, -100, -300, 133])); A.d(e + 0x3F8, r.choice([0, 0, 50, -50]))
    A.q(e + 0x5C0, r.choice([1, 2, 3, 4, 6, 18]))
    T = W['T']
    A.q(e + 0xB0, r.choice([0, 0, T, T + 1, 10000])); A.q(e + 0xB8, r.choice([0, T, T + 1, 10000])); A.q(e + 0xC0, r.choice([0, T, T + 1, 10000]))
    cc = [r.choice([2, 3, 4, 5, 0, 1, 7])] if r.random() < .2 else []
    p = A.alloc(0x28 * len(cc) + 8); A.q(e + 0x2C0, p); A.q(e + 0x2C8, len(cc))
    for i, x in enumerate(cc): A.d(p + 0x28 * i, x)
    setmul(r, e)


def inner(team, x, y):
    """적 우물 ㄱ자(내 팀 기준)"""
    if team == 1: x, y = y, x
    return (y <= 64000 and 800000 <= x <= 960000) or (y <= 160000 and 896000 <= x <= 960000)


def gen(r):
    w = mk_world(r, r.choice([60, 60, 60, 30, 100, 1])); T = w['T']; W['T'] = T; W['mode'] = r.choice([0, 0, 0, 0, 1, 2, 1 << 32])
    W['towmax'] = r.choice([0, 100, 300]); cache = w['cache']
    team = r.randrange(2); ps = r.randrange(5)
    P = player(team, ps, r.getrandbits(30)); A.q(P + 0x810, r.choice([1, 777, 778]))
    A.b(P + 0x2C0, r.choice([1, 1, 0, 2])); A.b(P + 0x2C1, r.choice([0, 0, 1])); A.b(P + 0x2C2, r.choice([0, 0, 1]))
    A.q(P + 0x230, r.choice([0, 50, 99, 100, 101, 300, r.randrange(100), M])); A.q(P + 0x210, r.choice([0, 50, 100, 101])); A.q(P + 0x278, r.randrange(1200)); A.q(P + 0x298, r.randrange(1200))
    now = r.randrange(1000, 90000); A.q(cache + 0x390, now); A.q(cache + 0x398, r.getrandbits(50)); W['tick'] = now
    A.d(w['x'] + 0x38, r.randrange(9)); A.q(w['x'], bump_())
    for o in (0x13F8, 0x1400, 0x1408): A.q(w['cfg'] + o, r.choice([now + 1, now, now + 2, 1 << 40, 1 << 40, 1 << 40, 0, 1]))
    X, Y = (r.randrange(200000, 760000), r.randrange(200000, 760000)) if r.random() < .7 else ((r.randrange(700000, 960000), r.randrange(0, 260000)) if team == 0 else (r.randrange(0, 260000), r.randrange(700000, 960000)))

    def e_fill(e):
        slots(r, e)
        tt = A.gq(e + 8); k = A.gq(e + 0xD8)
        if tt == team and k == ps: x, y = X, Y
        else:
            D = r.choice([150000, 150001, 149999, 60000, 100000, 30000, 250000, 250001, 249999, 200000, 200000, 400000, r.randrange(300000)])
            if r.random() < .55: x, y = r.choice([(X + D, Y), (X - D, Y), (X, Y + D), (X, Y - D)])
            else:
                an = r.random() * 6.283; x, y = int(X + D * math.cos(an)), int(Y + D * math.sin(an))
            x = max(0, x); y = max(0, y)
        A.q(e + 0x658, x); A.q(e + 0x660, y)
        mx = r.choice([1000, 3000, 2500]); A.q(e + 0x620, mx); A.q(e + 0x668, r.choice([mx, mx * 2 // 5, mx * 2 // 5 - 1, r.randrange(1, mx + 1), r.randrange(mx // 2, mx + 1)]))
        A.q(e + 0x638, r.choice([100, 200, 300, r.randrange(100, 400)]))
        A.q(e + 0x498, r.choice([0, 30000, 70000, 100000])); A.q(e + 0x4A0, r.choice([0, 0, 1000])); A.q(e + 0x430, r.choice([0, 0, 5000]))
        for t in (0, 1): A.q(e + 0x38 + 0x18 * t, 0 if r.random() < .9 else r.choice([1, 2, 3]))
    es = champs(r, cache, .06, e_fill); pls = players(r, cache, es, r.choice([0, 0, 0, 0, .1]), .06)
    me = es[5 * team + ps]
    if A.gq(cache + 0x210 + 0x28 * team + 8 * ps) == 0 and r.random() < .7: A.q(cache + 0x210 + 0x28 * team + 8 * ps, me)
    A.q(cache + 0x260 + 0x28 * team + 8 * ps, P)
    if r.random() < .03: A.q(me, 1)
    for t in (0, 1):
        for o in (0x1b0, 0x1c0, 0x1d0, 0x1e0, 0x1f0, 0x200):
            if r.random() < .35: A.q(cache + o + 8 * t, 1)
        n = r.choice([0, 0, 1, 2]); L = A.alloc(0x20)
        A.q(cache + 0x140 + 0x20 * t, L); A.q(cache + 0x158 + 0x20 * t, n)
        for i in range(n): A.q(L + 8 * i, 1)
        slotsA = [cache + o + 8 * t for o in (0x1b0, 0x1c0, 0x1d0, 0x1e0, 0x1f0, 0x200) if A.gq(cache + o + 8 * t)] + [L + 8 * i for i in range(n)]
        for k, sa in enumerate(slotsA):
            s = ent(0, 0, 0, t, r.choice([4, 4, 5]), 100 + 10 * t + k); slots(r, s)
            A.d(s + 0x4B8, 0xffffffff if r.random() < .05 else 0)
            c = r.choice(es); D = r.choice([150000, 150001, 149999, 100000, 300000, r.randrange(500000)])
            A.q(s + 0x658, max(0, A.gq(c + 0x658) + r.choice([0, D, -D]))); A.q(s + 0x660, A.gq(c + 0x660) + (D if r.random() < .5 else 0))
            A.q(sa, s)
    tab = A.alloc(0x1090 * 2); A.q(cache + 0x3c8, tab)
    z = r.choice([1, 1, 5, 20])
    for t in (0, 1):
        for p in range(5):
            row = tab + 0x1090 * t + 0x350 * p
            for o in (0, 0x28, 0x50, 0x78):
                for c in range(5): A.q(row + o + 8 * c, r.choice([0, r.randrange(200 * z), r.randrange(50)]))
            for o in (0x190, 0x1b8, 0x1e0, 0x208):
                for c in range(5): A.q(row + o + 8 * c, r.choice([0, r.randrange(300 * z), r.randrange(40)]))
    ctx = w['ctx']; out = A.alloc(0x30); lg = A.alloc(0x200)
    if r.random() < .06: A.q(r.choice(es) + 0xD8, r.randrange(5))
    c = dict(w=w, P=P, team=team, ps=ps, me=me, es=es, out=out, lg=lg, a1=r.getrandbits(40), ctx=ctx, tab=tab, T=T, now=now)
    # HP 를 K 경계에 맞추기
    for e in es[5 * (1 - team):5 * (1 - team) + 5]: pass
    if A.gq(cache + 0x210 + 0x28 * team + 8 * ps) and T and r.random() < .95:
        for rep in range(2):
            pr = []
            try: impl(c, lambda k: 0, pr)
            except O.Panic: break
            if not pr: break
            Radj, Badj = pr[0]['Re'], pr[0]['Be']
            if rep == 0 and r.random() < .6:
                want = r.choice([r.randrange(20, 120), r.randrange(60, 600), r.randrange(10, 40)]); h = (want * max(1, Radj) + T - 1) // T + Badj
                A.q(me + 0x668, h); A.q(me + 0x620, max(h, 1) if r.random() < .8 else h * 3 + 1)
                continue
            bigD = r.random() < .4
            if bigD: A.q(me + 0x668, 50000000); A.q(me + 0x620, 50000000)
            for q in pr:
                e = q['e']; D = q['D']; s = lambda a, b: max(0, a - b)
                want = r.choice([D, s(D, q['A']), s(D, q['A']), s(D, q['A2']), q['B'], q['B'], T, T, s(q['Tm'], q['C']), s(q['Tm'], q['C']), 0, r.randrange(0, 2 * D + 2) if D < 1 << 30 else 5, min(T, s(D, q['A'])) // 2, 59, 61]) + r.choice([0, 0, 1, -1, -2])
                want = max(0, want)
                if bigD: want = max(0, r.choice([q['B'], q['B'], s(q['Tm'], q['C']), s(q['Tm'], q['C']), s(q['Tm'], q['C']), T, 59]) + r.choice([0, 0, 0, 1, -1]))
                if want > 1 << 24: want = 100
                h = (want * max(1, q['Ru']) + T - 1) // T + q['Bu']
                if h >= 1 << 62: h = 1000
                A.q(e + 0x668, h); A.q(e + 0x620, max(1, h))
            if r.random() < .7:
                e = r.choice(pr)['e']; o = eobj(me, 0x488)
                oth = A.gq(me + 0x4A0) * (A.gq(me + 0x5C0) - 1) + A.gq(me + 0x430) + v228(o, me) + (rad(me) if A.gd(me + 0x4B8) == 0 else 0) + rad(e)
                d = isqrt(D2(me, e)); v = v220(o, me, e)
                A.q(me + 0x498, max(0, d - oth + r.choice([0, 0, -1, 1, -v, -v, -v - 1, -v + 1, 20000, 20000])))
                if r.random() < .6: A.q(me + 0x638, r.choice([100, 90]))
    if r.random() < .12: A.q(es[5 * (1 - team) + r.randrange(5)] + 0x638, 0)
    return c


def bump_():
    return c91.bump(A, 0x8000)


def orig(c):
    LOG.clear(); C.memset(c['out'], 0x5a, 0x30)
    call(F, c['out'], c['a1'], 0xdead0001, c['P'], c['ctx'], 0xdead0002, c['lg'])
    o = c['out']; k = A.gd(o)
    return ((k,) + ((A.gq(o + 8), A.gq(o + 0x10)) if k else ()), tuple(LOG))


def impl(c, H, pr=None):
    LOG.clear(); w = c['w']; cache = w['cache']; cfg = w['cfg']; x = w['x']; P = c['P']; T = c['T']; now = c['now']; a1 = c['a1']; ctx = c['ctx']
    L = LOG.append; team = A.gq(P + 0x820); ps = A.gd(P + 0x8b0); op = 1 - team
    me = A.gq(cache + 0x210 + 0x28 * team + 8 * ps)
    if me == 0:
        H('내 칸 패닉'); return PANIC
    sat = lambda a, b: max(0, a - b)
    al = []
    for k in range(5):
        e = A.gq(cache + 0x210 + 0x28 * team + 8 * k)
        if e and D2(e, me) <= 150000 ** 2:
            if A.gq(e + 0x668) * 100 // A.gq(e + 0x620) >= 40: al.append(e); H('아군 담음')
            else: H('아군 HP 낮음')
    seen = lambda e: A.gb(me) != 0 or A.gq(e + 0x38 + 0x18 * A.gq(me + 8)) == 0
    well = lambda e: A.gb(e) == 0 and A.gq(e + 8) == 1 - team and inner(team, *P2(e))
    near = []; far = []
    foes = [A.gq(cache + 0x210 + 0x28 * op + 8 * k) for k in range(5)]
    for e in foes:
        if e and D2(e, me) <= 150000 ** 2:
            if not seen(e): H('안 보임')
            elif well(e): H('우물')
            else: near.append(e); H('가까운 적')
    if W['mode'] == 0:
        for e in foes:
            if e and ((D2(e, me) - (150000 ** 2 + 1)) & M) >> 12 <= 0x9502F8 and seen(e) and not well(e):
                k = (a1, ctx, P, e, 1, me, 0, 1, 0, 0, 0, 0, 0); L(('far',) + k)
                if far_v(*k) < T: far.append(e); H('먼 적')
                else: H('먼 적 못 죽임')
    mode = A.gd(x + 0x38)
    lim = sat(A.gq(cfg + (0x1400 if mode in (1, 2, 3, 4, 6) else 0x1408 if mode == 5 else 0x13F8)), 1)
    tw = []
    if now <= lim:
        tw = [A.gq(cache + o + 8 * op) for o in (0x1B0, 0x1D0, 0x1F0, 0x1C0, 0x1E0, 0x200)]
        tw = [t for t in tw if t]
        l = A.gq(cache + 0x140 + 0x20 * op); tw += [A.gq(l + 8 * i) for i in range(A.gq(cache + 0x158 + 0x20 * op))]
        H('마감 전')
        if now == lim: H('딱 마감')
    else: H('마감 뒤')

    def hit(e, col):
        pe = e87(cache, A.gq(e + 0x5b8))
        if not pe: H('선수 없음 패닉'); raise O.Panic('p')
        tm, p = A.gq(pe + 0x820), A.gd(pe + 0x8B0)
        row = c['tab'] + 0x1090 * tm + 0x350 * p + 8 * col
        ch = A.gd(e + 0x68) == 15
        v = 0
        if R0(e)[0] & 0xff or A.gq(e + 0xB0) <= T: v = max(v, A.gq(row)); H('평타 준비')
        if R1(e)[0] & 0xff or not ch or A.gq(e + 0xB8) <= T: v = max(v, A.gq(row + 0x28)); H('스킬1 준비')
        if R2(e)[0] & 0xff or not ch or A.gq(e + 0xC0) <= T: v = max(v, A.gq(row + 0x50)); H('스킬2 준비')
        return v, (A.gq(row + 0x190) + A.gq(row + 0x1B8) + A.gq(row + 0x1E0)) & M
    Be = Re = 0
    for e in near:
        b, q = hit(e, ps); Be += b; Re += q
    xg = min(100, A.gq(P + 0x230))
    a0 = 80 + (80000 - 800 * xg) // 1000
    if A.gb(P + 0x2C1): An, Bn, Cn = 0, 67, 32; H('공격적')
    elif A.gb(P + 0x2C2): An, Bn, Cn = 240, 67, 32; H('수비적')
    else: An, Bn, Cn = a0, 45 + 450 * xg // 1000, 15 + 350 * xg // 1000; H('기본 성향')
    g = 0
    if A.gb(P + 0x2C0) == 1 and W['mode'] == 0:
        a = (A.gq(cache + 0x398), A.gq(P + 0x818), now, T, min(100, A.gq(P + 0x210)), A.gq(P + 0x278), A.gq(P + 0x298))
        L(('lapse',) + a); g = lapse_v(*a) & 0xff
        g = g - 256 if g > 127 else g; H('굴림')
    for e in near + far:
        pc = e87(cache, A.gq(e + 0x5b8))
        if not pc:
            H('후보 선수 없음 패닉'); raise O.Panic('p')
        col = A.gd(pc + 0x8B0)
        Bu = Ru = 0
        for a in al:
            b, q = hit(a, col); Bu += b; Ru += q
        Bt, Rt = Be, Re
        for s in tw:
            d = D2(s, e)
            if d <= 150000 ** 2:
                if d == 150000 ** 2: H('딱 포탑 거리')
                if A.gd(s + 0x4B8) == 0xffffffff:
                    H('포탑 칸 패닉'); return PANIC
                a = (a1, ctx, s + 0x488, s, me); L(('tow',) + a); dm = tow_v(*a)
                dv = max(1, s32(A.gd(s + 0x3F4)) + 100); o = A.gq(s + 0x568)
                iv = max(3, 100 * t90(o) // dv)
                if A.gd(s + 0x68) != 15: iv += max(3, 100 * t80(o) // dv)
                Bt += dm; Rt += dm * T // iv; H('포탑 몫')
        K = T * sat(A.gq(e + 0x668), Bu) // max(1, Ru); D = T * sat(A.gq(me + 0x668), Bt) // max(1, Rt)
        if pr is not None:
            spd = A.gq(e + 0x638)
            pr.append(dict(e=e, Bu=Bu, Ru=Ru, Be=Bt, Re=Rt, D=D, A=An, A2=a0, B=Bn, C=Cn, Tm=min([isqrt(D2(s, e)) for s in tw] or [99999999]) // max(1, spd) if tw else 99999999))
            continue
        if g <= 0:
            if K > sat(D, An):
                H('거절1'); continue
            if K == sat(D, An): H('거절1 같음')
        else:
            if K > D:
                H('거절1 들뜸'); continue
            if K == D: H('들뜸 같음')
        if A.gb(P + 0x2C1) and g <= 0 and K > sat(D, a0):
            a = (a1, ctx, P, me, e); L(('chase',) + a)
            if chase_v(*a) & 0xff:
                H('거절2'); continue
            H('거절2 통과')
        if tw:
            spd = A.gq(e + 0x638)
            if spd == 0:
                H('이속 0 패닉'); return PANIC
            Tm = min(isqrt(D2(s, e)) for s in tw) // spd
        else:
            Tm = 99999999; H('포탑 없음')
        ok = False
        if W['mode'] == 0 and K < T:
            a = (a1, ctx, P, me, e); L(('chase',) + a)
            if chase_v(*a) & 0xff == 0: ok = True; H('바로 받음')
            else: H('바로 못 받음')
        if not ok:
            if A.gq(me + 0x638) > A.gq(e + 0x638):
                if K < sat(Tm, Cn): ok = True; H('빠름 받음')
                else:
                    H('빠름 버림')
                    if K == sat(Tm, Cn): H('빠름 딱 같음')
            else:
                if A.gd(me + 0x4B8) == 0xffffffff:
                    H('내 칸 -1 패닉'); return PANIC
                o = eobj(me, 0x488)
                rg = A.gq(me + 0x498) + A.gq(me + 0x4A0) * (A.gq(me + 0x5C0) - 1) + A.gq(me + 0x430) + v228(o, me) + (rad(me) if A.gd(me + 0x4B8) == 0 else 0) + rad(e)
                d = D2(me, e); inr = d <= rg * rg
                if not inr and d <= (rg + v220(o, me, e)) ** 2: inr = True; H('사거리 덧붙임')
                if not inr: H('느림 사거리 밖')
                elif K < Bn and K < sat(Tm, Cn): ok = True; H('느림 받음')
                else:
                    H('느림 버림')
                    if K == Bn: H('느림 딱 B')
        if ok:
            if K < 60: H('기한 60')
            else: H('기한 K')
            return ((1, A.gq(e + 0x5b8), now + max(K, 60)), tuple(LOG))
    H('없음')
    return ((0,), tuple(LOG))


MUT = [("g <= 0:", "g < 0:"), ("if K > sat(D, An)", "if K >= sat(D, An)"), ("if K > D:", "if K >= D:"), ("K > sat(D, a0)", "K >= sat(D, a0)"), (">= 40", "> 40"), ("<= 0x9502F8", "< 0x9502F8"), ("(150000 ** 2 + 1)", "(150000 ** 2)"),
       ("far_v(*k) < T", "far_v(*k) <= T"), ("near + far", "far + near"), ("now <= lim", "now < lim"), ("80000 - 800 * xg", "80000 - 700 * xg"), ("45 + 450", "45 + 350"), ("15 + 350", "15 + 450"), ("240, 67, 32", "240, 67, 33"), ("0, 67, 32; H('공", "0, 68, 32; H('공"),
       ("= 99999999; H", "= 0; H"), ("K < T:", "K <= T:"), ("A.gq(me + 0x638) > A", "A.gq(me + 0x638) >= A"), ("K < Bn and", "K <= Bn and"), ("K < sat(Tm, Cn): ok = True; H('빠", "K <= sat(Tm, Cn): ok = True; H('빠"), ("max(K, 60)", "max(K, 61)"), ("iv += max", "iv = max"), ("max(3, 100 * t90", "max(4, 100 * t90"), ("Be += b; Re += q", "Be += b; Re = q"),
       ("Bu += b", "Bu = max(Bu, b)"), ("A.gq(e + 0xB0) <= T", "A.gq(e + 0xB0) < T"), ("A.gq(e + 0xB8) <= T", "A.gq(e + 0xB8) < T"), ("A.gq(e + 0xC0) <= T", "False"), ("R1(e)[0] & 0xff or", ""), ("R2(e)[0] & 0xff or", ""), ("row + 0x1E0", "row + 0x208"), ("hit(e, ps)", "hit(e, A.gd(e + 0xD8))"), ("col = A.gd(pc + 0x8B0)", "col = A.gd(e + 0xD8)"), ("A.gd(pe + 0x8B0)", "A.gd(e + 0xD8)"), ("hit(a, col)", "hit(a, ps)"), ("d <= 150000 ** 2:", "d < 150000 ** 2:"),
       ("D2(s, e)\n            if d <=", "D2(s, me)\n            if d <="), ("if A.gd(me + 0x4B8) == 0 else 0", "if A.gd(me + 0x4B8) <= 1 else 0"), ("v228(o, me) + ", ""), ("0x1400 if mode in (1, 2, 3, 4, 6)", "0x1400 if mode in (1, 2, 3, 4, 7)"), ("0x1D0, 0x1F0, 0x1C0", "0x1C0, 0x1D0, 0x1F0"), ("- 1) + A.gq(me + 0x430)", "+ 0) + A.gq(me + 0x430)")]
if __name__ == '__main__': finish(0xf2abd0, gen, orig, impl, MUT, 3000)
