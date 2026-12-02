import sys; sys.path.insert(0,'.'); from h import *
print(prof(0x1bd7630,0x1c9c9f0), 'align %.3f'%align(0x1bd7630,0x1c9c9f0))
def kcalls(img,I,f):
    out=[]
    for s,t in calls_in(img,f,I[f]['size']):
        if t in I and I[t]['size']>1500 and rd(img,t,8)==bytes.fromhex('5541574156415541'):
            # find kind cmp in first 0x200
            ks=[x.op_str for x in insns(img,t,0x200) if x.mnemonic=='cmp' and '0x68]' in x.op_str]
            out.append((hex(s),hex(t),I[t]['size'],ks[:2]))
    return out
print('old'); [print('  ',x) for x in kcalls(O,IO,0x1bd7630)]
print('new'); [print('  ',x) for x in kcalls(N,IN,0x1c9c9f0)]
