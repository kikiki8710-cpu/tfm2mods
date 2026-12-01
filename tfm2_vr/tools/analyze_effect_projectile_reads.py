"""두 경기의 공식 상태 해시와 내부 원소 읽기를 대조한다. 미확정 필드는 후보로 남긴다."""
from pathlib import Path
from collections import Counter
import hashlib,json,struct
r=Path(__file__).resolve().parents[1]
def analyze(path,probe):
 core=hashlib.sha256();full=hashlib.sha256();rows=0;frames=0;types=Counter();empty=0;age=Counter();seen=set();alive={};changes=Counter();examples={};result=None;maximum=0;header=None
 for line in path.open('r',encoding='utf-8'):
  d=json.loads(line)
  if d['type']=='header':header=d
  if d['type']=='result':result=d
  if d['type']=='frame':
   fields=['tick','kills','entities','players'];core.update(json.dumps({k:d[k]for k in fields},separators=(',',':')).encode());fields+=['projectileCount','projectiles'];full.update(json.dumps({k:d[k]for k in fields},separators=(',',':')).encode());frames+=1
  if d['type']!='rawProjectileProbe':continue
  now={};maximum=max(maximum,d['count'])
  assert len(d['records'])==d['count']
  for index,row in enumerate(d['records']):
   assert row['handle']==index+1;b=bytes.fromhex(row['raw']);assert len(b)==0x138
   u=lambda x:struct.unpack_from('<Q',b,x)[0]
   name=row.get('kindKey',row.get('kindCandidate'));born=u(0x120);assert born==row.get('spawnTick',row.get('tick120'))and born<=d['tick']
   ident=(u(0x98),born,u(0xf8));rows+=1;types[name]+=1;empty+=not bool(name)
   if ident not in seen:age[d['tick']-born]+=1;seen.add(ident)
   if u(0x98)in alive:
    old=alive[u(0x98)]
    for k,field in [('tick120',0x120),('origin110',0x110),('origin118',0x118)]:changes[k]+=old[field]!=u(field)
   now[u(0x98)]={field:u(field)for field in [0x120,0x110,0x118]}
   if name not in examples:examples[name]={'tick':d['tick'],'raw':row['raw'],'candidateScalars':{hex(k):u(k)for k in [0x10,0x48,0x50,0x58,0x110,0x118,0x120,0x128]}}
  alive=now
 assert result and result['frames']==frames and frames==result['ticks']+1
 if probe:assert rows>0 and sum(types.values())==rows and age=={1:len(seen)}
 return {'header':header,'result':result,'coreSHA256':core.hexdigest(),'projectileSHA256':full.hexdigest(),'frames':frames,'rawRows':rows,'kinds':dict(types),'emptyKindRows':empty,'firstObservedMinusTick120':dict(age),'lifetimes':len(seen),'stablePointerChanges':dict(changes),'maxProjectiles':maximum,'examples':examples}
results={}
for key in [0,1]:
 probe=analyze(r/f'_cache/effect_read/key{key}_probe.ndjson',True)
 baseline=analyze(r/('_cache/replay_v4/match.ndjson'if key==0 else f'_cache/effect_read/key{key}_baseline.ndjson'),False)
 assert probe['coreSHA256']==baseline['coreSHA256']and probe['projectileSHA256']==baseline['projectileSHA256']and probe['result']==baseline['result']
 results[str(key)]=probe
assert results['0']['coreSHA256']=='b5eb4a5149ea39dc3555b957ebe4d84054e6a4004982f2260bdd786aff05bb9c'
assert results['0']['projectileSHA256']=='a77333992009f6bbfb0a6a73c2703c4350123807de1b5dd8bd53ff472112863a'
summary={'검증':'공식/내부 원소 전체틱 일치 및 두 경기 재현 해시 불변','keys':results,'미확정':'종류키+90과tick+120은 후보. 생성/방향/속도/대상 필드의 정적 쓰기·읽기 근거를 추가 확인 중.','실기기':'미검증'}
(r/'_tmp/logs/effect_projectile_read_analysis.json').write_text(json.dumps(summary,ensure_ascii=False,indent=2),'utf-8')
print(json.dumps({k:{x:v for x,v in d.items()if x not in ['examples','header']}for k,d in results.items()},ensure_ascii=False))
