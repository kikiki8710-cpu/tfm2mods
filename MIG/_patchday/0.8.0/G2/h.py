"""G2 보조: 0.8.0b(O) / 0.8.0(N) 이미지 + 콜그래프 + 디스어셈 헬퍼. import h 후 사용."""
import sys, pickle, re, struct, collections
sys.path.insert(0, 'F:/claude/tfm2mods/MIG')
from repin import Img
import capstone
from capstone.x86 import X86_OP_IMM, X86_OP_MEM, X86_REG_RIP
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_64); md.detail = True
OE = 'F:/claude/tfm2/tfm2_0.8.0b/TeamfightManager2.exe'
NE = 'F:/claude/tfm2/tfm2_0.8.0/TeamfightManager2.exe'
O = Img(OE, 'F:/claude/tfm2mods/_fnidx_080b.pkl')
N = Img(NE, 'F:/claude/tfm2mods/_fnidx_080.pkl')
CO = pickle.load(open('F:/claude/tfm2mods/_cg_080b.pkl', 'rb'))
CN = pickle.load(open('F:/claude/tfm2mods/_cg_080.pkl', 'rb'))
IB = 0x140000000


def img(v): return O if v == 'O' else N


def cg(v): return CO if v == 'O' else CN


def callers(v, f): return sorted(cg(v)['caller'].get(f, []))


def callees(v, f): return cg(v)['callee'].get(f, [])


def dis(v, a, n=None, stop_ret=False):
    I = img(v)
    if n is None:
        n = I.fn[a]['size'] if a in I.fn else 0x80
    b = I.read(a, n) or b''
    out = []
    for i in md.disasm(b, a):
        out.append(i)
        if stop_ret and i.mnemonic == 'ret': break
    return out


def calls_in(v, f):
    """함수 f 안의 direct call 목록 [(at, target)]"""
    r = []
    for i in dis(v, f):
        if i.mnemonic == 'call' and i.operands and i.operands[0].type == X86_OP_IMM:
            r.append((i.address, i.operands[0].imm))
    return r


def pr(v, a, n=None, stop_ret=False):
    for i in dis(v, a, n, stop_ret):
        print('%x  %-8s %s' % (i.address, i.mnemonic, i.op_str))


def q8(v, a):
    b = img(v).read(a, 8)
    return struct.unpack('<Q', b)[0] if b and len(b) == 8 else 0


def size(v, f): return img(v).fn.get(f, {}).get('size')


MASKSTK = [False]


def norm(i):
    t = i.mnemonic + ' ' + i.op_str
    if MASKSTK[0]:
        t = re.sub(r'\[(rbp|rsp) [+-] 0x[0-9a-f]+\]', '[STK]', t)
    isref = (i.mnemonic == 'call' or i.mnemonic.startswith('j')) and i.operands and i.operands[0].type == X86_OP_IMM
    if 'rip' in i.op_str or isref:
        t = re.sub(r'0x[0-9a-f]+', '#', t)
    return t


def fdiff(o, n, ctx=0, show=200, no=None, nn=None):
    """구 함수 o ↔ 신 함수 n 정규화 명령 diff (변위 차이가 보임)"""
    import difflib
    A = dis('O', o, no); B = dis('N', n, nn)
    a = [norm(i) for i in A]; b = [norm(i) for i in B]
    sm = difflib.SequenceMatcher(None, a, b, autojunk=False)
    k = 0
    print('ratio %.3f  len %d/%d' % (sm.ratio(), len(a), len(b)))
    for tag, i1, i2, j1, j2 in sm.get_opcodes():
        if tag == 'equal': continue
        for x in range(max(i1, i2 - 0) if False else i1, i2):
            print('  - %x %s' % (A[x].address, a[x]))
        for y in range(j1, j2):
            print('  + %x %s' % (B[y].address, b[y]))
        print('  ----')
        k += 1
        if k >= show: break


def amap(o, n, no=None, nn=None):
    """정렬된 명령 주소 대응 {구주소: 신주소}"""
    import difflib
    A = dis('O', o, no); B = dis('N', n, nn)
    a = [norm(i) for i in A]; b = [norm(i) for i in B]
    sm = difflib.SequenceMatcher(None, a, b, autojunk=False)
    M = {}
    for tag, i1, i2, j1, j2 in sm.get_opcodes():
        if tag == 'equal' or (tag == 'replace' and i2 - i1 == j2 - j1):
            for x, y in zip(range(i1, i2), range(j1, j2)): M[A[x].address] = (B[y].address, tag)
    return M
