"""원본 파일을 실행하지 않고 공식 투사체 읽기·오라클 해제 경계를 확인한다."""
from pathlib import Path
import bisect,struct,json,pefile,capstone
r=Path(__file__).resolve().parents[1]
pe=pefile.PE('C:/Program Files (x86)/Steam/steamapps/common/Teamfight Manager2/TeamfightManager2.exe',fast_load=True)
base=pe.OPTIONAL_HEADER.ImageBase;directory=pe.OPTIONAL_HEADER.DATA_DIRECTORY[3]
functions=list(struct.iter_unpack('<III',pe.get_data(directory.VirtualAddress,directory.Size)));starts=[x[0]for x in functions]
md=capstone.Cs(capstone.CS_ARCH_X86,capstone.CS_MODE_64);md.detail=True
out=r/'_tmp/analysis/effect_inputs073';out.mkdir(parents=True,exist_ok=True)
rows=[]
targets=[('frame_drop',0x2210cc0)]
targets.append(('world_projectile_iterator',struct.unpack('<Q',pe.get_data(0x41982d8+0x228,8))[0]-base))
for offset in [0x190,0x198,0x1a0,0x1a8]:
 address=struct.unpack('<Q',pe.get_data(0x438ca60+offset,8))[0]-base
 targets.append((f'sdk_slot_{offset:x}',address))
for label,address in targets:
 index=bisect.bisect_right(starts,address)-1;f=functions[index]
 if f[0]<=address<f[1]:begin,end=f[:2]
 else:begin,end=address,min(address+1024,starts[index+1])
 lines=[];calls=[]
 for i in md.disasm(pe.get_data(begin,end-begin),begin):
  line=f'{i.address:08x} {i.mnemonic} {i.op_str}'
  if i.mnemonic=='call'and i.operands[0].type==capstone.x86.X86_OP_IMM:calls.append(hex(i.operands[0].imm))
  for op in i.operands:
   if op.type==capstone.x86.X86_OP_MEM and op.mem.base==capstone.x86.X86_REG_RIP:
    a=i.address+i.size+op.mem.disp;line+=f' ; RVA={a:x} '+repr(pe.get_data(a,64))
  lines.append(line)
 (out/f'{begin:08x}.asm').write_text('\n'.join(lines),'utf-8')
 rows.append({'label':label,'rva':hex(address),'begin':hex(begin),'end':hex(end),'lines':len(lines),'directCalls':calls})
(r/'_tmp/logs/effect_inputs_static073.json').write_text(json.dumps(rows,ensure_ascii=False,indent=2),'utf-8')
print(json.dumps(rows,ensure_ascii=False))
