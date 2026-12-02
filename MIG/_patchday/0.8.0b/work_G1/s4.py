import sys; sys.path.insert(0,'.'); from h import *
def allstr(img,I,f):
    out=[]
    for i in insns(img,f,I[f]['size']):
        m=re.search(r'\[rip \+ (0x[0-9a-f]+)\]',i.op_str)
        if m and i.mnemonic=='lea':
            t=i.address+i.size+int(m.group(1),16)-B
            b=(rd(img,t,40) or b'')
            out.append((hex(t), b[:24]))
    return out
print('old handler', allstr(O,IO,0x2d70330)[:30])
print('new 260d6d0', allstr(N,IN,0x260d6d0)[:30])
print('old 9cfd80', hex(0x9cfd80), IO.get(0x9cfd80,{}).get('size'), 'callers', [hex(c) for c in callers(CO,0x9cfd80)])
print('new e88c20', IN.get(0xe88c20,{}).get('size'), 'callers', [hex(c) for c in callers(CN,0xe88c20)])
print('new e868f0', IN.get(0xe868f0,{}).get('size'), [hex(c) for c in callers(CN,0xe868f0)], ' 23fd640', IN.get(0x23fd640,{}).get('size'), [hex(c) for c in callers(CN,0x23fd640)])
print(prof(0x9cfd80,0xe88c20))
print('old handler data refs', [hex(x) for x in findall(O, struct.pack('<Q',B+0x2d70330), b'.rdata')])
