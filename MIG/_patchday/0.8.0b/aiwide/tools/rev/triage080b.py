# -*- coding: utf-8 -*-
"""sweep080b.pkl → 재검 후보 분류. 0.7.2 triage 의 잡음 규칙을 0.8.0b 공통 원인으로 바꾼 것.

0.8.0b: 아래 표는 전부 이번 회차(0.7.4→0.8.0b) 1차 sweep 빈도 + .rdata vtable 정렬로 다시 정했다.
        0.7.2 판(0.7.1→0.7.2 의 vtable 4메서드 삽입 · 0x238→0x210 등 LAYOUT)은 이번엔 틀린 값이라 전부 뺐다.
        근거·표본 RVA·명령 = aiwide\\공통원인.md §2.

잡음(자동 제거)
  · 효과(엔티티) trait vtable 슬롯 재배열(구 80/81 메서드 → 신 101/102, 메서드 21개 끼어듦 · vtable 230쌍 정렬) — slot_new
    — 사라진 슬롯 수만큼 사상된 신 슬롯이 생겼을 때만(양쪽 수가 맞을 때만)
  · 구조체 배치 즉치 짝(LAYOUT — 챔피언 개체 필드 Δ+0x78/+0x88 · 레코드 필드 Δ+0x60) — 사라진 수만큼 사상된 신 값이 생겼을 때만
  · 무리 배치 짝(LAYOUT_GROUP — 스킬 슬롯별 필드 표 Δ+0x60) — 무리 구성원 3개 이상이 한 함수에서 같이 맞을 때만
  · 호출 대상 교체가 크기 ±15% 안에서 개수가 맞음(썽크·자매 함수)
  · 필드 오프셋형 즉치 이동(0x100~0x10000 · 짝 수 일치 · 차 ≤0x800)
  · (semlib) Blackboard 보폭 0x1010→0x1018 · BigPlan 크기 0x4d8→0x518 는 구 쪽 즉치를 미리 정규화
공통 진짜 변화(자동 제거 안 함 · `[공통:G]`/`[공통:E]` 표시 — 헬퍼 하나만 읽으면 되는 행)
  · G = 「goblin_rider」 효과 이름 비교 고리 인라인(신 `movabs r,0x725f6e696c626f67`·`xor r,0x72656469`·`cmp dword [..],0xc`·`add rdx,0x120`)
  · E = 효과값 계산 블록(÷100 `0x28f5c28f5c28f5c3` + `and -0x10; add 0x10` + 효과 trait 슬롯 호출)이
        헬퍼 구 0x1ba9f70(371B) → 신 0x1fe3e50(544B) 호출로 바뀜(헬퍼 자체에 G 가 들어가 커짐)
약한 차이(따로 표시 · 자동 제거 안 함)
  · cmp 즉치 ±1 짝(cmp x,N;ja ↔ cmp x,N+1;jae 코드젠일 수 있으나 진짜 문턱 변경일 수도 있다)
"""
import collections
import os
import pickle
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from semlib import *

X = pickle.load(open(os.path.join(HERE2, 'sweep080b.pkl'), 'rb'))
R, H, G = X['R'], X['H'], X['G']
GI = {v: k for k, v in G.items()}
FO, FN = full()


def slot_new(s):
    """효과(엔티티) trait vtable 구 슬롯 → 신 슬롯 후보.

    0.8.0b: .rdata vtable 230쌍(구 80/81 메서드 → 신 101/102) 메서드 지문 정렬 결과(prep\\vtscan.py eff · 공통원인.md §2-1).
    정렬이 갈린 슬롯은 후보 둘(앞이 다수).
    """
    if s == 0x40:
        return (0x50,)                 # 167/230 (62 는 +0x40 그대로 — 그대로면 차이가 안 나니 후보에서 뺌)
    if 0x48 <= s <= 0x80:
        return (s + 0x10,)
    if s == 0x88:
        return (0x98, 0xa0)            # 154 / 74
    if 0x90 <= s <= 0xa0:
        return (s + 0x18,)
    if s == 0xa8:
        return (0xc0, 0xc8)            # 212 / 18
    if s == 0xb0:
        return (0xc8, 0xd0)            # 167 / 62
    if s == 0xb8:
        return (0xd0, 0xd8)            # 137 / 89
    if 0xc0 <= s <= 0x120:
        return (s + 0x28,)
    if s == 0x128:
        return (0x150, 0x158)
    if 0x130 <= s <= 0x168:
        return (s + 0x30,)
    if s == 0x170:
        return (0x1e0, 0x1a0)          # 208 / 22
    if 0x178 <= s <= 0x1f8:
        return (s + 0x70,)
    if 0x200 <= s <= 0x210:
        return (s + 0x78,)
    if 0x218 <= s <= 0x250:
        return (s + 0x90,)
    if s == 0x258:
        return (0x2e8, 0x2f8)          # 203 / 24
    if 0x260 <= s <= 0x278:
        return (s + 0xa0,)
    if 0x280 <= s <= 0x290:
        return (s + 0xa8,)
    if s == 0x298:
        return (0x340,)                # 81·102 메서드 쪽만(40쌍)
    return ()


