"""0.7.3 번들에서 설정 JSON·글자 자료를 assets/setting, assets/text 로 뽑는다(읽기만). 재료 = VR 세션의 bundle_index.json"""
import json,os
d=json.load(open('F:/claude/tfm2mods/tfm2_vr/_cache/assets/bundle_index.json',encoding='utf-8'))
A='F:/claude/tfm2mods/tfm2_battle_lab/assets/'
want={'game_setting','item_setting','champion_info_sheet','patch_setting','i18n','sprite_sheet','other_setting','data_setting','data_champion'}
f=open(d['bundle'],'rb')
n={}
for r in d['rows']:
    k=r['key'].replace('asset/base/','')
    if r['type'] in want and ('setting/' in k or k.startswith('text/') or 'item_icons' in k or 'strategy' in k):
        f.seek(r['offset']); b=f.read(r['length'])
        out=A+('setting_src/' if k.startswith('setting/') else 'text_src/' if k.startswith('text/') else '')+k.replace('/','__')+'.'+r['type']
        os.makedirs(os.path.dirname(out),exist_ok=True); open(out,'wb').write(b); n[r['type']]=n.get(r['type'],0)+1
print(n); print(sorted(os.listdir(A+'setting_src')) if os.path.isdir(A+'setting_src') else '', sorted(os.listdir(A+'text_src'))[:20] if os.path.isdir(A+'text_src') else '')
