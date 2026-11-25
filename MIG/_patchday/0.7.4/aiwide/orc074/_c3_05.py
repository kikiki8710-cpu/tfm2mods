# -*- coding: utf-8 -*-
"""묶음 3_05 시험 공용: seh20 호출 + bump + 실행기(h36 의 run 과 같은 꼴)."""
import sys, random, struct
pass
import orc073 as O
import seh20 as H
import ctypes as C

MASK = (1 << 64) - 1
s64 = O.s64


def fn(rva):
    return H.fn(rva)


def hsh(*a):
    h = 0x9E3779B97F4A7C15
    for x in a:
        h = ((h ^ (int(x) & MASK)) * 0xBF58476D1CE4E5B9) & MASK
        h ^= h >> 29
        h = (h * 0x94D049BB133111EB) & MASK
        h ^= h >> 32
    return h


def bump(A, size):
    """bumpalo Bump: +0x10 = 바닥글(+0 자료 시작, +0x20 = 현재 포인터, 아래로 내려감)"""
    b = A.alloc(0x30); d = A.alloc(size); f = A.alloc(0x40)
    A.q(b + 0x10, f); A.q(f, d); A.q(f + 0x20, d + size)
    return b


_cbs = {}


def cb(py):
    return O.callback(py)


def jump_patch(rva, addr):
    O.patch(rva, b'\x48\xb8' + struct.pack('<Q', addr) + b'\xff\xe0')


def d2(ax, ay, bx, by):
    dx = (ax - bx) & MASK; dy = (ay - by) & MASK
    return (dx * dx + dy * dy) & MASK


class Cnt(dict):
    def hit(s, k):
        s[k] = s.get(k, 0) + 1


def run(rva, one, branches, muts, cases, seed, minhit=20):
    cnt = Cnt(); rng = random.Random(seed); mism = 0; first = []; av = 0
    for i in range(cases):
        r = one(random.Random(rng.getrandbits(64)), cnt, None)
        if r == 'AV':
            av += 1
        elif r:
            mism += 1
            if len(first) < 5:
                first.append((i, r))
    for x in first:
        print('어긋남', x)
    low = [b for b in branches if cnt.get(b, 0) < minhit]
    print('갈래', {b: cnt.get(b, 0) for b in branches}, '모자람' if low else '', low or '')
    ex = [k for k in cnt if k not in branches]
    if ex:
        print('그밖 셈', {k: cnt[k] for k in ex})
    caught = 0; missed = []
    for m in muts:
        rng = random.Random(seed + 1); dummy = Cnt(); hit = 0
        for i in range(min(cases, 3000)):
            r = one(random.Random(rng.getrandbits(64)), dummy, m)
            if r and r != 'AV':
                hit = i + 1; break
        if hit:
            caught += 1
        else:
            missed.append(m)
    print('변이 %d/%d' % (caught, len(muts)), '놓침' if missed else '', missed or '')
    print('%s %s cases=%d branches=%d/%d av=%d mutants=%d/%d mism=%d' % ('OK' if not mism and not low and not missed else 'NG', rva, cases - av, len(branches) - len(low), len(branches), av, caught, len(muts), mism))
    return mism


def args():
    n = int(sys.argv[1]) if len(sys.argv) > 1 else 5000
    s = int(sys.argv[2]) if len(sys.argv) > 2 else 1
    return n, s