SLOT = {s: slot_new(s) for s in range(0x28, 0x2a0, 8)}
# 구조체 배치 즉치 짝(구 → 신 후보). 'imm op' 에만 적용. 공통원인.md §2-3 표와 같다(표본 RVA·명령은 거기).
#   전부 `add r,imm`·`lea r,[r+imm]`(필드 기준)·`mov r,[r+imm]` 꼴 문맥으로 확인한 것만 넣었다.
LAYOUT = {
    # 챔피언(개체) 구조체 앞쪽 필드 Δ+0x78 (≤0x530)
    0x470: (0x4e8,), 0x478: (0x4f0,), 0x488: (0x500,), 0x4c0: (0x538,), 0x4f8: (0x570,), 0x530: (0x5a8,),
    # 챔피언(개체) 구조체 뒤쪽 필드 Δ+0x88 (0x568~0x668)
    0x568: (0x5f0,), 0x578: (0x600,), 0x588: (0x610,), 0x598: (0x620,), 0x5a0: (0x628,), 0x5b8: (0x640,),
    0x620: (0x6a8,), 0x638: (0x6c0,), 0x658: (0x6e0,), 0x660: (0x6e8,), 0x668: (0x6f0,),
    # 레코드 필드 Δ+0x60 (`add rax,0x8b0` · `lea rax,[rsi+0x820]` — 0x1194fb0→0x10c2ca0)
    0x820: (0x880,), 0x8b0: (0x910,),
}
# 무리로만 인정하는 배치 짝: 스킬 슬롯별 필드 오프셋 점프표(`mov eax,0xb8; jmp` …) Δ+0x60.
#   값이 작아(0xb0~0xf0) 하나씩은 다른 뜻과 구별이 안 되므로 한 함수에서 MIN_GROUP 개 이상 함께 맞을 때만 지운다.
LAYOUT_GROUP = [
    {0xb0: 0x110, 0xb8: 0x118, 0xc0: 0x120, 0xc8: 0x128, 0xd0: 0x130, 0xe8: 0x148, 0xf0: 0x150, 0x110: 0x170, 0x1e8: 0x248},
]
MIN_GROUP = 3
# 작은 수라 자동 제거하지 않고 'weak' 로만 표시하는 배치 짝 — 0.8.0b 는 근거 있는 항목이 없어 비워 둔다(미판정 후보 = 공통원인.md §4).
LAYOUT_WEAK = {}

# 공통 진짜 변화(표시만) ---------------------------------------------------------------
GOB_MAGIC = 'op 0x725f6e696c626f67'           # 'goblin_r'
GOB_SET = ('op 0x72656469', 'cmp 0xc', 'op 0x120')   # 'ider' · 이름 길이 12 · 효과 원소 보폭 0x120
EFF_HELPER = '%x' % 0x1fe3e50                  # 구 0x1ba9f70 ↔ 신 0x1fe3e50 (unk 투표 26/30)
EFF_BLOCK = {('imm', 'op 0x64'): 2, ('imm', 'op 0x28f5c28f5c28f5c3'): 2, ('imm', 'op 0xfffffffffffffff0'): 1,
             ('imm', 'op 0x10'): 1, ('vcall', '+228'): 1, ('vcall', '+220'): 1}


def cancel(rm, ad, table):
    """rm·ad = Counter(값→개수). table[구값] = 신값 후보들. 사라진 수 ≤ 후보 쪽 생긴 수 합일 때만 지운다. 지운 것 반환."""
    hit = []
    for s, c in list(rm.items()):
        cands = table.get(s, ())
        if not cands or c <= 0:
            continue
        if sum(ad.get(t, 0) for t in cands) < c:
            continue
        left = c
        for t in cands:
            u = min(left, ad.get(t, 0))
            ad[t] -= u
            left -= u
        del rm[s]
        hit.append(s)
    return hit


def cancel_group(rm, ad):
    hit = []
    for g in LAYOUT_GROUP:
        ok = [s for s, c in rm.items() if s in g and c > 0 and ad.get(g[s], 0) >= c]
        if len(ok) < MIN_GROUP:
            continue
        for s in ok:
            ad[g[s]] -= rm[s]
            del rm[s]
            hit.append(s)
    return hit


