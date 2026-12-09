import sys, json; sys.path.insert(0,'.'); from h import *
d=json.load(open('../repin_map.aligned.json',encoding='utf-8'))
out={}
for m in ['tfm2_comptest_unlock','tfm2_elemental_serpen']:
  for k,v in d[m].items():
    r=int(k,16); ow=owner(SO,r)
    rec=dict(mod=m,name=v['name'],old=k,kind=v['kind'],eng=v.get('new'),al=v.get('align',{}).get('new'),alv=v.get('align',{}).get('verdict'))
    if v.get('sect_old')!='.text' or ow is None or r>=ow+IO[ow]['size']:
        rec['sect']=v.get('sect_old'); out[m+'|'+k+'|'+v['name']]=rec; continue
    rec['oow']=hex(ow); rec['off']=hex(r-ow); rec['osz']=IO[ow]['size']
    rec['ob']=rd(O,r,16).hex()
    try: rec['vote']=cand(ow,4)
    except Exception as e: rec['vote']=str(e)
    rec['gm']=hex(GM[ow]) if ow in GM else None
    cs_=[]
    for c in {v.get('new'),v.get('align',{}).get('new')}:
      if not c: continue
      cr=int(c,16); nw=owner(SN,cr)
      x=dict(c=c,now=hex(nw),noff=hex(cr-nw),nb=rd(N,cr,16).hex())
      try:
        p=prof(ow,nw); x['prof']=p; x['ratio']=round(align(ow,nw),3) if IO[ow]['size']<60000 else None
      except Exception as e: x['err']=str(e)
      cs_.append(x)
    rec['cands']=cs_
    out[m+'|'+k+'|'+v['name']]=rec
json.dump(out,open('s1.json','w',encoding='utf-8'),ensure_ascii=False,indent=1)
for k,r in out.items():
  print(r['name'][:34].ljust(34), r['old'], r.get('oow'), r.get('off'), r['kind'][:14], 'gm=',r.get('gm'), 'vote=',r.get('vote') if not isinstance(r.get('vote'),tuple) else (r['vote'][0], r['vote'][1][:2]))
  for x in r.get('cands',[]):
    p=x.get('prof',{})
    print('    ->',x['c'],x['now'],x['noff'],'same16' if x['nb']==r['ob'] else 'DIFF16', 'sz %s->%s cr %s->%s callee %s/%s inter %s str %s/%s ratio %s'%(p.get('osz'),p.get('nsz'),p.get('cr_o'),p.get('cr_n'),p.get('nco'),p.get('ncn'),p.get('inter'),p.get('s_int'),p.get('s_o'),x.get('ratio')))
