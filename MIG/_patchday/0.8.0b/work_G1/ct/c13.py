import sys; sys.path.insert(0,'.'); from h import *
def pdata_end(img,f):
    s=sec(img,b'.pdata'); d=img[0]
    for o in range(s[3],s[3]+s[2],12):
        a,b,u=struct.unpack_from('<III',d,o)
        if a==f: return b
print('CT_REGION old end', hex(pdata_end(O,0x27741e0)), 'new end', hex(pdata_end(N,0x2c4df70)), 'next fn', hex(SN[SN.index(0x2c4df70)+1]))
# SRV
o=0x1dba2c5; ow=owner(SO,o); print('SRV owner',hex(ow),hex(o-ow),IO[ow]['size'], 'GM',hex(GM.get(ow,0)), rd(O,o,12).hex())
print(dis(O,o-8,5))
n_ow=0x1fe8160; print('cand owner kind a', IN[n_ow]['size'], prof(ow,n_ow))
pat=rd(O,o-6,18); print('ctx hits new', [hex(x+6) for x in findall(N,pat)])
L=insns(N,n_ow,IN[n_ow]['size'])
# find same instruction text as old site
ox=[x for x in insns(O,ow,IO[ow]['size']) if x.address-B==o]
print('old insn', [(x.mnemonic,x.op_str) for x in ox])
