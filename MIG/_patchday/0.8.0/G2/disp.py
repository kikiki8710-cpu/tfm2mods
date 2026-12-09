"""변위 스캔: python disp.py O|N 0xdisp [최대]  — .text 에서 disp32 가 그 값인 명령(디스어셈 확인) 위치·함수"""
import sys, struct, collections
from h import *
def scan(v, disp, mx=60):
    I = img(v); pat = struct.pack('<I', disp); out = []
    for nm, va, vsz, rr, rs in I.secs:
        if nm != '.text': continue
        b = I.raw[rr:rr + rs]; j = 0
        while True:
            j = b.find(pat, j)
            if j < 0: break
            a = va + j
            for back in range(2, 8):
                s = a - back
                ins = list(md.disasm(I.read(s, 16), s, 1))
                if ins and ins[0].address + ins[0].size >= a + 4 and ins[0].address < a and ('0x%x]' % disp) in ins[0].op_str:
                    out.append((s, ins[0].mnemonic + ' ' + ins[0].op_str, I.owner(s))); break
            j += 1
    return out
if __name__ == '__main__':
    v = sys.argv[1]; d = int(sys.argv[2], 16); mx = int(sys.argv[3]) if len(sys.argv) > 3 else 40
    r = scan(v, d)
    c = collections.Counter(o for _, _, o in r)
    print(len(r), 'owners', [(hex(o or 0), n) for o, n in c.most_common(12)])
    for s, t, o in r[:mx]: print('  %x %s  (%x)' % (s, t, o or 0))
