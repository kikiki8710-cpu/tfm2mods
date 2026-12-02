from fp import *
for f in (0x1c9aca0,0x1c99c20):
    L=fdis(N,f,IN[f]['size']); print('==',hex(f),IN[f]['size'],'callers',len(callers(CN,f)))
    for k,l in enumerate(L):
        if re.search(r'0x6a8\]|0x6f0\]|0x6a0\]|0x758\]|0x2d8|0x2e0|0x2e8|0x268|0x270|0x278|0x280|0x4f8',l): print('  ',l)
