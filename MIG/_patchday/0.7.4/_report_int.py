# -*- coding: utf-8 -*-
# 0.7.4 통합판 재빌드·디시 글 기록 (바이트로 이어 쓰기 — 원래 줄바꿈 유지)
import sys
sys.stdout.reconfigure(encoding='utf-8')
R = r'F:\claude\tfm2\.claude\worktrees\salary-transfer-fee-analysis-1bf168\mods_report' + '\\'


def app(p, s):
    b = open(R + p, 'rb').read()
    nl = b'\r\n' if b.count(b'\r\n') * 2 > b.count(b'\n') else b'\n'
    n = b.rstrip(b'\r\n') + nl + s.encode('utf-8').replace(b'\n', nl)
    assert not [c for c in n if c < 32 and c not in (9, 10, 13)], p
    open(R + p, 'wb').write(n)


def rep(p, pairs):
    b = open(R + p, 'rb').read()
    for x, y in pairs:
        x, y = x.encode('utf-8'), y.encode('utf-8')
        assert b.count(x) == 1, (p, x.decode(), b.count(x))
        b = b.replace(x, y)
    assert not [c for c in b if c < 32 and c not in (9, 10, 13)], p
    open(R + p, 'wb').write(b)


app(r'daram2_view_plus\02_구현정보.md', '''
## 통합판 `daram2_view_plus` v1.0.0 — 0.7.4 재빌드 (2026-11-25 · 유저 「통합판 재빌드해」)
- 바꾼 것: `mod.mod_info` deps ~~`>=0.7.2, <0.7.3`~~ → `>=0.7.4, <0.7.5` · `last_updated` · `src\\lib.rs` 머리 주석 · 창작마당 설명(`workshop\\daram2_view_plus\\description.bbcode.txt`) 대상 버전 0.7.4. 버전 번호 1.0.0 그대로(아직 창작마당에 안 올린 판). 7모듈 코드는 단독판과 같은 소스(0.7.3 은 건너뜀 — Tank 지원·0.7.4 ui_kit 상수·픽 카드 글꼴 수정이 이번에 처음 들어감).
- 빌드: `cargo build --release`(rc 0 · 로그 `MIG\\_patchday\\0.7.4\\build\\daram2_view_plus.log`) → dll 1,620,992B @2026-11-25 21:49 sha256 `BFA95A259B86`(0.7.2 판 1,619,456B `F6554584FE1B` = `MIG\\_patchday\\0.7.4\\daram2_view_plus_072.dll.bak`).
- 묶음: `python pack.py` → `workshop\\daram2_view_plus\\package\\daram2_view_plus\\` 10파일 2,003,680B · 검사 통과(export = stable 진입점만 · PII 0 · 허용 목록 일치 · i18n 17언어 · ui 치환 5). 산출물 = 묶음 dll.
- 정적 대조: banpick 매니페스트 값 28/28 · ui_kit 값(단독판이 쓰는 9) 9/9 이 통합판 dll 에 있음 · 0.7.2 옛 값 잔존 0 · 묶음 `blue/red_pick_slot.ui` = 고친 소스를 경로만 치환한 것.
- 게임 폴더·1호기에는 설치하지 않았다(단독판 7개가 켜져 있어 같이 두면 모듈이 꺼진다). ⬜인게임(0.7.4 통합판) · ⬜창작마당 업로드(유저 몫).
''')
rep('_0.7.4_마이그.md', [('- 안 한 것: 창작마당 통합판(`daram2_view_plus`) 재빌드 · 디시 게시글 · 푸시.',
     '- ~~안 한 것: 창작마당 통합판(`daram2_view_plus`) 재빌드 · 디시 게시글~~ → ✅통합판 재빌드(11-25 21:49 · 1,620,992B `BFA95A259B86` · 묶음 검사 통과 · 인게임 ⬜ · `daram2_view_plus\\02`) · ✅디시 글 초안 `_0.7.4_디시게시글.md`·`_0.7.4_디시게시글_HTML.txt`(기준 = 실제 0.7.3 글 no=21990 · 카드 12). 안 한 것: 푸시 · 글 올리기(유저 몫).')])
app(r'banpick_view_plus\03_시행착오.md', '''
## [2026-11-25 / 0.7.4] 문서 릴리스 줄에 NUL — heredoc 안 역슬래시(재발)
- 증상: 8개 모드 02 문서의 `release` 뒤 버전 앞 역슬래시+0 이 NUL 바이트로 들어가 `grep` 이 「Binary file」로 봄.
- 원인: 파이썬 코드를 Bash heredoc 으로 넘기며 역슬래시 두 개를 썼다(heredoc 이 하나로 줄여 `\\0` 이스케이프가 됨). 제어문자 검사를 회차 정본 한 파일만 돌렸다.
- 교훈: 여러 파일에 이어 쓸 때는 Write 도구로 만든 스크립트에서 **쓰는 자리마다** 제어문자를 검사한다(`MIG\\_patchday\\0.7.4\\_report_int.py` 의 `app`). 같은 스크립트가 CRLF 문서를 LF 로 바꾼 것도 바이트로 이어 쓰면 안 생긴다.
''')
print('ok')
