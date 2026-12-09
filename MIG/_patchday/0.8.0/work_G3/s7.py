import sys,io,re
sys.stdout=io.TextIOWrapper(sys.stdout.buffer,encoding='utf-8')
from util import *
for img,f in ((O,0x2be33b0),(O,0x2be3560),(N,0x30beea0),(N,0x30bf050)):
    I=insns(img,f,200)
    print(hex(f),rd(img,f,8).hex(),[ (i.mnemonic+' '+i.op_str) for i in I if re.search(r'mov (e|r)(cx|dx|8d?), 0x|qword ptr \[r.. ?\], 0x',i.mnemonic+' '+i.op_str)][:6])
for img,S,san,tag in ((O,SO,0x2ccbd90,'o'),(N,SN,0x3199370,'n')):
    for site,op in callmap(img)[san]:
        print(tag,'SANITIZE site %x'%site); print(dis(img,site,40,before=0x20))
