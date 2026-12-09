import sys,re,collections;sys.path.insert(0,'.')
from h import *
# imul reg,reg,imm32 encodings: 48/4c/49/4d 69 modrm imm32
def imul_count(img,v):
    import struct
    pat=re.compile(rb'[\x48\x49\x4c\x4d]\x69[\xc0-\xff]'+re.escape(struct.pack('<I',v)))
    s=sec(img,b'.text'); _,va,vs,ro,rs=s; blob=img[0][ro:ro+min(vs,rs)]
    return [va+m.start() for m in pat.finditer(blob)]
for v in [0x1a8,0x1b0,0x1b8,0x1c0,0x1c8,0x1d0,0x1e8,0x1f0,0x200,0x268,0x270,0x6b0,0x6f8,0xe0,0xe8,0x918,0x9d8,0x1e90,0x1ea0]:
    print(hex(v),'old',len(imul_count(O,v)),'new',len(imul_count(N,v)))
