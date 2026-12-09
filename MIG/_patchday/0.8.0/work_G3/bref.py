import struct,re,glob
def paths(p):
    S={};
    with open(p,'rb') as f:
        n=struct.unpack('<I',f.read(4))[0]
        for _ in range(n):
            t=f.read(struct.unpack('<I',f.read(4))[0]).decode('utf-8','replace')
            pa=f.read(struct.unpack('<I',f.read(4))[0]).decode('utf-8','replace')
            ln=struct.unpack('<I',f.read(4))[0]
            if pa=='asset/base/style/main': S[pa]=f.read(ln)
            else: S[pa]=None; f.seek(ln,1)
    return S
N=paths('F:/claude/tfm2/tfm2_0.8.0/bundle.game_data')
style=N.get('asset/base/style/main') or b''
R='F:/claude/tfm2mods/'
files=glob.glob(R+'banpick_view_plus/ui/layout/banpick/*.ui')+glob.glob(R+'tfm2_champ_pos_lock/assets/*.ui')+glob.glob(R+'tfm2_champion_exclude/assets/*.ui')+glob.glob(R+'training_view_plus/**/*.ui',recursive=True)+glob.glob(R+'facility_view_plus/**/*.ui',recursive=True)+glob.glob(R+'custom_tier_assignment/**/*.ui',recursive=True)
miss=set()
for fn in files:
    s=open(fn,encoding='utf-8',errors='replace').read()
    for m in re.finditer(r'"(asset/base/[^"#?]+)(#([A-Za-z0-9_]+))?"',s):
        p,_,st=m.groups()
        if p not in N: miss.add((fn.split('tfm2mods/')[1],p))
        elif st and p=='asset/base/style/main' and (st.encode()+b':') not in style and (b'#'+st.encode()) not in style and st.encode() not in style: miss.add((fn.split('tfm2mods/')[1],p+'#'+st))
print(len(files),'files; missing',len(miss))
for x in sorted(miss): print(' ',x)
