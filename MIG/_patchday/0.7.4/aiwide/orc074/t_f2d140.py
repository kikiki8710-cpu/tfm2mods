# -*- coding: utf-8 -*-
"""f2d140 본진 방어 필요 인원. fdb500·fd96c0·fd5360 콜백, 1652360·11c35e0·16487e0 원본, 월드 vt 콜백."""
from c91 import *
F = H.fn(0xf2d140)
ST = {}


def q(a): return struct.unpack('<Q', O.rd(a, 8))[0]


def sdb(team, ctx, *_):
    assert (team, ctx) == (ST['team'], ST['ctx']); return 0xee00 | ST['reach']


def s96(a1, pl, ctx, *_):
    assert (a1, pl, ctx) == (0x1234, ST['pl'], ST['ctx']); return (ST['late'], 77)


def s53(out, a1, pl, ctx, *_):
    assert (a1, pl, ctx) == (0x1234, ST['pl'], ST['ctx'])
    C.memmove(out, struct.pack('<QQQQ', 0xcafe00 | ST['th'][0], ST['th'][1], 7, 9), 32); return out


def v40(w, *_):
    assert w == ST['w']; return (ST['mm'][0], ST['mm'][1])


def vf8(w, team, i, *_):
    assert (w, team) == (ST['w'], ST['team']); return 0x5500 | ST['vis'][i]


def v208(w, i, *_):
    assert w == ST['w']; return ST['ids'].get(i, 0)


redirect(0xfdb500, sdb); redirect(0xfd96c0, s96); redirect(0xfd5360, s53)
C40, CF8, C208 = cb(v40), cb(vf8), cb(v208)
LANES = {0: (0, 1, 2), 7: (0, 1, 2), 8: (0, 1, 2), 1: (2,), 3: (2,), 2: (0,), 4: (1,), 5: (1, 2), 6: ()}


def gen(A, R):
    cache = A.alloc(0x500); S = A.alloc(0x80); ctx = A.alloc(0x30); A.q(ctx, cache); A.q(ctx + 8, S)
    A.q(S, bump(A, 0x4000)); mode = R.choice([0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8]); A.b(S + 0x38, mode)
    w = A.alloc(16); vt = A.alloc(0x400); A.q(vt + 0x40, C40); A.q(vt + 0xf8, CF8); A.q(vt + 0x208, C208); A.q(cache + 0x380, w); A.q(cache + 0x388, vt)
    team = R.choice([0, 1] * 25 + [2, U]); pl = A.alloc(0x8c0); A.q(pl + 0x820, team); tm = team if team < 2 else 0
    mm = A.alloc(0x300); A.q(mm + 0x240, R.choice([0, 0, 1, 100])); A.q(mm + 0x248, R.choice([0, 0, 1, 100]))
    for l in range(3):
        for t in range(2): A.q(cache + 0x2b0 + 0x10 * l + 8 * t, R.choice([0, 1, 2, 3, 6] if R.random() < .6 else [1, 2]))
    ids = {}; nid = [10]

    def ent(kind):
        e = A.alloc(0x6b8); nid[0] += 1; A.q(e + 0x5b8, nid[0]); A.d(e + 0x68, kind); ids[nid[0]] = e; return e
    nx = {}
    for t in range(2):
        if R.random() < .985:
            nx[t] = ent(5); A.q(nx[t] + 0x658, 500000 + R.randrange(1000)); A.q(nx[t] + 0x660, 500000); A.q(cache + 0x1a0 + 8 * t, nx[t])
    n0 = nx.get(tm); bx, by = (A.gq(n0 + 0x658), A.gq(n0 + 0x660)) if n0 else (0, 0)

    def put(e, rad):
        r = R.random()
        if r < .35: A.q(e + 0x658, bx + R.choice([rad, rad, rad + 1, rad - 1, -rad % (1 << 32) if bx < rad else 0])); A.q(e + 0x660, by + R.choice([0, 0, 0, 1]))
        elif r < .5: A.q(e + 0x658, bx - min(rad, bx)); A.q(e + 0x660, by)
        else: A.q(e + 0x658, R.randrange(0, 1200000)); A.q(e + 0x660, R.randrange(0, 1200000))
    many = R.random() < .5; quiet = R.random() < .3
    vis = {}
    for t in range(2):
        for i in range(5):
            if R.random() < .85:
                e = ent(15); A.q(cache + 0x210 + 0x28 * t + 8 * i, e); put(e, 300000 if not quiet else 900000); vis[A.gq(e + 0x5b8)] = R.choice([0, 1, 1]); A.q(e + 0x668, R.choice([0, 100]))
    tgts = [ent(k) for k in (5, 4, 4, 4, 4, 4, 4, 15, 3, 2, 6, 0)]
    for i, e in enumerate(tgts[1:7]): A.b(e + 0x128, (0, 1, 2, 3, 4, 5)[i])
    A.b(tgts[-1] + 0x128, 3)
    for t in range(2):
        for off in (0, 0x80, 0xc0):
            n = R.choice([0, 1, 2, 3, 4] if not quiet else [1, 2, 3, 4]) if many else R.choice([0, 0, 0, 0, 1])
            lst = A.alloc(8 * n + 8); A.q(cache + 0x20 * t + off, lst); A.q(cache + 0x20 * t + off + 0x18, n)
            for i in range(n):
                e = ent(R.choice([3] * 9 + [2])); A.q(lst + 8 * i, e); put(e, 150000)
                A.b(e + 0x88, R.choice([1, 1, 1, 0])); A.q(e + 0x90, A.gq(R.choice(tgts[:1] + tgts[4:6] if R.random() < (.6 if not quiet else .9) else tgts) + 0x5b8) if R.random() < .95 else 99999)
    ST.update(team=team, ctx=ctx, pl=pl, w=w, ids=ids, vis=vis, reach=R.choice([0] * 12 + [1]), late=R.choice([0, 1, 1, 2]), th=(R.choice([0, 1, 1]), R.choice([0, 1, 2, 3, 4, 5] if not quiet else [0, 0, 1])),
              mm=(R.choice([0] * 40 + [1, 2]), mm))
    return dict(cache=cache, S=S, ctx=ctx, pl=pl, mm=mm, mode=mode)


