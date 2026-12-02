import sys; sys.path.insert(0,'.'); from h import *
print(prof(0x21895e0,0x290e500), 'cand', cand(0x21895e0,4))
print('OLD D'); print(dis(O,0x218aca7-12,10))
L=insns(N,0x290e500,IN[0x290e500]['size'])
for i,x in enumerate(L):
    if x.mnemonic.startswith('cmov') and 'r15' in x.op_str or (x.mnemonic=='cmove'):
        print('%x %s %s'%(x.address-B,x.mnemonic,x.op_str), '| prev:', '; '.join('%s %s'%(y.mnemonic,y.op_str) for y in L[i-3:i]))
print('OLD warn/daily ctx'); print(dis(O,0x218ace7-8,5)); print(dis(N,0x290fd55-8,5)); print(dis(O,0x218b081-13,6)); print(dis(N,0x2910065-13,6))
