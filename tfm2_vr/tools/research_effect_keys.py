"""원본 0.7.3의 선택 자산 문자열과 RIP 참조를 읽기 전용으로 찾는다."""
from pathlib import Path
import pefile,struct,bisect,json,re,capstone
r=Path(__file__).resolve().parents[1]
pe=pefile.PE('C:/Program Files (x86)/Steam/steamapps/common/Teamfight Manager2/TeamfightManager2.exe',fast_load=True)
pe.parse_data_directories(directories=[3]);funcs=pe.DIRECTORY_ENTRY_EXCEPTION;starts=[x.struct.BeginAddress for x in funcs]
terms=[b'ice_mage_effect',b'pyromancer_skill2_effect',b'gunner_skill2_effect',b'gambler_projectile',b'skill2_stack_off']
targets={}
for section in pe.sections:
 data=section.get_data()
 for term in terms:
  pos=0
  while True:
   pos=data.find(term,pos)
   if pos<0:break
   targets[section.VirtualAddress+pos]=term.decode();pos+=1
rows=[];md=capstone.Cs(capstone.CS_ARCH_X86,capstone.CS_MODE_64)
out=r/'_tmp/analysis/effect_keys073';out.mkdir(parents=True,exist_ok=True)
for section in pe.sections:
 if not section.Characteristics&0x20000000:continue
 data=section.get_data()
 for m in re.finditer(rb'[\x48\x4c]\x8d[\x05\x0d\x15\x1d\x25\x2d\x35\x3d]',data):
  p=m.start();addr=section.VirtualAddress+p
  if p+7>len(data):continue
  target=addr+7+struct.unpack_from('<i',data,p+3)[0]
  matches=[(a,t)for a,t in targets.items()if a-96<=target<=a]
  if not matches:continue
  f=funcs[bisect.bisect_right(starts,addr)-1].struct
  begin=f.BeginAddress if f.BeginAddress<=addr<f.EndAddress else addr
  end=f.EndAddress if begin!=addr else addr+128
  snippet='\n'.join(f'{i.address:08x} {i.mnemonic} {i.op_str}'for i in md.disasm(pe.get_data(begin,end-begin),begin))
  (out/f'{begin:08x}.asm').write_text(snippet,'utf-8')
  rows.append({'ref':hex(addr),'target':hex(target),'function':hex(begin),'nearKeys':[t for a,t in matches],
               'text':pe.get_data(target,100).decode('ascii','replace')})
(r/'_tmp/logs/effect_key_refs_073.json').write_text(json.dumps(rows,ensure_ascii=False,indent=2),'utf-8')
print(json.dumps(rows,ensure_ascii=False))
