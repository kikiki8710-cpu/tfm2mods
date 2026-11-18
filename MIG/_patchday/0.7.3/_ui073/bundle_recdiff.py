# -*- coding: utf-8 -*-
"""두 bundle.game_data 를 레코드 단위로 대조 (포맷 = tools/bundle/extract_bundle_all.py 머리말)."""
import struct, sys, hashlib, json
sys.stdout.reconfigure(encoding='utf-8')
def read(p):
    d = {}
    with open(p, 'rb') as f:
        n = struct.unpack('<I', f.read(4))[0]
        for _ in range(n):
            t = f.read(struct.unpack('<I', f.read(4))[0]).decode('utf-8', 'replace')
            pa = f.read(struct.unpack('<I', f.read(4))[0]).decode('utf-8', 'replace')
            ln = struct.unpack('<I', f.read(4))[0]
            b = f.read(ln)
            d[(t, pa)] = (ln, hashlib.sha1(b).hexdigest(), b if ln < 4000000 and t not in ('sprite', 'sound', 'font') else None)
    return d
a = read(sys.argv[1]); b = read(sys.argv[2])
print('레코드', len(a), len(b))
new = sorted(set(b) - set(a)); gone = sorted(set(a) - set(b))
ch = sorted(k for k in a if k in b and a[k][1] != b[k][1])
print('신규', len(new)); [print('  +', k, b[k][0]) for k in new]
print('삭제', len(gone)); [print('  -', k, a[k][0]) for k in gone]
print('변경', len(ch)); [print('  ~', k, a[k][0], '->', b[k][0]) for k in ch]
out = sys.argv[3]
import os
os.makedirs(out, exist_ok=True)
for k in ch:
    if a[k][2] is not None and b[k][2] is not None:
        nm = (k[0] + '__' + k[1]).replace('/', '_')[:120]
        open(os.path.join(out, nm + '.old'), 'wb').write(a[k][2])
        open(os.path.join(out, nm + '.new'), 'wb').write(b[k][2])
