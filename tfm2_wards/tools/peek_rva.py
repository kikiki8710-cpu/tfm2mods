# -*- coding: utf-8 -*-
"""exe 파일에서 RVA 의 바이트를 읽는다(섹션 표로 파일 위치 환산).
   실행: python -X utf8 tools/peek_rva.py <exe> <rva hex> [길이]"""
import struct, sys
p, rva, n = sys.argv[1], int(sys.argv[2], 16), int(sys.argv[3]) if len(sys.argv) > 3 else 17
b = open(p, 'rb').read()
pe = struct.unpack_from('<I', b, 0x3c)[0]
nsec = struct.unpack_from('<H', b, pe + 6)[0]
opt = struct.unpack_from('<H', b, pe + 20)[0]
sec = pe + 24 + opt
for k in range(nsec):
    name, vsz, va, rsz, raw = struct.unpack_from('<8sIIII', b, sec + 40 * k)
    if va <= rva < va + max(vsz, rsz):
        off = raw + rva - va
        print(name.rstrip(b'\0').decode(), hex(off), b[off:off + n].hex(' '))
        break
else:
    print('섹션 없음')
