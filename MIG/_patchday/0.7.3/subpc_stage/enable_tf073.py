# -*- coding: utf-8 -*-
"""1호기 mods.json 에 tfm2_transfer_fix 를 켠다 — enabled_mods + accepted_code_mod_warnings 둘 다 (BOM 없는 UTF-8).
원본 백업 = mods.json.bak_073_20261118 (install073.ps1 이 만든 것). 원복은 after073 에서 그 백업으로.
python enable_tf073.py <mods.json>"""
import json, sys
p = sys.argv[1]
raw = open(p, 'rb').read()
if raw[:3] == b'\xef\xbb\xbf':
    raw = raw[3:]
j = json.loads(raw.decode('utf-8'))
mid = 'tfm2_transfer_fix'
for k in ('enabled_mods', 'accepted_code_mod_warnings'):
    lst = j.setdefault(k, [])
    if mid not in lst:
        lst.append(mid)
open(p, 'w', encoding='utf-8', newline='').write(json.dumps(j, ensure_ascii=False, separators=(',', ':')))
j2 = json.loads(open(p, 'rb').read().decode('utf-8'))
print('enabled', mid in j2['enabled_mods'], 'accepted', mid in j2['accepted_code_mod_warnings'], 'first', hex(open(p, 'rb').read(1)[0]))
