from fp import *
for a in (0x430e2a0,0x430e2a8):
    row=[]
    for k in range(-6,8):
        q=struct.unpack('<Q',rd(O,a+8*k,8))[0]-B
        g=GM.get(q)
        row.append('%d:%s->%s'%(k,hex(q) if 0<q<0x6000000 else '-',hex(g) if g else '?'))
    print(hex(a),' '.join(row))
# new refs to candidate functions
for f in (0x23fd640,0x260d6d0,0xe868f0):
    rs=findall(N,struct.pack('<Q',B+f),b'.rdata'); print(hex(f),IN[f]['size'],'rdata refs',[hex(x) for x in rs],'callers',[hex(c) for c in callers(CN,f)])
    for a in rs:
        row=[]
        for k in range(-6,8):
            q=struct.unpack('<Q',rd(N,a+8*k,8))[0]-B
            row.append('%d:%s'%(k,hex(q) if 0<q<0x6000000 else '-'))
        print('   ',' '.join(row))
print('old 2d70330 callees', [hex(x) for x in ncallees(O,0x2d70330,IO)][:80])
