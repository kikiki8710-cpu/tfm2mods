"""공식 읽기 쿨다운과 발사 시점으로만 종류를 추정하고 기존 상태 불변을 확인한다."""
from pathlib import Path
from collections import defaultdict,deque,Counter
import json,math,hashlib,itertools
r=Path(__file__).resolve().parents[1];directory=r/'_cache/replay_v3'
old=(r/'_cache/replay_v2/match.ndjson').open(encoding='utf-8');new=(directory/'match.ndjson').open(encoding='utf-8')
def records(f,book):
 for line in f:
  d=json.loads(line)
  if d['type']=='frame':yield d
  elif d['type']=='entity':book['catalog'][d['id']]=d
  else:book[d['type']]=d
books=[{'catalog':{}},{'catalog':{}}];before=records(old,books[0]);after=records(new,books[1]);digests=[hashlib.sha256(),hashlib.sha256()]
info=json.loads((r/'_cache/config/setting/champion_info_sheet.json').read_text('utf-8-sig'));info.update({a['id']:a for a in info['mod_champions']})
events=defaultdict(deque);previous_cd={};previous_flights={};classifications={};kind_counts=Counter();birth_counts=Counter();examples=[];ambiguous=0;count=0;delay_counts=Counter()
annotated=directory/'classified.ndjson';out=annotated.open('w',encoding='utf-8',newline='\n');emitted=set()
for tick,pair in enumerate(itertools.zip_longest(before,after)):
 a,b=pair;assert a is not None and b is not None and a['tick']==b['tick']==tick
 if tick==0:out.write(json.dumps(books[1]['header'],ensure_ascii=False,separators=(',',':'))+'\n')
 for ident,meta in books[1]['catalog'].items():
  if ident not in emitted:out.write(json.dumps(meta,ensure_ascii=False,separators=(',',':'))+'\n');emitted.add(ident)
 for j,item in enumerate(pair):
  body={k:item[k]for k in ['tick','kills','entities','players','projectileCount','projectiles']};digests[j].update(json.dumps(body,separators=(',',':')).encode())
 assert all(a[k]==b[k]for k in ['tick','kills','entities','players','projectileCount','projectiles']),f'기존 상태 변화 {tick}'
 for row in b['cooldowns']:
  ident,*cd=row;assert len(cd)==4 and all(isinstance(v,int)and v>=0 for v in cd)
  prev=previous_cd.get(ident)
  if prev is not None:
   for slot,(now,was)in enumerate(zip(cd,prev)):
    if now>was+1:events[ident].append((tick,slot,now))
  previous_cd[ident]=cd
  while events[ident]and tick-events[ident][0][0]>120:events[ident].popleft()
 current={};evidence=[]
 for p in b['projectiles']:
  h,x,y,raw,team,end=p;key=(h,raw,team);prev=previous_flights.get(h)
  born=prev is None or prev[3]!=raw or prev[4]!=team or math.hypot(x-prev[1],y-prev[2])>60000 or prev[5]!=0
  if born:
   caster=raw+1;meta=books[1]['catalog'].get(caster,{});name=meta.get('name','');candidates=[]
   for et,slot,value in events[caster]:
    slot_name=['attack','skill','skill2','ult'][slot];setting=info.get(name,{}).get(slot_name,{})
    # 원본 start_timing/duration 안에서만 연결한다. 실제 타입이 아니라 시간적 근거다.
    timing=setting.get('start_timing',0);duration=setting.get('duration',timing)
    window=min(120,max(2,timing+duration+2))
    if 0<=tick-et<=window:candidates.append((et,slot,value,tick-et))
   slots={c[1]for c in candidates};kind=next(iter(slots))+1 if len(slots)==1 else 0
   matched=max(candidates,default=None,key=lambda z:z[0]);event_tick=matched[0]if kind and matched else None
   classifications[key]=(kind,event_tick)
   birth_counts[(name,kind)]+=1;ambiguous+=len(slots)>1
   if kind and matched:delay_counts[(name,kind,matched[3])]+=1
   if len(examples)<30 or(name=='soldier'and sum(e['casterName']=='soldier'for e in examples)<15):examples.append({'tick':tick,'handle':h,'casterName':name,'category':kind,'events':candidates,'판정':'쿨다운 기반 추정'if kind else'알 수 없음'})
  kind,event_tick=classifications.get(key,(0,None));evidence.append([h,raw,kind,event_tick]);kind_counts[kind]+=1;current[h]=p
 b['projectileKinds']=evidence;out.write(json.dumps(b,ensure_ascii=False,separators=(',',':'))+'\n');previous_flights=current;count+=1
assert digests[0].digest()==digests[1].digest()and books[0]['catalog']==books[1]['catalog']and books[0]['result']==books[1]['result']
out.write(json.dumps(books[1]['result'],separators=(',',':'))+'\n');out.close();old.close();new.close()
# 원본 추출은 보관하고 주석을 단 복사본만 pack 입력으로 지정한다.
summary={'검증':'공식 쿨다운 추가 전후 전체 틱 상태·투사체 불변','frames':count,'기존전체상태투사체SHA256':digests[0].hexdigest(),'categoryEnum':{'0':'알 수 없음','1':'일반 공격','2':'skill 슬롯','3':'skill2 슬롯','4':'궁극기'},'행별분류수':dict(kind_counts),'여러슬롯겹침발사수':ambiguous,'시전자분류별발사수':[{'caster':n,'category':k,'count':v}for(n,k),v in birth_counts.items()],'cooldownEventDelayTicks':[{'caster':n,'category':k,'delay':delay,'count':v}for(n,k,delay),v in sorted(delay_counts.items())],'examples':examples,'한계':'공식 ProjectileInfo에는 타입/키가 없다. 원본 start_timing+duration 범위의 단일 쿨다운 슬롯 상승만 추정 연결한다. 중복 슬롯·증거없음은 알 수 없음. 소환물·지속공격·버프 추가탄 및 핸들 재사용은 틱/좌표 단절 검사의 한계가 남는다.'}
(r/'_tmp/logs/projectile_cooldown_classification.json').write_text(json.dumps(summary,ensure_ascii=False,indent=2),'utf-8')
print(json.dumps({k:v for k,v in summary.items()if k not in ['examples','cooldownEventDelayTicks','시전자분류별발사수']},ensure_ascii=False))
