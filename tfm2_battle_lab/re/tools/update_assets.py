"""assets/ 안의 게임 자료를 지금 번들 내용으로 맞춘다(읽기 = 번들, 쓰기 = assets 만). 사용: python update_assets.py <bundle.game_data> [--write]
내용이 JSON 으로 같으면(키 순서만 다름) 그대로 둔다."""
import sys, os, json, struct, collections
A = 'F:/claude/tfm2mods/tfm2_battle_lab/assets/'
p = sys.argv[1]; write = '--write' in sys.argv
rec = collections.defaultdict(list)
with open(p, 'rb') as f:
    for _ in range(struct.unpack('<I', f.read(4))[0]):
        t = f.read(struct.unpack('<I', f.read(4))[0]).decode()
        k = f.read(struct.unpack('<I', f.read(4))[0]).decode()
        ln = struct.unpack('<I', f.read(4))[0]
        rec[k.split('/')[-1] + '.' + t].append((k.replace('asset/base/', ''), f.tell(), ln)); f.seek(ln, 1)
    same = order = 0; ch = []; none = []
    for b, _, fs in os.walk(A):
        for n in fs:
            fp = os.path.join(b, n).replace(os.sep, '/')
            rel = fp[len(A):]
            stem, ext = os.path.splitext(n)
            c = rec.get(stem.split('__')[-1] + ext, [])
            if '__' in n: c = [x for x in c if x[0] == stem.replace('__', '/')]
            elif len(c) > 1:
                d = [x for x in c if x[0].endswith(os.path.splitext(rel)[0])]
                c = d or c
            if not c: none.append(rel); continue
            old = open(fp, 'rb').read()
            hit = False
            for k, o, ln in c:
                f.seek(o); new = f.read(ln)
                if new == old: same += 1; hit = True; break
            if hit: continue
            if len(c) > 1: ch.append((rel, '후보 %d' % len(c))); continue
            try: eq = json.loads(old) == json.loads(new)
            except Exception: eq = False
            if eq: order += 1; continue
            ch.append((rel, '%d -> %d' % (len(old), len(new))))
            if write: open(fp, 'wb').write(new)
print('같음', same, '키 순서만 다름', order, '내용 다름', ch)
print('번들에 없는 것(우리가 만든 파일)', none)
