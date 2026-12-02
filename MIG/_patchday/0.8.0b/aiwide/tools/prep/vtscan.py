# -*- coding: utf-8 -*-
"""0.8.0b: .rdata vtable 전수 수집 + 구↔신 메서드 지문 정렬(0.7.2 회차 scratchpad vtscan/vtalign2 의 재작성).

vtable 꼴 = [drop(함수 시작 또는 0), size, align(2의 거듭제곱 ≤ 4096), 메서드(함수 시작)…].
메서드 지문 = 첫 16명령 니모닉 + 비주소 즉치 + 비RIP 변위(호출 대상·RIP 변위는 버림 → 리링크 불변).
  python -X utf8 prep\\vtscan.py           → vt.pkl 생성 + 메서드 수 분포 + 구↔신 정렬 요약
  python -X utf8 prep\\vtscan.py SLOT...   → (정렬된 vtable 쌍 전부에서) 구 슬롯 → 신 슬롯 사상 빈도
"""
import collections
import difflib
import os
import pickle
import struct
import sys

sys.path.insert(0, r'F:\claude\tfm2mods\MIG')
import aidiff as A
from capstone import Cs, CS_ARCH_X86, CS_MODE_64
from capstone.x86 import X86_OP_IMM, X86_OP_MEM, X86_REG_RIP

HERE = os.path.dirname(os.path.abspath(__file__))
OLD = r'F:\claude\tfm2\tfm2_0.7.4\TeamfightManager2.exe'
NEW = r'F:\claude\tfm2\tfm2_0.8.0b\TeamfightManager2.exe'
BASE = 0x140000000
md = Cs(CS_ARCH_X86, CS_MODE_64)
md.detail = True


def fp(img, r):
    out = []
    for i in md.disasm(img.code(r, 0x100), BASE + r):
        s = i.mnemonic
        for op in i.operands:
            if op.type == X86_OP_IMM and not (BASE <= op.imm < BASE + 0x6000000) and not (s == 'call' or s.startswith('j')):
                s += ' %x' % (op.imm & 0xffffffff)
            elif op.type == X86_OP_MEM and op.mem.base != X86_REG_RIP and op.mem.disp:
                s += ' [%x]' % (op.mem.disp & 0xffffffff)
        out.append(s)
        if len(out) >= 16 or i.mnemonic in ('ret', 'jmp', 'ud2'):
            break
    return '|'.join(out)


def scan(path):
    img = A.Img(path)
    # .pdata 에 없는 잎 함수(스택 프레임 없음)도 메서드일 수 있어 「함수 시작」이 아니라 「.text 안」으로 본다.
    t0, t1 = [(va, va + sz) for nm, va, sz, pr in img.secs if nm == '.text'][0]

    class _S:
        def __contains__(self, r):
            return t0 <= r < t1
    starts = _S()
    vts = []
    for nm, va, sz, pr in img.secs:
        if nm != '.rdata':
            continue
        blob = img.data[pr:pr + sz]
        n = len(blob) // 8
        q = struct.unpack_from('<%dQ' % n, blob, 0)
        i = 0
        while i < n - 4:
            d0, s0, a0 = q[i], q[i + 1], q[i + 2]
            ok0 = d0 == 0 or (BASE <= d0 < BASE + 0x6000000 and (d0 - BASE) in starts)
            if ok0 and s0 < 0x1000000 and a0 in (1, 2, 4, 8, 16, 32, 64, 128, 256, 4096) and (s0 % a0 == 0):
                ms = []
                j = i + 3
                while j < n and BASE <= q[j] < BASE + 0x6000000 and (q[j] - BASE) in starts:
                    ms.append(q[j] - BASE)
                    j += 1
                if len(ms) >= 3:
                    vts.append((va + 8 * i, s0, a0, ms))
                    i = j
                    continue
            i += 1
    return img, vts


