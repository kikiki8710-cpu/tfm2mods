import sys; sys.path.insert(0,'.'); sys.path.insert(0,'ct'); from h import *; from pd import posdiff
r,p,s=posdiff(0x199bb30,0x1feba80)
print('ratio %.3f'%r)
for k,v in sorted(p.items(),key=lambda t:int(t[0][1],16)):
    if k[0] in ('rsp','rbp'): continue
    print('  DIFF',k,v)
for k,v in sorted(s.items(),key=lambda t:int(t[0][1],16)):
    if 0x1b00<=int(k[1],16)<0x1e00 or int(k[1],16)>=0x14000: print('  same',k,v)
# global: inc qword [reg + 0x143d8/0x143e0]
s_=sec(N,b'.text'); blob=N[0][s_[3]:s_[3]+s_[2]]
for d in (0x14308,0x14310,0x143d8,0x143e0,0x142f8,0x143c8,0x14300,0x143d0):
    pat=struct.pack('<I',d)
    print(hex(d),'new cnt',blob.count(pat), 'old cnt', O[0][sec(O,b'.text')[3]:sec(O,b'.text')[3]+sec(O,b'.text')[2]].count(pat))
