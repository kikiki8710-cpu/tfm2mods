"""serde Serialize(JSON) 함수에서 (필드명, self 오프셋, 직렬화 콜리) 표를 뽑는다.
패턴: lea rdx,[rip+이름] ; mov r8d,길이 ; (lea r9,[rdi+off] | mov r9,rdi) ; call serialize_field<T>
사용: python serlayout.py <exe> <함수 rva hex> [self 레지스터=rdi]"""
import sys, re, struct
sys.path.insert(0, sys.path[0])
from capstone import Cs, CS_ARCH_X86, CS_MODE_64
from pe import PE
p = PE(sys.argv[1])
f = int(sys.argv[2], 16)
selfreg = sys.argv[3] if len(sys.argv) > 3 else 'rdi'
fn = p.func_of(f)
md = Cs(CS_ARCH_X86, CS_MODE_64)
o = p.off(fn[0])
code = p.d[o:o + (fn[1] - fn[0])]
name = None; ln = None; off = None
rows = []
for x in md.disasm(code, p.base + fn[0]):
    s = x.op_str
    if x.mnemonic == 'lea' and s.startswith('rdx, [rip'):
        disp = int(re.search(r'rip ([+-]) (0x[0-9a-f]+)', s).group(2), 16) * (1 if '+' in s else -1)
        tgt = x.address + x.size + disp - p.base
        name = tgt
    elif x.mnemonic == 'mov' and s.startswith('r8d, '):
        ln = int(s.split(', ')[1], 16)
    elif s.startswith('r9, ') and x.mnemonic in ('lea', 'mov'):
        m = re.match(r'r9, \[%s \+ (0x[0-9a-f]+)\]' % selfreg, s)
        if m: off = int(m.group(1), 16)
        elif s == 'r9, %s' % selfreg: off = 0
        else: off = None
    elif x.mnemonic == 'call' and name is not None and ln is not None:
        so = p.off(name)
        fname = p.d[so:so + ln].decode('utf-8', 'replace')
        callee = int(s, 16) - p.base if s.startswith('0x') else None
        rows.append((fname, off, callee))
        name = ln = off = None
for fname, off, callee in rows:
    print('%-24s +%s  ser=%s' % (fname, hex(off) if off is not None else '?', hex(callee) if callee else '?'))
