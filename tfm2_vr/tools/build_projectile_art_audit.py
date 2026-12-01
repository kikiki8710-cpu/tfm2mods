"""챔피언 시트 태그·기존 선택·원본 근거의 범위를 표로 남긴다."""
from pathlib import Path
import json
r=Path(__file__).resolve().parents[1]
assets=json.loads((r/'_cache/assets/manifest.json').read_text('utf-8'));info=json.loads((r/'_cache/config/setting/champion_info_sheet.json').read_text('utf-8-sig'));i18n=json.loads((r/'_cache/config/text/champion.i18n').read_text('utf-8-sig'))['ko']['description']
names={k:v['name']for k,v in i18n.items()if isinstance(v,dict)and isinstance(v.get('name'),str)}
champions={k:v for k,v in info.items()if k!='mod_champions'}
champions.update({x['id']:x for x in info['mod_champions']})
rows=[]
for name,record in champions.items():
 key='champions/'+name;tags=list(assets['sprites'].get(key,{}).get('anims',{}));old=next((t for t in ['attack_projectile','projectile','skill_projectile','skill2_projectile','ult_projectile']if t in tags),None)
 if name=='archer'and not any(t in tags for t in ['attack_projectile','projectile']):old='sprite/arrow:idle'
 if name=='gambler'and not any(t in tags for t in ['attack_projectile','projectile']):old='skill_effect/gambler_projectile:attack'
 source='원본 타입→그림 연결 미확정. 명명된 태그만으로 실제 투사체 종류를 확정하지 않음.';certainty='추정';normal=None
 if name in ['soldier','gunner','archer']:
  normal={'soldier':'sprite/bullet','gunner':'sprite/gunner_bullet','archer':'sprite/arrow'}[name];certainty='원본 등록키→그림 연결 확정, 재생 행 종류는 쿨다운 기반 추정'
  source={'soldier':'0.7.3 RVA0x22b58d7..0x22b598c: soldier_attack 문자열(상주r15=soldier_, rsi=r_attack)과 sprite/bullet을 같은32B그림객체/vtable0x429a0b8로 등록. 정보시트 attack/skill.name=soldier_attack.', 'gunner':'0.7.3 RVA0x22b5a97..0x22b5b82: gunner_attack과 sprite/gunner_bullet을 같은객체로 등록. 정보시트 attack.name=gunner_attack.', 'archer':'0.7.3 RVA0x22b56f3..0x22b57c3: archer_attack과 sprite/arrow를 같은객체로 등록. 정보시트 attack.name=archer_attack.'}[name]
 else:
  tag=next((t for t in ['attack_projectile','projectile']if t in tags),None)
  if tag:normal=key+':'+tag;source='원본 시트의 '+tag+' 존재. 일반 공격 사용 여부는 태그 기반 추정이며 원본 생성 연결 미확정.'
 rows.append({'id':name,'한국어':names.get(name,name+'(한국어 키 미확인)'),'시트태그':tags,'기존선택':old,'잘못된스킬궁대체':old in ['skill_projectile','skill2_projectile','ult_projectile'],'일반후보':normal,'원본근거':source,'판정':certainty})
out={'gameVersion':'0.7.3','champions':rows,'원칙':'일반 그림 부재를 스킬/궁 태그로 대체하지 않는다. 쿨다운으로도 종류를 좁히지 못하면 팀색 빛. 등록키 근거와 재생 행의 추정은 구분한다.'}
(r/'_cache/effects/champion_names_ko.json').write_text(json.dumps(names,ensure_ascii=False),'utf-8')
(r/'_tmp/logs/projectile_art_champions_audit.json').write_text(json.dumps(out,ensure_ascii=False,indent=2),'utf-8')
lines=['# 전체 챔피언 투사체 그림 점검 · 0.7.3','',out['원칙'],'','| 챔피언 | 투사체 관련 태그 | 종전 선택 | 일반 후보 | 판정·근거 |','|---|---|---|---|---|']
for x in rows:
 relevant=[t for t in x['시트태그']if any(k in t for k in ['projectile','bullet','arrow'])]
 lines.append('| '+' | '.join([x['한국어']+' (`'+x['id']+'`)',', '.join(relevant)or'없음',x['기존선택']or'팀색 빛',x['일반후보']or'팀색 빛',x['판정']+' · '+x['원본근거']])+' |')
(r/'docs/투사체_챔피언별그림표.md').write_text('\n'.join(lines)+'\n','utf-8')
print(json.dumps({'챔피언수':len(rows),'스킬궁잘못된대체수':sum(x['잘못된스킬궁대체']for x in rows),'잘못된대체챔피언':[x['한국어']for x in rows if x['잘못된스킬궁대체']]},ensure_ascii=False))