def main():
    pk = os.path.join(HERE, 'vt.pkl')
    if not os.path.exists(pk):
        io_, vo = scan(OLD)
        inn, vn = scan(NEW)
        F = {}
        for tag, img, V in (('o', io_, vo), ('n', inn, vn)):
            for vt, s, a, ms in V:
                for m in ms:
                    if (tag, m) not in F:
                        F[(tag, m)] = fp(img, m)
        pickle.dump(dict(vo=vo, vn=vn, F=F), open(pk, 'wb'))
    X = pickle.load(open(pk, 'rb'))
    vo, vn, F = X['vo'], X['vn'], X['F']
    print('vtable 구 %d 신 %d' % (len(vo), len(vn)))
    # 같은 크기 · 메서드 수 ≥ 20 인 것만 정렬(작은 trait 은 슬롯 충돌·잡음이 많다)
    big_o = [v for v in vo if len(v[3]) >= 20]
    big_n = [v for v in vn if len(v[3]) >= 20]
    co = collections.Counter(len(v[3]) for v in big_o)
    cn = collections.Counter(len(v[3]) for v in big_n)
    print('메서드 수 분포(≥20) 구', sorted(co.items()))
    print('메서드 수 분포(≥20) 신', sorted(cn.items()))
    bys = collections.defaultdict(list)
    for v in big_n:
        bys[v[1]].append(v)
    res = []
    for vt, s, a, ms in big_o:
        so = [F[('o', m)] for m in ms]
        best = None
        # 0.8.0b: 효과 trait 이 80/81 → 101/102 메서드로 21개 늘어 창을 +30 으로. 같은 크기가 없으면 크기 무시.
        pool = bys.get(s, []) or big_n
        for vt2, s2, a2, ms2 in pool:
            if not (len(ms) - 2 <= len(ms2) <= len(ms) + 30):
                continue
            sn = [F[('n', m)] for m in ms2]
            r = difflib.SequenceMatcher(None, so, sn, autojunk=False).ratio()
            if best is None or r > best[0]:
                best = (r, vt2, ms2, sn)
        if best and best[0] >= 0.6:
            res.append((vt, s, ms, so, best))
    print('정렬된 쌍', len(res))
    cls = collections.Counter((len(x[2]), len(x[4][2])) for x in res)
    print('(구 메서드수, 신 메서드수) 쌍 분포', sorted(cls.items()))
    # 클래스별 삽입·삭제 위치(신 오프셋) 빈도
    ins = collections.defaultdict(collections.Counter)
    smap = collections.defaultdict(collections.Counter)
    samp = collections.defaultdict(list)
    for vt, s, ms, so, (r, vt2, ms2, sn) in res:
        key = (len(ms), len(ms2))
        sm = difflib.SequenceMatcher(None, so, sn, autojunk=False)
        if len(samp[key]) < 3:
            samp[key].append('구 %#x ↔ 신 %#x size %#x 유사 %.3f' % (vt, vt2, s, r))
        for tag, i1, i2, j1, j2 in sm.get_opcodes():
            if tag == 'equal':
                for k in range(i2 - i1):
                    smap[key][(0x18 + 8 * (i1 + k), 0x18 + 8 * (j1 + k))] += 1
            if tag in ('insert', 'replace') and (j2 - j1) > (i2 - i1):
                ins[key]['+%#x×%d' % (0x18 + 8 * j1, (j2 - j1) - (i2 - i1))] += 1
            if tag in ('delete', 'replace') and (i2 - i1) > (j2 - j1):
                ins[key]['-구%#x×%d' % (0x18 + 8 * i1, (i2 - i1) - (j2 - j1))] += 1
    for key in sorted(cls, key=lambda k: -cls[k]):
        print('== 클래스 구%d→신%d  쌍 %d   표본 %s' % (key[0], key[1], cls[key], ' / '.join(samp[key])))
        print('   삽입/삭제 위치 상위', ins[key].most_common(8))
        # 구 슬롯 → 신 슬롯 우세 사상(이동한 것만)
        best = {}
        for (a_, b_), c in smap[key].items():
            if a_ not in best or c > best[a_][1]:
                best[a_] = (b_, c)
        runs = []
        for a_ in sorted(best):
            d = best[a_][0] - a_
            if runs and runs[-1][2] == d and runs[-1][1] + 8 == a_:
                runs[-1][1] = a_
            else:
                runs.append([a_, a_, d])
        print('   사상(구 구간 → Δ)', ', '.join('%#x~%#x:%+#x' % tuple(x) for x in runs))
    if len(sys.argv) > 1:
        if sys.argv[1] == 'eff':
            # 효과 trait(구 80/81 메서드 → 신 101/102) 전 슬롯 사상표 — triage.slot_new 의 근거
            keys = [k for k in smap if k[0] in (80, 81) and k[1] in (101, 102)]
            npairs = sum(cls[k] for k in keys)
            tot = collections.defaultdict(collections.Counter)
            for key in keys:
                for (a_, b_), c in smap[key].items():
                    tot[a_][b_] += c
            print('효과 trait 정렬 쌍', npairs)
            for a_ in sorted(tot):
                mc = tot[a_].most_common(3)
                print('구 +%#05x → %s' % (a_, '  '.join('+%#05x(%d)' % (b_, c) for b_, c in mc)))
            return
        want = [int(x, 16) for x in sys.argv[1:]]
        tot = collections.defaultdict(collections.Counter)
        for key in smap:
            for (a_, b_), c in smap[key].items():
                if a_ in want:
                    tot[a_][(key, b_)] += c
        for a_ in want:
            print('슬롯 %#x →' % a_, tot[a_].most_common(8))


if __name__ == '__main__':
    main()
