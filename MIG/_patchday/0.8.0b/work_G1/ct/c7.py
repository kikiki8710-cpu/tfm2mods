import sys; sys.path.insert(0,'.'); from h import *
import collections
print(rd(N,0xeab7ea,19).hex(), rd(O,0x9f2eda,19).hex())
def slots(img,I,f,fr):
    c=collections.Counter()
    for x in insns(img,f,I[f]['size']):
        for mm in re.finditer(r'\[rbp \+ (0x[0-9a-f]+)\]',x.op_str):
            v=int(mm.group(1),16)
            if v>=fr-0x40: c[v-fr]+=1
    return sorted(c.items())
print('old', slots(O,IO,0x9f2e70,0x17ff8)); print('new', slots(N,IN,0xeab780,0x181d8))
