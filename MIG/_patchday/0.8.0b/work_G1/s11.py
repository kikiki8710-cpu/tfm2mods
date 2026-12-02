import sys; sys.path.insert(0,'.'); from h import *
def leas(img,I,f):
    out=[]
    for i in insns(img,f,I[f]['size']):
        m=re.search(r'\[rip \+ (0x[0-9a-f]+)\]',i.op_str)
        if m and i.mnemonic=='lea':
            t=i.address+i.size+int(m.group(1),16)-B
            q=[struct.unpack_from('<Q',rd(img,t+8*k,8))[0]-B for k in range(4)]
            out.append((hex(i.address-B-f),hex(t),[hex(x) if 0<x<0x6000000 else '-' for x in q]))
    return out
for img,I,f in ((O,IO,0xb85330),(O,IO,0xb84490),(N,IN,0x861130),(N,IN,0x861e70),(N,IN,0x862bb0)):
    print(hex(f)); 
    for x in leas(img,I,f): print('   ',x)
