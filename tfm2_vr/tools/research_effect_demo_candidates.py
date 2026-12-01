"""이펙트 시연의 작은 규칙 후보와 필요한 입력을 정적으로 추린다."""
from pathlib import Path
import re,json
r=Path(__file__).resolve().parents[1];out=r/'_tmp/analysis/effect_demo073';out.mkdir(parents=True,exist_ok=True);rows=[]
for rel in ['game-view/src/view/effect.rs.c','game-view/src/view/effect/champions_070_v2.rs.c','game-view/src/view/entity/gunner.rs.c','game-view/src/view/projectile/animated.rs.c']:
 p=r/'ref/ida_073'/rel;s=p.read_text('utf-8');starts=list(re.finditer(r'^/\* RVA (0x[0-9a-f]+)  size (\d+)',s,re.M))
 for i,m in enumerate(starts):
  body=s[m.start():starts[i+1].start()if i+1<len(starts)else len(s)];names=re.findall(r'__fastcall\s+(\w+)\s*\(',body);literals=re.findall(r'"([^"\r\n]{2,180})"',body)
  row={'rva':m[1],'size':int(m[2]),'name':names[0]if names else'미확인','file':rel,'line':s.count('\n',0,m.start())+1,'literals':literals[:30],'animationLookup':'m_RVA_ANIM_GET'in body,'fmod':'fmodf'in body,'switches':re.findall(r'switch\s*\([^\n]+',body)};rows.append(row);(out/(m[1]+'.c')).write_text(body,'utf-8')
(r/'_tmp/logs/effect_demo_candidates_073.json').write_text(json.dumps(rows,ensure_ascii=False,indent=2),'utf-8')
print(json.dumps([{k:v for k,v in x.items()if k!='literals'}for x in rows],ensure_ascii=False))
