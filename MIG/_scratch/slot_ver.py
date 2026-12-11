import sys,re,struct; sys.path.insert(0,'MIG'); from _x063 import load,insns,cs
for v in ('0.6.0','0.6.1','0.6.2','0.6.3'):
    img=load(r"C:\Users\jungs\Desktop\claude\tfm2\tfm2_%s\TeamfightManager2.exe"%v)
    d,secs=img; tx=[s for s in secs if s[0]==b'.text'][0]; _,va,vs,ro=tx; blob=d[ro:ro+vs]
    out=[]
    for m in re.finditer(rb'\x48\x8b\x49\x68',blob):
        seg=blob[m.start():m.start()+60]
        if b'\x83\x39\x06' in seg[:20]:
            ins=list(cs.disasm(seg,0))
            ds=[i.op_str for i in ins if re.search(r'\+ 0x[0-9a-f]{3,5}\]',i.op_str)]
            out.append((hex(m.start()+va),ds[:2]))
    print(v,out)
