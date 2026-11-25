import sys,random,subprocess,re,os
idx0=int(sys.argv[1]); cnt0=int(sys.argv[2]); sec=sys.argv[3]
sys.argv=['x']
import dm_dis
from capstone.x86 import *
from capstone import CS_AC_READ
base=dm_dis.F['n'][0]; code0=bytes(dm_dis.I['n'].code(*dm_dis.F['n']))
cands=[]
for x in dm_dis.D['n']:
    o=x.address-dm_dis.B-base
    if o>0xec:  # skip prologue
        if x.mnemonic in('je','jne','jb','jae','ja','jbe','jle','js') and o+base<0xecd5a0: cands.append(('jcc',o,x))
        if x.mnemonic=='cmp' and x.operands[1].type==X86_OP_IMM and x.imm_size in(1,4): cands.append(('imm',o,x))
        if x.mnemonic in('mov','movzx','cmp') and any(p.type==X86_OP_MEM and p.mem.base not in(0,X86_REG_RIP,X86_REG_RBP,X86_REG_RSP) and p.mem.disp for p in x.operands) and x.disp_size in(1,4): cands.append(('disp',o,x))
        if x.mnemonic=='mov' and any(p.type==X86_OP_MEM and p.mem.base==X86_REG_RBP and p.access&CS_AC_READ for p in x.operands) and x.disp_size==4: cands.append(('slot',o,x))
r=random.Random(77); r.shuffle(cands)
src=open('dm_run.py',encoding='utf-8').read().replace("from dm_sym import *\n","")
for q in range(idx0,idx0+cnt0):
    kind,o,x=cands[q]; c=bytearray(code0)
    if kind=='jcc': p=o+(1 if c[o]==0x0f else 0); c[p]^=1
    elif kind=='imm': c[o+x.imm_offset]=(c[o+x.imm_offset]+1)&0xff
    else: c[o+x.disp_offset]=(c[o+x.disp_offset]+8)&0xff if x.disp_size==4 else (c[o+x.disp_offset]+8)&0x7f
    open('mut_%d.bin'%q,'wb').write(c)
    prog='''import sys
sys.argv=['x','%d','%s']
import dm_dis
c=open('mut_%d.bin','rb').read()
dm_dis.D['n']=list(dm_dis.md.disasm(c,dm_dis.B+dm_dis.F['n'][0]))
from dm_sym import *
exec(open('dm_run.py',encoding='utf-8').read().split("from dm_sym import *")[1])
'''%(q+5,sec,q)
    ERR=''
    try:
        t=subprocess.run([sys.executable,'-X','utf8','-c',prog],capture_output=True,text=True,encoding='utf-8',errors='replace',timeout=float(sec)*3); ERR=t.stderr; t=t.stdout
        m=re.search(r'runs (\d+) same (\d+)',t)
        nb=re.search(r'\nBAD\n(.*?)\nNEWCOND\n(.*?)\nARGMIS\n(.*?)\nSNAPMIS',t,re.S)
        nb=re.search(r'\nBAD\n(.*)NEWCOND\n(.*)ARGMIS\n(.*)SNAPMIS',t,re.S)
        res='runs %s same %s bad %d newc %d argmis %d'%(m.group(1),m.group(2),nb.group(1).count('\n'),nb.group(2).count('\n'),nb.group(3).count('\n'))
    except Exception as e: res='HARNESS_ERR '+type(e).__name__+' '+(ERR or '')[-200:]
    print(q,kind,'%x'%(o+base),x.mnemonic,x.op_str,'=>',res,flush=True)
    os.remove('mut_%d.bin'%q)
