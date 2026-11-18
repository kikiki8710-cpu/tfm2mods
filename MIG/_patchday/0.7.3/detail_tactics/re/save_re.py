# -*- coding: utf-8 -*-
r"""그룹 판정 원문을 REPORT RE 폴더로 복사한다(CLAUDE.md §11 — 첫 줄 지시: · 요약: · 원문 그대로).

    python -X utf8 save_re.py <G1..G6> "<요약>"
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
RE = os.path.join(r'F:\claude\tfm2\.claude\worktrees\detailed-tactics-migration-591e25', 'mods_report', 'tfm2_detail_tactics', 'RE')
TOPIC = {'G1': '정글갱', 'G2': '위치라인푸시', 'G3': '호출자변화'}
g, summary = sys.argv[1], sys.argv[2]
body = open(os.path.join(HERE, g + '.md'), encoding='utf-8').read()
out = os.path.join(RE, '2026-11-18_0.7.3-창판정_%s_%s.md' % (g, TOPIC[g]))
head = ('지시: 상세전술 0.7.2→0.7.3 창 판정 %s(공통 지침 = MODS\\MIG\\_patchday\\0.7.3\\detail_tactics\\re\\BRIEF.md)\n'
        '요약: %s\n\n---\n\n' % (g, summary))
open(out, 'w', encoding='utf-8', newline='\n').write(head + body)
print(out, os.path.getsize(out))
