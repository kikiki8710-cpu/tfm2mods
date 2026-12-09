# tfm2_vr_bridge 재핀 보조: 0.8.0b 값 4곳을 0.8.0 정식 exe 에서 찾는다(읽기만).
# 함수 3곳 = 구 exe 의 함수 앞부분(rel32 는 가림)을 신 exe .text 에서 유일 검색.
# VT_LAZY = 구 vtable 이 가리키는 함수들의 신 주소(앞 방식) → 그 순서로 된 qword 열을 신 .rdata 에서 검색.
import sys, re, pefile, capstone

OLD = r'F:\claude\tfm2\tfm2_0.8.0b\TeamfightManager2.exe'
NEW = r'F:\claude\tfm2\tfm2_0.8.0\TeamfightManager2.exe'
FUNCS = {'RVA(frame)': 0xfd060, 'RVA_LOOKUP': 0xf4fe0, 'RVA_UNREF': 0x448c700}
VT_LAZY = 0x54d56f0

def load(p):
    pe = pefile.PE(p, fast_load=True)
    img = pe.get_memory_mapped_image()
    return pe, img

ope, oimg = load(OLD)
npe, nimg = load(NEW)
base = 0x140000000
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_64)
md.detail = True

def sec(pe, name):
    for s in pe.sections:
        if s.Name.rstrip(b'\0').decode() == name:
            return s.VirtualAddress, s.VirtualAddress + s.Misc_VirtualSize
    raise KeyError(name)

ntext = sec(npe, '.text')

def pattern(img, rva, n=64):
    out = bytearray(); mask = bytearray(); off = 0
    for ins in md.disasm(bytes(img[rva:rva + n + 16]), base + rva):
        if off >= n: break
        b = bytearray(ins.bytes); m = bytearray([1] * len(b))
        # rip-상대·rel32 변위는 가린다
        if ins.disp_size == 4 and ins.disp_offset:
            for i in range(ins.disp_offset, ins.disp_offset + 4): m[i] = 0
        if ins.imm_size == 4 and ins.imm_offset and ins.group(capstone.CS_GRP_JUMP) or (ins.imm_offset and ins.group(capstone.CS_GRP_CALL)):
            for i in range(ins.imm_offset, ins.imm_offset + ins.imm_size): m[i] = 0
        out += b; mask += m; off += len(b)
        if ins.mnemonic in ('ret', 'jmp', 'int3'): break
    return bytes(out), bytes(mask)

def find(img, rng, pat, mask):
    rx = b''.join(re.escape(bytes([c])) if k else b'.' for c, k in zip(pat, mask))
    data = bytes(img[rng[0]:rng[1]])
    return [rng[0] + m.start() for m in re.finditer(rx, data, re.S)]

res = {}
for name, rva in FUNCS.items():
    for n in (48, 96, 160, 256):
        p, m = pattern(oimg, rva, n)
        hits = find(nimg, ntext, p, m)
        if len(hits) <= 1: break
    res[name] = hits
    print(f'{name:12} old={rva:#x} len={len(p)} hits={[hex(h) for h in hits[:5]]}{" ..." if len(hits) > 5 else ""}')

# vtable
slots = []
for i in range(16):
    q = int.from_bytes(oimg[VT_LAZY + 8 * i: VT_LAZY + 8 * i + 8], 'little')
    if not (base < q < base + 0x8000000): break
    slots.append(q - base)
print('old vt slots', [hex(s) for s in slots])
new_slots = []
for s in slots:
    hits = []
    for n in (32, 64, 128, 256):
        p, m = pattern(oimg, s, n)
        hits = find(nimg, ntext, p, m)
        if len(hits) <= 1: break
    new_slots.append(hits)
print('new slot candidates', [[hex(h) for h in hs[:3]] for hs in new_slots])
# 유일한 슬롯들로 qword 열 검색
rdata = (0, len(nimg))
anchor = [(i, hs[0]) for i, hs in enumerate(new_slots) if len(hs) == 1]
cands = None
for i, f in anchor:
    q = (base + f).to_bytes(8, 'little')
    pos = {m.start() - 8 * i for m in re.finditer(re.escape(q), bytes(nimg))}
    cands = pos if cands is None else cands & pos
print('VT_LAZY candidates', sorted(hex(c) for c in (cands or [])))