def nsz(t):
    k = inn.owner(t)
    return (k[1] - k[0]) if k else -1


def common_tags(d):
    """공통 진짜 변화 G·E 를 떼어 낸다. (남은 d, 태그 목록)."""
    dd = {kk: [a, b, oa, na] for kk, a, b, oa, na in d}
    tags = []
    g = 0
    k = ('imm', GOB_MAGIC)
    if k in dd and dd[k][1] > dd[k][0]:
        g = dd[k][1] - dd[k][0]
        dd[k][1] = dd[k][0]
        for v in GOB_SET:
            kk = ('imm', v)
            if kk in dd and dd[kk][1] > dd[kk][0]:
                dd[kk][1] -= min(g, dd[kk][1] - dd[kk][0])
        tags.append(('공통:G', 'goblin_rider', 0, g))
    k = ('call', EFF_HELPER)
    if k in dd and dd[k][1] > dd[k][0]:
        h = dd[k][1] - dd[k][0]
        dd[k][1] = dd[k][0]
        for kk, per in EFF_BLOCK.items():
            if kk in dd and dd[kk][0] > dd[kk][1]:
                dd[kk][0] -= min(per * h, dd[kk][0] - dd[kk][1])
        tags.append(('공통:E', 'eff-helper', 0, h))
    out = [(kk, a, b, oa, na) for kk, (a, b, oa, na) in dd.items() if a != b]
    return out, tags


def classify(d):
    d, tags = common_tags(d)
    rest = []
    calls_rm = collections.Counter()
    calls_ad = collections.Counter()
    vrm = collections.Counter()
    vad = collections.Counter()
    for (t, v), a, b, oa, na in d:
        if t == 'vcall':
            s = int(v[1:], 16)
            (vad if b > a else vrm)[s] += abs(b - a)
            continue
        if t in ('call', 'call?'):
            if t == 'call':
                tt = int(v, 16)
                sz = nsz(tt)
            else:
                tt = int(v[1:], 16)
                if v[0] == 'o':
                    k = io_.owner(tt)
                    sz = (k[1] - k[0]) if k else -1
                else:
                    sz = nsz(tt)
            if b > a:
                calls_ad[sz] += b - a
            else:
                calls_rm[sz] += a - b
            continue
        rest.append((t, v, a, b))
    cancel(vrm, vad, SLOT)
    # 구조체 배치 즉치 짝
    irm = collections.Counter()
    iad = collections.Counter()
    for x in rest:
        if x[0] == 'imm' and x[1].startswith('op '):
            vv = int(x[1][3:], 16)
            if x[2] > x[3]:
                irm[vv] += x[2] - x[3]
            else:
                iad[vv] += x[3] - x[2]
    hit = cancel(irm, iad, LAYOUT) + cancel_group(irm, iad)
    hitw = cancel(irm, iad, LAYOUT_WEAK)
    if hit or hitw:
        rest = [x for x in rest if not (x[0] == 'imm' and x[1].startswith('op '))]
        rest += [('imm', 'op %#x' % vv, c, 0) for vv, c in sorted(irm.items()) if c]
        rest += [('imm', 'op %#x' % vv, 0, c) for vv, c in sorted(iad.items()) if c]
        if hit:
            rest.append(('layout', '', 0, 0))
        if hitw:
            rest.append(('layout?', ','.join('%#x' % vv for vv in hitw), 0, 0))
    for s, c in vrm.items():
        if c:
            rest.append(('vcall-', '+%x' % s, c, 0))
    for s, c in vad.items():
        if c:
            rest.append(('vcall+', '+%x' % s, 0, c))
    a_ = sorted(calls_rm.elements())
    b_ = sorted(calls_ad.elements())
    if not (len(a_) == len(b_) and all(abs(x - y) <= max(16, 0.15 * max(x, y)) for x, y in zip(a_, b_))):
        rest.append(('calls', str(dict(calls_rm)) + '->' + str(dict(calls_ad)), 0, 0))
    im = [x for x in rest if x[0] == 'imm' and x[1].startswith('op ')]
    rm = [(int(x[1][3:], 16), x[2] - x[3]) for x in im if x[2] > x[3]]
    ad = [(int(x[1][3:], 16), x[3] - x[2]) for x in im if x[3] > x[2]]
    if rm and ad and sum(c for _, c in rm) == sum(c for _, c in ad) and all(0x100 <= v < 0x10000 for v, _ in rm + ad) \
            and all(min(abs(v - w) for w, _ in ad) <= 0x800 for v, _ in rm):
        rest = [x for x in rest if x not in im] + [('offset-shift', '', 0, 0)]
    return rest + tags


