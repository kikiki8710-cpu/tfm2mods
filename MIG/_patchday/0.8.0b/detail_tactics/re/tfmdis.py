import sys,pefile,capstone,struct,bisect,pickle,os
ver=sys.argv[1]; cmd=sys.argv[2]
path={'074':'F:/claude/tfm2/tfm2_0.7.4/TeamfightManager2.exe','080':'F:/claude/tfm2/tfm2_0.8.0b/TeamfightManager2.exe'}[ver]
pe=pefile.PE(path,fast_load=True)
img=pe.get_memory_mapped_image()
text=[s for s in pe.sections if s.Name.startswith(b'.text')][0]
tva=text.VirtualAddress; tsz=text.Misc_VirtualSize
# pdata
pd=[s for s in pe.sections if s.Name.startswith(b'.pdata')][0]
pdb=img[pd.VirtualAddress:pd.VirtualAddress+pd.Misc_VirtualSize]
funcs=[]
for i in range(0,len(pdb)-11,12):
    b,e,u=struct.unpack_from('<III',pdb,i)
    if b==0: break
    funcs.append((b,e,u))
funcs.sort()
starts=[f[0] for f in funcs]
def owner(rva):
    i=bisect.bisect_right(starts,rva)-1
    if i<0: return None
    b,e,u=funcs[i]
    # chained unwind: follow to primary
    return (b,e) if b<=rva<e else None
def primary(rva):
    # follow chained unwind info to primary function start
    o=owner(rva)
    if not o: return None
    b,e=o
    i=starts.index(b); u=funcs[i][2]
    while True:
        flags=img[u]>>3
        if flags&4:
            cnt=img[u+2]; off=u+4+((cnt+1)&~1)*2
            pb,pe_,pu=struct.unpack_from('<III',img,off)
            b,u=pb,pu
        else: break
    return b
md=capstone.Cs(capstone.CS_ARCH_X86,capstone.CS_MODE_64)
def dis(a,b):
    for ins in md.disasm(bytes(img[a:b]),a):
        print(f'{ins.address:#x}: {ins.bytes.hex(" "):<30} {ins.mnemonic} {ins.op_str}')
if cmd=='dis':
    dis(int(sys.argv[3],16),int(sys.argv[4],16))
elif cmd=='own':
    for a in sys.argv[3:]:
        r=int(a,16); print(a, [hex(x) for x in owner(r) or ()], 'primary', hex(primary(r) or 0))
elif cmd=='callers':
    tgt=int(sys.argv[3],16)
    t=bytes(img[tva:tva+tsz])
    i=0
    while True:
        i=t.find(b'\xe8',i)
        if i<0: break
        rel=struct.unpack_from('<i',t,i+1)[0]
        if tva+i+5+rel==tgt:
            a=tva+i; print(f'E8 call @ {a:#x} ret {a+5:#x} owner {[hex(x) for x in owner(a) or ()]} primary {hex(primary(a) or 0)}')
        i+=1
    # jmp e9
    i=0
    while True:
        i=t.find(b'\xe9',i)
        if i<0: break
        rel=struct.unpack_from('<i',t,i+1)[0]
        if tva+i+5+rel==tgt:
            a=tva+i; print(f'E9 jmp @ {a:#x} owner {[hex(x) for x in owner(a) or ()]}')
        i+=1
    # absolute pointer occurrences
    p=struct.pack('<Q',0x140000000+tgt)
    data=bytes(img); j=0
    while True:
        j=data.find(p,j)
        if j<0: break
        print(f'ptr @ {j:#x}'); j+=1
if cmd=='ctx':
    # disasm whole function containing addr linearly, print +-N insns around addr
    a=int(sys.argv[3],16); n=int(sys.argv[4]) if len(sys.argv)>4 else 30
    b,e=owner(a)
    L=list(md.disasm(bytes(img[b:e]),b))
    idx=[i for i,x in enumerate(L) if x.address==a]
    if not idx: print('not aligned'); 
    i=idx[0]
    for x in L[max(0,i-n):i+6]:
        print(f'{x.address:#x}: {x.bytes.hex(" "):<30} {x.mnemonic} {x.op_str}')
if cmd=='prolog':
    b=primary(int(sys.argv[3],16))
    for x in list(md.disasm(bytes(img[b:b+0x80]),b))[:22]:
        print(f'{x.address:#x}: {x.bytes.hex(" "):<30} {x.mnemonic} {x.op_str}')
if cmd=='writes':
    # list instructions in function writing given reg (by name family) or memory operand substring
    a=int(sys.argv[3],16); pats=sys.argv[4:]
    b,e=owner(a)
    # include chained parts: scan from primary start to max end among pdata entries with same primary
    p=primary(a)
    rng=[(fb,fe) for fb,fe,_ in funcs if primary(fb)==p] if False else [(b,e)]
    md.detail=False
    for x in md.disasm(bytes(img[b:e]),b):
        ops=x.op_str
        dst=ops.split(',')[0].strip()
        for pt in pats:
            if pt.startswith('['):
                if pt[1:] in dst and x.mnemonic.startswith(('mov','lea','add','sub','and','or','xor')): print(f'{x.address:#x}: {x.mnemonic} {ops}')
            else:
                if (dst==pt or dst==pt+'d' or dst==pt+'b' or dst==pt+'w') and not x.mnemonic.startswith(('cmp','test','push')): print(f'{x.address:#x}: {x.mnemonic} {ops}')
                if x.mnemonic in ('xchg','pop') and pt in ops: print(f'{x.address:#x}: {x.mnemonic} {ops}')
if cmd=='backjumps':
    a=int(sys.argv[3],16); lo=int(sys.argv[4],16); hi=int(sys.argv[5],16)
    b,e=owner(a)
    for x in md.disasm(bytes(img[b:e]),b):
        if x.mnemonic.startswith('j') and x.op_str.startswith('0x'):
            t=int(x.op_str,16)
            if x.address>=lo and t<=hi: print(f'{x.address:#x}: {x.mnemonic} {x.op_str}')
if cmd=='jumpsto':
    a=int(sys.argv[3],16); lo=int(sys.argv[4],16); hi=int(sys.argv[5],16)
    b,e=owner(a)
    for x in md.disasm(bytes(img[b:e]),b):
        if x.mnemonic.startswith('j') and x.op_str.startswith('0x'):
            t=int(x.op_str,16)
            if lo<=t<=hi: print(f'{x.address:#x}: {x.mnemonic} {x.op_str}')
