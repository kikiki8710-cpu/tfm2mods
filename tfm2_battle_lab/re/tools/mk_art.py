"""투사체·이펙트 이름 → 그림 표(assets/art.json). 재료 = VR 세션의 0.7.3 뷰 등록 표(정적 추출) + 확정표. 그림 파일이 없는 항목은 화면에서 점으로 그린다."""
import json, os
r = json.load(open('F:/claude/tfm2mods/tfm2_vr/_tmp/logs/view_registry_22a64e0_073.json', encoding='utf-8'))
KA = json.load(open('F:/claude/tfm2mods/tfm2_vr/_cache/effects/kind_art.json', encoding='utf-8'))['table']
EA = json.load(open('F:/claude/tfm2mods/tfm2_vr/_cache/effects/effect_art.json', encoding='utf-8'))['table']
A = 'F:/claude/tfm2mods/tfm2_battle_lab/assets/'
SYS = {'0x4299fc8': 'animated', '0x429a0b8': 'sprite', '0x429a130': 'three', '0x4299ee8': 'effect', '0x429fa68': 'trail'}


def strings(o, out):
    if isinstance(o, dict):
        for k, v in o.items():
            if k == 's' and isinstance(v, str):
                out.append(v)
            elif k == 'strings' and isinstance(v, list):
                out.extend(x for x in v if isinstance(x, str))
            else:
                strings(v, out)
    elif isinstance(o, list):
        for v in o:
            strings(v, out)


def short(k):
    for p in ('asset/base/aseprite_resources/', 'asset/base/'):
        if k.startswith(p):
            return k[len(p):]
    return k


tab = {'proj': {}, 'fx': {}, 'buff': {}}
for e in r['entries']:
    out = []
    strings(e.get('data'), out)
    strings(e.get('closures'), out)
    keys = [short(s) for s in out if s.startswith('asset/')]
    tags = [s for s in out if not s.startswith('asset/')]
    kind = 'fx' if e['vtable'] == '0x4299ee8' else 'proj' if e['vtable'] in SYS else 'buff' if e['vtable'] in ('0x4299e58', '0x4299e90') else None
    if kind is None or not keys:
        continue
    # 등록 코드에 앞 항목의 찌꺼기 글자가 섞인다 → 이름과 같은 챔피언 시트를 우선, 없으면 마지막 것 · 꼬리표도 뒤에서부터
    own = [k for k in keys if any(e['name'].startswith(k.split('/')[-1][:n]) for n in (len(k.split('/')[-1]),)) or k.split('/')[-1].split('_')[0] == e['name'].split('_')[0]]
    tab[kind].setdefault(e['name'], {'k': (own or keys)[-1], 't': tags[::-1], 's': SYS.get(e['vtable'], 'buff')})


def ok(k):
    return os.path.exists(A + k + '#sheet.png') or os.path.exists(A + k + '.png')


for n, v in KA.items():
    if v and v.get('key'):
        tab['proj'][n] = {'k': v['key'], 't': v.get('tags') or [], 's': v.get('system')}
for n, v in EA.items():
    if v and v.get('key'):
        tab['fx'][n] = {'k': v['key'], 't': [v['tag']] if v.get('tag') else [], 's': 'effect', 'follow': v.get('follow')}
# 손으로 채운 궁 그림(등록 코드가 전용이라 자동 추출이 안 되는 것 · 이름과 시트 꼬리표 대조, 추정 포함)
HP = {'barrier_magician_ult': ('skill_effect/barrier_magician_skill_effect', 'ult'), 'bomber_ult_projectile': ('champions/bomber', 'ult_projectile'), 'cavalry_knight_ult_road': ('champions/cavalry_knight', 'ult_road_effect'),
      'druid_ult_bear': ('champions/druid', 'bear_run'), 'druid_ult_eagle': ('champions/druid', 'eagle_idle'), 'druid_ult_ground': ('champions/druid', 'ult_effect'), 'guardian_spirit_ult': ('champions/guardian_spirit', 'ult_effect'),
      'shadowmancer_ult_end': ('champions/shadowmancer', 'ult_end'), 'whip_master_ult_projectile': ('champions/whip_master', 'ult_effect'), 'wind_mage_ult': ('champions/wind_mage', 'ult projectile'),
      'alchemist_ult_projectile': ('champions/alchemist', 'ult_projectile'), 'harpooner_ult_projectile': ('champions/harpooner', 'projectile'), 'crossbowman_ult_projectile': ('champions/crossbowman', 'attack_projectile')}
HF = {'bomber_ult_range': ('champions/bomber', 'ult_range'), 'dokkaebi_ult_effect': ('champions/dokkaebi', 'ult_effect'), 'enchanter_ult': ('champions/enchanter', 'ult_effect'), 'exorcist_ult_area': ('champions/exorcist', 'ult_area'),
      'hitman_ult_target': ('champions/hitman', 'ult_target'), 'illusionist_skill_effect_ult': ('champions/illusionist', 'ult_effect'), 'poison_dart_hunter_ult_target': ('skill_effect/poison_dart_hunter_ult_effect', 'ult'),
      'shadowmancer_ult_lock': ('champions/shadowmancer', 'lock'), 'taoist_ult_area': ('champions/taoist', 'ult_area'), 'voodoo_shaman_ult_on': ('champions/voodoo_shaman', 'ult_on'), 'voodoo_shaman_ult_effect': ('champions/voodoo_shaman', 'ult_effect')}
for h, d in ((HP, 'proj'), (HF, 'fx')):
    for n, (k, t) in h.items():
        tab[d].setdefault(n, {'k': k, 't': [t], 's': 'hand'})
miss = [(n, v['k']) for d in tab.values() for n, v in d.items() if not ok(v['k'])]
json.dump(tab, open(A + 'art.json', 'w', encoding='utf-8'), ensure_ascii=False)
print({k: len(v) for k, v in tab.items()}, '그림 파일 없는 항목', len(miss), miss[:8])
