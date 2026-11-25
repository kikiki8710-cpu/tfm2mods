# -*- coding: utf-8 -*-
"""100bd00(rcx=결과 벡터, rdx=a2, r8=선수, r9=맥락, [5]=모드, [6]=지정 대상 id). 효과·행동 객체·월드 vt, 1e8ec20·1e9eb90·1e8ef20·1e9d160·1cce4e0·10c4c90·1040580·11a3ba0·f1a460·1d23e40·104c030·104fac0 = 인자 대조 콜백. fa3760·fa8000 = 원본."""
from _b22 import *
F = O.fn(0x100bd00)
ST = {}; LOG = []
T1 = O.rd(O.BASE + 0x4115d40, 16); T2 = O.rd(O.BASE + 0x4115d50, 16)
SL = (0x488, 0x4C0, 0x4F8, 0x530)


def use(i):
    def f(e, *_): return dirtyb(ST['use'][i] if e == ST['me'] else 0, i)
    return f


def p4e0(kind, a, b, *_): return dirtyb(hh(40, kind, a, b) % 12 != 0, kind)
def pdmg(a2, ctx, slot, me, tg, *_): return hh(41, a2, ctx, slot, me, tg) % 1000
def p1040580(a2, ctx, pl, me, tg, x, y, d, *_): return dirtyb(hh(42, a2, ctx, pl, me, tg, x, y, d) % 2, d)
def p11a3ba0(a2, slot, ctx, pl, me, *_): return dirtyb(hh(43, a2, slot, ctx, pl, me) % 2, slot)
def pf1a460(s, a2, slot, ctx, a, b, *_):
    v = ST['bf'].get(slot, (0, 0)) if (a2, ctx, a, b) == (ST['a2'], ST['ctx'], ST['me'], ST['me']) else (7, 7)
    z = bytearray(b'\xcc' * 0x120); z[0x48:0x4c] = struct.pack('<I', v[0] & 0xffffffff); z[0x88:0x8c] = struct.pack('<I', v[1] & 0xffffffff)
    C.memmove(s, bytes(z), 0x120); return s
def p1d23e40(d, w, vt, me, *_): return dirtyb(hh(44, d, w, vt, me) % 2, d)
def p104c030(pl, ctx, me, slot, sp, mm, vec, *_): LOG.append(('104c030', pl, ctx, me, slot, sp, mm, A.gq(vec + 0x18))); return 0
def p104fac0(pl, ctx, me, sp, mm, pc, vec, *_): LOG.append(('104fac0', pl, ctx, me, sp, mm, pc, A.gq(vec + 0x18))); return 0


for rva, f in ((0x1e8ec20, use(0)), (0x1e9eb90, use(1)), (0x1e8ef20, use(2)), (0x1e9d160, use(3)), (0x1cce4e0, p4e0), (0x10c4c90, pdmg), (0x1040580, p1040580), (0x11a3ba0, p11a3ba0), (0xf1a460, pf1a460), (0x1d23e40, p1d23e40), (0x104c030, p104c030), (0x104fac0, p104fac0)):
    redirect(rva, f)


def unexpected(o):
    def f(*a): CBERR.append(RuntimeError('뜻밖의 vt+%x' % o)); return 0
    return f


BAD = {o: cb(unexpected(o)) for o in range(0x18, 0x400, 8)}


def fullvt(slots, al=8):
    v = S.alloc(0x400); S.q(v + 8, 8); S.q(v + 0x10, al)
    for o, p in BAD.items(): S.q(v + o, p)
    for o, p in slots.items(): S.q(v + o, cb(p))
    return v


def v228(d, e, *_): return hh(228, d, e) % 4 * 1000
def v220(d, e, t, *_): return hh(220, d, e, t) % 4 * 1000
def eb(k):
    def f(d, *_): return dirtyb(ST['ef'].get(d, {}).get(k, 0), d)
    return f
def eq(k):
    def f(d, *_): return ST['ef'].get(d, {}).get(k, 0)
    return f
def v88(s, d, *_):
    C.memmove(s, struct.pack('<QQQ', ST['ef'].get(d, {}).get('88', 0), 11, 22), 24); return s


