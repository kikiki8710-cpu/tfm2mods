import tarfile, os, hashlib
G=r'C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2'
M='tfm2_level_cap tfm2_champion_exclude banpick_view_plus tfm2_comptest_unlock tfm2_elemental_serpen tfm2_champ_pos_lock training_view_plus facility_view_plus custom_tier_assignment tfm2_transfer_fix'.split()
h=lambda p:hashlib.sha256(open(p,'rb').read()).hexdigest().upper()
out=[]
with tarfile.open('mods074.tar','w') as t:
    for m in M:
        for f in (m+'.dll','mod.mod_info'):
            p=os.path.join(G,'mods',m,f); t.add(p,'mods/%s/%s'%(m,f))
            out.append('%s/%s %d %s'%(m,f,os.path.getsize(p),h(p)))
        b=open(os.path.join(G,'mods',m,'mod.mod_info'),'rb').read(); assert b[:1]==b'{' and b'0.7.4' in b, m
open('main_mod_hashes.txt','w').write('\n'.join(out)+'\n')
g=[]
for f in ('TeamfightManager2.exe','bundle.game_data','TFM2ModUploader.exe','mod-sdk-stable/base_version.txt'):
    g.append('%s %s'%(f,h(os.path.join(G,f))))
open('main_hashes.txt','w').write('\n'.join(g)+'\n'); print('\n'.join(g+out))
