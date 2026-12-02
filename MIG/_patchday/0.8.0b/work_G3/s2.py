from h import *
from util import *
print(info('n',0x2c27850))
for side,f in (('o',0x27584d0),('n',0x2c27850)):
    P,C=(PO,CO) if side=='o' else (PN,CN)
    print(side,'callers',[hex(x) for x in C['caller'].get(f,[])])
    big=sorted(C['callee'].get(f,[]),key=lambda x:-P[x]['size'] if x in P else 0)[:5]
    print(side,'big callees',[(hex(x),P[x]['size'] if x in P else None) for x in big])
