# -*- coding: utf-8 -*-
"""0.8.0b: 즉치·vcall 슬롯이 쓰인 명령 문맥 보기(공통 원인 근거용).
  python -X utf8 prep\\ctx.py <구rva> <신rva> <구값hex> <신값hex> [앞뒤줄=3]
값은 즉치 또는 메모리 변위(call [r+disp] 포함)에 맞춘다.
"""
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from common import *  # noqa


def show(img, rva, val, ctxn):
    k = img.owner(rva)
    ins = dis(img, k)
    hit = 0
    for idx, i in enumerate(ins):
        ok = False
        for op in i.operands:
            if op.type == X86_OP_IMM and (op.imm & 0xffffffffffffffff) == (val & 0xffffffffffffffff):
                ok = True
            if op.type == X86_OP_MEM and op.mem.base != X86_REG_RIP and (op.mem.disp & 0xffffffffffffffff) == (val & 0xffffffffffffffff):
                ok = True
        if ok:
            hit += 1
            if hit > 6:
                continue
            print('  --')
            for q in ins[max(0, idx - ctxn): idx + ctxn + 1]:
                print('   %s%x  %s %s' % ('>' if q is i else ' ', q.address - BASE, q.mnemonic, q.op_str))
    print('  (총 %d곳 · 함수 %#x %dB)' % (hit, k[0], k[1] - k[0]))


if __name__ == '__main__':
    a, b, va, vb = (int(x, 16) for x in sys.argv[1:5])
    n = int(sys.argv[5]) if len(sys.argv) > 5 else 3
    print('구 %#x 값 %#x' % (a, va))
    show(io_, a, va, n)
    print('신 %#x 값 %#x' % (b, vb))
    show(inn, b, vb, n)
