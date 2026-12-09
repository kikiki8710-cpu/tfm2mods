import sys,io
sys.stdout=io.TextIOWrapper(sys.stdout.buffer,encoding='utf-8')
from util import *
BHo=0x2c4df70; BHn=0x311c4d0
print(info('o',BHo)); print(info('n',BHn))
for img,S,f,tag in ((O,SO,BHo,'o'),(N,SN,BHn,'n')):
    tot,c=refs(img,S,f); print(tag,'refs',tot,{(hex(a),op):v for (a,op),v in c.items()})
    for (a,op),v in c.items():
        P=PO if tag=='o' else PN
        print(' owner',info(tag,a))
        for site,op2 in callmap(img)[f]:
            print('  site %x'%site)
            print(dis(img,site-0xa0,45))
