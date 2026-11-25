# -*- coding: utf-8 -*-
"""fd41a0(rcx a1 → fd96c0 로만 넘김, rdx 선수, r8 ctx{Cache, 모델(+0x38 모드), BB}) → al 4비트.
ABI: e7c980 @e7ca5a~e7ca63 호출부 + 다른 명세의 「fd41a0(a1, 선수, ctx)」. fd96c0 은 콜백(기록 비교).
한 케이스에 2~3번 부른다: 같은 열쇠 다시(메모 적중 — 사이에 월드를 바꿔도 같은 값) · 틱+1 뒤(새로 계산)."""
from _x313 import *
F = fn(0xfd41a0)
PTS = [(48000, 528000), (240000, 720000), (432000, 912000)]
LINES = {0: [0, 1, 2], 7: [0, 1, 2], 8: [0, 1, 2], 1: [2], 3: [2], 2: [0], 4: [1], 5: [1, 2], 6: []}
B3 = [0x185, 0x1B1, 0x1AB]


def cb_96(a1, pl, ctx, *_):
    LOG.append(('fd96c0', a1, pl, ctx))
    return ST['f96']


redirect(0xfd96c0, cb_96)


def mklist(addr, items):
    p = ptrlist(items); A.q(addr, p); A.q(addr + 0x18, len(items))


