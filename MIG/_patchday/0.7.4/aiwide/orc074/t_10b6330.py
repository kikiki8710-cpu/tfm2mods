# -*- coding: utf-8 -*-
"""10b6330: rcx = sret(+0 상대 수, +8 HP50%↑, +0x10 HP55%↑, +0x18 플래그 바이트), rdx = 스레드 칸 LocalKey(0x4126020),
r8 = 묶음 {[0] &열쇠3(시드·세대·틱), [8] &팀, [0x10] &포지션, [0x18] Cache, [0x20] 할당자, [0x28] 선수, [0x30] &초반}
(ABI 는 부르는 쪽 fc91f0 @fc92bf~fc9314 에서 얻음). 벡터 늘리기 16487e0 은 콜백.
비교: sret 0x20B · 패닉 · 같은 케이스 두 번째 호출(메모 적중/빗나감)."""
import sys
pass
from _k303 import *
FN = F(0x10b6330)
KEY = O.BASE + 0x4126020
GA = O.Arena(1 << 22)


def grow(vec, *_):
    ptr, al, cap, n = struct.unpack('<4Q', O.rd(vec, 32))
    nc = max(4, cap * 2)
    if GA.p + 8 * nc + 64 > GA.base + GA.size: GA.p = GA.base
    p = GA.alloc(8 * nc)
    if n: C.memmove(p, ptr, 8 * n)
    C.memmove(vec, struct.pack('<Q', p), 8); C.memmove(vec + 16, struct.pack('<Q', nc), 8)
    return 0


redirect8(0x16487e0, grow)


