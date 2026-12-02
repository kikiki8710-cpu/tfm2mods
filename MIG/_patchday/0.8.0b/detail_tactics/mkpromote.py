# promote_074.py → promote_080.py (버전 토큰·경로만). add_windows 처리는 판정 결과를 본 뒤 promote_080.py 에 손으로 붙인다.
import os
BS = chr(92)
HERE = os.path.dirname(os.path.abspath(__file__))
src = os.path.join('F:' + BS, 'claude', 'tfm2mods', 'MIG', '_patchday', '0.7.4', 'detail_tactics', 'promote_074.py')
s = open(src, encoding='utf-8').read()
R = [("DRAFT = HERE / 'draft_targets'", "DRAFT = HERE / 'track' / 'draft_targets'"),
     ('baseline_0.7.3.json', 'baseline_0.7.4.json'),
     ("V = '0.7.4'", "V = '0.8.0'"),
     ('decisions_074', 'decisions_080'),
     ('promote_074.log.txt', 'promote_080.log.txt'),
     ('0.7.4 상세전술 승격', '0.8.0b 상세전술 승격'),
     ('tools/targets/*_0.7.4.json (2026-11-25)', 'tools/targets/*_0.8.0.json (2026-12-03)'),
     ('promote_074.py [--dry]', 'promote_080.py [--dry]'),
     ('0.7.3 판(promote_073.py)과 다른 점: 버전 토큰만. 창 판정 = re/G1.json(REVIEW 4전술 12창).',
      '0.7.4 판(promote_074.py)과 다른 점: 버전 토큰·초안 경로(track/draft_targets) · 판정 add_windows(사본 늘어남) 처리. 창 판정 = re/G1~G6.json.')]
for a, b in R:
    assert a in s, a
    s = s.replace(a, b)
open(os.path.join(HERE, 'promote_080.py'), 'w', encoding='utf-8', newline='').write(s)
dec = ('"""0.8.0b 상세전술 사람 결정 — promote_080.py 가 읽는다. 유저 승인분만 적는다."""\n'
       'DECISIONS = {}\nNEW_SITES = []\nFIELD_FIX = {}\nKNOB_FIX = {}\nNEW_KNOB_SITES = []\nTACTIC_FIX = {}\nNEW_TACTICS = []\n')
p = os.path.join(HERE, 'decisions_080.py')
if not os.path.exists(p):
    open(p, 'w', encoding='utf-8', newline='\n').write(dec)
print('ok')
