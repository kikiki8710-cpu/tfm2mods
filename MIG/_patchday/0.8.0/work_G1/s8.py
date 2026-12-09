import sys,re,collections,struct;sys.path.insert(0,'.')
from h import *
def vrefs(img,t):
    return findall(img,struct.pack('<Q',B+t),b'.rdata')
def nb(img,a,k=7):
    r=[]
    for i in range(-k,k+1):
        v=struct.unpack('<Q',rd(img,a+8*i,8))[0]-B
        r.append(v)
    return r
o=0x1ba2ab0; n=0x1c0da30
vo=vrefs(O,o); vn=vrefs(N,n); print('old vt refs',[hex(x) for x in vo],'new',[hex(x) for x in vn])
for a in vo:
  for b_ in vn:
    A=nb(O,a); Bn=nb(N,b_)
    m=sum(1 for x,y in zip(A,Bn) if x in GM and GM[x]==y); t=sum(1 for x in A if x in GM)
    print(hex(a),hex(b_),'slot match %d/%d'%(m,t), [(hex(x)[:10],hex(y)[:10]) for x,y in zip(A,Bn)])
p=prof(o,n); print(p)
# siblings
for s in [0x1c2bcb0,0x1c44a50]:
  print(hex(s),[hex(x) for x in vrefs(N,s)])