def mkchamp(R, ca, t, k):
    e = M.alloc(0x700)
    mh = R.choice([100, 1000, 3000, 7, 1 << 40, (1 << 64) // 100 + 3]) if R.random() > .01 else 0
    M.q(e + 0x620, mh)
    hp = R.choice([mh // 2, mh // 2 - 1, (mh * 55 + 99) // 100, (mh * 55 + 99) // 100 - 1, mh, R.randrange(mh + 1) if mh else 0, R.getrandbits(64) if R.random() < .05 else 0])
    M.q(e + 0x668, max(0, hp))
    M.q(ca + 0x210 + 0x28 * t + 8 * k, e)


def gen(R):
    ca = M.alloc(0x400)
    for t in (0, 1):
        for k in range(5):
            if R.random() < .75: mkchamp(R, ca, t, k)
        M.q(ca + 0x158 + 0x20 * t, R.choice([0, 0, 1, 2]))
    key = M.alloc(0x18); M.q(key, R.getrandbits(32)); M.q(key + 8, R.getrandbits(16)); M.q(key + 16, R.getrandbits(16))
    team = R.choice([0, 1]) if R.random() > .03 else R.choice([2, 5])
    pos = R.randrange(5) if R.random() > .03 else R.choice([5, 9])
    pl = M.alloc(0x900); M.q(pl + 0x820, team); M.q(pl + 0x8b0, pos)
    pt = M.alloc(8); M.q(pt, team); pp = M.alloc(8); M.q(pp, pos)
    early = M.alloc(8); M.b(early, R.choice([0, 1]))
    al0 = M.alloc(0x20); al1 = M.alloc(0x40); M.q(al0 + 0x10, al1)
    blk = M.alloc(0x40)
    for i, v in enumerate([key, pt, pp, ca, al0, pl, early]): M.q(blk + 8 * i, v)
    sret = M.alloc(0x20)
    for i in range(0x20): M.b(sret + i, 0xA0 + i)
    c = dict(ca=ca, key=key, pl=pl, pt=pt, pp=pp, early=early, blk=blk, sret=sret,
             two=R.random() < .6, rk=R.choice([0, 0, 0, 1, 2, 3]), t2=R.choice([0, 1]), p2=R.randrange(5), same=R.random() < .5, chg=R.random() < .7, e2=R.choice([0, 1]),
             seed2=R.getrandbits(30))
    c['snap'] = M.get(M.base, M.p)
    return c


def change(c):
    """두 번째 호출 전 상태 바꾸기: HP·플래그·열쇠(rk)·팀/포지션."""
    R = __import__('random').Random(c['seed2'])
    ca = c['ca']
    if c['chg']:
        for t in (0, 1):
            for k in range(5):
                e = M.gq(ca + 0x210 + 0x28 * t + 8 * k)
                if e: M.q(e + 0x668, R.randrange(M.gq(e + 0x620) + 1) if M.gq(e + 0x620) else 0)
            M.q(ca + 0x158 + 0x20 * t, R.choice([0, 1]))
    M.b(c['early'], c['e2'])
    if c['rk']: M.q(c['key'] + 8 * (c['rk'] - 1), M.gq(c['key'] + 8 * (c['rk'] - 1)) + 1)
    if not c['same']:
        M.q(c['pt'], c['t2']); M.q(c['pp'], c['p2']); M.q(c['pl'] + 0x820, c['t2']); M.q(c['pl'] + 0x8b0, c['p2'])


def orig(c):
    out = []
    for i in range(2 if c['two'] else 1):
        if i: change(c)
        for j in range(0x20): M.b(c['sret'] + j, 0xA0 + j)
        try:
            FN(c['sret'], KEY, c['blk']); p = False
        except O.Panic:
            p = True
        out.append((p, M.get(c['sret'], 0x19)))          # +0x19~ 는 채움 바이트(원본이 칸 32B 를 통째로 복사 — 쓰레기)
        if p: break
    return tuple(out)


def impl(c, B):
    M.put(M.base, c['snap'])
    memo = {}

    def comp(team, pos, early):
        if team > 1: B('팀 패닉'); raise Pan
        if pos >= 5: B('포지션 패닉'); raise Pan
        ca = c['ca']
        if (team, pos) in memo: B('메모 적중'); return memo[(team, pos)]
        en = sum(1 for k in range(5) if M.gq(ca + 0x210 + 0x28 * (1 - team) + 8 * k))
        h50 = h55 = 0
        for k in range(5):
            e = M.gq(ca + 0x210 + 0x28 * team + 8 * k)
            if not e: continue
            mh = M.gq(e + 0x620)
            if mh == 0: B('최대HP 0 패닉'); raise Pan
            pct = ((100 * M.gq(e + 0x668)) & MASK) // mh
            if pct >= 50: h50 += 1; B('50 이상')
            else: B('50 미만')
            if pct >= 55: h55 += 1; B('55 이상')
        fl = int(early != 0 and M.gq(ca + 0x158 + 0x20 * (1 - team)) != 0)
        B('플래그 ' + str(fl))
        r = struct.pack('<QQQB', en, h50, h55, fl)
        memo[(team, pos)] = r
        return r
    out = []
    keyv = None
    for i in range(2 if c['two'] else 1):
        if i: change(c)
        k = tuple(M.gq(c['key'] + 8 * j) for j in range(3))
        if k != keyv:
            if keyv is not None: B('열쇠 바뀜')
            memo.clear(); keyv = k
        try:
            r = comp(M.gq(c['pt']), M.gq(c['pp']), M.gb(c['early']))
            out.append((False, r))
        except Pan:
            out.append((True, bytes(0xA0 + j for j in range(0x19)))); break
    return tuple(out)


MU = [('50', 'if pct >= 50:', 'if pct > 50:'),
      ('55', 'if pct >= 55:', 'if pct >= 56:'),
      ('100 넘침', '((100 * M.gq(e + 0x668)) & MASK)', '(100 * M.gq(e + 0x668))'),
      ('상대 팀', '0x28 * (1 - team) + 8 * k)', '0x28 * team + 8 * k)'),
      ('플래그 초반', 'early != 0 and', 'True and'),
      ('플래그 목록', 'ca + 0x158 + 0x20 * (1 - team)', 'ca + 0x158 + 0x20 * team'),
      ('메모', "if (team, pos) in memo:", "if False:"),
      ('메모 칸', "memo[(team, pos)] = r", "memo[(team, 0)] = r"),
      ('열쇠', "if k != keyv:", "if keyv is None:"),
      ('팀 패닉', 'if team > 1:', 'if team > 2:'),
      ('포지션 패닉', 'if pos >= 5:', 'if pos >= 6:')]

if __name__ == '__main__':
    run('10b6330', gen, orig, impl, MU, ['팀 패닉', '포지션 패닉', '메모 적중', '최대HP 0 패닉', '50 이상', '50 미만', '55 이상', '플래그 0', '플래그 1', '열쇠 바뀜'], n=5000)
