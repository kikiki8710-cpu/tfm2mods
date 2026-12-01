# -*- coding: utf-8 -*-
"""community_reaction_mod v0.6.2 버전 올림 (2026-12-01) — 제보 「2:0 이 1:1 무승부로」 수정분.
사용: python -X utf8 MIG\\_patchday\\0.7.4\\_crm_v062.py"""
import sys
sys.stdout.reconfigure(encoding='utf-8')
D = 'F:/claude/tfm2mods/community_reaction_mod/'


def sub(p, pairs):
    b = open(D + p, 'rb').read(); crlf = b'\r\n' in b
    assert not b.startswith(b'\xef\xbb\xbf'), p
    t = b.decode('utf-8').replace('\r\n', '\n')
    for x, y in pairs:
        assert t.count(x) == 1, (p, x[:80], t.count(x)); t = t.replace(x, y)
    assert not [c for c in t if ord(c) < 32 and c not in '\n\t'], p
    open(D + p, 'wb').write((t.replace('\n', '\r\n') if crlf else t).encode('utf-8')); print('ok', p, crlf)


sub('Cargo.toml', [('version = "0.6.1"', 'version = "0.6.2"')])
sub('mod.mod_info', [('"version": "0.6.1"', '"version": "0.6.2"'), ('"last_updated": "2026-11-25"', '"last_updated": "2026-12-01"')])
sub('src/lib.rs', [('community_reaction_mod (stable 0.6.1)', 'community_reaction_mod (stable 0.6.2)')])
sub('README_설치안내.txt', [
    ('community_reaction_mod v0.6.1 — 게임 0.6.0 이상', 'community_reaction_mod v0.6.2 — 게임 0.6.0 이상'),
    ('★ v0.6.1 (2026-11-26)', '''★ v0.6.2 (2026-12-01)
   - 2:0 으로 이긴 경기가 반응·이슈에서 「1:1 무승부」나 「진 경기」로 나오던 문제를 고쳤습니다.
     (세트마다 블루/레드 진영이 바뀌는데, AI 가 진영으로 승수를 세던 것)
     경기 데이터 맨 앞에 시리즈 스코어 한 줄을 넣고, 이슈(뉴스) 생성에도 공식 집계를 넣었습니다.
   - TFA2_gallery.html 도 바뀌었으니 dll 과 함께 덮어쓰세요.

★ v0.6.1 (2026-11-26)'''),
    ('본체 (v0.6.1 stable)', '본체 (v0.6.2 stable)'),
])
