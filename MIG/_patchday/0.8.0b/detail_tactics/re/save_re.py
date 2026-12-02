# 묶음 판정 원문(re/<G>.md)을 REPORT RE 폴더에 「지시: / 요약: / 원문 그대로」 형식으로 저장한다.
# 사용: python -X utf8 save_re.py <G> <주제> <요약 파일(utf-8 · 여러 줄)>
import os, sys
BS = chr(92)
HERE = os.path.dirname(os.path.abspath(__file__))
RE = os.path.join('F:' + BS, 'claude', 'tfm2', '.claude', 'worktrees', 'counterparty-swap-mechanics-341dd8',
                  'mods_report', 'tfm2_detail_tactics', 'RE')
g, topic, sumf = sys.argv[1], sys.argv[2], sys.argv[3]
body = open(os.path.join(HERE, g + '.md'), encoding='utf-8').read()
summ = open(sumf, encoding='utf-8').read().strip()
head = ('지시: 0.8.0b 상세전술 창 판정 묶음 ' + g + '(' + topic + ') — 지시서 `MIG' + BS + '_patchday' + BS + '0.8.0b' + BS
        + 'detail_tactics' + BS + 're' + BS + 'BRIEF.md` · 기계판 `re' + BS + g + '.json` (2026-12-03 · 유저 「전술 이식 먼저 해」)\n'
        + '요약: ' + summ + '\n\n---\n\n')
out = os.path.join(RE, '2026-12-03_0.8.0b-창판정_' + g + '_' + topic + '.md')
open(out, 'w', encoding='utf-8', newline='\n').write(head + body)
bad = [c for c in (head + body) if ord(c) < 32 and c not in '\n\t']
print(out, len(head + body), '제어문자', len(bad))
