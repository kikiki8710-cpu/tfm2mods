from pathlib import Path
import re,json
r=Path(__file__).resolve().parent.parent;functions=[]
for p in (r/'ref/ida_073').rglob('*.c'):
 text=p.read_text('utf-8');starts=list(re.finditer(r'^/\* RVA (0x[0-9a-f]+)  size (\d+)',text,re.M))
 for i,m in enumerate(starts):
  body=text[m.start():starts[i+1].start()if i+1<len(starts)else len(text)];sig=re.search(r'__fastcall\s+([\w_]+)\s*\(',body)
  if sig:functions.append({'rva':m[1],'size':int(m[2]),'name':sig[1],'file':p.relative_to(r).as_posix(),'line':text.count('\n',0,m.start())+1,'body':body})
out=r/'_tmp/analysis/render073';out.mkdir(parents=True,exist_ok=True)
summary=[]
for f in functions:
 if 'renderer.rs.c'in f['file']or f['name']in ['m_RENDER_STEP_RVA','src_gv_view_game_L2210','src_gv_view_game_L868']:
  (out/(f['rva']+'.c')).write_text(f['body'],'utf-8');item={k:v for k,v in f.items()if k!='body'};item['switches']=[{'line':f['line']+f['body'].count('\n',0,m.start()),'text':m[0]}for m in re.finditer(r'(?:switch\s*\([^\n]+|case [^\n]+)',f['body'])];summary.append(item)
(r/'_tmp/logs/render_commands_candidates.json').write_text(json.dumps(summary,ensure_ascii=False,indent=2),'utf-8')
for f in summary:print(f['rva'],f['name'],f['file'],f['line'],'크기',f['size'],'분기',len(f['switches']))
