"""mig_map(0.8.0b->0.8.0) 대조: python q.py  — 두 모드 매니페스트 값을 fn/ref 표로 조회"""
import json, pickle, sys
P = pickle.load(open('map.pkl', 'rb'))
FN, REF = P['fn'], P['ref']
al = json.load(open('../repin_map.aligned.json', encoding='utf-8'))
def look(v):
    f = FN.get(v)
    r = REF.get(v)
    rs = ' '.join('%x:%d' % (t, n) for t, n in sorted(r.items(), key=lambda x: -x[1])[:3]) if r else ''
    return (hex(f) if f else '-'), rs
if __name__ == '__main__':
    for m in sys.argv[1:] or ['tfm2_battle_lab', 'tfm2_ingame_lab']:
        d = json.load(open('F:/claude/tfm2mods/MIG/manifest/%s.json' % m, encoding='utf-8'))
        print('=====', m)
        for e in d['entries']:
            if e.get('ignore') and e['name'] != 'OBSERVER_FLAG': continue
            v = int(e['value'], 16)
            eng = al.get(m, {}).get(e['value'], {}).get('new')
            f, rs = look(v)
            flag = '' if (eng and f != '-' and int(eng, 16) == int(f, 16)) else ' <<'
            print('%-30s %-10s eng=%-10s fn=%-10s ref=%s%s' % (e['name'][:30], e['value'], eng, f, rs, flag))
