import sys; sys.path.insert(0,'.'); from h import *
import numpy as np
for img,nm in ((O,'old'),(N,'new')):
    s=sec(img,b'.rdata'); _,va,vs,ro,rs=s; blob=img[0][ro:ro+min(vs,rs)]
    a=np.frombuffer(blob[:len(blob)//8*8],dtype=np.uint64)
    idx=np.nonzero((a[1:-5]>=0x2000)&(a[1:-5]<0x2600)&(a[2:-4]==0x10)&(a[5:-1]==(np.arange(len(a)-6,dtype=np.uint64)*8+va+B-0x48)))[0]
    for i in idx:
        p=va+int(i)*8
        q=[int(a[i+k]) for k in range(9)]
        print(nm,hex(p),[hex(v-B) if v>B else hex(v) for v in q], 'refs',[hex(x) for x in riprefs(img,p)])
