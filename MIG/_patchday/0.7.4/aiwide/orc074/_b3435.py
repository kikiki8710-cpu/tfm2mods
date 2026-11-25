# -*- coding: utf-8 -*-
"""묶음 3_34·3_35 공용: _k303 틀(Mem M·run·변이·seh20 호출) + 팀플랜 공용 상태(ctx·캐시·월드 vtable·맵정의·BB).
ctx = {[0] 캐시, [1] 모델 c8, [2] BB}. c8+0x38 = 모드(바이트), [c8+8] = 설정(+0x12B8 W, +0x12C0 H, +0x12F8 TPS), [c8+0x20] = 맵정의.
캐시: +0x210 챔피언 10칸, +0x260 선수 10칸, +0x380/+0x388 월드 dyn, +0x390 지금 틱.
월드 vtable 칸은 ST 사전을 읽는 콜백(케이스마다 ST 를 새로 채움)."""
import sys, math
pass
pass
from _k303 import *          # noqa
isqrt = math.isqrt
ST = {}
WOBJ = P.alloc(0x40)


def v28(w, *_):
    ST.setdefault('log28', []).append(w)
    return ST.get('now28', 0)


def v40(w, *_):
    return (ST.get('v40rax', 0), ST.get('moba', 0))


def vF8(w, team, ident, *_):
    ST.setdefault('logF8', []).append((w, team, ident))
    return ST.get('vis', {}).get((team, ident), ST.get('visdef', 0xab00))


def v168(w, ident, *_):
    return ST.get('pl168', {}).get(ident, 0)


def v208(w, ident, *_):
    return ST.get('ent208', {}).get(ident, 0)


def v100(w, team, cx, cy, *_):
    ST.setdefault('log100', []).append((w, team, cx, cy))
    return ST['f100'](team, cx, cy) if 'f100' in ST else 0


def v20(w, *a):
    ST.setdefault('log20', []).append((w,) + a[:4])
    return ST['f20'](*a) if 'f20' in ST else 0


WVT = vtable({0x20: v20, 0x28: v28, 0x40: v40, 0xF8: vF8, 0x100: v100, 0x168: v168, 0x208: v208})


class W:
    pass


def world(R, mode=None, tps=None):
    """공용 바탕을 만든다."""
    ST.clear()
    w = W()
    w.cache = M.alloc(0x400); M.q(w.cache + 0x380, WOBJ); M.q(w.cache + 0x388, WVT)
    w.c8 = M.alloc(0x80); w.cfg = M.alloc(0x1400); w.md = M.alloc(0x9200)
    w.bb = M.alloc(0x1010 * 2 + 0x100)
    M.q(w.c8 + 8, w.cfg); M.q(w.c8 + 0x20, w.md)
    w.mode = mode if mode is not None else (R.randrange(9) if R.random() > .04 else R.choice([9, 12, 255]))
    M.b(w.c8 + 0x38, w.mode)
    w.tps = tps if tps is not None else R.choice([60, 60, 30, 1, 7])
    M.q(w.cfg + 0x12F8, w.tps)
    w.W = R.choice([960000, 960000, 900000, R.randrange(500000, 1100000)])
    w.H = R.choice([960000, 960000, 1000000, R.randrange(500000, 1100000)])
    M.q(w.cfg + 0x12B8, w.W); M.q(w.cfg + 0x12C0, w.H)
    w.ctx = M.alloc(0x20); M.q(w.ctx, w.cache); M.q(w.ctx + 8, w.c8); M.q(w.ctx + 0x10, w.bb)
    w.now = R.randrange(200, 200000); M.q(w.cache + 0x390, w.now)
    ST['now28'] = R.choice([w.now, w.now, R.randrange(200, 200000)])
    return w


def player(team, pos, pid=None):
    p = M.alloc(0x900); M.q(p + 0x820, team); M.d(p + 0x8B0, pos)
    if pid is not None: M.q(p + 0x818, pid)
    return p


