# -*- coding: utf-8 -*-
"""100adf0(rcx=sret, rdx=a2(10870b0 첫 인자), r8=선수, r9=[Cache,설정묶음,BB], a5=나, a6=이전 flee_dir{바이트, dx, dy}) 16방향 도주 시뮬레이션.
1e8ec20·1e9eb90·1e8ef20·1e9d160(rcx=적) · 10870b0(a2, 문맥, 적, 나) 은 콜백. e87fd0 은 원본."""
import sys
pass
from c91 import *
import math
F = H.fn(0x100adf0); E87 = H.fn(0xe87fd0)
ST = {}
for _k, _rva in enumerate((0x1e8ec20, 0x1e9eb90, 0x1e8ef20, 0x1e9d160)):
    redirect(_rva, (lambda k: lambda e, *_: ST['rdy'][(k, e)])(_k))


def rmax(a, b, c, d):
    h = hsh(ST['seed'], a, b, c, d)
    return [0, h % 50000, 20000 + h % 150000, h % 400000][h >> 62] + ST['bias']


redirect(0x10870b0, lambda a, b, c, d, *_: rmax(a, b, c, d))
DIRS = [(s64(struct.unpack('<Q', O.rd(BASE + 0x412A2C8 + 16 * i, 8))[0]), s64(struct.unpack('<Q', O.rd(BASE + 0x412A2D0 + 16 * i, 8))[0])) for i in range(16)]
I64MAX = (1 << 63) - 1


