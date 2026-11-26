import struct, collections, sys
B = r'C:/Program Files (x86)/Steam/steamapps/common/Teamfight Manager2/bundle.game_data'
f = open(B, 'rb')
cnt = struct.unpack('<I', f.read(4))[0]
types = collections.Counter(); prefix = collections.Counter(); samples = collections.defaultdict(list)
n = 0
while True:
    b = f.read(4)
    if len(b) < 4: break
    tl = struct.unpack('<I', b)[0]
    if tl > 1000: print('bad', tl, f.tell()); break
    t = f.read(tl).decode('latin1')
    pl = struct.unpack('<I', f.read(4))[0]
    path = f.read(pl).decode('utf-8', 'replace')
    if t in ('wav', 'mp3', 'ogg'):
        dl = struct.unpack('<I', f.read(4))[0]
    else:
        dl = struct.unpack('<I', f.read(4))[0]
    pos = f.tell()
    head = f.read(min(dl, 24))
    f.seek(pos + dl)
    types[t] += 1
    seg = '/'.join(path.split('/')[:4])
    prefix[(t, seg)] += 1
    if len(samples[t]) < 6: samples[t].append((path, dl, head))
    n += 1
print('declared', cnt, 'scanned', n)
for t, c in types.most_common(): print('TYPE', t, c)
for (t, s), c in sorted(prefix.items()):
    if t not in ('png', 'aseprite', 'wav', 'mp3', 'ogg', 'folder'): print('  ', t, s, c)
for t, l in samples.items():
    for x in l: print('S', t, x)
