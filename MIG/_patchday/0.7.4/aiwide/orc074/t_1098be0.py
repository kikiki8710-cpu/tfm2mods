# -*- coding: utf-8 -*-
"""1098be0(sret, LocalKey, 입력 묶음) 새 교전 모델 판정. LocalKey 는 가짜(콜백이 Arena 의 셀을 돌려줌: +0 빌림 표지, 칸 = +8+0x55A0×팀+0x1568×번호).
115c6f0(시뮬)·1164f70(입력 만들기) = 해시 콜백(상태 0x358B 내용까지 비교). 월드 vt+0x208 = 콜백.
비교: sret(뜻 있는 칸)·참가자 목록 내용·칸 저장 자리 전부·빌림 표지·호출 차례와 인자·패닉."""
import sys
pass
from _w414 import *
import zlib
FN = F(0x1098be0)
SZ = 0x1568
LOG = []


def h(*a): return H(ST['c']['seed'], *a)


def simres(st, me, scale):
    """시뮬 결과 0x38B (상태 내용·나·눈금의 순수 함수)"""
    c = ST['c']; z = h(1, zlib.crc32(st), zlib.adler32(st), me, scale)
    x = c['xs'][(z >> 8) % len(c['xs'])]
    k = (z >> 16) % 12
    d = [x, -x, 2 * x, -2 * x, 3 * x, 0, -(abs(x) // 2), x + 1, -x - 1, -x // 2, (z >> 20) % 400 - 200, 3 * x + 1][k]
    d += (0, 0, 0, 1, -1)[(z >> 32) % 5]
    tag = (z >> 40) & 1; bad = 1 if (z >> 44) % 100 < c['badp'] else 0
    return struct.pack('<QQQQqqQ', tag, (z >> 10) & 0xffffff, (z >> 41) & 1, (z >> 22) & 0xffffff, w64(d), x, bad)


def s_115c6f0(out, ctx, st, me, scale, *_):
    c = ST['c']; b = O.rd(st, 0x358)
    if M.gq(c['cell']) != MASK: BAD.append(('빌림 표지', M.gq(c['cell'])))
    LOG.append(('sim', ctx, zlib.crc32(b), me, scale))
    wr(out, simres(b, me, scale)[:0x31]); return out


def s_1164f70(out, first, ctx, req, ap, an, *_):
    c = ST['c']; r = [rdq(req + 8 * i) for i in range(7)]
    LOG.append(('mk', first, ctx, r[0], tuple(rdq(r[1] + 8 * i) for i in range(min(r[2], 9))), tuple(rdq(r[3] + 8 * i) for i in range(min(r[4], 9))), r[5], r[6], an))
    wr(out, mk(LOG[-1])); return out


def mk(key):
    z = zlib.crc32(repr(key).encode()); R_ = random.Random(z); b = bytearray(R_.randbytes(0x358)); b[:8] = struct.pack('<Q', z & 1); return bytes(b)


redirect12(0x115c6f0, s_115c6f0); redirect12(0x1164f70, s_1164f70)
KEY = P.alloc(0x10); P.q(KEY, callback12(lambda *a: ST['c']['cell']))


def gen(R):
    w = world(R, mode=0)
    c = dict(w=w, seed=R.randrange(1 << 60)); ST['c'] = c; ST['ent208'] = {}
    c['badp'] = R.choice([0, 0, 0, 10, 40]); c['xs'] = [R.choice([0, 1, 2, 3, 10, 101, 100000, R.randrange(1 << 40), -5, -10]) if R.random() < .7 else R.randrange(1, 50) for _ in range(3)]
    if R.random() < .02: c['xs'] = [(1 << 62) + R.randrange(99)]
    M.q(w.c8, bump(0x8000))
    team = R.choice([0, 1]) if R.random() > .02 else R.choice([2, MASK]); idx = R.randrange(4) if R.random() > .02 else R.choice([4, 9])
    c['team'], c['idx'] = team, idx
    c['cell'] = M.alloc(0x10 + 2 * 0x55A0); M.q(c['cell'], 0 if R.random() > .02 else R.choice([1, MASK]))
    X, Y = R.randrange(960000), R.randrange(960000)
    n = R.choice([1, 2, 3, 4, 5, 5, 8]) if R.random() > .04 else 0
    ours = [entity(R, *(near(R, X, Y, 50000))) for _ in range(n)]
    ids = R.sample([R.randrange(1, 1 << 24) for _ in range(20)] + [MASK - 3, 5, 1 << 40], max(n, 1))
    for e, i in zip(ours, ids): M.q(e + 0x5B8, i)
    for a in range(len(ours)):            # 같은 거리(동률)
        if a and R.random() < .25: M.q(ours[a] + 0x658, M.gq(ours[a - 1] + 0x658)); M.q(ours[a] + 0x660, M.gq(ours[a - 1] + 0x660))
        M.q(ours[a] + 0x658, M.gq(ours[a] + 0x658)); M.q(ours[a] + 0x660, M.gq(ours[a] + 0x660))
    for e in ours: ST['ent208'][M.gq(e + 0x5B8)] = e
    me = R.choice(ours) if ours and R.random() > .1 else entity(R, X, Y)
    c['me'] = me; c['ours'] = ours
    if ours and R.random() < .04: del ST['ent208'][M.gq(R.choice(ours) + 0x5B8)]
    c['first'] = R.randrange(1 << 40); c['ext'] = R.choice([0, entity(R, 1, 1, ty=4)]); c['en'] = [entity(R, 3, 3) for _ in range(R.choice([1, 2, 5, 8]))]
    c['scale'] = R.choice([100, 550, 999, 1000, 1000, 1000, 1001, 1500]); c['s'] = R.choice([0, 1, 255, 0, 1, 255, 2, 254]); c['t'] = R.choice([0, 1, 255, 255, 254, 251, 2, 128, 127]); c['m'] = R.choice([0, 1, 255, 0, 1, 255, 2])
    c['rec'] = R.choice([0, 1, 1])
    if R.random() < .03: c['xs'] = [R.choice([-5, -11, -1000])]; c['s'] = 255; c['m'] = 1
    L = M.alloc(8 * 9)
    for i, e in enumerate(c['en']): M.q(L + 8 * i, e)
    ev = M.alloc(0x20); M.q(ev, L); M.q(ev + 8, M.gq(w.c8)); M.q(ev + 0x10, 8); M.q(ev + 0x18, len(c['en']))
    b = M.alloc(0x70); c['b'] = b

    def box(v, n_=8):
        p = M.alloc(0x10); M.put(p, R.randbytes(16)); M.put(p, struct.pack('<Q', v & MASK)[:n_]); return p
    for i, v in enumerate([box(team), box(idx), w.ctx, me, box(c['scale']), box(c['s'], 1), box(c['t'], 1), box(c['m'], 1), box(c['first']), ev, box(c['ext']), box(c['rec'], 1)]): M.q(b + 8 * i, v)
    c['slot'] = None
    if team < 2 and idx < 4:
        p = c['cell'] + 8 + 0x55A0 * team + SZ * idx; c['slot'] = p
        M.put(p, R.randbytes(SZ)); st = bytearray(R.randbytes(0x358)); st[:8] = struct.pack('<Q', R.choice([0, 1])); M.put(p, bytes(st))
        if R.random() < .03: M.d(p, 0xffffffff)
        if R.random() < .6: M.q(p + 0x358, MASK)
        else:
            M.put(p + 0x358, simres(R.randbytes(0x358), 1, 1))
        full = R.random() < .15
        for k in range(5):
            q = p + 0x390 + 0x360 * k
            M.q(q, R.choice([M.gq(me + 0x5B8), R.randrange(1 << 20), R.randrange(1 << 20), R.randrange(1 << 20)]))
            M.q(q + 8, R.choice([0, 1]) if full or R.random() < .55 else MASK)
        M.put(p + 0x1498, struct.pack('<8Q', *([M.gq(e + 0x5B8) for e in ours] + [0] * (8 - n))))
        for i in range(8): M.q(p + 0x14D8 + 8 * i, R.choice([0, 60, MASK, R.randrange(400)]))
        M.b(p + 0x1560, R.choice([0, 0xff, R.randrange(256)])); M.b(p + 0x1562, n); M.b(p + 0x1563, len(c['en']))
        c['slotsnap'] = M.get(p, SZ)
    c['vsnap'] = view(c); c['cell0'] = M.gq(c['cell']); c['out'] = M.alloc(0xC0)
    return c


def reset_cell(c):
    M.q(c['cell'], c['cell0'])
    if c['slot']: M.put(c['slot'], c['slotsnap'])


def view(c):
    """칸에서 뜻 있는 자리(결과의 채움 7B 제외)"""
    if not c['slot']: return None
    b = bytearray(M.get(c['slot'], SZ)); b[0x358 + 0x31:0x390] = bytes(7); return bytes(b)


def orig(c):
    reset_cell(c); LOG.clear(); o = c['out']; M.put(o, b'\xCC' * 0xC0)
    try: FN(o, KEY, c['b'])
    except O.Panic:
        BAD.clear(); CBERR.clear(); raise
    b = finish()
    log = tuple(LOG); LOG.clear()
    if M.gd(o) == 0xffffffff: return ('FAIL', M.gq(o) == MASK, M.gq(c['cell']), view(c) == c['vsnap'] if c['slot'] else 0, b)
    g = [M.gq(o + 8 * i) for i in range(20)]
    ln = g[0x98 // 8]; recs = tuple((rdq(g[16] + 24 * i), rdq(g[16] + 24 * i + 8), rdb(g[16] + 24 * i + 16)) for i in range(min(ln, 9)))
    kw = M.gd(o + 0x20)
    r40 = (g[8], g[9] if g[8] == 1 else None, g[10], g[11] if g[10] else None, s64(g[14]), M.gb(o + 0x78), M.gb(o + 0x79)) if g[8] != MASK else None
    return (g[0], g[1] if g[0] == 1 else None, g[2] & 0xffffffff, g[3] if g[2] & 1 else None, kw, g[5] if kw else None, s64(g[6]), M.gb(o + 0x38), M.gb(o + 0x39), r40, M.gb(o + 0x60), recs, M.gq(c['cell']), zlib.crc32(view(c)), view(c) == c['vsnap'], log, b)


def td(a, b):
    q = abs(a) // abs(b); return q if (a < 0) == (b < 0) else -q


def w64(v): return s64(v & MASK)


def verdict(d, x, s, t, m, B):
    if m != 1:
        if s == 1:
            r = 1 if d < w64(-x) else 2 if d < 0 else 0; B('판정 s1 %d%s' % (r, ' m-1' if m == 255 else '')); return r
        tt = t if s == 255 else min(t, 0)
        U = w64(x * (1 - tt))
        if m == 255: U = max(U, w64(3 * x))
        if s == 255: r = 0 if d > U else 2 if d > 0 else 1
        else: r = 0 if d > U else 1 if d < w64(-x) else 2
        B('판정 %s%s %d' % ('sFF' if s == 255 else 's0', ' m-1' if m == 255 else '', r)); return r
    if s == 1:
        r = 1 if d < w64(-2 * x) else 2 if d < w64(-x) else 0
    else:
        U = td(w64(-x), 2)
        r = 0 if d > U else (2 if d > 0 else 1) if s == 255 else (1 if d < w64(-x) else 2)
    B('판정 m1 %s %d' % ('s1' if s == 1 else 'sFF' if s == 255 else 's0', r)); return r


def impl(c, B):
    w = c['w']; reset_cell(c); cell = c['cell']; team, idx = c['team'], c['idx']; log = []
    if M.gq(cell) != 0: B('빌림 패닉'); raise Pan
    if team >= 2: B('팀 패닉'); raise Pan
    if idx >= 4: B('칸 패닉'); raise Pan
    p = c['slot']; me = c['me']; mid = M.gq(me + 0x5B8)
    if M.gd(p) == 0xffffffff: B('빈 칸'); return ('FAIL', True, 0, True, ())
    n = M.gb(p + 0x1562); recs = []
    for i in range(n):
        e = ST['ent208'].get(M.gq(p + 0x1498 + 8 * i), 0)
        if not e: B('참가자 없음'); return ('FAIL', True, 0, True, ())
        recs.append((e, M.gq(p + 0x14D8 + 8 * i), M.gb(p + 0x1560) >> i & 1))
    scale = c['scale']; st = M.get(p, 0x358)

    def sim(s_, sc):
        log.append(('sim', w.ctx, zlib.crc32(s_), me, sc)); return simres(s_, me, sc)

    def shared():
        if M.gq(p + 0x358) == MASK:
            M.put(p + 0x358, sim(st, 1000)[:0x31]); B('공유 새로')
        else: B('공유 재사용')
        return M.get(p + 0x358, 0x38)
    if scale <= 999: r = sim(st, scale); B('흔들림 시뮬')
    else: r = shared()
    tag, fid, otag, oid, d, x, bad = struct.unpack('<QQQQqqQ', r); bad &= 0xff
    t = c['t'] - 256 if c['t'] > 127 else c['t']; s, m = c['s'], c['m']
    if bad: B('시뮬 불가'); v = 2; d = 0; tag = 0; otag = 0
    else: v = verdict(d, x, s, t, m, B)
    al = [e for e, _, f in recs if f == 1 and M.gq(e + 0x5B8) != mid]
    kw, kid, score, v2 = 0, None, d, v
    if al:
        ent = None
        for k in range(5):
            q = p + 0x390 + 0x360 * k
            if M.gd(q + 8) != 0xffffffff and M.gq(q) == mid: ent = q; B('나 빼고 재사용'); break
        if ent is None:
            key = ('mk', c['first'], w.ctx, me, tuple(al), tuple(c['en']), c['ext'], 1000, 0); log.append(key); ns = mk(key)
            k = next((k for k in range(5) if M.gd(p + 0x398 + 0x360 * k) == 0xffffffff), None)
            B('나 빼고 ' + ('빈 칸' if k is not None else '0번 칸'))
            ent = p + 0x390 + 0x360 * (k or 0); M.q(ent, mid); M.put(ent + 8, ns)
        br = struct.unpack('<QQQQqqQ', sim(M.get(ent + 8, 0x358), scale))
        b = 0 if br[6] & 0xff else br[4]
        if br[6] & 0xff: B('기준선 불가')
        if bad: score, v2 = 0, 2; B('전체 불가 내 몫')
        else: score = w64(d - b); v2 = verdict(score, x, s, t, m, B)
        if v2 != v:
            best = min(al, key=lambda e: (dist2(e, M.gq(me + 0x658), M.gq(me + 0x660)), M.gq(e + 0x5B8)))
            kw, kid = 1, M.gq(best + 0x5B8); B('핵심 동료 %s' % ('여럿' if len(al) > 1 else '하나'))
        else: B('판정 같음')
    else: B('동료 없음')
    r40 = None
    if c['rec'] != 0:
        z = struct.unpack('<QQQQqqQ', shared()); zb = z[6] & 0xff
        if zb: r40 = (0, None, 0, None, 0, 2, 2); B('기록 불가')
        else:
            q = 0 if z[4] > z[5] else 1 if z[4] < w64(-z[5]) else 2
            r40 = (z[0], z[1] if z[0] == 1 else None, z[2], z[3] if z[2] else None, z[4], q, q); B('기록 %d' % q)
    else: B('기록 안 함')
    return (tag, fid if tag == 1 else None, otag, oid if otag & 1 else None, kw, kid, score, v2, v, r40, 0, tuple(recs), 0, zlib.crc32(view(c)), view(c) == c['vsnap'], tuple(log), ())


MU = [('999', 'scale <= 999', 'scale <= 1000'), ('1000', 'sim(st, 1000)', 'sim(st, scale)'), ('나 제외', "and M.gq(e + 0x5B8) != mid", ''), ('위기 표지', 'if f == 1 and', 'if'), ('동률 id', ', M.gq(e + 0x5B8)))', ', -M.gq(e + 0x5B8)))'),
      ('기준선 눈금', 'sim(M.get(ent + 8, 0x358), scale)', 'sim(M.get(ent + 8, 0x358), min(scale, 1000))'), ('첫 빈 칸', 'ent = p + 0x390 + 0x360 * (k or 0)', 'ent = p + 0x390'), ('폭', 'verdict(score, x, s', 'verdict(score, br[5], s'),
      ('d-b', 'w64(d - b)', 'w64(d + b)'), ('기록 판정', '0 if z[4] > z[5]', '0 if z[4] >= z[5]'), ('기록 짐', '1 if z[4] < w64(-z[5])', '1 if z[4] <= w64(-z[5])'), ('합류 틱 개수', 'c[\'ext\'], 1000, 0)', 'c[\'ext\'], 1000, len(al))'),
      ('표지 조건', 'if v2 != v', 'if True'), ('불가 기준선', 'b = 0 if br[6] & 0xff else', 'b ='), ('재사용 id', 'and M.gq(q) == mid', '')]
MV = [('s1', 'd < w64(-x) else 2 if d < 0', 'd <= w64(-x) else 2 if d < 0'), ('s1 0', 'if d < 0 else 0', 'if d <= 0 else 0'), ('3x', 'w64(3 * x)', 'w64(2 * x)'), ('min t', 'min(t, 0)', 't'), ('1-t', '(1 - tt)', '(1 + tt)'), ('2x', 'w64(-2 * x)', 'w64(-3 * x)'),
      ('x/2', 'td(w64(-x), 2)', 'w64(-x)'), ('U 경계', 'r = 0 if d > U else 2 if d > 0', 'r = 0 if d >= U else 2 if d > 0'), ('d>0', 'else 2 if d > 0 else 1', 'else 2 if d >= 0 else 1'), ('m-1', 'if m == 255: U', 'if False: U'), ('버림', 'td(w64(-x), 2)', '(w64(-x) >> 1)')]
NEED = ['빌림 패닉', '팀 패닉', '칸 패닉', '빈 칸', '참가자 없음', '흔들림 시뮬', '공유 새로', '공유 재사용', '시뮬 불가', '동료 없음', '나 빼고 재사용', '나 빼고 빈 칸', '나 빼고 0번 칸', '기준선 불가', '전체 불가 내 몫',
        '핵심 동료 여럿', '핵심 동료 하나', '판정 같음', '기록 안 함', '기록 0', '기록 1', '기록 2', '기록 불가'] + ['판정 s1 %d%s' % (r, k) for r in (0, 1, 2) for k in ('', ' m-1')] + \
       ['판정 %s%s %d' % (s_, k, r) for s_ in ('sFF', 's0') for k in ('', ' m-1') for r in (0, 1, 2)] + ['판정 m1 %s %d' % (s_, r) for s_ in ('s1', 'sFF', 's0') for r in (0, 1, 2)]


def mutants_v():
    """verdict 변이: impl 의 전역 verdict 를 바꾼 사본"""
    out = []
    src = textwrap.dedent(inspect.getsource(verdict)); isrc = textwrap.dedent(inspect.getsource(impl))
    for nm, a, b in MV:
        assert a in src, nm
        g = dict(globals()); exec(src.replace(a, b, 1), g); exec(isrc, g); out.append((nm, g['impl']))
    return out


import _c05
_om = _c05.mutants
if __name__ == '__main__':
    import _c05 as _m
    _m.mutants = lambda f, r: _om(f, r) + mutants_v()
    run('1098be0', gen, orig, impl, MU, NEED, n=12000)
