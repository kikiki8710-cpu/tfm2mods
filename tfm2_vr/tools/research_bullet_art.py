"""0.7.3 원본 exe를 실행하지 않고 투사체 키 참조와 함수 경계를 조사한다."""
from pathlib import Path
import json,pefile,capstone,bisect
r=Path(__file__).resolve().parents[1]
exe=Path('C:/Program Files (x86)/Steam/steamapps/common/Teamfight Manager2/TeamfightManager2.exe')
pe=pefile.PE(str(exe),fast_load=True);pe.parse_data_directories(directories=[3]);base=pe.OPTIONAL_HEADER.ImageBase
md=capstone.Cs(capstone.CS_ARCH_X86,capstone.CS_MODE_64);md.detail=True
funcs=pe.DIRECTORY_ENTRY_EXCEPTION;starts=[f.struct.BeginAddress for f in funcs]
out=r/'_tmp/analysis/bullet073';out.mkdir(parents=True,exist_ok=True)
summary=[]
for ref in [0x22b5744,0x22b5914,0x22b5ade,0x22b5ae9,0x26cb827,0x3896b37]:
 f=funcs[bisect.bisect_right(starts,ref)-1].struct;assert f.BeginAddress<=ref<f.EndAddress
 code=pe.get_data(f.BeginAddress,f.EndAddress-f.BeginAddress);lines=[];calls=[]
 for i in md.disasm(code,f.BeginAddress):
  line=f'{i.address:08x} {i.mnemonic} {i.op_str}'
  for op in i.operands:
   if op.type==capstone.x86.X86_OP_MEM and op.mem.base==capstone.x86.X86_REG_RIP:
    address=i.address+i.size+op.mem.disp;raw=pe.get_data(address,160);s=raw.split(b'\x00')[0]
    if s and all(32<=c<127 for c in s[:30]):line+=' ; '+repr(s[:120])
  if i.mnemonic=='call'and i.operands[0].type==capstone.x86.X86_OP_IMM:calls.append(i.operands[0].imm)
  lines.append(line)
 (out/f'{f.BeginAddress:08x}.asm').write_text('\n'.join(lines),'utf-8')
 summary.append({'reference':hex(ref),'function':hex(f.BeginAddress),'end':hex(f.EndAddress),'directCallCount':len(calls),'uniqueDirectCalls':[hex(a)for a in sorted(set(calls))]})
idx=json.loads((r/'_cache/assets/bundle_index.json').read_text('utf-8'))
summary_obj={'원본':'0.7.3 exe 읽기 전용 · 실행 없음','references':summary,'spriteEntries':[x for x in idx['rows']if x['key'].startswith('asset/base/sprite/')],'dataEntries':[x for x in idx['rows']if any(k in x['key']for k in ['champion.i18n','champion_info_sheet'])]}
(r/'_tmp/logs/bullet_art_073_research.json').write_text(json.dumps(summary_obj,ensure_ascii=False,indent=2),'utf-8')
print(json.dumps({'references':[{k:v for k,v in x.items()if k!='uniqueDirectCalls'}for x in summary],'spriteProjectilePNG':[x['key']for x in summary_obj['spriteEntries']if x['type']=='png'and any(s in x['key']for s in ['bullet','projectile','arrow'])],'dataEntries':summary_obj['dataEntries']},ensure_ascii=False))
