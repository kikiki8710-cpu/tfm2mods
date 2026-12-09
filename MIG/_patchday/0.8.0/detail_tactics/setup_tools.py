# 0.8.0b 회차의 창판정 도구를 0.8.0 정식 회차용으로 복사하고 버전 토큰만 바꾼다(구=0.8.0b · 신=0.8.0). 2026-12-09
# 버전별 캐시(pkl)는 복사하지 않는다(처음 실행 때 새로 만든다 · _callmap 캐시 이름도 바꿔 베타 캐시를 안 읽게 한다).
# 구(베타) targets 는 tools\targets\*_0.8.0.json 이 정식 승격 때 덮일 수 있으므로 이 폴더 targets_080b\ 사본을 읽게 한다.
import os, shutil, glob
BS = chr(92)
SRC = 'F:' + BS + 'claude' + BS + 'tfm2mods' + BS + 'MIG' + BS + '_patchday' + BS + '0.8.0b' + BS + 'detail_tactics'
DST = os.path.dirname(os.path.abspath(__file__))
TGT = 'F:' + BS + 'claude' + BS + 'tfm2mods' + BS + 'tfm2_detail_tactics' + BS + 'tools' + BS + 'targets'
files = ['sbs.py', 'calc_table.py'] + [os.path.relpath(p, SRC) for p in glob.glob(os.path.join(SRC, 're', 'tools', '*.py'))] \
        + [os.path.relpath(p, SRC) for p in glob.glob(os.path.join(SRC, 'widen', '*.py'))]
REPL = [('0.8.0b' + BS + 'detail_tactics', '0.8.0' + BS + 'detail_tactics'),
        ('tfm2_0.8.0b', '@@NEW@@'), ('tfm2_0.7.4', 'tfm2_0.8.0b'), ('@@NEW@@', 'tfm2_0.8.0'),
        ("TARGETS = r'" + TGT + "'", "TARGETS = r'" + DST + BS + "targets_080b'"),
        ("'*_0.7.4.json'", "'*_0.8.0.json'"),
        ('_callmap074.pkl', '_callmap080.pkl'),
        ('구 0.7.4', '구 0.8.0b'), ('신 0.8.0b', '신 0.8.0'), ('0.8.0b 대응 조사용', '0.8.0 정식 대응 조사용')]
for f in files:
    s = open(os.path.join(SRC, f), encoding='utf-8').read()
    for a, b in REPL:
        s = s.replace(a, b)
    out = os.path.join(DST, f)
    os.makedirs(os.path.dirname(out), exist_ok=True)
    open(out, 'w', encoding='utf-8', newline='').write(s)
    left = [t for t in ('tfm2_0.7.4', '_0.7.4.json', '_callmap074') if t in s]
    print('%-36s %s' % (f, ('남은 토큰 ' + str(left)) if left else 'ok'))
os.makedirs(os.path.join(DST, 'targets_080b'), exist_ok=True)
for p in glob.glob(os.path.join(TGT, '*_0.8.0.json')):
    shutil.copyfile(p, os.path.join(DST, 'targets_080b', os.path.basename(p)))
print('베타 targets 사본 ->', os.path.join(DST, 'targets_080b'))
