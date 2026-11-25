# -*- coding: utf-8 -*-
"""묶음 20 공용: 실행·비교·갈래 계수·변이 검사 틀"""
import sys, random, inspect, re, collections, math, time, struct
pass
import orc073 as O
import ctypes as C
import seh20
O.fn = seh20.fn
M = O.MASK
s64 = O.s64
isqrt = math.isqrt
A = O.Arena(1 << 20)          # 케이스마다 지우는 작업 메모리
S = O.Arena(1 << 18)          # 지우지 않는 것(가짜 vtable)
PANIC = ('PANIC',)


def u64(x): return x & M
def s32(x):
    x &= 0xffffffff
    return x - (1 << 32) if x >> 31 else x


def sdiv(a, b):               # 부호 있는 0 쪽 버림
    q = abs(a) // abs(b)
    return q if (a < 0) == (b < 0) else -q


def absdiff(a, b):            # 부호 없는 |a-b|
    a &= M; b &= M
    return a - b if a >= b else b - a


def d2of(x1, y1, x2, y2):
    dx = absdiff(x1, x2); dy = absdiff(y1, y2)
    return (dx * dx + dy * dy) & M


def h64(*a):
    x = 0x9E3779B97F4A7C15
    for v in a:
        x ^= v & M
        x = (x * 0xBF58476D1CE4E5B9) & M
        x ^= x >> 29
        x = (x * 0x94D049BB133111EB) & M
        x ^= x >> 32
    return x


def noise(r, p, n):
    C.memmove(p, r.randbytes(n), n)


def rad(e):                   # 몸집 = +0x678, +0x468≠0 이면 ×(+0x468+100)/100
    m = s32(A.gd(e + 0x468))
    b = A.gq(e + 0x678)
    if m == 0:
        return b
    return ((b * ((m + 100) & M)) & M) // 100


# ---- 가짜 월드 ----
W = {'seed': 0, 'tick': 0, 'mode': 0, 'players': {}, 'data': 0, 'visp': 50}


def w_tick(a1, *_): return W['tick'] if a1 == W['data'] else 0
def w_mode(a1, *_): return W['mode'] if a1 == W['data'] else 7
def w_vis(a1, team, eid, *_):
    if a1 != W['data']:
        return 1
    # al 만 뜻이 있음: 위쪽 비트에 쓰레기
    h = h64(W['seed'], team, eid)
    return (h & 0xffffffffffffff00) | (1 if (h >> 8) % 100 < W['visp'] else 0)
def w_player(a1, eid, *_):
    return W['players'].get(eid, 0) if a1 == W['data'] else 0


WVT = O.vtable(S, {0x28: w_tick, 0x40: w_mode, 0xF8: w_vis, 0x168: w_player}, size=0x400)


def vis(team, eid):
    return w_vis(W['data'], team & M, eid & M) & 0xff


def run(rva, gen, orig, impl, mutants, n, seed, need=20):
    """gen(r)->ctx · orig(ctx)->출력 튜플 · impl(ctx,H)->출력 튜플. 패닉은 PANIC"""
    src = inspect.getsource(impl)
    names = sorted(set(re.findall(r"H\('([^']+)'\)", src)))
    muts = []
    for old, new in mutants:
        assert src.count(old) >= 1, '변이 원문 없음: ' + old
        ns = dict(impl.__globals__)
        exec(compile(src.replace(old, new), '<mut>', 'exec'), ns)
        muts.append((old, new, ns[impl.__name__]))
    caught = [0] * len(muts)
    cnt = collections.Counter()
    H = cnt.update
    def HH(k): cnt[k] += 1
    def H0(k): pass
    r = random.Random(seed)
    av = mism = done = pan = 0
    t0 = time.time()
    for i in range(n):
        A.reset(); O.reset()
        ctx = gen(r)
        try:
            o = orig(ctx)
        except O.AV:
            av += 1; continue
        except O.Panic:
            o = PANIC; pan += 1
        done += 1
        loc = collections.Counter()
        O.reset()
        try:
            m = impl(ctx, lambda k: loc.update((k,)))
        except (O.Panic,):
            m = PANIC
        cnt.update(loc)
        if m != o:
            mism += 1
            if mism <= 5:
                print('불일치 #%d' % i, 'orig', tuple(hex(x) if isinstance(x, int) else x for x in o),
                      'mine', tuple(hex(x) if isinstance(x, int) else x for x in m), dict(loc), ctx if len(repr(ctx)) < 600 else '')
        for j, (_, _, f) in enumerate(muts):
            if i >= 6000 and caught[j]:
                continue
            O.reset()
            try:
                v = f(ctx, H0)
            except Exception as e:
                v = ('EXC', type(e).__name__)
                if isinstance(e, O.Panic): v = PANIC
            if v != o:
                caught[j] += 1
    for k in names:
        print('  갈래 %-28s %d%s' % (k, cnt[k], '' if cnt[k] >= need else '  <<< 부족'))
    for j, (old, new, _) in enumerate(muts):
        print('  변이 [%s] -> [%s] : %s' % (old, new, caught[j] if caught[j] else '안 잡힘 <<<'))
    ok = mism == 0 and all(cnt[k] >= need for k in names) and all(caught)
    print('  AV %d (%.2f%%) 패닉 %d  %.1fs' % (av, 100.0 * av / n, pan, time.time() - t0))
    print('%s %x cases=%d branches=%d mism=%d mutants=%d/%d av=%.2f%%' %
          ('OK' if ok else 'FAIL', rva, done, len(names), mism, sum(1 for c in caught if c), len(muts), 100.0 * av / n))
    return ok


def argv(dn=6000):
    n = int(sys.argv[1]) if len(sys.argv) > 1 else dn
    sd = int(sys.argv[2]) if len(sys.argv) > 2 else 1
    return n, sd
