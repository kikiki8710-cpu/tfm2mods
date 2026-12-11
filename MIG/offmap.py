# -*- coding: utf-8 -*-
r"""offmap — 0.5.8 함수와 0.6.1 함수의 명령어 열을 정렬해 (옛 displacement → 새 displacement), (옛 즉치 → 새 즉치) 대응을 뽑는다.

소스가 같아도 구조체에 필드가 늘면 displacement 만 바뀐다. 명령어 골격(니모닉·레지스터·피연산자 종류)으로
정렬한 뒤, 같은 자리 명령의 disp/imm 차이를 모은다. 한 옛 값이 한 새 값으로만 가면 '확정', 여럿이면 '모호'.

    python MIG\offmap.py 0x<old> 0x<new>          # 대응표 출력
    (모듈로 쓰기) pairs(old_rva, new_rva) → (dmap, imap, 골격 일치율) : {old: Counter(new)}
    ⚠이름표 '0.5.8'/'0.6.1' 은 '구'/'신' 자리다 — use(구exe, 신exe) 로 다른 버전 쌍을 끼울 수 있다.
"""
import collections, difflib, os, re, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import aidiff as A
from capstone import Cs, CS_ARCH_X86, CS_MODE_64
from capstone.x86 import X86_OP_MEM, X86_OP_IMM, X86_OP_REG, X86_REG_RIP
ARCH = r"C:\Users\jungs\Desktop\claude\tfm2"
_IMG = {}


def img(ver):
    if ver not in _IMG:
        _IMG[ver] = A.Img(os.path.join(ARCH, 'tfm2_%s' % ver, 'TeamfightManager2.exe'))
    return _IMG[ver]


def insns(im, rva):
    f = im.owner(rva)
    if not f:
        return []
    md = Cs(CS_ARCH_X86, CS_MODE_64); md.detail = True
    out = []
    for ins in md.disasm(im.code(f[0], f[1] - f[0]), A.BASE + f[0]):
        sh, disp, imm = [ins.mnemonic], [], []
        for op in ins.operands:
            if op.type == X86_OP_REG:
                sh.append(ins.reg_name(op.reg))
            elif op.type == X86_OP_MEM:
                m = op.mem
                sh.append('[%s+%s*%d]' % (ins.reg_name(m.base) if m.base else '', ins.reg_name(m.index) if m.index else '', m.scale))
                if m.base != X86_REG_RIP:
                    disp.append(m.disp)
            elif op.type == X86_OP_IMM:
                sh.append('imm')
                if ins.mnemonic not in ('call', 'jmp') and not ins.mnemonic.startswith('j'):
                    imm.append(op.imm)
        out.append((' '.join(sh), disp, imm))
    return out


def use(old_path, new_path):
    """비교할 두 exe 를 바꾼다(기본 0.5.8 → 0.6.1). 주간 비교는 specdiff 가 구/신 경로로 부른다."""
    _IMG['0.5.8'] = A.Img(old_path)
    _IMG['0.6.1'] = A.Img(new_path)


def pairs(old_rva, new_rva):
    a, b = insns(img('0.5.8'), old_rva), insns(img('0.6.1'), new_rva)
    sm = difflib.SequenceMatcher(None, [x[0] for x in a], [x[0] for x in b], autojunk=False)
    dmap, imap = collections.defaultdict(collections.Counter), collections.defaultdict(collections.Counter)
    for i, j, n in sm.get_matching_blocks():
        if n < 3:
            continue                                   # 짧은 우연 일치는 버린다
        for k in range(n):
            (_, da, ia), (_, db, ib) = a[i + k], b[j + k]
            for x, y in zip(da, db):
                dmap[x][y] += 1
            for x, y in zip(ia, ib):
                imap[x][y] += 1
    return dmap, imap, similarity(a, b)


_REG = re.compile(r'(?<![\w.])(r\w+|e\w\w|[abcd][lhx]|[sd]il?|[sb]pl?|xmm\d+)(?!\w)')


def similarity(a, b):
    """레지스터 이름을 지운 골격 일치율 — 레지스터 배정만 바뀐 재컴파일은 1 에 가깝다."""
    f = lambda s: s.split(' ', 1)[0] + ' ' + _REG.sub('R', s.split(' ', 1)[1]) if ' ' in s else s
    return difflib.SequenceMatcher(None, [f(x[0]) for x in a], [f(x[0]) for x in b], autojunk=False).ratio()


def pairs_newdisps(rva, ver='0.6.1'):
    """함수의 (RIP 아닌) displacement 전체."""
    return [d for _, ds, _ in insns(img(ver), rva) for d in ds]


def imms_of(rva, ver='0.6.1'):
    return [v for _, _, vs in insns(img(ver), rva) for v in vs]


def changed(m):
    """바뀐 것만: {old: (new, 확정여부, 분포)}"""
    out = {}
    for x, c in m.items():
        if set(c) == {x}:
            continue
        top, n = c.most_common(1)[0]
        out[x] = (top, len(c) == 1, dict(c))
    return out


if __name__ == '__main__':
    o, n = int(sys.argv[1], 16), int(sys.argv[2], 16)
    dm, im, r = pairs(o, n)
    print('정렬 일치율 %.3f' % r)
    for x, (y, ok, c) in sorted(changed(dm).items()):
        print('  disp 0x%x → 0x%x %s %s' % (x, y, '확정' if ok else '모호', '' if ok else {hex(k): v for k, v in c.items()}))
    for x, (y, ok, c) in sorted(changed(im).items()):
        if abs(x) < 0x100000:
            print('  imm  %d → %d %s %s' % (x, y, '확정' if ok else '모호', '' if ok else c))
