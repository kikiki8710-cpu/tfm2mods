# -*- coding: utf-8 -*-
"""fd9950(rcx=?, rdx=?, r8=선수, r9=문맥{[0]Cache,[1]모델(+0 범프,+0x38 모드),[2]BB}, [20]=라인 바이트, [28]=?) -> al.
ABI = 호출부 ec13a2~ec13c0·ec2268~ec2286·ec29ad~ec29cb(명령)·ec0c40.c 1810~1821(호출 줄) + 탐침(rcx·rdx·[28] 에 못 쓰는 주소를 줘도 AV 없음 → 이 경로들에선 안 씀).
피호출 fdb350 = 콜백(인자 기록 + 해시 bool). 월드 = _b3031 가짜 월드. 명세만 보고 다시 씀."""
import sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from _b3031 import *
f = O.fn(0xfd9950)
BADP = 0x5A5A0000DE00
ST = {'s': 0, 'p': 50}
REC = []
D680 = [820000, 817000, 880000]
D698 = [80000, 144000, 144000]


def fdb(pl, ctx, ln, tid):
    return hb(hsh(ST['s'], pl, ctx, ln & 0xff, tid), ST['p'] / 100)


def s_fdb(pl, ctx, ln, tid, *_):
    REC.append(('fdb350', pl, ctx, ln & 0xff, tid)); return fdb(pl, ctx, ln, tid)


redirect(0xfdb350, s_fdb)


def v108s(out, d, t, *_):
    # 첫 대조 340 불일치 → 기계어 fd9de4~fd9deb: vt+0x108 은 sret(rcx=24B 버퍼, rdx=월드, r8=팀)
    if (d & M) != WD['data']:
        return BAD
    C.memmove(out, O.rd(WD['strat'][t & M], 24), 24); return out


WV2 = O.vtable(S, {0x28: v28, 0x40: v40, 0xE8: vE8, 0x108: v108s, 0xF8: vF8, 0x168: v168, 0x208: v208}, size=0x400)


def gen(r):
    cache = world(r); A.q(cache + 0x388, WV2)
    ST['s'] = r.getrandbits(60); ST['p'] = r.choice([30, 80, 100])
    team = r.choice([0, 1] * 15 + [2])
    pl = player(team, r.randrange(5))
    mdl = A.alloc(0x100); A.q(mdl, mkbump()); A.b(mdl + 0x38, r.choice([0, 7, 8] * 6 + [1, 2, 3, 4, 5, 6, 9, 0xff]))
    bb = A.alloc(0x2100)
    ctx = A.alloc(0x40); A.q(ctx, cache); A.q(ctx + 8, mdl); A.q(ctx + 0x10, bb)
    g = A.alloc(0x300); WD['tbl'] = g
    for t in (0, 1):
        A.q(g + 0x240 + 8 * t, r.choice([0, 1, 1, 1, 7]))
    A.q(g + 0x238, r.choice([0, 1]))
    WD['fail'] = 0 if r.random() < .97 else 1
    WD['visp'] = r.choice([0, 30, 70])
    WD['solo'] = r.choice([0, 1, 0x100])
    lane = r.choice([0, 1, 2])
    tt = team & 1
    T = None
    # 대상 포탑 칸
    for o in range(0x1B0, 0x208, 8):
        A.q(cache + o, 0)
    pick = r.random()
    tx, ty = r.randrange(960000), r.randrange(960000)
    tid = r.getrandbits(32)
    for k, base in enumerate((0x1B0, 0x1C0) if lane == 0 else (0x1D0, 0x1E0) if lane == 1 else (0x1F0, 0x200)):
        for t in (0, 1):
            if r.random() < (.55 if k == 0 else .5):
                A.q(cache + base + 8 * t, ent(x=r.randrange(960000), y=r.randrange(960000), eid=r.getrandbits(32)))
    # 넥서스 포탑 목록
    for t in (0, 1):
        n = r.choice([0, 0, 1, 2, 3])
        lst = A.alloc(8 * n + 8)
        rx, ry = (D698[min(lane, 2)], D680[min(lane, 2)]) if t == 0 else (D680[min(lane, 2)], D698[min(lane, 2)])
        for i in range(n):
            if r.random() < .3:
                x, y = rx + r.choice([-3, 3, 0]) * 1000, ry + r.choice([-4, 4, 0]) * 1000   # 같은 거리 동률
            else:
                x, y = r.randrange(960000), r.randrange(960000)
            A.q(lst + 8 * i, ent(x=x, y=y, eid=r.getrandbits(32)))
        A.q(cache + 0x140 + 0x20 * t, lst); A.q(cache + 0x158 + 0x20 * t, n)
    # T 후보 하나 정해 적을 그 주변에
    cands = [A.gq(cache + o) for o in range(0x1B0, 0x208, 8) if A.gq(cache + o)]
    nl = A.gq(cache + 0x140 + 0x20 * tt)
    if A.gq(cache + 0x158 + 0x20 * tt):
        cands.append(A.gq(nl))
    cx, cy = (A.gq(cands[0] + 0x658), A.gq(cands[0] + 0x660)) if cands else (500000, 500000)
    WD['tick'] = r.choice([0, 120, 500, r.randrange(100000)])
    for t in (0, 1):
        for i in range(5):
            if r.random() < .15:
                A.q(cache + 0x210 + 0x28 * t + 8 * i, 0); continue
            x, y = near(r, cx, cy, 200000)
            eid = r.getrandbits(32)
            e = ent(x=x & M, y=y & M, eid=eid)
            A.q(cache + 0x210 + 0x28 * t + 8 * i, e)
            if r.random() < .8:
                WD['pl'][eid] = player(t, r.randrange(5))
    for t in (0, 1):
        for p in range(5):
            A.q(bb + 0x1010 * t + 0xA08 + 8 * p, r.choice([WD['tick'] - 120, WD['tick'] - 121, WD['tick'] - 119, WD['tick'], 0, M]) & M)
    # 전략
    A.b(pl + 0x388 + 0xE, r.choice([0, 0, 1, 2]))
    for t in (0, 1, 2):
        s = A.alloc(0x20); A.b(s + 0xE, r.choice([0, 0, 1, 5])); WD['strat'][t] = s
    return dict(pl=pl, ctx=ctx, lane=lane | (r.getrandbits(56) << 8 if r.random() < .2 else 0), cache=cache, mdl=mdl, bb=bb, g=g)


