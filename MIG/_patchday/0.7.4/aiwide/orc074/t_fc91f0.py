# -*- coding: utf-8 -*-
"""fc91f0: rcx = sret 36B(F), rdx = 선수, r8 = 문맥 {[0] Cache, [8] ctx1(+8 설정, +0x38 모드 바이트), [0x10] 블랙보드}, r9 = 라인.
10b6330 은 콜백(sret = 첫 인자로 보고 케이스마다 정한 25바이트를 씀, 인자 기록), 1e035f0 은 원본, 월드 vt+0x208 은 가짜.
비교: sret 0x28 바이트(앞뒤 여유 포함) · 패닉 · 10b6330 호출 여부."""
import sys
pass
from _k303 import *
FN = F(0xfc91f0)
ZONE = F(0x1e035f0)
CS = {}
TOFF = struct.unpack('<9Q', O.rd(O.BASE + 0x4126908, 72))


def cb6330(a1, *a):
    CS['call'].append((a1,) + a[:5])
    C.memmove(a1, CS['r6'], 25)
    return a1


redirect8(0x10b6330, cb6330)
GA = O.Arena(1 << 22)


def grow(vec, *_):
    """벡터 늘리기 16487e0: Vec {ptr, 할당자, 용량, 개수} 의 용량을 늘림(bump 할당자 대신)."""
    ptr, al, cap, n = struct.unpack('<4Q', O.rd(vec, 32))
    nc = max(4, cap * 2)
    if GA.p + 8 * nc + 64 > GA.base + GA.size: GA.p = GA.base
    p = GA.alloc(8 * nc)
    if n: C.memmove(p, ptr, 8 * n)
    C.memmove(vec, struct.pack('<Q', p), 8); C.memmove(vec + 16, struct.pack('<Q', nc), 8)
    return 0


redirect8(0x16487e0, grow)
WVT = vtable({0x208: lambda w, i, *_: CS['ent'].get(i, 0) if w == CS['w'] else 0})


def coord(R, W):
    r = R.random()
    if r < .1: return R.choice([0, 192000, 192001, W - 192000, W - 1, W])
    return R.randrange(W + 1)


