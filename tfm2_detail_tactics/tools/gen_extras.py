"""56개 정적 검증 후보의 카탈로그/네이티브 창을 공용 생성기에 연결한다."""
import json, re, struct
from pathlib import Path
from capstone import CS_GRP_JUMP, CS_GRP_CALL, CS_GRP_RET
from capstone.x86 import X86_OP_IMM, X86_OP_MEM, X86_REG_RIP
ROOT = Path(__file__).resolve().parent.parent

DEFAULT_VER = '0.6.5'


def records(ver=DEFAULT_VER):
    """원천 = tools/targets/extra_{lane,combat,ops,verified}_<ver>.json (ver = gen_sites --ver)."""
    docs = [json.loads((ROOT/'tools'/'targets'/f'extra_{part}_{ver}.json').read_text(encoding='utf-8')) for part in ('lane','combat','ops')]
    rows = sorted([t for d in docs for t in d['tactics']], key=lambda t:t['audit_id'])
    assert len(rows)==56 and len({t['audit_id'] for t in rows})==56
    assert len({t['id'] for t in rows})==56
    verified=json.loads((ROOT/'tools'/'targets'/f'extra_verified_{ver}.json').read_text(encoding='utf-8'))
    assert len(verified['tactics'])==18   # 12 + 0.7.2 신설 E001~E004 + 0.8.0b 신설 E005·E006(후방 추가 · 기존 번호 보존)
    # 기존 88개 저장 순서를 고정하고 검증 후보는 후방에만 추가한다.
    docs.append(verified);rows.extend(verified['tactics'])
    assert len(rows)==74 and len({t['id'] for t in rows})==74
    return docs, rows

def write_catalog(ver=DEFAULT_VER):
    _,rows=records(ver)
    q=lambda s:json.dumps(s,ensure_ascii=False)
    lines=['    // BEGIN GENERATED EXTRAS — tools/gen_extras.py']
    for t in rows:
        args=','.join(q(t[k]) for k in ('id',)) + ','+q('extra_'+t['audit_id'].lower())+','+q(t['name'])+','+q(t['desc'])+','+('P' if t['scope']=='Player' else 'T')
        if t['kind']=='Toggle': lines.append('    t('+args+'),')
        else: lines.append('    v('+args+','+','.join(str(t[k]) for k in ('default','low','high','min','max'))+'),')
    lines.append('    // END GENERATED EXTRAS')
    path=ROOT/'src'/'tactics.rs';s=path.read_text(encoding='utf-8')
    s=re.sub(r'    // BEGIN GENERATED EXTRAS.*?    // END GENERATED EXTRAS\n','',s,flags=re.S)
    s=s.replace('\n];\n\npub const N:', '\n'+'\n'.join(lines)+'\n];\n\npub const N:',1)
    s=re.sub(r'pub const N: usize = \d+;', f'pub const N: usize = {32+len(rows)};',s)
    path.write_text(s,encoding='utf-8',newline='\n')
    # Preserve existing category membership and save identities; append audit rows.
    path=ROOT/'src'/'presentation.rs';s=path.read_text(encoding='utf-8')
    old=s[s.index('pub const CATEGORIES:'):s.index('\npub fn tactic_at')]
    cats=[]
    for name,body in re.findall(r'Category \{ name: "([^"]+)", ids: &\[(.*?)\] \}',old,re.S):
        cats.append((name,[i for i in re.findall(r'"([a-z0-9_]+)"',body) if i not in {t['id'] for t in rows}]))
    for name in ('오브젝트','위치·기술'):
        if name not in [n for n,_ in cats]:cats.append((name,[]))
    visible=set(json.loads((ROOT/'tools'/'visible_extras.json').read_text(encoding='utf-8'))['audit_ids'])
    assert len(visible)==35 and visible <= {t['audit_id'] for t in rows}
    for t in rows:
        if t['audit_id'] not in visible:continue
        match=next((ids for name,ids in cats if name==t['tab']),None)
        if match is None:raise ValueError('unknown tab '+t['tab'])
        match.append(t['id'])
    catalog='pub const CATEGORIES: &[Category] = &[\n'+''.join('    Category { name: '+q(n)+', ids: &[\n'+''.join('        '+q(i)+',\n' for i in ids)+'    ] },\n' for n,ids in cats)+'];\n'
    s=s.replace(old,catalog.rstrip())
    s=re.sub(r'pub const ROWS: usize = \d+;',f'pub const ROWS: usize = {max(len(ids) for _,ids in cats)};',s)
    s=re.sub(r'    // BEGIN EXTRA VISIBILITY.*?    // END EXTRA VISIBILITY\n','',s,flags=re.S)
    visibility='    // BEGIN EXTRA VISIBILITY\n    match id {\n'+''.join('        '+q(t['id'])+' => return '+str(t['pos_mask'])+' & (1 << col) != 0,\n' for t in rows)+'        _ => {}\n    }\n    // END EXTRA VISIBILITY\n'
    s=s.replace('    match id {',visibility+'    match id {',1)
    path.write_text(s,encoding='utf-8',newline='\n')

