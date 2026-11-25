# -*- coding: utf-8 -*-
"""묶음 orc2 22·23·24 공용(orc20 위에): 인자 12개 콜백, 진입부 바꿔치기, 효과·행동 객체 가짜 vtable, 개체·캐시 생성."""
from orc20 import *
from c91 import cb, CBERR, bump

SD = {'s': 1}


def redirect(rva, py):
    a = cb(py); O.patch(rva, bytes([0x48, 0xb8]) + struct.pack('<Q', a) + bytes([0xff, 0xe0]))


def hh(*a): return h64(SD['s'], *a)
def dirtyb(b, x=0): return (h64(SD['s'], 99, x) & 0xffffffffffffff00) | (b & 0xff)
def w1(x): return x & M


def pvt(slots, al=8, size=0x400):
    """지우지 않는 vtable"""
    v = S.alloc(size); S.q(v + 8, 8); S.q(v + 0x10, al)
    for o, p in slots.items(): S.q(v + o, cb(p))
    return v


def body(data, vt):           # Arc<dyn> 본체
    return (data + ((A.gq(vt + 0x10) - 1) & ~15 & M) + 16) & M


def near(r, x, y, d):
    """(x,y) 에서 거리 정확히 d(축) 또는 대략 d"""
    d = max(0, min(int(d), 3000000))
    k = r.random()
    if k < .8:
        s = r.choice((1, -1)) * d
        return ((x + s) & M, y) if r.random() < .5 else (x, (y + s) & M)
    if k < .9:
        a = r.random() * 6.2832
        return int(x + d * math.cos(a)) & M, int(y + d * math.sin(a)) & M
    return (x + r.randrange(-d - 1, d + 2)) & M, (y + r.randrange(-d - 1, d + 2)) & M


def dist2(a, b): return d2of(A.gq(a + 0x658), A.gq(a + 0x660), A.gq(b + 0x658), A.gq(b + 0x660))
def setpos(e, p): A.q(e + 0x658, p[0]); A.q(e + 0x660, p[1])
def xy(e): return A.gq(e + 0x658), A.gq(e + 0x660)


def mklist(p, ents):
    """bump Vec: +0 ptr, +0x18 len"""
    v = A.alloc(8 * len(ents) + 8)
    for i, e in enumerate(ents): A.q(v + 8 * i, e)
    A.q(p, v); A.q(p + 0x18, len(ents))


def proj_iter(r, recs, stride=0x140):
    """투사체 반복자 0x28B 바이트열을 만든다. recs = fill 함수 목록 → (바이트열, 레코드 주소 순서)"""
    n = len(recs); it = A.alloc(0x28); order = []
    if r.random() < .4:
        ar = A.alloc(0x138 * n + 16)
        for k in range(n): recs[k](ar + 0x138 * k); order.append(ar + 0x138 * k)
        A.q(it + 8, ar); A.q(it + 0x10, ar + 0x138 * n); A.q(it + 0x18, r.getrandbits(64)); A.q(it + 0x20, r.choice([0, 3, 100]))
    else:
        G = 2; tb = A.alloc(0x140 * 16 * G + 0x10); end = tb + 0x140 * 16 * G; ctrl = A.alloc(16 * (G + 1))
        C.memset(ctrl, 0xff, 16 * (G + 1)); sl = sorted(r.sample(range(16 * G), n))
        for i, s in enumerate(sl):
            A.b(ctrl + s, r.randrange(0x80)); p = end - 0x140 * (s + 1); recs[i](p + 8); A.q(p, r.getrandbits(64)); order.append(p + 8)
        bm = sum(1 << s for s in sl if s < 16)
        A.q(it, end); A.q(it + 8, ctrl + 16); A.q(it + 0x10, ctrl + 16 * G); A.w(it + 0x18, bm); A.q(it + 0x20, n)
    return O.rd(it, 0x28), order


_ns = dict(globals())
exec(compile(inspect.getsource(run).replace('i >= 6000', 'i >= 500'), '<run>', 'exec'), _ns)     # 변이는 500 케이스 뒤엔 안 잡힌 것만
_run = _ns['run']


def run2(rva, gen, orig, impl, mut, n, sd, need=20):
    def orig2(c):
        CBERR.clear()
        try:
            o = orig(c)
        finally:
            if CBERR: raise CBERR[0]
        return o
    return _run(rva, gen, orig2, impl, mut, n, sd, need)