def one(rng, cnt, m):
    hit = cnt.hit
    now = rng.choice([0, 5, 119, 120, 121, 1000, 50000])
    c = world(now=now, rng=rng)
    O.reset()
    LOG.clear()
    ctx = ST['ctx']; bb = ST['bb']
    team = rng.randrange(2)
    pl = player(team, rng.randrange(5))
    mode = rng.randrange(9)
    A.q(ST['cfgb'] + 0x38, mode)
    ST['f96'] = rng.choice([0, 1, 1, 2, 0x101, 0x100])
    nx, ny = (60000, 900000) if team == 0 else (900000, 60000)
    nx += rng.randrange(-5000, 5000); ny += rng.randrange(-5000, 5000)
    nex = ent(nx, ny, team, 0, 5)     # 넥서스는 널 검사 없이 읽힌다(정의역: 있음)
    A.q(c + 0x1A0 + 8 * team, nex)
    if nex: A.b(nex + 0x6B1, rng.choice([0, 1, 1, 2]))
    for L in range(3):
        for o in (0x1B0, 0x1C0):
            if rng.random() < .3: A.q(c + o + 0x20 * L + 8 * team, ent())
    et = 1 - team
    for i in range(5):
        if rng.random() < .1: continue
        k = rng.randrange(3)
        X, Y = PTS[k] if team == 0 else PTS[k][::-1]
        ex, ey = near_xy(rng, nx, ny, isqrt(d2(X, Y, nx, ny)) + rng.choice([-1, 0, 1, -5000, 5000, 0])) if nex else pos_xy(rng)
        if rng.random() < .25: ex, ey = X, Y       # 기준점 위 = 거리 같음
        e = ent(ex, ey, et, 0, 15)
        put_champ(et, i, e)
        ST['vis'][(team, eid(e))] = 1 if rng.random() < .3 else 0
        if rng.random() < .75: ST['pl'][eid(e)] = player(rng.choice([et, team]), rng.randrange(5))
    for i in range(5):
        A.q(lv(et, i), rng.choice([0, now, now - 120, now - 121, now - 119, U - 5]) & U)
        A.q(lv(team, i), rng.choice([0, now]))
    # 넥서스 포탑 목록
    nt = []
    for j in range(rng.choice([0, 1, 1, 2, 3])):
        tx, ty_ = near_xy(rng, nx, ny, rng.choice([20000, 40000, 80000]))
        nt.append(ent(tx, ty_, team, 0, 4))
    mklist(c + 0x140 + 0x20 * team, nt)
    D = d2e(nt[0], nex) if (nt and nex) else 0
    R = isqrt(D)
    # 적 라인 목록 3개(+0/+0x80/+0xC0), 원소 = 개체 포인터
    for off in (0, 0x80, 0xC0):
        items = []
        nn = rng.choice([0, 3, 5, 6, 7, 9])
        for j in range(nn):
            x, y = near_xy(rng, nx, ny, R + rng.choice([-1, 0, 1, -3000, 3000])) if nex else pos_xy(rng)
            mi = ent(x, y, et, 0, rng.choice([3, 3, 3, 4]))
            A.q(mi + 0x88, rng.choice([1, 1, 0, 2, 0x101]))
            A.q(mi + 0x90, eid(nex) if (nex and rng.random() < .3) else rng.getrandbits(10))
            items.append(mi)
        mklist(c + 0x20 * et + off, items)
        mklist(c + 0x20 * team + off, [])
    a1 = rng.getrandbits(48)
    seq = [('first',), ('same',) if rng.random() < .7 else ('tick',), ('tick',) if rng.random() < .5 else ('same',)]
    out = []
    snap = []
    for st in seq:
        if st[0] == 'tick':
            ST['now'] += 1; A.q(c + 0x390, ST['now'])
        if st[0] != 'first':
            ST['f96'] = rng.choice([0, 1])     # 메모 적중이면 반영 안 됨
        snap.append((ST['now'], ST['f96']))
        LOG.clear()
        w = go(lambda: F(a1, pl, ctx)[0] & 0xff)
        out.append((w, tuple(LOG)))

    def calc(now, f96):
        bits = 0
        if (f96 == 1 if m != 'al비교' else (f96 & 0xff) == 1):
            bits |= 1; hit('b0')
        if not nex: hit('넥서스없음'); raise PAN
        for L in LINES[mode]:
            if (A.gq(c + 0x1B0 + 0x20 * L + 8 * team) | A.gq(c + 0x1C0 + 0x20 * L + 8 * team)) != 0:
                hit('라인막힘'); continue
            X, Y = PTS[L] if (team == 0) != (m == '교환반대') else PTS[L][::-1]
            th = d2(X, Y, *xy(nex))
            got = False
            for i in range(5):
                e = A.gq(c + 0x210 + 0x28 * et + 8 * i)
                if not e: continue
                kn = ST['vis'].get((team, eid(e)), 0)
                if not kn:
                    pp = ST['pl'].get(eid(e), 0)
                    if pp:
                        pos = A.gd(pp + 0x8b0) if m != '칸번호' else i
                        kn = ((A.gq(lv(et if m != '내팀BB' else team, pos)) + (120 if m != '119' else 119)) & U) >= now
                    else:
                        hit('선수없음')
                if not kn: hit('모름'); continue
                q = d2e(e, nex)
                if q <= th if m != '미만' else q < th:
                    got = True; break
            if got:
                bits |= 2; hit('b1'); break
        if A.gb(nex + 0x6B1) != 0:
            for off in (0, 0x80, 0xC0):
                p = A.gq(c + 0x20 * et + off); n = A.gq(c + 0x20 * et + off + 0x18)
                if any(A.gd(x + 0x68) == 3 and A.gq(x + 0x88) == 1 and A.gq(x + 0x90) == eid(nex) for x in vecptr(p, n)):
                    bits |= 4; hit('b2'); break
        else:
            hit('조준불가')
        if nt and mode <= 8:
            for L, off in ((0, 0), (1, 0x80), (2, 0xC0)):
                if not (B3[L] >> mode) & 1: continue
                if (A.gq(c + 0x1B0 + 0x20 * L + 8 * team) | A.gq(c + 0x1C0 + 0x20 * L + 8 * team)) != 0: continue
                p = A.gq(c + 0x20 * et + off); n = A.gq(c + 0x20 * et + off + 0x18)
                k = sum(1 for x in vecptr(p, n) if (d2e(x, nex) <= D if m != 'D미만' else d2e(x, nex) < D))
                if k >= (6 if m != '문턱5' else 5):
                    bits |= 8; hit('b3'); break
                hit('b3모자람')
        return bits

    def impl():
        res = []
        memo = {}
        for (st, (now, f96)) in zip(seq, snap):
            key = (now,)
            if key in memo and m != '메모없음':
                hit('메모적중'); res.append((memo[key], ())); continue
            try:
                v = calc(now, f96)
            except PAN:
                res.append(('PANIC', ((('fd96c0', a1, pl, ctx),)))); return res
            memo[key] = v
            res.append((v, (('fd96c0', a1, pl, ctx),)))
        return res
    g = impl()
    if any(o[0] == 'AV' for o in out): return 'AV'
    # 원본은 패닉 뒤 다음 호출도 한다 — 첫 패닉까지만 비교
    k = next((i for i, o in enumerate(out) if o[0] == 'PANIC'), None)
    if k is not None:
        out = out[:k + 1]; out[k] = ('PANIC', out[k][1])
    return check(out, g, (team, mode, seq))


main('fd41a0', one, ['b0', 'b1', 'b2', 'b3', '라인막힘', '모름', '조준불가', 'b3모자람', '메모적중'],
     ['al비교', '칸번호', '교환반대', '119', '내팀BB', '미만', 'D미만', '문턱5', '메모없음'], 5000)
