# 글꼴(@main#...label / font:)이 자기 블록에 없는 :label 류 노드를 찾는다(중괄호 토큰 방식 · .ui 와 .rs 문자열 겸용)
import re, sys
BS=chr(92)
K=('label','rich_label','richtext','rich_text','text_edit')
def blocks(t):
    st=[]; i=0; seg=0
    for m in re.finditer(r'[{};]|//[^\n]*',t):
        c=m.group(0)
        if c.startswith('//'): continue
        if c=='{':
            h=t[seg:m.start()].strip().split('\n')[-1].strip()
            mm=re.search(r'([#\w\-{}]*)\s*:\s*(\w*)\s*$',h); st.append(dict(h=h,kind=mm.group(2) if mm else '',own='',pos=m.start(),line=t.count('\n',0,m.start())+1))
        elif c==';':
            if st: st[-1]['own']+=t[seg:m.start()]+';'
        else:
            if st:
                n=st.pop()
                yield n,[x for x in st]
        seg=m.end()
tot=0
for p in [l.strip() for l in open(sys.argv[1],encoding='utf-8') if l.strip()]:
    s=open(p,encoding='utf-8',errors='replace').read()
    texts=[(0,s)]
    if p.endswith('.rs'):
        texts=[]
        for m in re.finditer('r(#*)"(.*?)"'+BS+'1|"((?:[^"'+BS*2+']|'+BS*2+'.)*)"',s,re.S):
            x=m.group(2) if m.group(2) is not None else m.group(3).replace(BS+'"','"').replace(BS+'n',chr(10)).replace(BS+chr(10),'')
            if 'label {' in x or 'label{' in x: texts.append((s.count('\n',0,m.start())+1,x.replace('{{','{').replace('}}','}')))
    bad=[];n=0
    for ln,x in texts:
        for nd,par in blocks(x):
            if nd['kind'] in K:
                n+=1
                if not re.search(r'@"[^"]*"',nd['own']) and 'font' not in nd['own']: bad.append((ln+nd['line'],nd['h'][:60],[q['h'][:40] for q in par if re.search(r'main#\w*label',q['own'])]))
    print(p[-75:], 'labels',n,'noFont',len(bad))
    for b in bad[:12]: print('    ',b)
