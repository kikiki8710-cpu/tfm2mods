import sys,io,re
sys.stdout=io.TextIOWrapper(sys.stdout.buffer,encoding='utf-8')
from util import *
def scan(img,f,pats,maxn=30):
    I=insns(img,f,int((PO if img is O else PN)[f]['size']))
    for k,i in enumerate(I):
        s=i.mnemonic+' '+i.op_str
        for p in pats:
            if re.search(p,s):
                print('  %x: %s'%(i.address-0x140000000,s)); break
print('== old loop'); scan(O,0x2c27850,[r'\[rbx \+ 0xa0\], r9',r'qword ptr \[rbx \+ 0x470\], 1$',r'movaps xmmword ptr \[rbx \+ 0x190\]',r'movaps xmmword ptr \[rbx \+ 0x1a0\]',r'call 0x143057200'])
print('== new loop'); scan(N,0x30f4bb0,[r'\[rbx \+ 0x50\], r9',r'qword ptr \[rbx \+ 0x430\], 1$',r'xmmword ptr \[rbx \+ 0x140\], xmm',r'xmmword ptr \[rbx \+ 0x150\], xmm',r'call 0x1426e5f40',r'\[rbx \+ 0x50\]$'])
