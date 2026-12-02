from fp import *
for img,S,I,nm,exp in ((O,SO,IO,'old',0x1d9e400),(N,SN,IN,'new',0x2ecc820)):
    for h in findall(img,b'Stats',b'.rdata'):
        for r in riprefs(img,h):
            L=list(cs.disasm(rd(img,r,80),B+r))[:8]
            for i in L[1:]:
                if i.mnemonic=='call' and i.op_str.startswith('0x') and int(i.op_str,16)-B==exp:
                    ow=owner(S,r); print(nm,'site',hex(i.address-B),'owner',hex(ow),I[ow]['size'],'next5:',rd(img,h,8),'|',' ; '.join('%s %s'%(x.mnemonic,x.op_str) for x in L[:6]))
print('15B old',rd(O,0x1d9e400,15).hex(' ')); print('15B new',rd(N,0x2ecc820,15).hex(' '), rd(N,0x1cf7cd0,15).hex(' '))
print('owner map', hex(GM.get(0x0,0)))
