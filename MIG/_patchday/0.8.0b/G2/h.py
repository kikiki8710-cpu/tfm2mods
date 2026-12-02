"""G2 보조: 0.7.4(O) / 0.8.0b(N) 이미지 + 콜그래프 + 디스어셈 헬퍼. import h 후 사용."""
import sys, pickle, re, struct, collections
sys.path.insert(0, 'F:/claude/tfm2mods/MIG')
from repin import Img
import capstone
from capstone.x86 import X86_OP_IMM, X86_OP_MEM, X86_REG_RIP
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_64); md.detail = True
OE = 'F:/claude/tfm2/tfm2_0.7.4/TeamfightManager2.exe'
NE = 'F:/claude/tfm2/tfm2_0.8.0b/TeamfightManager2.exe'
O = Img(OE, 'F:/claude/tfm2mods/_fnidx_074.pkl')
N = Img(NE, 'F:/claude/tfm2mods/_fnidx_080b.pkl')
CO = pickle.load(open('F:/claude/tfm2mods/_cg_074.pkl', 'rb'))
CN = pickle.load(open('F:/claude/tfm2mods/_cg_080b.pkl', 'rb'))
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