EV = [fullvt({0x228: v228, 0x220: v220, 0x98: eb('98'), 0x88: v88, 0x290: eb('290'), 0x68: eq('68'), 0x70: eq('70'), 0xC8: eb('c8'), 0x230: eb('230'), 0x108: eq('108')}, al) for al in (1, 8, 16, 32)]


def aC8(d, w, vt, me, *_): return dirtyb(hh(51, d, w, vt, me) % 12 != 0, d)
def aD0(d, w, vt, me, tg, *_): return dirtyb(hh(52, d, w, vt, me, tg) % 10 != 0, tg)
def a68(d, *_): return (ST['any'].get(d, 0), TV)
def tid(s, d, *_): C.memmove(s, {1: T1, 2: T2}.get(ST['ty'].get(d, 0), b'\x77' * 16), 16); return s


TV = pvt({0x18: tid})
ACT = fullvt({0xC8: aC8, 0xD0: aD0, 0x68: a68})


def w_now(d, *_): return ST['now2']
def w_ent(d, i, *_): return ST['ents'].get(i, 0)
def w_pl(d, i, *_): return ST['pls'].get(i, 0)
def w_vis(d, t, i, *_): return dirtyb(hh(8, t, i) % 3 != 0, i)


WV = pvt({0x28: w_now, 0x208: w_ent, 0x168: w_pl, 0xF8: w_vis})


def reach(e, o, t, two=True):
    """칸 식: growth×(레벨−1)+range+추가 사거리+vt228+vt220(나,대상)+두 반경"""
    b = body(A.gq(e + o), A.gq(e + o + 8))
    return (A.gq(e + o + 0x10) + A.gq(e + o + 0x18) * (A.gq(e + 0x5c0) - 1) + A.gq(e + 0x430) + v228(b, e) + v220(b, e, t) + (rad(e) + rad(t) if two else 0)) & M


