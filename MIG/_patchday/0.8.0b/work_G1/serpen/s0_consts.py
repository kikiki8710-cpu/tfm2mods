# s0: 소스 const 중 16진 리터럴이 있는 줄 전수 + 인라인 `+ 0x..` 오프셋 사용 줄 (판정용 목록)
import io,re
SRC=r"F:\claude\tfm2mods\tfm2_elemental_serpen\src\lib.rs"
L=io.open(SRC,encoding='utf-8').read().split('\n')
out=io.open(r"F:\claude\tfm2mods\MIG\_patchday\0.8.0b\work_G1\serpen\s0_consts.out",'w',encoding='utf-8')
out.write('== const (hex)\n')
for n,l in enumerate(L,1):
    m=re.match(r'\s*(?:pub )?const (\w+)\s*:\s*([^=]+)=\s*(.*)',l)
    if m and re.search(r'0x[0-9a-fA-F]+',m.group(3).split('//')[0]):
        out.write('%5d %s : %s = %s\n'%(n,m.group(1),m.group(2).strip(),m.group(3).split('//')[0].strip()[:120]))
out.write('\n== inline + 0x.. (non-const lines)\n')
for n,l in enumerate(L,1):
    code=l.split('//')[0]
    if re.match(r'\s*(?:pub )?const ',code): continue
    for m in re.finditer(r'(?:\+|wrapping_add\()\s*(0x[0-9a-fA-F]+)',code):
        out.write('%5d %s | %s\n'%(n,m.group(1),code.strip()[:140]))
out.close()
