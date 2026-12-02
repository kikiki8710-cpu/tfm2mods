# -*- coding: utf-8 -*-
"""바깥 dll 에서 함수를 직접 call/jmp 하는 곳과 그 함수 (읽기 전용) — 사용: python -I callers.py 0x1d490 ..."""
import bisect, re, struct, sys, os
import pefile
sys.stdout.reconfigure(encoding='utf-8')
P = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'out', "Summoner's Rift", "Summoner's Rift.dll")
pe = pefile.PE(P, fast_load=True)
pe.parse_data_directories(directories=[pefile.DIRECTORY_ENTRY['IMAGE_DIRECTORY_ENTRY_EXCEPTION']])
fns = sorted((r.struct.BeginAddress, r.struct.EndAddress) for r in pe.DIRECTORY_ENTRY_EXCEPTION); st = [f[0] for f in fns]
def fn_of(r):
    i = bisect.bisect_right(st, r) - 1
    return fns[i][0] if i >= 0 and fns[i][0] <= r < fns[i][1] else None
t = [s for s in pe.sections if s.Name.startswith(b'.text')][0]; d = t.get_data(); va = t.VirtualAddress
want = {int(x, 16) for x in sys.argv[1:]}
out = {w: [] for w in want}
for m in re.finditer(rb'[\xe8\xe9]', d):
    i = m.start()
    if i + 5 > len(d): continue
    tgt = va + i + 5 + struct.unpack_from('<i', d, i + 1)[0]
    if tgt in want: out[tgt].append((va + i, fn_of(va + i), 'call' if d[i] == 0xe8 else 'jmp'))
# 함수 포인터로 쓰이는 곳(lea)
for m in re.finditer(rb'[\x48\x4c]\x8d[\x05\x0d\x15\x1d\x25\x2d\x35\x3d]', d):
    i = m.start(); tgt = va + i + 7 + struct.unpack_from('<i', d, i + 3)[0]
    if tgt in want: out[tgt].append((va + i, fn_of(va + i), 'lea'))
for w, l in out.items():
    print(hex(w), '←', ', '.join('%s@%x(fn %s)' % (k, a, hex(f) if f else '?') for a, f, k in l[:20]), '' if len(l) <= 20 else '... %d' % len(l))