def load(pe,sha,md,starts,ends,order,func_cache,interior_all,log,ver=DEFAULT_VER):
    """반환 = (patches, unsupported). 전술에 "unsupported"(이유) 가 있으면 sites 가 비어 있어야 하고 창을 만들지 않는다
    (= knobs 의 subjects unsupported 와 같은 처리 — 전술 단위 원본 유지, sites.rs UNSUPPORTED 로 보냄)."""
    docs,rows=records(ver);assert all(d['exe_sha256'].lower()==sha.lower() for d in docs)
    patches=[];unsupported=[]
    for t in rows:
        assert t['min']<=t['low']<=t['max'] and t['min']<=t['high']<=t['max']
        if t.get('unsupported'):
            assert not t['sites'],(t['audit_id'],'unsupported 전술은 sites 를 비워야 한다')
            kid='extra_'+t['audit_id'].lower();unsupported.append((kid,t['unsupported']))
            log.append(f"[미지원] {kid} ({t['id']}): {t['unsupported']}")
            continue
        assert t['sites'],t['audit_id']
        for s in t['sites']:
            patches.append(build_site(pe,md,starts,ends,func_cache,interior_all,log,order['extra_'+t['audit_id'].lower()],
                                      f"extra_{t['audit_id'].lower()}@{s['rva']}",s,s['src'],s.get('team_chk'),f"[추가창] {t['audit_id']}"))
    assert len({p['tactic'] for p in patches})+len(unsupported)==74
    return patches,unsupported


def build_site(pe,md,starts,ends,func_cache,interior_all,log,tactic,name,s,src,team_chk,label):
    """추가창 형식 지점 1개를 검증해 patch dict 로 만든다(extras 와 knobs 의 "form":"extra" 지점이 같은 검증을 쓴다).
    s = {rva, win_hex, first_len, dynamic_hex, tf} · src/team_chk = 판단 주체 JSON."""
    from gen_sites import find_func,parse_src,JCC
    rva=int(s['rva'],16); win=bytes.fromhex(s['win_hex']);dyn=bytes.fromhex(s['dynamic_hex']);first=s['first_len']
    assert len(win)>=5 and pe.read(rva,len(win))==win,(name,'bytes')
    ins=list(md.disasm(win,0x140000000+rva));assert sum(i.size for i in ins)==len(win)
    bounds={i.address-0x140000000-rva for i in ins}|{len(win)}
    assert first in bounds and 0<first<=len(win),(name,'fragment boundary')
    branches=[]
    for i in ins:
        off=i.address-0x140000000-rva
        assert not i.group(CS_GRP_CALL) and not i.group(CS_GRP_RET)
        assert not any(o.type==X86_OP_MEM and o.mem.base==X86_REG_RIP for o in i.operands)
        if i.group(CS_GRP_JUMP):
            assert off>=first and i.operands[0].type==X86_OP_IMM
            branches.append((off,i.size,JCC.get(i.mnemonic),i.operands[0].imm-0x140000000))
    di=list(md.disasm(dyn,0));assert dyn and sum(i.size for i in di)==len(dyn)
    assert not any(i.group(CS_GRP_JUMP) or i.group(CS_GRP_CALL) or i.group(CS_GRP_RET) for i in di)
    fn=find_func(starts,ends,rva);assert fn and rva+len(win)<=fn[1]
    if fn not in func_cache:
        tg=set()
        for i in md.disasm(pe.read(fn[0],fn[1]-fn[0]),0x140000000+fn[0]):
            if (i.group(CS_GRP_JUMP) or i.group(CS_GRP_CALL)) and i.operands and i.operands[0].type==X86_OP_IMM:tg.add(i.operands[0].imm-0x140000000)
            if i.mnemonic=='lea' and len(i.operands)==2 and i.operands[1].type==X86_OP_MEM and i.operands[1].mem.base==X86_REG_RIP:
                tb=i.address+i.size+i.operands[1].mem.disp-0x140000000
                raw=pe.read(tb,8192) if pe.off(tb) is not None else b'';mode=None
                for j in range(len(raw)//4):
                    e=struct.unpack_from('<i',raw,4*j)[0]
                    if mode is None:mode='rel' if fn[0]<=tb+e<fn[1] else ('abs' if fn[0]<=e<fn[1] else None)
                    if mode is None:break
                    cand=tb+e if mode=='rel' else e
                    if not fn[0]<=cand<fn[1]:break
                    tg.add(cand)
        func_cache[fn]=tg
    interior=set(range(rva+1,rva+len(win)));assert not interior&func_cache[fn],(name,'incoming branch')
    for h in interior:interior_all[h]=(name,s['rva'])
    tf=s['tf']
    if 'calc' in tf:
        assert re.fullmatch(r'(extra_(lane|combat|ops)|verified_candidates)::[a-z0-9_]+',tf['calc'])
        trans='Tf::Compute(crate::'+tf['calc']+')'
    elif tf['kind']=='Add':trans=f"Tf::Add({tf['value']})"
    elif tf['kind']=='Sq1':trans='Tf::Sq1'
    elif tf['kind']=='Map':trans=f"Tf::Map {{ on: {tf['on']}, off: {tf['off']} }}"
    else:raise ValueError(tf)
    fields=[f'Field {{ off: 0, width: 8, tf: {trans}, max: i64::MAX }}']
    asm=' ; '.join(i.mnemonic+' '+i.op_str for i in ins)
    log.append(f"{label} {s['rva']} {asm} | 주체 {src}")
    return dict(name=name,tactic=tactic,rva=rva,win=win,fields=fields,branches=branches,src=parse_src(src),chk=parse_src(team_chk),asm=asm,func=fn[0],first_len=first,dynamic=dyn)