def gen(R):
    CS.clear()
    sret = M.alloc(0x30)
    for i in range(0x30): M.b(sret + i, 0xC0 | (i & 0x3f))
    ca = M.alloc(0x2400); w = M.alloc(0x10); M.q(ca + 0x380, w); M.q(ca + 0x388, WVT)
    st = M.alloc(0x1500)
    W = R.choice([960000, 960000, 800000, 1100000]); H_ = R.choice([W, W, 900000])
    M.q(st + 0x12b8, W); M.q(st + 0x12c0, H_)
    ctx1 = M.alloc(0x40); M.q(ctx1 + 8, st)
    al0 = M.alloc(0x20); al1 = M.alloc(0x40); M.q(al0 + 0x10, al1); M.q(ctx1, al0)       # bump 할당자(끝 되감기 검사용)
    mode = R.randrange(9); M.b(ctx1 + 0x38, mode)
    bb = M.alloc(0x2200)
    ctx = M.alloc(0x20); M.q(ctx, ca); M.q(ctx + 8, ctx1); M.q(ctx + 0x10, bb)
    tick = R.getrandbits(16); M.q(ca + 0x390, tick); M.q(ca + 0x398, R.getrandbits(32))
    dl = R.choice([tick, tick + 1, tick - 1 if tick else 0, R.getrandbits(16), 0, MASK])
    M.q(st + TOFF[mode], dl)
    pl = M.alloc(0x900)
    team = R.choice([0, 1]) if R.random() > .03 else R.choice([2, 7])
    pos = R.randrange(5) if R.random() > .03 else R.choice([5, 6, 0x100000002])
    M.q(pl + 0x820, team); M.q(pl + 0x8b0, pos)
    lane = R.choice([0, 1, 2]) if R.random() > .04 else R.choice([3, 5, 0xFFFFFFFF, 0x100, 0x102, 0x201])
    ent = {}
    for t in (0, 1):
        for k in range(5):
            if R.random() < .75 or (t == (team & 1) and k == pos and R.random() < .9):
                e = M.alloc(0x700)
                M.q(e + 0x658, coord(R, W)); M.q(e + 0x660, coord(R, H_))
                mh = R.choice([100, 1000, 3000, 1 << 40]) if R.random() > .01 else 0
                M.q(e + 0x620, mh)
                hp = R.choice([mh * 49 // 100, mh // 2, mh // 2 - 1, mh // 2 + 1, R.randrange(mh + 1) if mh else 0, mh, (mh * 50 + 99) // 100])
                M.q(e + 0x668, max(0, hp))
                M.q(ca + 0x210 + 0x28 * t + 8 * k, e)
        if R.random() > .06:
            nx = M.alloc(0x700); M.q(nx + 0x658, coord(R, W)); M.q(nx + 0x660, coord(R, H_)); M.q(ca + 0x1a0 + 8 * t, nx)
        for ln in range(3):
            for o in (0x1b0, 0x1c0):
                if R.random() < .4: M.q(ca + o + 0x20 * ln + 8 * t, R.getrandbits(40) | 8)
    for t in (0, 1):
        for off in (0, 0x78, 0xF0):
            rec = bb + 0x1010 * t + off
            M.d(rec, R.choice([0, 1, 1, 1, 2]))
            tid = R.randrange(1, 30); M.q(rec + 8, tid)
            if R.random() < .85:
                e = M.alloc(0x700); ent[tid] = e
                nx = M.gq(ca + 0x1a0 + 8 * (1 - t))
                if nx and R.random() < .5:
                    r = R.choice([450000, 449999, 450001, 0, 100000])
                    M.q(e + 0x658, M.gq(nx + 0x658) + r); M.q(e + 0x660, M.gq(nx + 0x660))
                else:
                    M.q(e + 0x658, coord(R, W)); M.q(e + 0x660, coord(R, H_))
            M.q(rec + 0x60, R.choice([0, 999, 1000, 1001, 2999, 3000, 3001, -1, -5000, 1 << 63, R.getrandbits(64)]))
            M.d(rec + 0x70, R.choice([0, 1, 2, 3, 4, 5, -1, 0x80000000, 0x7fffffff]))
    # 상대 넥서스 700000 경계
    if team < 2:
        nx = M.gq(ca + 0x1a0 + 8 * (1 - team))
        if nx and R.random() < .5:
            for k in range(5):
                e = M.gq(ca + 0x210 + 0x28 * team + 8 * k)
                if e and R.random() < .5:
                    M.q(e + 0x658, M.gq(nx + 0x658) + R.choice([700000, 699999, 700001])); M.q(e + 0x660, M.gq(nx + 0x660))
    r6 = bytes(R.getrandbits(8) for _ in range(24)) + bytes([R.choice([0, 1, 2, 0x81])])
    CS.update(ent=ent, w=w, r6=r6, call=[])
    return dict(sret=sret, pl=pl, ctx=ctx, ctx1=ctx1, ca=ca, bb=bb, st=st, lane=lane, team=team, pos=pos, mode=mode, r6=r6)


def orig(c):
    CS['call'] = []
    try:
        FN(c['sret'], c['pl'], c['ctx'], c['lane']); p = False
    except O.Panic:
        p = True
    return (p, M.get(c['sret'], 0x30), len(CS['call']))


def impl(c, B):
    buf = bytearray(M.get(c['sret'], 0x30)) if False else bytearray(0xC0 | (i & 0x3f) for i in range(0x30))
    calls = 0

    def res(p): return (p, bytes(buf), calls)
    ca = c['ca']; team = M.gq(c['pl'] + 0x820); pos = M.gq(c['pl'] + 0x8b0); lane = c['lane'] & 0xffffffff; lb = lane & 0xff      # 포탑·기록은 하위 바이트, 1e035f0 엔 32비트
    if team > 1: B('팀 패닉'); return res(True)
    pos &= 0xffffffff                      # dword, 범위 검사 없음
    me = M.gq(ca + 0x210 + 0x28 * team + 8 * pos)
    if pos >= 5: B('포지션 5+')
    if not me: B('내 챔피언 없음'); buf[0x23] = 2; return res(False)
    nx = M.gq(ca + 0x1a0 + 8 * (1 - team))
    if not nx: B('상대 넥서스 없음'); buf[0x23] = 2; return res(False)
    tick = M.gq(ca + 0x390)
    dl = M.gq(M.gq(c['ctx1'] + 8) + TOFF[M.gb(c['ctx1'] + 0x38)])
    early = tick < dl
    calls = 1
    r6 = c['r6']
    if early:
        if lb > 2: B('라인 3+')
        tw = M.gq(ca + 0x1b0 + 0x20 * lb + 8 * (1 - team)) | M.gq(ca + 0x1c0 + 0x20 * lb + 8 * (1 - team))
        f21 = int(tw != 0); B('초반 포탑 ' + str(f21))
    else:
        f21 = 0; B('초반 아님')
    roff = 0 if lb == 0 else 0xF0 if lb == 2 else 0x78
    rec = c['bb'] + 0x1010 * team + roff
    near = False
    if M.gd(rec) == 1:
        t = CS['ent'].get(M.gq(rec + 8), 0)
        if t:
            near = d2(M.gq(t + 0x658), M.gq(t + 0x660), M.gq(nx + 0x658), M.gq(nx + 0x660)) < 450000 * 450000 + 1
            B('근접 ' + str(int(near)))
        else: B('대상 없음')
    else: B('태그 아님')
    cc = s32(M.gd(rec + 0x70)); q = s64(M.gq(rec + 0x60))
    strong = cc >= 4 and (q >= 3000 or near)
    weak = cc >= 4 or (cc >= 2 and (q >= 1000 or near))
    B('강 ' + str(int(strong))); B('약 ' + str(int(weak)))
    cnt = 0
    for k in range(5):
        e = M.gq(ca + 0x210 + 0x28 * team + 8 * k)
        if not e: continue
        mh = M.gq(e + 0x620)
        if mh == 0: B('최대HP 0 패닉'); return res(True)
        pct = ((100 * M.gq(e + 0x668)) & MASK) // mh
        if pct <= 49: B('HP 낮음'); continue
        x, y = M.gq(e + 0x658), M.gq(e + 0x660)
        if ZONE(c['ctx1'], x, y, lane)[0] & 0xff:
            cnt += 1; B('구역 안')
        elif d2(x, y, M.gq(nx + 0x658), M.gq(nx + 0x660)) < 700000 * 700000 + 1:
            cnt += 1; B('넥서스 근처')
        else: B('셈 안 함')
    buf[0:0x18] = r6[0:0x18]
    struct.pack_into('<Q', buf, 0x18, cnt)
    buf[0x20] = r6[0x18]; buf[0x21] = f21; buf[0x22] = int(strong); buf[0x23] = int(weak)
    return res(False)


MU = [('강 c', 'strong = cc >= 4 and', 'strong = cc >= 3 and'),
      ('강 q', '(q >= 3000 or near)', '(q > 3000 or near)'),
      ('약 c', 'weak = cc >= 4 or', 'weak = cc >= 5 or'),
      ('약 c2', '(cc >= 2 and', '(cc >= 3 and'),
      ('약 q', '(q >= 1000 or near)', '(q >= 1001 or near)'),
      ('q 부호', 'q = s64(M.gq(rec + 0x60))', 'q = M.gq(rec + 0x60)'),
      ('c 부호', 'cc = s32(M.gd(rec + 0x70))', 'cc = M.gd(rec + 0x70)'),
      ('근접', '< 450000 * 450000 + 1', '< 450000 * 450000'),
      ('태그', 'if M.gd(rec) == 1:', 'if M.gd(rec) != 0:'),
      ('HP 49', 'if pct <= 49:', 'if pct <= 50:'),
      ('700000', '< 700000 * 700000 + 1', '< 700000 * 700000'),
      ('초반 비교', 'early = tick < dl', 'early = tick <= dl'),
      ('포탑 칸', 'M.gq(ca + 0x1c0 + 0x20 * lb', 'M.gq(ca + 0x1d0 + 0x20 * lb'),
      ('라인 기록', 'roff = 0 if lb == 0 else 0xF0 if lb == 2 else 0x78', 'roff = 0 if lb == 0 else 0x78 if lb == 2 else 0xF0'),
      ('라인 폭', 'roff = 0 if lb == 0 else', 'roff = 0 if lane == 0 else'),
      ('블랙보드 팀', "c['bb'] + 0x1010 * team", "c['bb'] + 0x1010 * (1 - team)"),
      ('셈 위치', "struct.pack_into('<Q', buf, 0x18, cnt)", "struct.pack_into('<Q', buf, 0x18, cnt + 1)"),
      ('플래그', 'buf[0x20] = r6[0x18]', 'buf[0x20] = 0')]

if __name__ == '__main__':
    run('fc91f0', gen, orig, impl, MU, ['팀 패닉', '포지션 5+', '내 챔피언 없음', '상대 넥서스 없음', '초반 포탑 0', '초반 포탑 1', '초반 아님', '근접 0', '근접 1', '대상 없음', '태그 아님',
                                        '강 0', '강 1', '약 0', '약 1', '최대HP 0 패닉', 'HP 낮음', '구역 안', '넥서스 근처', '셈 안 함'], n=5000)
