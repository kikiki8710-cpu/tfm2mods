# -*- coding: utf-8 -*-
"""ea6d20: 점 (x,y) 근처에 아군 — 챔피언 300000, 아니면 팀 개체 목록(1652360) 200000.
rcx=&[Cache, bump, 선수], rdx=x, r8=y. 1652360 은 파이썬으로 돌려(Vec 채움) 그 인자도 비교."""
import sys
pass
from b3233 import *

RVA = 0xea6d20
CUR = {}
LOG = []


def bump(A, size):
    b = A.alloc(0x30); d = A.alloc(size); f = A.alloc(0x40)
    A.q(b + 0x10, f); A.q(f, d); A.q(f + 0x20, d + size)
    return b


def f1652360(vec, cache, team, bp, *r):
    LOG.append((cache, team, bp))
    A = CUR['A']; lst = CUR['lst']
    arr = CUR['arr']
    O_ = A
    O_.q(vec, arr); O_.q(vec + 8, bp); O_.q(vec + 16, len(lst)); O_.q(vec + 24, len(lst))
    return vec


def gen(A, R):
    cache = A.alloc(0x400); pl = A.alloc(0x900); env = A.alloc(0x20)
    bp = bump(A, 0x2000)
    team = pick(R, 0, 1) if R.random() < 0.97 else 2
    A.q(pl + 0x820, team)
    A.q(env, cache); A.q(env + 8, bp); A.q(env + 16, pl)
    px = R.randrange(0, 3000000); py = R.randrange(0, 3000000)

    def place(rad):
        k = R.random()
        if k < 0.25:
            dx, dy = pick(R, (rad, 0), (0, rad), (rad * 3 // 5, rad * 4 // 5), (rad + 1, 0), (rad * 3 // 5, rad * 4 // 5 + 1))
        elif k < 0.6:
            dx = R.randrange(0, rad * 2); dy = R.randrange(0, rad * 2)
        else:
            dx = R.randrange(0, 2000000); dy = R.randrange(0, 2000000)
        return px + dx * pick(R, 1, -1), py + dy * pick(R, 1, -1)
    champs = {}
    for t in range(2):
        for i in range(5):
            if R.random() < 0.3:
                continue
            e = A.alloc(0x700)
            x, y = place(300000) if R.random() < 0.5 else (R.randrange(0, 3000000), R.randrange(0, 3000000))
            A.q(e + 0x658, x); A.q(e + 0x660, y)
            A.q(cache + 0x210 + 0x28 * t + 8 * i, e)
            champs[(t, i)] = (x & U, y & U)
    n = pick(R, 0, 1, 2, 4, 7)
    lst = []
    arr = A.alloc(8 * max(n, 1))
    for i in range(n):
        e = A.alloc(0x700)
        x, y = place(200000)
        A.q(e + 0x658, x); A.q(e + 0x660, y); A.q(arr + 8 * i, e)
        lst.append((x & U, y & U))
    return dict(env=env, px=px, py=py, team=team, champs=champs, lst=lst, arr=arr, cache=cache, bp=bp)


def impl(A, c, m, B):
    team = c['team']
    if team > 1:
        B['팀패닉'] += 1
        return 'PANIC'
    r1 = 300000 if m != 'r1' else 300001
    r2 = 200000 if m != 'r2' else 200001
    for i in range(5):
        p = c['champs'].get((team if m != 'opp' else 1 - team, i))
        if p is None:
            continue
        dd = d2(p[0], p[1], c['px'], c['py'])
        if (dd < r1 * r1 + 1) if m != 'le' else (dd < r1 * r1):
            B['챔피언참'] += 1
            return (1, None)
    B['목록봄'] += 1
    if not c['lst']:
        B['빈목록'] += 1
        return (0 if m != 'empty1' else 1, (c['cache'], team, c['bp']))
    for x, y in c['lst']:
        dd = d2(x, y, c['px'], c['py'])
        if (dd < r2 * r2 + 1) if m != 'le2' else (dd < r2 * r2):
            B['목록참'] += 1
            return (1 if m != 'inv' else 0, (c['cache'], team, c['bp']))
    B['모두멂'] += 1
    return (0, (c['cache'], team if m != 'tm' else 1 - team, c['bp']))


def callf(A, c):
    CUR['A'] = A; CUR['lst'] = c['lst']; CUR['arr'] = c['arr']
    LOG.clear()
    r, _ = call(RVA, c['env'], c['px'], c['py'])
    return (r & 0xFF, LOG[0] if LOG else None)


redirect(0x1652360, f1652360)
run('ea6d20', gen, callf, impl, ['팀패닉', '챔피언참', '목록봄', '빈목록', '목록참', '모두멂'],
    ['r1', 'r2', 'opp', 'le', 'le2', 'inv', 'tm', 'empty1'])
