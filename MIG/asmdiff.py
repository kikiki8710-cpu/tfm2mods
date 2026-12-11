# -*- coding: utf-8 -*-
r"""asmdiff — 구/신 함수의 기계어를 정렬해 **달라진 블록만** 보여 준다(주간 CODECHG 검토용).

    python MIG\asmdiff.py 0x<구RVA> 0x<신RVA> [--old exe --new exe] [-c 3] [-o out.txt]

정렬 기준은 레지스터 이름을 지운 골격(offmap.similarity 와 같음). 같은 블록은 생략하고,
바뀐/생긴/사라진 블록을 앞뒤 문맥 c 줄과 함께 좌(구)·우(신)로 찍는다. 상수·오프셋만 다른 줄은 `~` 로 표시.
RIP 상대 참조가 Rust 패닉 Location 이면 `; file.rs:line` 을 붙인다.
"""
import argparse, difflib, io, os, re, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import aidiff as A
import offmap as OM
from capstone import Cs, CS_ARCH_X86, CS_MODE_64
from capstone.x86 import X86_OP_MEM, X86_REG_RIP

_LOC = {}


def locs(tag):
    if tag not in _LOC:
        _LOC[tag] = A.find_locations(OM.img(tag))
    return _LOC[tag]


def lines(tag, rva):
    im = OM.img(tag)
    f = im.owner(rva)
    md = Cs(CS_ARCH_X86, CS_MODE_64); md.detail = True
    L = locs(tag)
    out = []
    for ins in md.disasm(im.code(f[0], f[1] - f[0]), A.BASE + f[0]):
        note = ''
        for op in ins.operands:
            if op.type == X86_OP_MEM and op.mem.base == X86_REG_RIP:
                t = ins.address + ins.size + op.mem.disp - A.BASE
                if t in L:
                    note = '  ; %s:%d' % (L[t][0].replace(chr(92), '/').split('/')[-1], L[t][1])
        txt = '%x  %-7s %s%s' % (ins.address - A.BASE, ins.mnemonic, ins.op_str, note)
        sk = ins.mnemonic + ' ' + OM._REG.sub('R', re.sub(r'0x[0-9a-f]+|\b\d+\b', 'N', ins.op_str))
        ops = re.sub(r'\[(rsp|rbp)[^\]]*\]', '[S]', ins.op_str)          # 스택 슬롯 번호는 의미 없음
        if ins.mnemonic.startswith('j') or ins.mnemonic == 'call' and not note and '[' not in ops:
            ops = re.sub(r'0x14[0-9a-f]{7}', 'T', ops)                           # 분기/호출 대상 주소
        full = ins.mnemonic + ' ' + OM._REG.sub('R', ops)
        out.append((sk, full, txt))
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('old'); ap.add_argument('new')
    ap.add_argument('--old-exe'); ap.add_argument('--new-exe')
    ap.add_argument('-c', type=int, default=2); ap.add_argument('-o')
    a = ap.parse_args()
    if a.old_exe and a.new_exe:
        OM.use(a.old_exe, a.new_exe)
    X, Y = lines('0.5.8', int(a.old, 16)), lines('0.6.1', int(a.new, 16))
    sm = difflib.SequenceMatcher(None, [x[0] for x in X], [y[0] for y in Y], autojunk=False)
    out = ['# asmdiff 구 %s (%d) → 신 %s (%d) · 골격 일치율 %.3f' % (a.old, len(X), a.new, len(Y), sm.ratio())]
    nchg = 0
    for tag, i1, i2, j1, j2 in sm.get_opcodes():
        if tag == 'equal':
            # 상수/오프셋만 다른 줄
            for k in range(i2 - i1):
                if X[i1 + k][1] != Y[j1 + k][1]:
                    out.append('  ~ %-60s | %s' % (X[i1 + k][2], Y[j1 + k][2])); nchg += 1
            continue
        nchg += 1
        out.append('@@ %s  구[%d:%d] 신[%d:%d]' % (tag, i1, i2, j1, j2))
        for k in range(max(0, i1 - a.c), i1):
            out.append('    %s' % X[k][2])
        for k in range(i1, i2):
            out.append('  - %s' % X[k][2])
        for k in range(j1, j2):
            out.append('  + %s' % Y[k][2])
    out.insert(1, '# 변경 블록/줄 %d' % nchg)
    txt = '\n'.join(out)
    if a.o:
        io.open(a.o, 'w', encoding='utf-8').write(txt)
        print(out[0]); print(out[1])
    else:
        print(txt)


if __name__ == '__main__':
    main()
