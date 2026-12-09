import sys,io,re
sys.stdout=io.TextIOWrapper(sys.stdout.buffer,encoding='utf-8')
from util import *
for tag,img,P,S,site,f in (('o UI',O,PO,SO,0x98396b,0x97a8b0),('n UI',N,PN,SN,0xd26f2b,0xd1db30),('o LEN',O,PO,SO,0x1b690fa,0x1b68d60),('n LEN',N,PN,SN,0x1bce2ca,0x1bcdf30)):
    print(tag,rd(img,site,7).hex(), info(tag[0],f))
    I=insns(img,f,int(P[f]['size']))
    br=[i for i in I if (i.mnemonic.startswith('j') or i.mnemonic=='call') and i.op_str.startswith('0x') and site<int(i.op_str,16)-0x140000000<site+7]
    print('  branch into site+1..+6:',len(br))
    if 'UI' in tag:
        for k,i in enumerate(I):
            if i.address-0x140000000==site:
                for j in I[k:k+800]:
                    if '+ 0xd08]' in j.op_str: print('  next d08 at +%x: %s %s'%(j.address-0x140000000-site,j.mnemonic,j.op_str)); break
                print('  ctx',' | '.join(x.mnemonic+' '+x.op_str for x in I[k-4:k+3]))
