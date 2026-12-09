# pkg080.py 가 만든 pkg\ 에서 tar 를 다시 만든다 — banpick_view_plus\illust 는 1호기 설치본에 이미 있는 것(같은 이름·크기)을 뺀다.
# 1호기 쪽 install080.ps1 이 설치본 illust 를 먼저 깐 뒤 이 tar 를 덮는다.
# 사용: python -X utf8 retar080.py <원격 illust 목록 txt(상대경로|크기)>
import os, sys, tarfile

HERE = os.path.dirname(os.path.abspath(__file__))
PKG = os.path.join(HERE, 'pkg')
TAR = os.path.join(HERE, 'overlay080.tar')
ILL = os.path.join('banpick_view_plus', 'illust')

remote = {}
for line in open(sys.argv[1], encoding='utf-8-sig'):
    line = line.strip()
    if '|' in line:
        k, v = line.rsplit('|', 1)
        remote[k.lower()] = int(v)

skipped = kept = 0
with tarfile.open(TAR, 'w') as t:
    for root, dirs, files in os.walk(PKG):
        for fn in files:
            p = os.path.join(root, fn)
            rel = os.path.relpath(p, PKG)
            if rel.lower().startswith(ILL.lower() + os.sep):
                k = os.path.relpath(p, os.path.join(PKG, ILL)).lower()
                if remote.get(k) == os.path.getsize(p):
                    skipped += 1
                    continue
                kept += 1
            t.add(p, arcname=rel.replace(os.sep, '/'))
print('illust skipped', skipped, 'kept', kept, 'tar', os.path.getsize(TAR))
