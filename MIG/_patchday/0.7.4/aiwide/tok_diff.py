# -*- coding: utf-8 -*-
# 「내용 바뀜」 함수의 뜻 토큰(즉치·구조체 변위·호출 대상·실수 상수·조건 분기 종류) 다중집합 차이
import json, sys, re, os, csv, collections
sys.path.insert(0, r'F:\claude\tfm2mods\MIG')
import aidiff as A
from capstone import Cs, CS_ARCH_X86, CS_MODE_64
from capstone.x86 import *
P = {int(k, 16): int(v, 16) for k, v in json.load(open('pairs.json')).items()}
O = A.Img(r'F:\claude\tfm2\tfm2_0.7.3\TeamfightManager2.exe'); N = A.Img(r'F:\claude\tfm2\tfm2_0.7.4\TeamfightManager2.exe')
md = Cs(CS_ARCH_X86, CS_MODE_64); md.detail = True
HI = A.BASE + 0x8000000
def toks(img, f, old):
    c = collections.Counter()
    for x in md.disasm(img.code(f[0], f[1] - f[0]), A.BASE + f[0]):
        m = x.mnemonic
        if m.startswith('nop'): continue
        for i, op in enumerate(x.operands):
            if op.type == X86_OP_IMM:
                v = op.imm
                if A.BASE <= v < HI:
                    t = v - A.BASE
                    if not (f[0] <= t < f[1]):
                        c[('call', '%x' % (P.get(t, t) if old else t))] += 1
                else: c[('imm', 'cmp' if m in ('cmp', 'test') else ('mov' if m.startswith('mov') else m), v)] += 1
            elif op.type == X86_OP_MEM:
                mm = op.mem
                if mm.base == X86_REG_RIP:
                    t = x.address + x.size + mm.disp - A.BASE
                    c[('rip', m)] += 1
                    if m not in ('lea', 'call', 'jmp') : c[('const', img.code(t, op.size).hex())] += 1
                elif x.reg_name(mm.base) if mm.base else '' :
                    b = x.reg_name(mm.base)
                    if b not in ('rsp', 'rbp'): c[('off', mm.disp, op.size, bool(mm.index))] += 1
        if m.startswith('j') and m != 'jmp' or m.startswith('set') or m.startswith('cmov'): c[('cc', m)] += 1
    return c
for r in csv.DictReader(open('spec_table.csv', encoding='utf-8-sig')):
    if r['판정'] != '내용 바뀜': continue
    o, n = int(r['rva_0.7.3'], 16), int(r['rva_0.7.4'], 16)
    a, b = toks(O, O.owner(o), 1), toks(N, N.owner(n), 0)
    print('##', r['rva_0.7.3'], r['rva_0.7.4'], r['구 명령'], r['신 명령'], r['이름'][:50])
    print('   -', dict(a - b)); print('   +', dict(b - a))