def mkent(r, kind, tag, team, pos, lv=None):
    e = A.alloc(0x720)
    if r.random() < .5: noise(r, e + 0x440, 0x720 - 0x440)
    A.q(e, tag); A.q(e + 8, team); A.d(e + 0x68, kind); i = 1000 + len(ST['ents']); A.q(e + 0x5b8, i); ST['ents'][i] = e; setpos(e, pos)
    A.q(e + 0x678, r.choice((0, 5000, 12000))); A.d(e + 0x468, r.choice((0, 0, 10, -20)))
    A.q(e + 0x638, r.choice((1000, 800, 300, r.randrange(1, 1500)))); mh = r.choice((100, 1000, r.randrange(1, 5000))) if r.random() < .995 else 0
    A.q(e + 0x620, mh); A.q(e + 0x668, r.choice((mh, mh * 79 // 100, mh * 80 // 100, r.randrange(mh + 1))))
    A.q(e + 0x5C0, lv or r.choice((1, 3, 5, 18))); A.q(e + 0x430, r.choice((0, 0, 3000, r.randrange(9000)))); A.b(e + 0x6b1, r.choice((1,) * 12 + (0,))); A.q(e + 0x698, r.choice((0,) * 12 + (5,)))
    for o in SL:
        d = A.alloc(64); v = r.choice(EV); A.q(e + o, d); A.q(e + o + 8, v); A.q(e + o + 0x10, r.choice((0, 30000, 90000, 60000, r.randrange(120000)))); A.q(e + o + 0x18, r.choice((0, 0, 100, r.randrange(1500))))
        A.d(e + o + 0x28, r.choice((0, 1, 2, 2, 3))); A.d(e + o + 0x30, r.choice((0, 1, 2, 3)) if r.random() < .93 else M)
        ST['ef'][body(d, v)] = {'98': r.choice((0, 0, 0, 1)), '88': r.choice((0, 0, 0, 1)), '290': r.choice((0, 1)), '68': r.choice((0, 0, 50, 1 << 32)), '70': r.choice((0, 0, 30, 1 << 32)), 'c8': r.choice((0, 0, 1)), '230': r.choice((0, 0, 0, 1)), '108': r.choice((0, 0, 1 << 32, 1))}
    for o in (0x578, 0x588, 0x598, 0x5A8):
        d = A.alloc(16); A.q(e + o, d); A.q(e + o + 8, ACT); x = A.alloc(0x20); ST['any'][d] = x; ST['ty'][x] = r.choice((0, 0, 1, 2)); A.q(x + 0x10, r.choice((0, 1, 1 << 32)))
    n = r.choice((0, 0, 0, 1, 2)); cc = A.alloc(0x28 * n + 8); A.q(e + 0x2C0, cc); A.q(e + 0x2C8, n)
    for j in range(n): A.d(cc + 0x28 * j, r.choice((3, 4, 5, 7, 8, 9, 3, 4, 0, 1, 2, 6, 10, 11)))
    n = r.choice((0, 0, 0, 1, 2)); sb = A.alloc(0x120 * n + 8); A.q(e + 0x2D8, sb); A.q(e + 0x2E0, n)
    for j in range(n):
        nm = b'bombardier_deployed' if r.random() < .4 else b'bombardier_deployee'; A.d(sb + 0x120 * j, r.choice((0x13, 0x13, 0x13, 0x12))); C.memmove(sb + 0x120 * j + 4, nm, 19)
    for t in (0, 1): A.q(e + 0x38 + 0x18 * t, r.choice((0, 0, 0, 1, 2)))
    return e


def spd(me, rec):
    """닿는 속도 v(적)"""
    tag, e = rec; s = A.gq(me + 0x638)
    if tag != 0: return s
    for j in range(A.gq(e + 0x2C8)):
        if not 0x3B8 >> A.gd(A.gq(e + 0x2C0) + 0x28 * j) & 1: return s
    for j in range(A.gq(e + 0x2E0)):
        b = A.gq(e + 0x2D8) + 0x120 * j
        if A.gd(b) == 0x13 and O.rd(b + 4, 19) == b'bombardier_deployed': return s
    return max(0, s - A.gq(e + 0x638))


def gen(r):
    SD['s'] = r.getrandbits(60); my = r.randrange(2); ST.clear()
    now = r.randrange(500, 9000)
    ST.update(my=my, ents={}, pls={}, ef={}, any={}, ty={}, bf={}, use=[1 if r.random() < .9 else 0 for _ in range(4)], now2=now + r.choice((0, 0, 5)), a2=A.alloc(16))
    cache = A.alloc(0x400); cfg = A.alloc(0x1400); c8 = A.alloc(0x30); bb = A.alloc(0x2020); ctx = A.alloc(0x40)
    A.q(c8, bump(A, 0x20000)); A.q(c8 + 8, cfg); A.q(cfg + 0x12f8, 60)
    A.q(ctx, cache); A.q(ctx + 8, c8); A.q(ctx + 0x10, bb); A.q(ctx + 0x18, A.alloc(16)); ST['ctx'] = ctx
    A.q(cache + 0x380, A.alloc(16)); A.q(cache + 0x388, WV); A.q(cache + 0x390, now)
    pl = A.alloc(0x900); pos = r.randrange(5); A.q(pl + 0x820, my); A.d(pl + 0x8b0, pos); op = 1 - my
    mp = (r.randrange(200000, 760000), r.randrange(200000, 760000)); lv = r.choice((1, 2, 3, 4, 5, 5, 5, 5, 18, 18))
    if r.random() < .05: mp = (r.randrange(0, 200000), r.randrange(750000, 960000)) if my else (r.randrange(750000, 960000), r.randrange(0, 200000))
    me = mkent(r, 15, 1 if r.random() < .06 else 0, my, mp, lv); A.b(me + 0x6b1, 1); ST['me'] = me
    A.q(cache + 0x210 + 0x28 * my + 8 * pos, me)
    for i, o in enumerate(SL): ST['bf'][me + o] = (r.choice((M, M, 0, 1, 2)), r.choice((0, 0, 30, -20)))
    if r.random() < .25:
        b = body(A.gq(me + 0x530), A.gq(me + 0x538)); A.q(me + 0x540, 150000 + r.choice((-1, 0, 1, 1, 40000)) - v228(b, me) - A.gq(me + 0x548) * (lv - 1) - A.gq(me + 0x430))
    mode = r.choice((0, 1, 2, 3, 4, 5)); mm = 0 if mode == 2 else 30
    al = []; alone = r.random() < .12; split = r.random() < .15
    for i in range(5):
        if i == pos or alone or r.random() < .35: continue
        e = mkent(r, 15, 0, my, near(r, *mp, r.choice((149999, 150000, 150001, 30000, 60000, r.randrange(250000))))); A.q(cache + 0x210 + 0x28 * my + 8 * i, e); al.append(e)
    en = []
    for i in range(5):
        if r.random() < .35: continue
        e = mkent(r, 15 if r.random() < .9 else 14, 0, op, near(r, *mp, r.choice((149999, 150000, 150001, r.randrange(250000), 800000)))); A.q(cache + 0x210 + 0x28 * op + 8 * i, e)
        tag = r.choice((0, 0, 0, 4, 6, 10, M, M - 1 if r.random() < .2 else 1)); A.q(bb + 0x1010 * op + 0x328 + 0x18 * i, tag); A.q(bb + 0x1010 * my + 0x328 + 0x18 * i, r.choice((0, 4)))
        q_ = A.alloc(0x900); A.d(q_ + 0x8b0, i)
        if r.random() < .9: ST['pls'][A.gq(e + 0x5b8)] = q_
        for t in (0, 1): A.q(bb + 0x1010 * t + 0xA08 + 8 * i, r.choice((0, ST['now2'] - 120, ST['now2'] - 121, ST['now2'])))
        k = r.random()
        if k < .6:
            o = r.choice(SL); v = spd(me, (tag, e)); setpos(e, near(r, *mp, reach(me, o, e) + mm * v * (r.random() < .8) + r.choice((-1, 0, 1, -20000))))
        elif k < .75 and al:
            a = r.choice(al); setpos(e, near(r, *xy(a), r.choice((120000, 120001, 119999, reach(a, 0x488, e), reach(a, 0x488, e) + 1, reach(a, 0x488, e) + 60 * A.gq(a + 0x638), reach(a, 0x488, e) + 60 * A.gq(a + 0x638) + 1))))
        elif k < .85: setpos(e, near(r, *mp, reach(me, 0x488, e) + r.choice((0, 1)) + r.choice((0, 60 * A.gq(me + 0x638)))))
        en.append(e)
    if split and al and en:      # 아군은 내 곁, 적은 아군 평타에만 닿고 나한테서는 150000 밖
        a = r.choice(al); setpos(a, ((mp[0] + 120000) & M, mp[1])); A.q(a + 0x498, 100000); A.d(a + 0x4b8, 0)
        for e in en: setpos(e, (mp[0] + 120000 + r.choice((30001, 40000, 90000)), mp[1])); A.q(e + 0x38 + 0x18 * my, 0)
        for o in SL[1:]: A.q(me + o + 0x10, 130000); ST['bf'][me + o] = (0, 0)
    for a in al:
        if not split and r.random() < .45: o = r.choice(SL[1:]); setpos(a, near(r, *mp, reach(me, o, a) + mm * A.gq(me + 0x638) + r.choice((-1, 0, 1, -20000))))
    for t in (0, 1):
        L = []
        for _ in range(r.choice((0, 0, 0, 1, 2))):
            c = r.choice(al) if al else me; L.append(mkent(r, r.randrange(9, 15), 0, t, near(r, *xy(c), r.choice((120000, 120001, 5000, 500000, 500000)))))
        mklist(cache + 0x100 + 0x20 * t, L)
    fid = r.choice([A.gq(e + 0x5b8) for e in en] + [5]) if en else 5
    if en and r.random() < .5:
        f = ST['ents'].get(fid)
        if f:
            for e in en:
                if e != f and r.random() < .4: setpos(e, near(r, *xy(f), r.choice((5999, 6000, 89999, 90000, 3000))))
    out = A.alloc(0x40)
    return out, ST['a2'], pl, ctx, mode, fid, cache, me, bb


def orig(c):
    out = c[0]; LOG.clear(); F(*c[:6])
    n = A.gq(out + 0x18); p = A.gq(out)
    return (tuple((A.gq(p + 0xf0 * i), A.gq(p + 0xf0 * i + 8), A.gq(p + 0xf0 * i + 16), A.gb(p + 0xf0 * i + 24)) for i in range(n)), tuple(LOG))


def impl(c, H):
    out, a2, pl, ctx, mode, fid, cache, me, bb = c
    my = A.gq(pl + 0x820); op = 1 - my; tick = A.gq(cache + 0x390); w = A.gq(cache + 0x380); wv = A.gq(cache + 0x388)
    rec = []; log = []
    def push(k, e): rec.append((k, tick, A.gq(e + 0x5b8), 0))
    ours = [A.gq(cache + 0x210 + 0x28 * my + 8 * i) for i in range(5)]; foes = [A.gq(cache + 0x210 + 0x28 * op + 8 * i) for i in range(5)]
    mid = A.gq(me + 0x5b8); lv = A.gq(me + 0x5c0); ms = A.gq(me + 0x638)
    allies = [e for e in ours if e and A.gq(e + 0x5b8) != mid and dist2(e, me) >> 8 < 0x53D1AC1]
    acts = []
    for i, e in enumerate(foes):
        if not e: continue
        if not w_vis(0, my, A.gq(e + 0x5b8)) & 0xff:
            p = ST['pls'].get(A.gq(e + 0x5b8))
            if not p: continue
            if A.gq(bb + 0x1010 * op + 0xA08 + 8 * A.gd(p + 0x8b0)) + 120 < ST['now2']: continue
        if A.gb(e + 0x6b1) == 0 or A.gq(e + 0x698) != 0: continue
        x, y = xy(e)
        if my == 0: x, y = y, x
        if (800000 <= y <= 960000 and x <= 64000) or (896000 <= y <= 960000 and x <= 160000):
            H('우물 구석'); continue
        tag = A.gq(bb + 0x1010 * op + 0x328 + 0x18 * i)
        if tag == M - 1: continue
        acts.append((10 if tag == M else tag, e))
    ntl = A.gb(me) & 1; vst = lambda e: A.gq(e + 0x38 + 0x18 * my)
    seen = lambda e: ntl or vst(e) == 0
    eA = any(e and A.gq(e + 0x5b8) != mid and dist2(e, me) < 0x53D1AC101 for e in ours)
    eB = any(e and seen(e) and dist2(e, me) < 0x53D1AC101 for e in foes)
    eng = eA and eB
    if eng: H('교전')
    else: H('교전 아님')
    mm = 0 if mode == 2 else 30
    summ = [A.gq(A.gq(cache + 0x100 + 0x20 * op) + 8 * i) for i in range(A.gq(cache + 0x118 + 0x20 * op))]
    ef = lambda o: ST['ef'][body(A.gq(me + o), A.gq(me + o + 8))]
    basic = lambda e: A.gd(e + 0x4b8) != 0xffffffff

    def inreach(a, o, t, extra): return dist2(a, t) <= (reach(a, o, t) + extra) ** 2 & M
    # 평타
    if basic(me) and ST['use'][0]:
        for q in acts:
            e = q[1]
            if not seen(e):
                H('평타 안 보임'); continue
            if not inreach(me, 0x488, e, mm * spd(me, q)):
                H('평타 밖'); continue
            H('평타'); push(0xC, e)
        log.append(('104c030', pl, ctx, me, me + 0x488, ms, mm, len(rec)))

    def landing(o, e):
        """착지 검사 통과?"""
        if not ef(o)['290']: return True
        if A.gd(e + 0x68) != 15:
            H('착지: 챔피언 아님'); return True
        ok = p1040580(a2, ctx, pl, me, e, *xy(e), pdmg(a2, ctx, me + o, me, e)) & 0xff
        H('착지 통과') if ok else H('착지 거절')
        return bool(ok)

    def skill(k):
        o = SL[k]; tagrec = 0xC + k; act = (0x578, 0x588)[k - 1]
        if k == 2 and lv < 3:
            H('스킬2 레벨'); return
        if A.gd(me + o + 0x30) == 0xffffffff or not ST['use'][k]:
            H('스킬 없음'); return
        ad = A.gq(me + act); C8 = lambda: aC8(ad, w, wv, me) & 0xff; D0 = lambda t: aD0(ad, w, wv, me, t) & 0xff
        E = ef(o); ty = A.gd(me + o + 0x28); K = lambda t: p4e0(me + o + 0x28, me, t) & 0xff
        for q in acts:
            e = q[1]
            if not seen(e): continue
            if not K(e) or not D0(e):
                H('스킬적 유형/행동'); continue
            if not inreach(me, o, e, mm * spd(me, q)):
                H('스킬적 밖'); continue
            if mode in (2, 3) and (E['98'] or E['88']):
                H('스킬적 이동류'); continue
            if mode != 0 and not landing(o, e): continue
            if not C8():
                H('스킬적 C8'); continue
            H('스킬적'); push(tagrec, e)
        mv, fv = ST['bf'][me + o]; mv = s32(mv); fv = s32(fv)
        for a in allies:
            if not K(a) or not D0(a):
                H('아군 유형/행동'); continue
            D = any((A.gd(me) == 1 or vst(e) == 0) and dist2(a, e) < 0x35A4E9001 for t, e in acts) or any(dist2(a, e) < 0x35A4E9001 for e in summ)
            mh = A.gq(a + 0x620)
            if mh == 0:
                H('아군 HP0 패닉'); return 'PANIC'
            hp = 100 * A.gq(a + 0x668) // mh
            if (ty == 2 and k == 1) or E['68'] == 0:
                if not (D or mv != -1 or E['70'] == 0):
                    H('아군 유형2/H0 거절'); continue
                H('아군 유형2/H0')
            elif mv != -1: H('아군 버프 통과')
            elif hp <= 79:
                if not (D or E['70'] == 0):
                    H('아군 79 거절'); continue
                H('아군 79')
            else:
                if not (p11a3ba0(a2, me + o, ctx, pl, a) & 0xff and (D or E['70'] == 0)):
                    H('아군 80 거절'); continue
                H('아군 80')
            if ((mv != -1 and fv == 0) or E['c8']) and not (ty == 2 and k == 1):
                if not basic(a):
                    H('아군 C 평타 없음'); continue
                if not any(seen(e) and inreach(a, 0x488, e, 0) for t, e in acts):
                    H('아군 C 적 없음'); continue
                if not eng:
                    H('아군 C 교전 아님'); continue
                H('아군 C')
            if not inreach(me, o, a, mm * ms):
                H('아군 밖'); continue
            if not C8():
                H('아군 C8'); continue
            H('아군'); push(tagrec, a)
        if k == 1 and E['230']:
            H('자기 230'); return
        if not K(me) or not D0(me):
            H('자기 유형/행동'); return
        if not (E['c8'] or (mv != -1 and fv == 0)) or (k == 1 and ty == 2): H('자기 곧바로')
        elif k == 2 and E['70'] and ST['ty'][ST['any'][ad]] == 1:
            if not (p1d23e40(ST['any'][ad], w, wv, me) & 0xff and eng):
                H('자기 죄수 거절'); return
            H('자기 죄수')
        else:
            if not basic(me):
                H('자기 평타 없음'); return
            if not any(seen(e) and inreach(me, 0x488, e, 0) for t, e in acts):
                H('자기 적 없음'); return
            if not eng:
                H('자기 교전 아님'); return
            H('자기 싸움')
        if not C8():
            H('자기 C8'); return
        H('자기'); push(tagrec, me)
    for k in (1, 2):
        if skill(k) == 'PANIC': return PANIC
    log.append(('104fac0', pl, ctx, me, ms, mm, 20, len(rec)))

    def ult():
        o = 0x530
        if lv < 5 or A.gd(me + o + 0x30) == 0xffffffff or not ST['use'][3]:
            H('궁 없음'); return
        ad = A.gq(me + 0x598); C8 = lambda: aC8(ad, w, wv, me) & 0xff; D0 = lambda t: aD0(ad, w, wv, me, t) & 0xff
        E = ef(o); K = lambda t: p4e0(me + o + 0x28, me, t) & 0xff
        x = ST['any'][ad]
        if ST['ty'][x] == 2 and A.gq(x + 0x10) != 0: du = 90000 ** 2; H('궁 도박사')
        else: du = 6000 ** 2
        b = body(A.gq(me + o), A.gq(me + o + 8))
        base = v228(b, me) + A.gq(me + o + 0x18) * (lv - 1) + A.gq(me + o + 0x10) + A.gq(me + 0x430)
        if base <= 150000: cand = allies; H('궁 후보 가까운')
        else: cand = [e for e in ours if e and A.gq(e + 0x5b8) != mid]; H('궁 후보 전원')
        ft = ST['ents'].get(fid)
        for q in acts:
            e = q[1]
            if not seen(e): continue
            if not K(e) or not D0(e): continue
            if mode < 3 and ft:
                if not dist2(e, ft) < du:
                    H('궁 지정 멀다'); continue
                H('궁 지정 가까움')
            if not inreach(me, o, e, mm * spd(me, q)):
                H('궁적 밖'); continue
            if mode in (2, 3) and (E['98'] or E['88']):
                H('궁적 이동류'); continue
            if mode in (1, 2) and fid == A.gq(e + 0x5b8): H('궁 지정이라 생략')
            elif mode == 0 or mode >= 5: H('궁 모드 생략')
            elif not landing(o, e): continue
            if not C8(): continue
            H('궁적'); push(0xF, e)
        mv = s32(ST['bf'][me + o][0])
        for a in cand:
            if not K(a) or not D0(a): continue
            if mv != -1 or E['c8'] or E['108']:
                if not basic(a):
                    H('궁아군 평타 없음'); continue
                ok = False
                for e in foes:
                    if not e: continue
                    if inreach(a, 0x488, e, 60 * A.gq(a + 0x638)): ok = True; H('궁아군 아군 평타'); break
                    mb = reach(me, 0x488, e, False) if basic(me) else 0
                    if not basic(me): H('궁아군 내 평타 없음')
                    if dist2(me, e) <= (mb + rad(me) + rad(e) + 60 * ms) ** 2 & M: ok = True; H('궁아군 내 평타'); break
                if not ok:
                    H('궁아군 적 없음'); continue
            else: H('궁아군 곧바로')
            if not inreach(me, o, a, mm * ms):
                H('궁아군 밖'); continue
            if not C8(): continue
            H('궁아군'); push(0xF, a)
        if not K(me) or not D0(me):
            H('궁자기 유형'); return
        if mv != -1 or E['c8'] or E['108']:
            if not basic(me) or not any(seen(e) and inreach(me, 0x488, e, 60 * ms) for t, e in acts):
                H('궁자기 적 없음'); return
            if not eng:
                H('궁자기 교전 아님'); return
            H('궁자기 싸움')
        else: H('궁자기 곧바로')
        if not C8():
            H('궁자기 C8'); return
        H('궁자기'); push(0xF, me)
    ult()
    return (tuple(rec), tuple(log))


MUT = [('>> 8 < 0x53D1AC1]', '>> 8 <= 0x53D1AC1]'), ('mm = 0 if mode == 2', 'mm = 0 if mode == 3'), ('mode in (2, 3) and (E[\'98\']', 'mode in (2, 4) and (E[\'98\']'), ('mode != 0 and not landing', 'mode not in (0, 4) and not landing'), ('0x35A4E9001 for t, e in acts', '0x35A4E9000 for t, e in acts'),
       ('hp <= 79', 'hp <= 80'), ('(ty == 2 and k == 1) or', '(ty == 2) or'), ('not (ty == 2 and k == 1):', 'not (ty == 2):'), ('if k == 1 and E[\'230\']', 'if E[\'230\']'), ("k == 2 and E['70'] and", "k == 2 and"), ('base <= 150000', 'base < 150000'), ('mode < 3 and ft', 'mode < 2 and ft'),
       ('if mode in (1, 2) and fid', 'if mode in (1, 2, 3) and fid'), ('60 * A.gq(a + 0x638)', '59 * A.gq(a + 0x638)'), ('rad(e) + 60 * ms', 'rad(e) + 61 * ms'), ('du = 6000 ** 2', 'du = 6001 ** 2'), ('dist2(e, ft) < du', 'dist2(e, ft) <= du'), ('mode == 0 or mode >= 5', 'mode == 0'), ("if mv != -1 or E['c8'] or E['108']:\n                if not basic(a)", "if mv != -1 or E['c8']:\n                if not basic(a)"),
       ('e and seen(e) and dist2', 'e and dist2'), ('dist2(e, me) < 0x53D1AC101 for e in ours', 'dist2(e, me) < 0x53D1AC100 for e in ours')]
if __name__ == '__main__':
    n, sd = argv(5000)
    run2(0x100bd00, gen, orig, impl, MUT, n, sd)
