import json,sys,io
sys.stdout=io.TextIOWrapper(sys.stdout.buffer,encoding='utf-8')
from h import *
from rat import ratio
m=json.load(open('../repin_map.aligned.json',encoding='utf-8'))
def proj(o,n):
    so=set(CO['callee'].get(o,[])); sn=set(CN['callee'].get(n,[])); hit=0
    for c in so:
        p=PO.get(c)
        if p and (set(FN['by_skel'].get(p['skel'],[]))&sn): hit+=1
    return hit,len(so),len(sn)
def ev(o,n):
    r={}
    if o in PO and n in PN:
        ra=ratio(o,n); h,a,b=proj(o,n)
        r.update(ratio=round(ra[0],4),nd=ra[1],co=len(CO['caller'].get(o,[])),cn=len(CN['caller'].get(n,[])),so=int(PO[o]['size']),sn=int(PN[n]['size']),proj='%d/%d(%d)'%(h,a,b),skelsame=PO[o]['skel']==PN[n]['skel'],e12=rd(O,o,12)==rd(N,n,12))
    else: r['fn']=(o in PO, n in PN)
    return r
if __name__=='__main__':
    mods=sys.argv[1].split(',')
    extra={}  # name -> [cands]
    for a in sys.argv[2:]:
        k,v=a.split('='); extra[k]=[int(x,16) for x in v.split('/')]
    for mod in mods:
        d=json.load(open(r'F:/claude/tfm2mods/MIG/manifest/%s.json'%mod,encoding='utf-8'))
        for e in d['entries']:
            k=e['value'].lower(); o=int(k,16); v=m.get(mod,{}).get(k)
            new=(v or {}).get('new') or (v or {}).get('new_aligned')
            st='REPIN' if v else 'PASS'
            ob=rd(O,o,12).hex()
            print('##',mod,e['name'],k,st,'eng',new,(v or {}).get('kind'),'manok',e.get('bytes')==ob, 'oldfn',o in PO)
            if o in PO:
                print('   skel_c',[hex(x) for x in FN['by_skel'].get(PO[o]['skel'],[])][:8],'head_c',[hex(x) for x in FN['by_head'].get(PO[o]['head'],[])][:8])
            cands=([int(new,16)] if new else [])+(extra.get(e['name'],[]))
            if st=='PASS': cands=[o]+cands
            for c in cands: print('   cand %x'%c, ev(o,c))
