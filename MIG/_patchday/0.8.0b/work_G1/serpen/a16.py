from fp import *
def vrefs(img,f):
    out=[]
    for secn in (b'.rdata',b'.data'):
        for a in findall(img,struct.pack('<Q',B+f),secn): out.append(a)
    return out
def vt(img,a,back=40,fwd=40):
    # find vtable start: scan back until non-code ptr
    res=[]
    for k in range(-back,fwd):
        q=struct.unpack('<Q',rd(img,a+8*k,8))[0]-B
        res.append((k,q))
    return res
for nm,img,I,f in (('old',O,IO,0x1c1ca30),('new',N,IN,0x1ba2ab0),('new sib1',N,IN,0x1bc1e50),('new sib2',N,IN,0x1bdce00)):
    rs=vrefs(img,f); print(nm,hex(f),'refs',[hex(x) for x in rs])
    for a in rs:
        # print slots -12..+4 around
        row=[]
        for k in range(-12,5):
            q=struct.unpack('<Q',rd(img,a+8*k,8))[0]-B
            row.append('%d:%s'%(k, hex(q) if 0<q<0x6000000 else '-'))
        print('   ',' '.join(row))
