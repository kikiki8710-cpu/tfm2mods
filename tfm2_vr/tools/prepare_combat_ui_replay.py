from pathlib import Path
from collections import Counter
import json,hashlib,itertools
r=Path(__file__).resolve().parents[1];directory=r/'_cache/replay_v4';books=[{'catalog':{},'items':{}},{'catalog':{},'items':{}}]
def frames(f,book):
 for line in f:
  d=json.loads(line)
  if d['type']=='frame':yield d
  elif d['type']=='entity':book['catalog'][d['id']]=d
  elif d['type']=='itemSet':book['items'][d['id']]=d['keys']
  else:book[d['type']]=d
digests=[hashlib.sha256(),hashlib.sha256()];legacy_digests=[hashlib.sha256(),hashlib.sha256()];gold_matches=Counter();score_examples=[];respawn=[];cc_kinds=Counter();cc_names=Counter();kills=[];previous={};deaths=[];removed=[];count=0
with (r/'_cache/replay_v3/classified.ndjson').open(encoding='utf-8')as old,(directory/'match.ndjson').open(encoding='utf-8')as new,(directory/'classified.ndjson').open('w',encoding='utf-8',newline='\n')as out:
 emitted_entities=set();emitted_items=set()
 for tick,pair in enumerate(itertools.zip_longest(frames(old,books[0]),frames(new,books[1]))):
  a,b=pair;assert a is not None and b is not None and a['tick']==b['tick']==tick
  if tick==0:out.write(json.dumps(books[1]['header'],ensure_ascii=False,separators=(',',':'))+'\n')
  for ident,meta in books[1]['catalog'].items():
   if ident not in emitted_entities:out.write(json.dumps(meta,ensure_ascii=False,separators=(',',':'))+'\n');emitted_entities.add(ident)
  for ident,keys in books[1]['items'].items():
   if ident not in emitted_items:out.write(json.dumps({'type':'itemSet','id':ident,'keys':keys},ensure_ascii=False,separators=(',',':'))+'\n');emitted_items.add(ident)
  for j,d in enumerate(pair):
   fields=['tick','kills','entities','players'];legacy_digests[j].update(json.dumps({k:d[k]for k in fields},separators=(',',':')).encode());fields+=['projectileCount','projectiles'];digests[j].update(json.dumps({k:d[k]for k in fields},separators=(',',':')).encode())
  assert all(a[k]==b[k]for k in ['tick','kills','entities','players','projectileCount','projectiles','cooldowns'])
  ui=b['ui'];gold=[sum(p[5]for p in ui['players']if p[2]==team)for team in [0,1]];delta=gold[0]-gold[1];score=ui['scoreDiff'];gold_matches['goldDifferenceEqualsScore']+=score[0]==delta;gold_matches['oppositeTeams']+=score[0]==-score[1];gold_matches['killDifferenceEqualsScore']+=score[0]==b['kills'][0]-b['kills'][1]
  if tick%3600==0:score_examples.append({'tick':tick,'goldTotal':gold,'goldDifference':delta,'scoreDiff':score})
  if tick%60==0:
   for p in ui['players']:
    if not p[6]and p[7]>0 and len(respawn)<180:respawn.append({'tick':tick,'player':p[0],'champion':p[1],'respawnRaw':p[7]})
  for c in ui['cc']:cc_kinds[c[1]]+=1;cc_names[c[3]]+=1
  kills.extend(ui['killLogNew'])
  current={e[0]:e for e in b['entities']};events=[]
  for ident,e in previous.items():
   meta=books[1]['catalog'][ident];now=current.get(ident)
   if e[6]and e[3]>0 and(not now or not now[6]or now[3]<=0):
    target=deaths if now else removed;item={'tick':tick,'id':ident,'kind':meta['kind'],'name':meta['name'],'team':e[5],'observedDeadRow':now is not None};target.append(item)
    if meta['kind']=='tower'or meta['name']in ['nexus','serpen_monster','epic_monster']:events.append([tick,ident,meta['name'],e[5],int(now is not None)])
  ui['objectivesNew']=events;b['projectileKinds']=a['projectileKinds'];out.write(json.dumps(b,ensure_ascii=False,separators=(',',':'))+'\n');previous=current;count+=1
 assert books[0]['catalog']==books[1]['catalog']and books[0]['result']==books[1]['result']and digests[0].digest()==digests[1].digest()and legacy_digests[0].digest()==legacy_digests[1].digest()
 out.write(json.dumps(books[1]['result'],separators=(',',':'))+'\n')
summary={'검증':'UI 공식 읽기 추가 전후 전체 상태 불변','frames':count,'기존9열players점수SHA256':legacy_digests[0].hexdigest(),'전체상태투사체SHA256':digests[0].hexdigest(),'goldCheck':dict(gold_matches),'scoreExamples':score_examples,'respawnSamples':respawn,'ccKindRows':dict(cc_kinds),'ccAnimationNames':dict(cc_names),'killLogs':kills,'itemSetCount':len(books[1]['items']),'uniqueItemKeys':sorted({k for items in books[1]['items'].values()for k in items}),'observedDeadEvents':deaths,'removedEvents':removed}
(r/'_tmp/logs/combat_ui_export_validation.json').write_text(json.dumps(summary,ensure_ascii=False,indent=2),'utf-8')
print(json.dumps({k:v for k,v in summary.items()if k not in ['respawnSamples','ccAnimationNames','observedDeadEvents','removedEvents','killLogs','uniqueItemKeys']},ensure_ascii=False))
