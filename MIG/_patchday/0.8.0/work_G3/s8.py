import sys,io,re
sys.stdout=io.TextIOWrapper(sys.stdout.buffer,encoding='utf-8')
from util import *
from dm import peer
for o in (0x30296c0,0xdce460,0xdce7c0,0x18a7b00):
    n,how=peer(o); print(hex(o),info('o',o),'->',hex(n) if n else None,how, info('n',n) if n else '')
    if n:
        for img,f in ((O,o),(N,n)):
            I=insns(img,f,int((PO if img is O else PN)[f]['size']))
            print('   ',sorted(collections.Counter(re.findall(r'0x(?:19[0-9a-f]{3}|2[89a][0-9a-f])\]', ' '.join(i.op_str for i in I))).items()))
