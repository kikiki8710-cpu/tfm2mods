import sys,re,io,json;sys.path.insert(0,'.')
from h import *
src=io.open('F:/claude/tfm2mods/tfm2_comptest_unlock/src/tfm2_comptest_unlock.rs',encoding='utf-8').read()
d=json.load(open('../repin_map.aligned.json',encoding='utf-8'))['tfm2_comptest_unlock']
pat=re.compile(r'Patch \{ name: "(\w+)", rva: (0x[0-9a-f]+|0),.*?orig:\s*&\[([^\]]*)\].*?fixed:\s*&\[([^\]]*)\]',re.S)
def bl(s): return bytes(int(x,16) for x in re.findall(r'0x[0-9a-fA-F]+',s.split('//')[0]))
for m in pat.finditer(src):
    nm,rva,orig,fixed=m.group(1),int(m.group(2),16),m.group(3),m.group(4)
    # orig may contain comments across lines
    ob=bytes(int(x,16) for x in re.findall(r'0x([0-9a-fA-F]{2})\b',re.sub(r'//[^\n]*','',orig)) )
    ob=bytes(int(x,16) for x in re.findall(r'0x[0-9a-fA-F]+',re.sub(r'//[^\n]*','',orig)))
    if rva==0: print(nm,'rva 0'); continue
    e=d.get(hex(rva),{}); cands={e.get('new'),e.get('align',{}).get('new')}-{None}
    old=rd(O,rva,len(ob))
    print(nm.ljust(24),hex(rva),'orig',ob.hex(),'oldexe',old.hex(),'OK' if old==ob else 'OLD-MISMATCH')
    for c in cands:
        nb=rd(N,int(c,16),len(ob)); print('    ->',c,nb.hex(),'MATCH' if nb==ob else 'diff')
