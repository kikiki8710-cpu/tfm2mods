# -*- coding: utf-8 -*-
"""둘째 물결 묶음 0·1 공용: _u97 틀 + 피호출 바꿔치기(기록 비교) + 범프 목록 읽기."""
from _u97 import *
import h36
OL = []          # 원본이 부른 기록
IL = []          # 구현이 부른 기록
G = {}           # 케이스 상태


class Stub:
    """원본 피호출을 파이썬 순수 함수로. val(*args[:n]) -> int. 구현은 s(*args)."""
    def __init__(s, rva, name, n, val):
        s.name = name; s.n = n; s.val = val
        if rva is not None:
            redirect(rva, s._orig)

    def _orig(s, *a):
        a = a[:s.n]; OL.append((s.name,) + a); return s.val(*a)

    def __call__(s, *a):
        a = tuple(x & M for x in a); assert len(a) == s.n
        IL.append((s.name,) + a); return s.val(*a)


def hb(h, p):
    """확률 p 의 bool(al) + 위쪽 쓰레기"""
    return (h & 0xffffffffffffff00) | (1 if (h >> 20) % 1000 < p * 1000 else 0)


def runo(f, *a):
    OL.clear()
    return call(f, *a)


def vec(sret, n=8):
    p, al, cap, ln = A.gq(sret), A.gq(sret + 8), A.gq(sret + 0x10), A.gq(sret + 0x18)
    return (al, tuple(A.gq(p + 8 * i) for i in range(ln)), ln, cap >= ln, p if cap == 0 else 0)


def vexp(alloc, items):
    """기대 벡터(빈 목록이면 포인터 8)"""
    return (alloc, tuple(items), len(items), True, 8 if not items else 0)


def adiff(a, b): return absdiff(a, b)


def edge(r, v, p=.5):
    return (v + r.choice([-1, 0, 0, 1])) if r.random() < p else v


def mkbump():
    return h36.bump(A, 0x2000)


def snap(p, n): return O.rd(p, n)


def put(b, off, v, n): b[off:off + n] = (int(v) & ((1 << 8 * n) - 1)).to_bytes(n, 'little')


def pyth(r, d):
    """거리 d 가 정확히 나오는 (dx,dy)"""
    k = r.randrange(4)
    if k == 0: t = (d, 0)
    elif k == 1: t = (0, d)
    elif d % 5 == 0: t = (d // 5 * 3, d // 5 * 4)
    else: t = (d, 0)
    return t[0] * r.choice([-1, 1]), t[1] * r.choice([-1, 1])


def around(r, x, y, d):
    """d 거리 경계 근처 점"""
    k = r.random()
    if k < .35:
        dx, dy = pyth(r, d)
        j = r.choice([0, 0, 0, 1, -1])
        return x + dx + (j if dx >= 0 else -j), y + dy
    if k < .5:
        return r.randrange(960000), r.randrange(960000)
    q = r.choice([.1, .5, .8, .95, .99, 1.01, 1.05, 1.5])
    import math as mm
    t = r.random() * 6.2832
    return int(x + d * q * mm.cos(t)), int(y + d * q * mm.sin(t))


def diff(new, old):
    return tuple((hex(i), new[i]) for i in range(len(old)) if new[i] != old[i])


sys.stdout.reconfigure(encoding='utf-8')


# ---- 신호 목록(std Vec{cap, ptr, len}, 원소 24B) : 늘리기 3f596c0 을 파이썬으로 ----
def _grow(v, *_):
    OL.append(('grow', v)); p, k = A.gq(v + 8), A.gq(v + 16); q_ = G['big']
    if k: C.memmove(q_, p, 24 * k)
    A.q(v, 16); A.q(v + 8, q_); return 0


def use_signals():
    redirect(0x3f596c0, _grow)


def mksig(r, at):
    k = r.choice([0, 1, 2, 3]); cap = r.choice([k, k, k + 1, 5])
    p = A.alloc(24 * 16) if cap else 8
    if cap: noise(r, p, 24 * 16)
    G['big'] = A.alloc(24 * 17)
    A.q(at, cap); A.q(at + 8, p); A.q(at + 16, k)
    return k, O.rd(p, 24 * k) if k else b''


def getsig(at):
    k = A.gq(at + 16)
    return k, O.rd(A.gq(at + 8), 24 * k) if k else b''


def sigres(at, old):
    """(옛 원소 그대로인가, 더해진 원소의 앞 2바이트들)"""
    k, b = getsig(at); k0, b0 = old
    return (b[:24 * k0] == b0, tuple(b[24 * i:24 * i + 2].hex() for i in range(k0, k)))
