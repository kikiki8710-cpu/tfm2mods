# RE 결과 즉시 저장(CLAUDE.md §11) — re/<G>.md 원문 + 에이전트 최종 응답 원문을 REPORT RE 폴더에 한 파일로.
# 사용: python -X utf8 save_re.py <G> <제목꼬리> <최종응답 txt 경로> "<요약 3~5줄 · ' / ' 구분>"
import os, sys
BS = chr(92)
HERE = os.path.dirname(os.path.abspath(__file__))
g, tail, final_p, summary = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4]
OUT = os.path.join('F:' + BS, 'claude', 'tfm2', 'mods_report', 'tfm2_detail_tactics', 'RE', '2026-12-09_0.8.0-창판정_%s_%s.md' % (g, tail))
md = open(os.path.join(HERE, 're', g + '.md'), encoding='utf-8').read()
final = open(final_p, encoding='utf-8').read()
s = ['지시: 0.8.0b→0.8.0 정식 상세전술 창 판정 묶음 %s (지침 = MIG/_patchday/0.8.0/detail_tactics/re/BRIEF.md · 배정 = re/groups.json · ghidra-re 에이전트)' % g,
     '요약:']
s += ['- ' + x.strip() for x in summary.split(' / ') if x.strip()]
s += ['', '기계판 = `F:\\claude\\tfm2mods\\MIG\\_patchday\\0.8.0\\detail_tactics\\re\\%s.json`' % g, '',
      '---', '', '## ① 에이전트 최종 응답 (원문 그대로)', '', final.rstrip(), '', '---', '',
      '## ② 결과 파일 re/%s.md (원문 그대로)' % g, '', md.rstrip(), '']
txt = '\n'.join(s)
bad = [c for c in txt if ord(c) < 32 and c not in '\n\t']
assert not bad, ('제어문자', len(bad))
open(OUT, 'w', encoding='utf-8', newline='\n').write(txt)
print(OUT, len(txt.encode('utf-8')))
