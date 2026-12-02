from h import *
import struct,re,collections
def q(img,rva):
    return struct.unpack('<Q',rd(img,rva,8))[0]-0x140000000
print('old slots'); print([hex(q(O,0x428d9a8+8*k)) for k in range(-6,8)])
print('new slots'); print([hex(q(N,0x48983e8+8*k)) for k in range(-6,8)])
def hist(img,f,size):
    c=collections.Counter()
    for i in insns(img,f,size):
        for m in re.finditer(r'\[(r(?:[a-d]x|si|di|[0-9]+)) \+ (0x[0-9a-f]+)\]',i.op_str):
            c[int(m.group(2),16)]+=1
    return c
ho=hist(O,0x219a6f0,int(PO[0x219a6f0]['size'])); hn=hist(N,0x2926c60,int(PN[0x2926c60]['size']))
for d in (0xce,0x168,0x180,0x198,0x1b0,0x3a8,0x3c0,0x3f8,0x400,0x410,0x418,0x47e,0x466,0x480,0x488,0x490):
    print(hex(d),ho[d],hn[d])
