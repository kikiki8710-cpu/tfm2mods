"""RIP 상대 참조 스캔: python riprefs.py O|N rva [rva...] -> 참조 명령 위치·함수"""
import sys, re
from h import *
import numpy as np
def scan(v, targets):
    I = img(v); T = set(targets); out = {t: [] for t in targets}
    for nm, va, vsz, rr, rs in I.secs:
        if nm != '.text': continue
        b = I.raw[rr:rr + rs]
        arr = np.frombuffer(b[:len(b) - len(b) % 1], dtype=np.uint8)
        # disp32 후보: 모든 오프셋 i 에 대해 rva = va+i+4+disp (명령 끝 = disp 뒤 0~5바이트) 근사 → 정확히는 디스어셈 확인
        d = np.frombuffer(b[:(len(b) // 4) * 4], dtype='<i4')
        for sh in range(4):
            dd = np.frombuffer(b[sh:sh + ((len(b) - sh) // 4) * 4], dtype='<i4').astype(np.int64)
            pos = np.arange(len(dd)) * 4 + sh
            for extra in range(0, 5):
                tgt = va + pos + 4 + extra + dd
                for t in targets:
                    for p in pos[tgt == t]:
                        a = va + int(p)
                        # 명령 시작 찾기: a-2..a-7 에서 디스어셈해 끝이 a+4+extra 이고 rip 참조인 것
                        for back in range(1, 8):
                            s = a - back
                            ins = list(md.disasm(I.read(s, 16), s, 1))
                            if ins and ins[0].address + ins[0].size == a + 4 + extra and 'rip' in ins[0].op_str:
                                out[t].append((hex(s), ins[0].mnemonic + ' ' + ins[0].op_str, hex(I.owner(s) or 0)))
                                break
    return out
if __name__ == '__main__':
    v = sys.argv[1]
    r = scan(v, [int(x, 16) for x in sys.argv[2:]])
    for t, L in r.items():
        print(hex(t), len(L))
        for x in sorted(set(L))[:30]: print('   ', x)
