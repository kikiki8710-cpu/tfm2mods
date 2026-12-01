import json,sys
from collections import Counter
d=json.load(open('_tmp/logs/view_registry_22a64e0_073.json',encoding='utf-8'))
E=d['entries']
want=sys.argv[1:]
print(len(E),Counter(e['vtable'] for e in E).most_common(14))
for w in want:
    hit=[e for e in E if e['name']==w]
    for e in hit: print(w,'|',e['vtable'],e['size'],json.dumps(e['data'],ensure_ascii=False)[:420])
    if not hit: print('!! 없음',w)