def orig(c):
    REC.clear()
    v = call(f, BADP, BADP + 0x100, c['pl'], c['ctx'], c['lane'], BADP + 0x200)[0] & 0xff
    return (v, tuple(REC))


def impl(c, H):
    log = []
    lane = c['lane'] & 0xff; cache = c['cache']; pl = c['pl']; bb = c['bb']
    mode = A.gb(c['mdl'] + 0x38)
    mask = 0x185 if lane == 0 else 0x1B1 if lane == 1 else 0x1AB
    if mode > 8 or not (mask >> mode) & 1:
        H('모드 마스크'); return (0, ())
    if mode - 1 <= 5 and mode >= 1:
        H('모드 1~6'); return (0, ())
    if WD['fail'] != 0:
        H('vt40 패닉'); return PANIC
    team = A.gq(pl + 0x820)
    g = WD['tbl']
    if team >= 2:
        H('팀 패닉 앞'); return PANIC
    if A.gq((g + 0x240 + 8 * ((1 - team) & M)) & M) == 0:
        H('경기+0x240 0'); return (0, ())
    first = 0x1F0 if lane >= 2 else 0x1D0 if lane == 1 else 0x1B0
    T = A.gq(cache + first + 8 * team)
    if not T:
        T = A.gq(cache + first + 0x10 + 8 * team)
        if T: H('둘째 칸')
    else:
        H('첫 칸')
    nl = A.gq(cache + 0x140 + 0x20 * team); nn = A.gq(cache + 0x158 + 0x20 * team)
    if not T:
        if nn == 0:
            H('목록 비고 T 없음'); return (0, ())
        li = lane
        rx, ry = (D698[li], D680[li]) if team == 0 else (D680[li], D698[li])
        best = A.gq(nl); bd = d2of(A.gq(best + 0x658), A.gq(best + 0x660), rx, ry)
        for i in range(1, nn):
            e = A.gq(nl + 8 * i); d = d2of(A.gq(e + 0x658), A.gq(e + 0x660), rx, ry)
            if d < bd:
                best, bd = e, d; H('더 가까움')
        T = best; H('넥서스 포탑')
    log.append(('fdb350', pl, c['ctx'], lane, A.gq(T + 0x5b8)))
    if not fdb(pl, c['ctx'], lane, A.gq(T + 0x5b8)) & 0xff:
        H('fdb 거짓'); return (0, tuple(log))
    n = 0
    tx, ty = A.gq(T + 0x658), A.gq(T + 0x660)
    for i in range(5):
        e = A.gq(cache + 0x210 + 0x28 * (1 - team) + 8 * i)
        if not e:
            continue
        eid = A.gq(e + 0x5b8)
        known = visv(team, eid) & 0xff
        if not known:
            p = WD['pl'].get(eid, 0)
            if p and (A.gq(bb + 0x1010 * (1 - team) + 0xA08 + 8 * A.gd(p + 0x8b0)) + 120) & M >= WD['tick']:
                known = 1; H('최근 목격')
        else:
            H('보임')
        if known:
            if d2of(A.gq(e + 0x658), A.gq(e + 0x660), tx, ty) < 200000 * 200000 + 1:
                n += 1; H('가까움')
            else:
                H('멂')
    if WD['solo'] & 0xff:
        md = A.gb(pl + 0x388 + 0xE); H('솔로 전략')
    else:
        md = A.gb(WD['strat'][team] + 0xE); H('팀 전략')
    if md == 0:
        H('md=0'); return (1 if n >= 2 else 0, tuple(log))
    H('md≠0'); return (1 if 1 <= n <= 2 else 0, tuple(log))


MUT = [("0x185 if lane == 0", "0x105 if lane == 0"), ("0x1B1 if lane == 1", "0x0B1 if lane == 1"), ("else 0x1AB", "else 0x1AA"), ("mode - 1 <= 5", "mode - 1 <= 6"),
       ("first + 0x10 + 8", "first + 0x18 + 8"), ("if d < bd", "if d <= bd"), ("(D698[li], D680[li]) if team == 0", "(D680[li], D698[li]) if team == 0"),
       ("+ 120) & M >= WD", "+ 121) & M >= WD"), ("< 200000 * 200000 + 1", "< 200000 * 200000"), ("1 if n >= 2 else 0", "1 if n >= 1 else 0"), ("1 <= n <= 2", "1 <= n <= 3"),
       ("visv(team, eid)", "visv(1 - team, eid)"), ("0x240 + 8 * ((1 - team) & M)", "0x240 + 8 * team"), ("pl + 0x388 + 0xE", "pl + 0x388 + 0xF"), ("WD['solo'] & 0xff", "WD['solo']")]
if __name__ == '__main__':
    n, sd = argv(6000)
    run(0xfd9950, gen, orig, impl, MUT, n, sd)
