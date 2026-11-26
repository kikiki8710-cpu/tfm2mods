"""함수 안의 call 목록(직접·간접) + RIP 문자열 참조 + 표시용 주석.
사용: python calls.py <exe> <함수 안 아무 rva hex> [from_rva hex] [to_rva hex]"""
import sys, re, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from capstone import Cs, CS_ARCH_X86, CS_MODE_64
from pe import PE
p = PE(sys.argv[1])
r = int(sys.argv[2], 16)
fn = p.func_of(r)
lo = int(sys.argv[3], 16) if len(sys.argv) > 3 else fn[0]
hi = int(sys.argv[4], 16) if len(sys.argv) > 4 else fn[1]
print('func 0x%x..0x%x size 0x%x' % (fn[0], fn[1], fn[1] - fn[0]))
md = Cs(CS_ARCH_X86, CS_MODE_64)
o = p.off(fn[0])
def cstr(rva):
    so = p.off(rva)
    if so is None:
        return None
    b = p.d[so:so + 48].split(b'\0')[0]
    try:
        s = b.decode('utf-8')
    except Exception:
        return None
    return s if len(s) >= 4 and sum(c.isprintable() for c in s) == len(s) else None
for x in md.disasm(p.d[o:o + (fn[1] - fn[0])], p.base + fn[0]):
    a = x.address - p.base
    if a < lo or a > hi:
        continue
    s = x.op_str
    note = ''
    m = re.search(r'\[rip ([+-]) (0x[0-9a-f]+)\]', s)
    if m:
        tgt = x.address + x.size + int(m.group(2), 16) * (1 if m.group(1) == '+' else -1) - p.base
        st = cstr(tgt)
        note = ' ->0x%x%s' % (tgt, (' ' + repr(st[:40])) if st else '')
    if x.mnemonic == 'call':
        if s.startswith('0x'):
            t = int(s, 16) - p.base
            f2 = p.func_of(t)
            print('%x: call 0x%x (size %s)' % (a, t, hex(f2[1] - f2[0]) if f2 else '?'))
        else:
            print('%x: call %s%s' % (a, s, note))
    elif m and x.mnemonic == 'lea' and cstr(int(note.split('0x')[1].split(' ')[0], 16)):
        print('%x:   lea %s%s' % (a, s.split(',')[0], note))