def gen(A, R):
    ST.clear(); ST.update(rdy={}, seed=R.getrandbits(40), bias=R.choice([0, 0, -20000 if R.random() < .3 else 0]))
    cache = A.alloc(0x500); cfg = A.alloc(0x1400); setp = A.alloc(0x40); ctx = A.alloc(0x20); bb = A.alloc(0x40)
    A.q(ctx, cache); A.q(ctx + 8, setp); A.q(ctx + 0x10, bb); A.q(setp + 8, cfg); A.q(setp, bump(A, 0x2000))
    tps = R.choice([60, 60, 60, 60, 30, 20, 10, 7, 4, 3, 1]) if R.random() < .97 else R.choice([0, -60, 120])
    A.q(cfg + 0x12f8, tps)
    mp = A.alloc(0x2000); A.q(setp + 0x20, mp)
    dens = R.choice([0, 0, .05, .15, .4])
    for k in range(900):
        if R.random() < dens: A.q(mp + 0x78 + 8 * k, R.choice([1, 2, 1 << 40, MASK]))
    my = R.randrange(2) if R.random() > .015 else R.choice([2, 5, MASK]); et = (1 - my) & U
    pl = A.alloc(0x900); A.q(pl + 0x820, my); mypos = R.randrange(5) if R.random() > .02 else 5; A.d(pl + 0x8b0, mypos)
    me = A.alloc(0x700); A.q(me + 0x5b8, 777)
    if R.random() < .25: mx, myy = R.choice([0, 1, 7999, 8000, 959999, 959998, 952000, 951999, 500]), R.choice([0, 1, 959999, 950000, 8000, 300000])
    else: mx, myy = R.randrange(960000), R.randrange(960000)
    A.q(me + 0x658, mx); A.q(me + 0x660, myy)
    v = R.choice([0, 1, 2, 3, 100, 400, 666, 1000, 1500, R.randrange(50, 2500)]) if R.random() < .97 else R.choice([MASK, (-500) & MASK])
    A.q(me + 0x638, v)
    tab = A.alloc(0x1090 * 2 + 0x100); A.q(cache + 0x3c8, tab)
    big = R.choice([5, 30, 100, 400])
    for t in range(2):
        for p in range(5):
            for q in range(5):
                b = tab + 0x1090 * t + 0x350 * p + 8 * q
                for o in (0, 0x28, 0x50, 0x78): A.q(b + o, R.choice([0, 1, big, 2 * big, -5, -big, R.randrange(0, 600)]))
                for o in (0x190, 0x1b8, 0x1e0): A.q(b + o, R.choice([0, 1, big, 2 * big, R.randrange(0, 300), R.randrange(0, 60), -7 if R.random() < .3 else 3]))
                A.q(b + 0x208, 9999)
    empty = R.random() < .03
    gp = R.choice([.95, .95, .95, .95, .95, .95, .1])
    for t in range(2):
        for p in range(5):
            if R.random() < R.choice([.3, .7]) or (empty and t == et): continue
            e = A.alloc(0x6f0); ident = t * 5 + p + 1
            A.q(e + 0x5b8, ident); A.q(e + 8, t)
            A.d(e + 0x68, 15 if R.random() < .8 else R.randrange(15))
            r = R.random()
            if r < .06: x, y = mx, myy
            elif r < .12: x, y = mx + R.choice([-1, 1]), myy
            else:
                rr = R.choice([3000, 30000, 100000, 250000]); x, y = mx + R.randint(-rr, rr), myy + R.randint(-rr, rr)
            A.q(e + 0x658, x); A.q(e + 0x660, y); A.q(e + 0x638, R.choice([0, 100, 400, 666, 900, R.randrange(0, 1500)]))
            for o in range(0x70, 0x240, 8): A.q(e + o, max(0, tps + R.choice([-1, 0, 1, 100])) if R.random() < .95 else MASK)
            for k in range(4): ST['rdy'][(k, e)] = R.choice([0, 0, 1]) | R.choice([0, 0xab00])
            n = R.choice([0, 0, 0, 1, 2, 4]); cc = A.alloc(0x28 * n + 8); A.q(e + 0x2c0, cc); A.q(e + 0x2c8, n)
            for j in range(n): A.d(cc + 0x28 * j, R.choice([3, 4, 3, 4, 0, 1, 2, 5, 6, 11])); A.d(cc + 0x28 * j + 4, R.getrandbits(32))
            A.q(cache + 0x210 + 0x28 * t + 8 * p, e)
            if R.random() < gp:
                g = A.alloc(0x900); A.q(g + 0x820, t if R.random() < .97 else R.choice([1 - t, 1 - t, 2])); A.d(g + 0x8b0, p if R.random() < .5 else R.randrange(5) if R.random() < .99 else 5)
                A.q(cache + 0x260 + 0x28 * t + 8 * p, g)
    hp = R.choice([1, 50, 300, 1000, 3000, 8000, 20000, R.randrange(1, 4000)]) if R.random() < .95 else R.choice([0, (-5) & MASK, 10 ** 9])
    A.q(me + 0x668, hp)
    prev = A.alloc(0x20); dd = R.choice(DIRS)
    A.b(prev, R.choice([0, 1, 1])); A.q(prev + 8, dd[0]); A.q(prev + 16, dd[1] if R.random() < .9 else 5)
    out = A.alloc(0x40)
    for o in range(0, 0x40, 8): A.q(out + o, 0xEEEEEEEEEEEEEEEE)
    c = dict(out=out, a2=R.getrandbits(40), pl=pl, ctx=ctx, me=me, prev=prev, cache=cache, my=my, et=et, mypos=mypos, tps=tps, mp=mp, tab=tab)
    # 여러 방향이 동점이 되도록: 가끔 HP 를 크게/속도 0
    if R.random() < .15: A.q(me + 0x638, 0)
    return c


ATK = {15: 0xb0, 3: 0xb8, 4: 0x110, 6: 0xe8, 9: 0xe8, 7: 0xd0, 8: 0x1e8, 0: 0x1e8, 1: 0x1e8, 10: 0xb0, 15: 0xb0, 11: 0xc8, 13: 0xc8, 12: 0xf0, 14: 0xc0}


def i64(x): return s64(x & U)


