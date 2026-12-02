import sys,json; sys.path.insert(0,'.'); from h import *
m=json.load(open('../repin_map.aligned.json',encoding='utf-8'))['tfm2_comptest_unlock']
src=open('F:/claude/tfm2mods/tfm2_comptest_unlock/src/tfm2_comptest_unlock.rs',encoding='utf-8').read()
pat={}
for mm in re.finditer(r'Patch \{ name: "(\w+)", rva: (0x[0-9a-f]+).*?orig:\s*&\[([^\]]*)\]',src,re.S):
    pat[int(mm.group(2),16)]=(mm.group(1),bytes(int(x,16) for x in mm.group(3).replace(' ','').split(',') if x))
def sect(img,r):
    for n,va,vs,ro,rs in img[1]:
        if va<=r<va+vs: return n.decode()
for o,e in m.items():
    oo=int(o,16); c=e.get('new') or e.get('new_aligned'); 
    row=[e['name'][:30].ljust(30),o.ljust(10),str(c).ljust(10),e['kind'][:14].ljust(14),e.get('align',{}).get('verdict','')[:14].ljust(14)]
    if not c: print(' '.join(row),'NO CAND'); continue
    n=int(c,16); so=sect(O,oo)
    ob=rd(O,oo,12); nb=rd(N,n,12)
    row.append('B12=' + ('same' if ob==nb else 'diff'))
    if so=='.text':
        ow=owner(SO,oo); nw=owner(SN,n)
        row.append('own %x+%x -> %x+%x GM=%s'%(ow,oo-ow,nw,n-nw, 'Y' if GM.get(ow)==nw else ('N:%x'%GM[ow] if ow in GM else '-')))
        if oo==ow and ow in IO and nw in IN:
            p=prof(ow,nw); row.append('cr %d/%d ce %d/%d sz %d/%d'%(p['cr_o'],p['cr_n'],p['inter'],p['mapped'],p['osz'],p['nsz']))
    else: row.append(so)
    if oo in pat:
        nm,ob2=pat[oo]; row.append('PATCH %s orig=%s new@=%s %s'%(nm,ob2.hex(),rd(N,n,len(ob2)).hex(),'MATCH' if rd(N,n,len(ob2))==ob2 else '!!MISMATCH'))
    print(' '.join(row))