NOISE = ('offset-shift', 'layout')
COMMON = ('공통:G', '공통:E')


def weak_only(rest):
    """남은 차이가 cmp 즉치 ±1 짝 · 작은 배치 짝(layout?) 뿐인가."""
    core = [x for x in rest if x[0] not in NOISE and x[0] != 'layout?']
    c = [x for x in core if x[0] == 'imm' and x[1].startswith('cmp ')]
    if len(c) != len(core):
        return False
    if not c:
        return any(x[0] == 'layout?' for x in rest)
    rm = sorted(int(x[1][4:], 16) for x in c for _ in range(max(x[2] - x[3], 0)))
    ad = sorted(int(x[1][4:], 16) for x in c for _ in range(max(x[3] - x[2], 0)))
    return len(rm) == len(ad) and all(abs(p - q) == 1 for p, q in zip(rm, ad))


def common_only(rest):
    """남은 차이가 공통 진짜 변화(G·E) 태그 + 잡음뿐인가(분기 수 차이는 G 고리 때문이라 본다)."""
    return any(x[0] in COMMON for x in rest) and all(x[0] in NOISE or x[0] in COMMON for x in rest)


def main():
    out = collections.defaultdict(list)
    for ko, (cat, kn, d, j) in sorted(R.items()):
        rest = classify(d)
        if cat == 'EDITED':
            out['EDITED'].append((ko, kn, cat, rest, j))
        elif all(x[0] in NOISE for x in rest) and j[0] == j[1]:
            out['clean' if not d else 'noise'].append((ko, kn))
        elif common_only(rest):
            out['common'].append((ko, kn, cat, rest, j))
        elif weak_only(rest) and j[0] == j[1]:
            out['weak'].append((ko, kn, cat, rest, j))
        else:
            out['review'].append((ko, kn, cat, rest, j))
    for ko, (kn, d, j) in sorted(H.items()):
        rest = classify(d)
        if all(x[0] in NOISE for x in rest) and j[0] == j[1]:
            out['H-clean' if not d else 'H-noise'].append((ko, kn))
        elif common_only(rest):
            out['H-common'].append((ko, kn, 'H', rest, j))
        else:
            out['H-review'].append((ko, kn, 'H', rest, j))
    for k, v in sorted(out.items()):
        print(k, len(v))
    f = open(os.path.join(HERE2, 'review.txt'), 'w', encoding='utf-8')
    for key in ('EDITED', 'review', 'weak', 'common', 'H-review', 'H-common'):
        print('#####', key, file=f)
        for ko, kn, cat, rest, j in out[key]:
            top = short(FO[ko]['top']) if ko in FO else 'no-loc'
            print('%s %#x->%#x %s %dB->%dB jcc %d->%d | %s' % (cat, ko[0], kn[0], top, ko[1] - ko[0], kn[1] - kn[0], j[0], j[1],
                                                             '; '.join('%s %s %s->%s' % x for x in rest)[:320]), file=f)
    pickle.dump(dict(out), open(os.path.join(HERE2, 'triage080b.pkl'), 'wb'))
    mods = collections.Counter()
    for key in ('EDITED', 'review'):
        for ko, kn, cat, rest, j in out[key]:
            mods[short(FO[ko]['top'])] += 1
    for m, c in mods.most_common(60):
        print(c, m)
    # 0.8.0b: 잡음으로 지운 규칙 내역(공통원인.md ① 통계용)
    why = collections.Counter()
    for ko, (cat, kn, d, j) in R.items():
        if cat == 'EDITED':
            continue
        rest = classify(d)
        if d and all(x[0] in NOISE for x in rest) and j[0] == j[1]:
            dd, _ = common_tags(d)
            kinds = set()
            if any(x[0][0] == 'vcall' for x in dd):
                kinds.add('slot')
            if any(x[0] == 'layout' for x in rest):
                kinds.add('layout')
            if any(x[0] == 'offset-shift' for x in rest):
                kinds.add('offset')
            if any(x[0][0] in ('call', 'call?') for x in dd):
                kinds.add('calls±15%')
            why['+'.join(sorted(kinds)) or '기타'] += 1
    print('잡음 규칙 내역', why.most_common())
    # 남은 vcall 차이(슬롯 표 밖) 빈도 — 다른 trait 재배열 탐지용
    vres = collections.Counter()
    for key in ('EDITED', 'review', 'H-review'):
        for ko, kn, cat, rest, j in out[key]:
            for x in rest:
                if x[0] in ('vcall-', 'vcall+'):
                    vres[(x[0], x[1])] += 1
    print('남은 vcall 차이 상위', vres.most_common(20))


if __name__ == '__main__':
    main()