def entity(R, x, y, ident=None, ty=0xF, mx=None, hp=None):
    e = M.alloc(0x700)
    M.d(e + 0x68, ty)
    ident = ident if ident is not None else R.randrange(1, 1 << 24)
    M.q(e + 0x5B8, ident)
    M.q(e + 0x658, x & MASK); M.q(e + 0x660, y & MASK)
    mx = mx if mx is not None else R.choice([1000, 3000, 2500, 1, R.randrange(1, 8000)])
    if hp is None:
        hp = R.choice([0, mx, mx // 2, mx * 39 // 100, mx * 4 // 10, mx * 4 // 10 + 1, mx // 2 - 1, mx // 2 + 1, R.randrange(0, mx + 2)])
    M.q(e + 0x620, mx); M.q(e + 0x668, hp)
    return e


def near(R, cx, cy, r):
    """점 (cx,cy) 기준 반경 r 경계 근처 좌표."""
    k = R.random()
    if k < .25:
        return cx + R.choice([-1, 1]) * r + R.choice([-1, 0, 0, 1]), cy
    if k < .4:
        return cx, cy + R.choice([-1, 1]) * r + R.choice([-1, 0, 0, 1])
    if k < .7:
        return cx + R.randrange(-r, r + 1), cy + R.randrange(-r, r + 1)
    return cx + R.randrange(-2 * r, 2 * r + 1), cy + R.randrange(-2 * r, 2 * r + 1)


def put_point(w, tag, team, x, y):
    a = w.md + 0x7068 + 0x20 * tag + 0x10 * (1 if team != 0 else 0)
    M.q(a, x); M.q(a + 8, y)


def get_point(w, tag, team):
    a = w.md + 0x7068 + 0x20 * tag + 0x10 * (1 if team != 0 else 0)
    return M.gq(a), M.gq(a + 8)


def pct(e):
    """100×hp ÷ 최대HP (0 이면 패닉)"""
    mx = M.gq(e + 0x620)
    if mx == 0: raise Pan
    return (100 * M.gq(e + 0x668) & MASK) // mx


def pct1(e):
    return (100 * M.gq(e + 0x668) & MASK) // max(M.gq(e + 0x620), 1)


def dist2(e, x, y):
    return d2(M.gq(e + 0x658), M.gq(e + 0x660), x, y)


def known(w, team, e, lim=120, bbt=None):
    """보임(vt+0xF8(team, id)) ∨ (vt+0x168 선수 ∧ BB[1−team].last_visible[pos]+120 ≥ vt+0x28)"""
    ident = M.gq(e + 0x5B8)
    if vF8(WOBJ, team, ident) & 0xff: return 'vis'
    pl = ST.get('pl168', {}).get(ident, 0)
    if not pl: return None
    et = (1 - team) & MASK if bbt is None else bbt
    lv = M.gq(w.bb + 0x1010 * et + 0xA08 + 8 * M.gd(pl + 0x8B0))
    if (lv + lim) & MASK >= ST.get('now28', 0): return 'mem'
    return None


def fill_known(R, w, team, e, pid_pos=None):
    """적 e 의 보임/목격 상태를 무작위로."""
    ident = M.gq(e + 0x5B8)
    ST.setdefault('vis', {}); ST.setdefault('pl168', {})
    if R.random() < .35: ST['vis'][(team, ident)] = R.choice([1, 0xab01, 0x101])
    elif R.random() < .3: ST['vis'][(team, ident)] = R.choice([0x100, 0])
    if R.random() < .7:
        pos = pid_pos if pid_pos is not None else R.randrange(5)
        pl = player((1 - team) & 1, pos); ST['pl168'][ident] = pl
        n = ST['now28']; et = (1 - team) & MASK
        if et < 2:
            M.q(w.bb + 0x1010 * et + 0xA08 + 8 * pos, R.choice([0, n - 120, n - 121, n - 119, n, n + 3, R.randrange(0, n + 1)]) & MASK)
