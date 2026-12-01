from pathlib import Path
import json,hashlib,itertools,math,collections
r=Path(__file__).resolve().parent.parent
books=[{'catalog':{}},{'catalog':{}}]
def frames(path,book):
 with path.open(encoding='utf-8')as f:
  for line in f:
   item=json.loads(line)
   if item['type']=='frame':yield item
   elif item['type']=='entity':book['catalog'][item['id']]=item
   else:book[item['type']]=item
old=frames(r/'_cache/replay/match.ndjson',books[0]);new=frames(r/'_cache/replay_v2/match.ndjson',books[1])
hashes=[hashlib.sha256(),hashlib.sha256()];counts=[];minimum=[math.inf]*2;maximum=[0,0];first=[];total=ended=0;previous={};reuse=far=0;max_step=0;caster_counts=collections.Counter()
for tick,pair in enumerate(itertools.zip_longest(old,new)):
 a,b=pair;assert a is not None and b is not None and a['tick']==b['tick']==tick
 for i,item in enumerate(pair):
  body={k:item[k]for k in ['tick','kills','entities','players']};hashes[i].update(json.dumps(body,separators=(',',':')).encode())
 assert all(a[k]==b[k]for k in ['tick','kills','entities','players']),f'기존 상태 차이 tick={tick}'
 rows=b['projectiles'];assert len(rows)==b['projectileCount'];assert len({p[0]for p in rows})==len(rows);counts.append(len(rows));current={}
 for p in rows:
  assert len(p)==6 and all(isinstance(x,int)and abs(x)<=2**53-1 for x in p)
  h,x,y,caster,team,end=p;assert team in [-1,0,1] and end in [0,1]
  caster_counts[caster]+=1;total+=1;ended+=end
  for j,value in enumerate([x,y]):minimum[j]=min(minimum[j],value);maximum[j]=max(maximum[j],value)
  if len(first)<12:first.append({'tick':tick,'row':p,'casterRawMeta':books[1]['catalog'].get(caster),'casterPlusOneMeta':books[1]['catalog'].get(caster+1)})
  if h in previous:
   oldp=previous[h];d=math.hypot(x-oldp[1],y-oldp[2]);reuse+=oldp[3]!=caster
   if oldp[3]==caster:max_step=max(max_step,d);far+=d>60000
  current[h]=p
 previous=current
assert hashes[0].digest()==hashes[1].digest() and books[0]['result']==books[1]['result'] and books[0]['catalog']==books[1]['catalog']
assert books[0]['header']['version']==1 and books[1]['header']['version']==2
assert books[1]['result']=={'type':'result','ticks':40987,'blueWin':True,'playerKills':[26,7],'frames':40988}
summary={'검증':'통과','공식읽기슬롯':['projectile_count','projectile_at','projectile_is_valid','projectile_info'],'header':books[1]['header'],'result':books[1]['result'],'전체기존상태SHA256':hashes[0].hexdigest(),'구신모든틱9열쿨다운점수일치':True,'틱별수':counts,'최대동시':max(counts),'투사체행합':total,'종료행':ended,'좌표최소':minimum,'좌표최대':maximum,'인접핸들시전자변경':reuse,'같은핸들시전자60000초과':far,'같은핸들시전자최대이동':max_step,'처음표본':first,'시전자별행수':dict(caster_counts)}
(r/'_tmp/logs/projectile_export_validation.json').write_text(json.dumps(summary,ensure_ascii=False,indent=2),encoding='utf-8')
print(json.dumps({k:summary[k]for k in ['검증','전체기존상태SHA256','최대동시','투사체행합','종료행','좌표최소','좌표최대','인접핸들시전자변경','같은핸들시전자60000초과']},ensure_ascii=False))
