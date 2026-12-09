import sys,io,re
sys.stdout=io.TextIOWrapper(sys.stdout.buffer,encoding='utf-8')
from util import *
a=rd(O,0x2b83d40,0x60); b=rd(N,0x3022ee0,0x60); print('drop 96B same (rel?)', a==b); print(a.hex()); print(b.hex())
# SEND count from BH
for img,S,bh,snd in ((O,SO,0x2c4df70,0x3057200),(N,SN,0x311c4d0,0x26e5f40)):
    n,c=refs(img,S,snd); print('SEND refs',n,[(hex(k[0]),v) for k,v in c.most_common(8)])
# SEND body
for img,f in ((O,0x3057200),(N,0x26e5f40),(N,0x26e60b0),(N,0x26e6220)):
    I=insns(img,f,310)
    print(hex(f),[ (i.mnemonic+' '+i.op_str) for i in I if re.search(r'0x7[0-9a-f]{2}\b|0xf[0-9a-f]{2}\b',i.op_str)][:8])
