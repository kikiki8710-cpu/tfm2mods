# -*- coding: utf-8 -*-
"""바깥 dll 에서 문자열(Rust fmt 조각 포함)을 쓰는 함수 찾기 (2026-12-02 · 읽기 전용)
사용: python -I find_strref.py "문자열1" "문자열2" ..."""
import bisect, re, struct, sys, os
import pefile
sys.stdout.reconfigure(encoding='utf-8')
P = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'out', "Summoner's Rift", "Summoner's Rift.dll")
b = open(P, 'rb').read()
pe = pefile.PE(data=b, fast_load=True)
pe.parse_data_directories(directories=[pefile.DIRECTORY_ENTRY['IMAGE_DIRECTORY_ENTRY_EXCEPTION']])
base = pe.OPTIONAL_HEADER.ImageBase
def o2r(o):
    for s in pe.sections:
        if s.PointerToRawData <= o < s.PointerToRawData + s.SizeOfRawData: return o - s.PointerToRawData + s.VirtualAddress
def r2o(r):
    for s in pe.sections:
        if s.VirtualAddress <= r < s.VirtualAddress + s.SizeOfRawData: return r - s.VirtualAddress + s.PointerToRawData
fns = sorted((r.struct.BeginAddress, r.struct.EndAddress) for r in pe.DIRECTORY_ENTRY_EXCEPTION); st = [f[0] for f in fns]
def fn_of(r):
    i = bisect.bisect_right(st, r) - 1
    return fns[i][0] if i >= 0 and fns[i][0] <= r < fns[i][1] else None
text = [s for s in pe.sections if s.Name.startswith(b'.text')][0]
td = text.get_data(); tva = text.VirtualAddress
# lea rip 대상 → 위치 목록
leas = {}
for m in re.finditer(rb'[\x48\x4c]\x8d[\x05\x0d\x15\x1d\x25\x2d\x35\x3d]', td):
    i = m.start(); tgt = tva + i + 7 + struct.unpack_from('<i', td, i + 3)[0]
    leas.setdefault(tgt, []).append(tva + i)
for key in sys.argv[1:]:
    k = key.encode()
    for mo in re.finditer(re.escape(k), b):
        srva = o2r(mo.start())
        if srva is None: continue
        hits = set()
        for t in range(srva - 8, srva + 1):
            for a in leas.get(t, []): hits.add(('direct', a))
        # 절대 포인터(조각 표)
        va = base + srva
        for pm in re.finditer(re.escape(struct.pack('<Q', va)), b):
            prva = o2r(pm.start())
            for t in range(prva - 0x80, prva + 1, 8):
                for a in leas.get(t, []): hits.add(('piece@%x' % prva, a))
        fs = sorted({(fn_of(a), how) for how, a in hits})
        print('%-45s rva %x → %s' % (key[:45], srva, ', '.join('fn %s(%s)' % (hex(f) if f else '?', h) for f, h in fs[:12])))