def impl(A, c, m, B):
    my, et, cache, me, tps, tab = c['my'], c['et'], c['cache'], c['me'], i64(c['tps']), c['tab']
    if my > 1:
        B['팀 패닉'] += 1; return 'PANIC'
    es = [A.gq(cache + 0x210 + 0x28 * et + 8 * p) for p in range(5)]
    es = [e for e in es if e]
    if not es:
        B['적 없음'] += 1; return (0,)
    Hh = (7 if m == 'H7' else 6) * tps
    s = tdiv(tps, 4) if m == 'tdiv' else tps >> 2
    if s < 2:
        s = 1; B['걸음 1'] += 1
    v = A.gi(me + 0x638)
    if v < 2:
        v = 1; B['속도 1'] += 1
    hp0 = A.gi(me + 0x668); mx, myy = A.gi(me + 0x658), A.gi(me + 0x660)
    L = []
    for e in es:
        g = E87(cache, A.gq(e + 0x5b8))[0]
        if not g:
            B['선수 없음'] += 1; continue
        tm, pos = A.gq(g + 0x820), A.gd(g + 0x8b0)
        if tm > 1:
            B['선수 패닉'] += 1; return 'PANIC'
        if pos == 5 or c['mypos'] == 5: B['포지션 5'] += 1
        E = tab + 0x1090 * tm + 0x350 * pos + 8 * c['mypos']
        cc = [A.gd(A.gq(e + 0x2c0) + 0x28 * j) for j in range(A.gq(e + 0x2c8))]
        a = 0
        if 3 in cc and m != 'cc3': B['CC3'] += 1
        else: a = A.gi(E + 0x190)
        if 4 in cc and m != 'cc4': B['CC4'] += 1
        else: a += A.gi(E + 0x1b8) + A.gi(E + 0x1e0)
        if m == 'ult_ps': a += A.gi(E + 0x208)
        ty = A.gd(e + 0x68); champ = ty == 15
        b = 0; tp = tps & U
        def small(x): return x <= tp if m != 'cd_lt' else x < tp
        # 평타
        if ST['rdy'][(0, e)] & 0xff: ok = True; B['평타 준비'] += 1
        elif ty in (2, 5): ok = True; B['평타 2·5'] += 1
        else:
            ok = small(A.gq(e + ATK[ty])); B['평타 쿨 %s%s' % ('안' if ok else '밖', '' if champ else '(비챔피언)')] += 1
        if ok: b = max(0, A.gi(E)) if m != 'neg0' else A.gi(E)
        for k, co, to, nm in ((1, 0xb8, 0x28, '스킬1'), (2, 0xc0, 0x50, '스킬2'), (3, 0xc8, 0x78, '궁')):
            if ST['rdy'][(k, e)] & 0xff: ok = True; B[nm + ' 준비'] += 1
            elif not champ and m != 'champ': ok = True; B[nm + ' 비챔피언'] += 1
            else:
                ok = small(A.gq(e + co)); B['%s 쿨 %s' % (nm, '안' if ok else '밖')] += 1
            if ok:
                x = A.gi(E + to)
                if m == 'sumB': b += x
                elif x > b: b = x; B[nm + ' 교체'] += 1
        ex, ey = A.gi(e + 0x658), A.gi(e + 0x660)
        dx, dy = mx - ex, myy - ey
        d = math.isqrt(dx * dx + dy * dy)
        gap = d - i64(rmax(c['a2'], c['ctx'], e, me) if m != 'rmswap' else rmax(c['a2'], c['ctx'], me, e))
        if d == 0: B['거리 0'] += 1
        L.append((gap, A.gi(e + 0x638), a, b, dx, dy, d or 1))
    if not L:
        B['선수 있는 적 없음'] += 1; return (0,)
    if Hh <= 0: B['H<=0'] += 1
    best = None
    pf, px, py = A.gb(c['prev']), A.gi(c['prev'] + 8), A.gi(c['prev'] + 16)
    for dx, dy in DIRS:
        w = 0; lim = v * Hh
        step = 8000 if m != '8001' else 8001
        while w < lim:
            x = mx + tdiv(dx * (w + step), 1000); y = myy + tdiv(dy * (w + step), 1000)
            if x < 0 or y < 0 or x > 959999 or y >= 960000:
                B['맵 밖'] += 1; break
            if A.gq(c['mp'] + 0x78 + 0xf0 * (y // 32000) + 8 * (x // 32000)):
                B['막힘'] += 1; break
            w += step
        else: B['길 끝까지'] += 1
        hp, t = hp0, 0
        gs = [x[0] for x in L]; hit = [False] * len(L)
        while True:
            if t >= Hh if m != 'tgt' else t > Hh:
                sc = I64MAX; rest = hp; B['버팀'] += 1; break
            mv = min(w, v * s)
            if mv == w: B['남은 길 짧음'] += 1
            for k, (g0, sp, a, b, ddx, ddy, d) in enumerate(L):
                dot = dx * ddx + dy * ddy
                if m == 'divorder': adv = tdiv(mv * dot, d * 1000)
                else: adv = tdiv(mv * tdiv(dot, d), 1000)
                gs[k] += adv - s * sp
                if (gs[k] <= 0 if m != 'g_lt' else gs[k] < 0):
                    if not hit[k] or m == 'Bmany':
                        hit[k] = True; hp -= b; B['첫 한 방'] += 1
                    hp -= tdiv(a * s, tps); B['지속'] += 1
                    if gs[k] == 0: B['g=0'] += 1
            w -= mv; t += s
            if hp <= 0 if m != 'hp_lt' else hp < 0:
                sc = t if m != 'tstart' else t - s
                rest = 0 if m != 'rest' else hp; B['죽음'] += 1; break
        pr = int(bool(pf) and px == dx and py == dy)
        if best is None: best = (sc, pr, rest, dx, dy)
        else:
            k1, k0 = (sc, pr, rest), best[:3]
            if m == 'nopr': k1, k0 = (sc, rest), (best[0], best[2])
            if m == 'order': k1, k0 = (sc, rest, pr), (best[0], best[2], best[1])
            if k1 > k0 or (m == 'tie' and k1 == k0):
                B['교체 ' + ('점수' if sc != best[0] else '선호' if pr != best[1] else 'HP')] += 1
                best = (sc, pr, rest, dx, dy)
            elif k1 == k0: B['완전 동률'] += 1
    B['결과'] += 1
    return (1, best[3], best[4], best[0])


def call(A, c):
    rax = F(c['out'], c['a2'], c['pl'], c['ctx'], c['me'], c['prev'])[0]
    if rax != c['out']: return ('rax', rax)
    o = c['out']
    if A.gq(o + 0x20) != 0xEEEEEEEEEEEEEEEE: return ('넘침',)
    f = A.gq(o)
    if f != 1: return (f,)
    return (f, A.gi(o + 8), A.gi(o + 16), A.gi(o + 24))


BR = ['팀 패닉', '적 없음', '걸음 1', '속도 1', '선수 없음', '선수 패닉', 'CC3', 'CC4', '평타 준비', '평타 2·5', '평타 쿨 안', '평타 쿨 밖', '평타 쿨 안(비챔피언)', '평타 쿨 밖(비챔피언)', '거리 0', '선수 있는 적 없음', '맵 밖', '막힘', '길 끝까지',
      '남은 길 짧음', '첫 한 방', '지속', 'g=0', '죽음', '버팀', '교체 점수', '교체 선호', '교체 HP', '완전 동률', '결과', 'H<=0', '포지션 5'] + [a + b for a in ('스킬1', '스킬2', '궁') for b in (' 준비', ' 비챔피언', ' 쿨 안', ' 쿨 밖', ' 교체')]
if __name__ == '__main__':
    run('100adf0', gen, call, impl, BR, ['H7', 'cc3', 'cc4', 'ult_ps', 'cd_lt', 'neg0', 'champ', 'sumB', 'rmswap', '8001', 'divorder', 'g_lt', 'Bmany', 'hp_lt', 'tstart', 'tgt', 'rest', 'nopr', 'order', 'tie'], size=1 << 20, ncase=3000)
