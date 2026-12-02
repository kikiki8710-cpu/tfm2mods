from fp import *
L=insns(N,0x1ba2ab0,IN[0x1ba2ab0]['size'])
for k,i in enumerate(L):
    if re.search(r'\+ 0x30[08]\]',i.op_str):
        print(' ; '.join('%x %s %s'%(j.address-B,j.mnemonic,j.op_str) for j in L[k-2:k+2]))
