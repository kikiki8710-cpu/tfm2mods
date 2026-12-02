from fp import *
L=insns(N,0x1ba2ab0,IN[0x1ba2ab0]['size'])
for k,i in enumerate(L):
    s=i.mnemonic+' '+i.op_str
    if (i.mnemonic=='inc' and '*8 +' in i.op_str) or re.search(r'0x143d8\]|0x14a3[08]\]|0x14a0[08]\]|0x149[0-9a-f]{2}\]',i.op_str):
        print('%x %s'%(i.address-B,s))
