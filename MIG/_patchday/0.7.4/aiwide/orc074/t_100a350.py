# -*- coding: utf-8 -*-
import x2h as X
from x2h import O, H, s64, MASK, tdiv
F = H.fn(0x100a350)
ST = {}
A0 = [None]


def score(tag, side, tgt):
    h = X.hsh(tag, side, ST['idx'].get(tgt, 999), ST['salt'])
    return (h % 400) - 150


def cb_base(clo, tgt):
    side = O.rd(X.struct.unpack('<Q', O.rd(clo, 8))[0], 1)[0]
    return score(1, side, tgt)


def cb_d70(clo, tgt):
    side = O.rd(X.struct.unpack('<Q', O.rd(clo + 8, 8))[0], 1)[0]
    return score(2, side, tgt)


X.redirect(0xfe8bb0, cb_base)
X.redirect(0xfe8d70, cb_d70)
VT = X.vt({0x218: lambda d: ST['rng'] if d == ST['eff'] + 16 else 1 / 0})


def gen(A, R):
    cache = A.alloc(0x600); ctx = A.alloc(0x40); pl = A.alloc(0xa00); slot = A.alloc(0x40); eff = A.alloc(0x40)
    cfg = A.alloc(0x100); A.q(cfg, X.bump()); A.q(ctx + 8, cfg)
    A.q(ctx, cache); A.q(slot, eff); A.q(slot + 8, VT)
    team = R.randrange(2); A.q(pl + 0x820, team)
    idx = {}; champs = []
    cx, cy = R.randrange(200000, 700000), R.randrange(200000, 700000)
    for t in range(2):
        for i in range(5):
            e = A.alloc(0x700)
            A.q(e + 8, t); A.d(e + 0x68, 15); idx[e] = t * 5 + i
            r = R.random()
            if r < .35:
                dx, dy = R.choice([(80000, 0), (80001, 0), (0, 80000), (48000, 64000), (48001, 64000), (-80000, 0), (0, -80001), (1, -80000)])
            elif r < .8:
                dx, dy = R.randrange(-60000, 60000), R.randrange(-60000, 60000)
            else:
                dx, dy = R.randrange(-200000, 200000), R.randrange(-200000, 200000)
            A.q(e + 0x658, cx + dx); A.q(e + 0x660, cy + dy)
            champs.append(e)
            if R.random() < .85:
                A.q(cache + 0x210 + 0x28 * t + 8 * i, e)
    caster = champs[team * 5 + R.randrange(5)]
    if R.random() < .1: A.q(caster + 8, 1 - team)          # 시전자 팀 ≠ 선수 팀
    tgt = R.choice(champs)
    if R.random() < .1: tgt = caster
    A.q(tgt + 0x658, cx); A.q(tgt + 0x660, cy)
    for e in (caster, tgt):
        if R.random() < .12: A.q(e, R.choice([1, 2]))
    if R.random() < .08: A.d(tgt + 0x68, R.choice([3, 4, 14, 16, 0]))
    j = R.choice([0, 30, 44, 45, 80, 100, 120, 250, R.randrange(0, 300)])
    d = R.choice([1000, 1000, 900, 500, 0, 1100, R.randrange(0, 2000)]); mm = R.choice([1000, 1000, 800, 1200, R.randrange(0, 2000)])
    if R.random() < .04: j = MASK - R.randrange(0, 500)
    if R.random() < .04: d = MASK - R.randrange(0, 500)
    if R.random() < .04: mm = MASK - R.randrange(0, 2000)
    A.q(pl + 0x218, j); A.q(pl + 0x288, d); A.q(pl + 0x280, mm)
    ST.update(idx=idx, salt=R.randrange(1 << 30), rng=R.random() < .75, eff=eff)
    return dict(cache=cache, ctx=ctx, pl=pl, slot=slot, team=team, caster=caster, tgt=tgt, a7=R.randrange(2), q=(j, d, mm), rng=ST['rng'])


def impl(A, c, E):
    t = c['tgt']; k = c['caster']
    if A.gd(t + 0x68) != E.v('kind', 15, 14):
        E.hit('notchamp'); return 0
    side = 1 if A.gq(t) == A.gq(k) and (A.gq(t) != 0 or A.gq(t + 8) == A.gq(k + 8)) else 0
    E.hit('side%d' % side)
    if E.m == 'side0' : side = 1 if A.gq(t + 8) == A.gq(k + 8) else 0
    base = score(1, side, t)
    if not c['rng']:
        total = score(2, side, t); E.hit('single')
    else:
        tm = c['team'] if side else 1 - c['team']
        if E.m == 'tm': tm = A.gq(t + 8)
        n = 0; total = 0
        for i in range(5):
            e = A.gq(c['cache'] + 0x210 + 0x28 * tm + 8 * i)
            if not e: continue
            if X.d2(A.gq(e + 0x658), A.gq(e + 0x660), A.gq(t + 0x658), A.gq(t + 0x660)) < 80000 ** 2 + E.v('rad', 1, 0):
                total += score(2, side, e); n += 1
        E.hit('n%d' % min(n, 3))
        if not (c['a7'] or n >= E.v('n2', 2, 1)):
            E.hit('half'); total = tdiv(total, 2) if E.m != 'floor' else total // 2
    j, d, mm = c['q']
    q = (((j * d) & MASK) // 1000 * mm & MASK) // 1000
    q = min(E.v('q100', 100, 101), q)
    E.hit('q<44' if q < 44 else 'q100' if q == 100 else 'q')
    w = s64((total - base) * (E.v('18', 18, 17) * q - E.v('800', 800, 801)))
    return (base + (tdiv(w, 1000) if E.m != 'fl2' else w // 1000)) & MASK


def call(A, c):
    return F(0x1234, c['ctx'], c['pl'], c['caster'], c['slot'], c['tgt'], c['a7'])[0]


X.run('100a350', gen, call, impl, ['notchamp', 'side0', 'side1', 'single', 'n0', 'n1', 'n2', 'n3', 'half', 'q<44', 'q100', 'q'],
      ['kind', 'side0', 'tm', 'rad', 'n2', 'floor', 'q100', '18', '800', 'fl2'], ncase=10000)
