"""복사된 0.7.3 덤프만 읽는 정적 조사. 게임 코드를 실행하지 않는다."""
from pathlib import Path
import re,json,hashlib
root=Path(__file__).resolve().parents[1]
files={p.relative_to(root).as_posix():p.read_text(encoding='utf-8') for p in (root/'ref/ida_073').rglob('*.c')}
functions=[]
for path,text in files.items():
    starts=list(re.finditer(r'^/\* RVA (0x[0-9a-f]+)  size (\d+)',text,re.M))
    for i,m in enumerate(starts):
        body=text[m.start():starts[i+1].start() if i+1<len(starts) else len(text)]
        signature=re.search(r'__fastcall\s+([\w_]+)\s*\(',body)
        if signature:
            functions.append({'rva':m[1],'size':int(m[2]),'name':signature[1],'file':path,'line':text.count('\n',0,m.start())+1,
                              'calls':sorted(set(re.findall(r'\b((?:src_|sub_|m_)[\w]+)\s*\(',body))-{signature[1]}),
                              'body':body})
targets=['m_RENDER_STEP_RVA','src_gv_view_game_L668','src_gv_view_game_L357','src_gv_view_game_L868','src_gv_view_game_L2210','src_gv_view_game_L2668','m_RVA_ANIM_GET','m_KEYRES_RVA','src_engine_backend_skia_renderer_L259']
selected=[]
for name in targets:
    f=next((f for f in functions if f['name']==name),None)
    if f:
        item={k:v for k,v in f.items() if k!='body'}
        item['callers']=[{'name':g['name'],'rva':g['rva'],'file':g['file'],'line':g['line']} for g in functions if name in g['calls']]
        selected.append(item)
        print(name,f['rva'],f['file'],f['line'],'직접 호출',len(f['calls']),'복사범위 호출자',len(item['callers']))
        print('호출:',', '.join(f['calls'][:22]))
report={'gameVersion':'0.7.3','method':'복사 덤프 정적 분석만 수행. 실행 가능 여부는 미검증.','files':len(files),'functions':len(functions),'selected':selected}
(root/'_tmp/logs/stage5_static.json').write_text(json.dumps(report,ensure_ascii=False,indent=2),encoding='utf-8')
evidence=[]
for key,pattern in [('자산 조회',r'm_RVA_ANIM_GET\('),('엔티티 동작',r'src_gv_view_game_L668\('),('화면 명령',r'case 4uLL:'),('시간 보간',r'Instant>::now'),('프레임 원본',r'0x128')]:
    hits=[]
    for path,text in files.items():
        for n,line in enumerate(text.splitlines(),1):
            if re.search(pattern,line):hits.append({'file':path,'line':n,'text':line.strip()})
    evidence.append({'topic':key,'count':len(hits),'examples':hits[:8]})
(root/'_tmp/logs/stage5_evidence.json').write_text(json.dumps(evidence,ensure_ascii=False,indent=2),encoding='utf-8')
