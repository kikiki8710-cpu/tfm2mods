import struct, re, sys
EXE=sys.argv[1]; ABI=sys.argv[2]
d=open(EXE,'rb').read()
pe=struct.unpack_from('<I',d,0x3c)[0]; n=struct.unpack_from('<H',d,pe+6)[0]; opt=struct.unpack_from('<H',d,pe+20)[0]
base=struct.unpack_from('<Q',d,pe+24+24)[0]
secs=[]
for i in range(n):
    o=pe+24+opt+40*i; name=d[o:o+8].rstrip(b'\0').decode(); vs,va,rs,rp=struct.unpack_from('<IIII',d,o+8); ch=struct.unpack_from('<I',d,o+36)[0]
    secs.append((name,va,vs,rp,rs,ch))
text=[s for s in secs if s[5]&0x20000000]
def in_text(q):
    r=q-base
    return any(va<=r<va+vs for _,va,vs,_,_,_ in text)
sizes={}
for line in open(ABI,encoding='utf-8',errors='replace'):
    m=re.match(r'size (\w+VtableV1) = (\d+)',line)
    if m: sizes[m.group(1)]=int(m.group(2))
print('sections',[(s[0],hex(s[1]),hex(s[2])) for s in secs])
for name,sz in sorted(sizes.items()):
    nslot=sz//8-1
    hits=[]
    for sname,va,vs,rp,rs,ch in secs:
        if ch&0x20000000: continue
        blob=d[rp:rp+rs]
        pat=struct.pack('<Q',sz)
        i=blob.find(pat)
        while i!=-1:
            if i%8==0:
                qs=struct.unpack_from('<%dQ'%nslot,blob,i+8) if i+8+8*nslot<=len(blob) else ()
                ok=sum(1 for q in qs if in_text(q)); z=sum(1 for q in qs if q==0)
                if qs and ok+z==nslot and ok>=nslot*0.6:
                    hits.append((sname,hex(base+va+i),ok,z))
            i=blob.find(pat,i+1)
    print(name,sz,'slots',nslot,'hits',hits[:6], '' if len(hits)<=6 else '...+%d'%(len(hits)-6))
