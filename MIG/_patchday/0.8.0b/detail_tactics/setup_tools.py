# 0.7.4 회차의 창판정 도구를 0.8.0b 회차용으로 복사하고 버전 토큰만 바꾼다(구=0.7.4 · 신=0.8.0b).
# 버전별 캐시(pkl)는 복사하지 않는다(처음 실행 때 새로 만든다).
import os, shutil, glob
BS = chr(92)
SRC = 'F:' + BS + 'claude' + BS + 'tfm2mods' + BS + 'MIG' + BS + '_patchday' + BS + '0.7.4' + BS + 'detail_tactics'
DST = os.path.dirname(os.path.abspath(__file__))
files = ['sbs.py', 'calc_table.py'] + [os.path.relpath(p, SRC) for p in glob.glob(os.path.join(SRC, 're', 'tools', '*.py'))] \
        + [os.path.relpath(p, SRC) for p in glob.glob(os.path.join(SRC, 'widen', '*.py'))]
REPL = [('tfm2_0.7.4', '@@NEW@@'), ('tfm2_0.7.3', 'tfm2_0.7.4'), ('@@NEW@@', 'tfm2_0.8.0b'),
        ('_0.7.3.json', '_0.7.4.json'),
        ('0.7.4' + BS + 'detail_tactics', '0.8.0b' + BS + 'detail_tactics'),
        ('구 0.7.3', '구 0.7.4'), ('신 0.7.4', '신 0.8.0b'), ('0.7.3 대응 조사용', '0.8.0b 대응 조사용')]
for f in files:
    s = open(os.path.join(SRC, f), encoding='utf-8').read()
    for a, b in REPL:
        s = s.replace(a, b)
    out = os.path.join(DST, f)
    os.makedirs(os.path.dirname(out), exist_ok=True)
    open(out, 'w', encoding='utf-8', newline='').write(s)
    left = [t for t in ('tfm2_0.7.3', '_0.7.3.json') if t in s]
    print('%-36s %s' % (f, ('남은 토큰 ' + str(left)) if left else 'ok'))
for f in ('track.json', 'track.md', 'review_queue.json'):
    shutil.copyfile(os.path.join(DST, 'track', f), os.path.join(DST, f))
print('track 출력 루트로 복사')
