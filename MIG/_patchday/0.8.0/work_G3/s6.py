import sys,io,re
sys.stdout=io.TextIOWrapper(sys.stdout.buffer,encoding='utf-8')
from util import *
for img,S,f,tag in ((O,SO,0x2cae940,'o'),(N,SN,0x3178140,'n')):
    n,c=refs(img,S,f); print(tag,'BUILD refs',n,[(hex(k[0]),k[1],v) for k,v in c.items()])
    for site,op in callmap(img)[f]:
        if op!=0xe8: continue
        print(' site %x'%site); print(dis(img,site,22,before=0x30))
print(adiff.__doc__)
