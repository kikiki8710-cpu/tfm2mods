import sys; sys.path.insert(0,'.'); from h import *
s=sec(N,b'.text'); blob=N[0][s[3]:s[3]+s[2]]
hits=[hex(s[1]+mm.start()) for mm in re.finditer(rb'\x48\x8b[\x80-\xbf]\x60\x02\x00\x00\x48\x83\xf8\x04',blob)]
print('inc 0x260 hits',hits)
so=sec(O,b'.text'); bo=O[0][so[3]:so[3]+so[2]]
print('old 0x1d0 hits',[hex(so[1]+mm.start()) for mm in re.finditer(rb'\x48\x8b[\x80-\xbf]\xd0\x01\x00\x00\x48\x83\xf8\x04',bo)])
# ordinal of cmp rax,4 in handler
def cmps(img,I,f):
    return [x.address-B for x in insns(img,f,I[f]['size']) if x.mnemonic=='cmp' and x.op_str=='rax, 4']
co=cmps(O,IO,0x27741e0); cn=cmps(N,IN,0x2c4df70)
print('old cmp rax,4', len(co), [hex(x) for x in co], 'idx', co.index(0x278a1a0) if 0x278a1a0 in co else None)
print('new cmp rax,4', len(cn), [hex(x) for x in cn], 'idx', cn.index(0x2c659cc) if 0x2c659cc in cn else None)
print(dis(N,0x2c62176,6)); print(dis(O,0x27863fe,6))
print(dis(N,0x2c6aedd,4)); 