def call(A, c):
    return F(0x1234, 0x99, c['pl'], c['ctx'])[0]


def impl(A, c, m, B):
    if ST['reach']: B['평타 닿음 5'] += 1; return 5
    cache = c['cache']; team = ST['team']
    P = 0
    if (ST['late'] == 1 if m != 'late' else ST['late'] != 0):
        if ST['th'][0]: P = ST['th'][1]; B['P 있음'] += 1
        else: B['P 결과 없음'] += 1
    else: B['P 늦지 않음'] += 1
    mode = c['mode']
    if 1 <= mode <= 6: A_ = False; B['A 모드 1~6'] += 1
    else:
        if ST['mm'][0] != 0: B['월드 종류 패닉'] += 1; return 'PANIC'
        if team >= 2: B['팀 패닉'] += 1; return 'PANIC'
        A_ = q(c['mm'] + 0x240 + 8 * ((1 - team) if m != 'buffteam' else team)) != 0
        B['A 참' if A_ else 'A 거짓'] += 1
    if team >= 2: B['팀 패닉'] += 1; return 'PANIC'
    nx = q(cache + 0x1a0 + 8 * team)
    if not nx: B['넥서스 없음 패닉'] += 1; return 'PANIC'
    L = any(q(cache + 0x2b0 + 0x10 * l + 8 * (team if m != 'lteam' else 1 - team)) == 0 for l in (LANES[mode] if m != 'lane' else LANES[mode][:2]))
    B['모드%d' % mode] += 1; B['L 참' if L else 'L 거짓'] += 1
    nxp = (q(nx + 0x658), q(nx + 0x660))
    mins = []
    for off in (0, 0x80, 0xc0):
        b = cache + 0x20 * (1 - team) + off
        mins += [q(q(b) + 8 * i) for i in range(q(b + 0x18))]
    N = any((d2(q(e + 0x658), q(e + 0x660), *nxp) < 150000 ** 2 + (1 if m != 'n150' else 0)) for e in (mins if m != 'nolane3' else mins[:q(cache + 0x20 * (1 - team) + 0x18)]))
    B['N 참' if N else 'N 거짓'] += 1
    Sx = 0
    for i in range(5):
        e = q(cache + 0x210 + 0x28 * (1 - team) + 8 * i)
        if not e: B['상대 널'] += 1; continue
        if m == 'alive' and q(e + 0x668) == 0: continue
        if d2(q(e + 0x658), q(e + 0x660), *nxp) > 300000 ** 2 - (1 if m == 's300' else 0): B['상대 멂'] += 1; continue
        B['상대 보임' if ST['vis'][q(e + 0x5b8)] else '상대 안 보임'] += 1
        Sx += ST['vis'][q(e + 0x5b8)] if m != 'novis' else 1
    if A_ and N: add = 2; B['가산 A∧N'] += 1
    elif A_: add = int(L); B['가산 A∧¬N'] += 1
    elif N: add = 1; B['가산 ¬A∧N'] += 1
    else: add = 0 if m != 'addL' else int(L); B['가산 없음'] += 1
    Sx += add
    qn = 0
    for e in mins:
        if A.gd(e + 0x68) != 3: B['q 미니언 아님'] += 1; continue
        if A.gb(e + 0x88) == 0: B['q 대상 없음'] += 1; continue
        t = ST['ids'].get(q(e + 0x90), 0)
        if not t: B['q 대상 개체 없음'] += 1; continue
        k = A.gd(t + 0x68)
        if k == 5 or (k == 4 and A.gb(t + 0x128) in ((3, 4) if m != 'tw' else (2, 3, 4))): qn += 1; B['q 셈'] += 1
        else: B['q 다른 대상'] += 1
    Cx = 0 if qn == 0 else (1 if qn < (6 if m != 'q7' else 7) else 2)
    B['C=%d' % Cx] += 1
    r = max(P, Sx, Cx) if m != 'sum' else max(P, Sx) + Cx
    B['답=P' if r == P and r > max(Sx, Cx) else '답=S' if r == Sx and r > max(P, Cx) else '답=C' if r == Cx and r > max(P, Sx) else '답 동률'] += 1
    return r


if __name__ == '__main__':
    run('f2d140', gen, call, impl,
        ['평타 닿음 5', 'P 있음', 'P 결과 없음', 'P 늦지 않음', 'A 모드 1~6', '월드 종류 패닉', '팀 패닉', 'A 참', 'A 거짓', '넥서스 없음 패닉', 'L 참', 'L 거짓', 'N 참', 'N 거짓', '상대 널', '상대 멂', '상대 보임', '상대 안 보임',
         '가산 A∧N', '가산 A∧¬N', '가산 ¬A∧N', '가산 없음', 'q 미니언 아님', 'q 대상 없음', 'q 대상 개체 없음', 'q 셈', 'q 다른 대상', 'C=0', 'C=1', 'C=2', '답=P', '답=S', '답=C', '답 동률'] + ['모드%d' % i for i in range(9)],
        ['late', 'buffteam', 'lteam', 'lane', 'n150', 'nolane3', 'alive', 's300', 'novis', 'addL', 'tw', 'q7', 'sum'], ncase=8000)
