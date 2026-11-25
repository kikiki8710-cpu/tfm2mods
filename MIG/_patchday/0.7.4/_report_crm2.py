# -*- coding: utf-8 -*-
import sys
sys.stdout.reconfigure(encoding='utf-8')
R = r'F:\claude\tfm2\.claude\worktrees\salary-transfer-fee-analysis-1bf168\mods_report\community_reaction_mod' + '\\'


def save(p, n):
    assert not [c for c in n if c < 32 and c not in (9, 10, 13)], p
    open(R + p, 'wb').write(n)


def app(p, s):
    b = open(R + p, 'rb').read()
    nl = b'\r\n' if b.count(b'\r\n') * 2 > b.count(b'\n') else b'\n'
    save(p, b.rstrip(b'\r\n') + nl + s.encode('utf-8').replace(b'\n', nl))


def rep(p, pairs):
    b = open(R + p, 'rb').read()
    for x, y in pairs:
        x, y = x.encode('utf-8'), y.encode('utf-8')
        assert b.count(x) == 1, (p, x.decode(), b.count(x))
        b = b.replace(x, y)
    save(p, b)


rep('03_시행착오.md', [
    ('(1호기 재현 · 미수정)', '(1호기 재현 · ~~미수정~~ → v0.6.1 수정·재확인 11-26)'),
    ('- **고칠 방향(미착수 · 유저 결정)**:', '- **고친 것(v0.6.1 · 유저 「둘다고쳐」 11-26)**: 아래 두 방향 그대로 — ①`series_finished`(매치 기록을 못 찾을 때만 승수) ②`export::reset` 을 서버 확장 `on_server_start`(세이브 로드·새 게임마다 발동 실측)에서 호출 + `MatchReplay` 최대 id 가 줄면 초기화(안전망) · 하이라이트 블록도 비움(`hl::reset` — 안 비우면 같은 매치 id·세트의 옛 블록이 「기존 유지」로 새 것을 버린다) · 최신 리플레이의 매치는 우리 팀 슬롯 우선(`pick_match`). ~~고칠 방향(미착수 · 유저 결정)~~:'),
])
rep('02_구현정보.md', [
    ('❌ 마지막 세트 빠짐(03 원인 ①)', '~~❌ 마지막 세트 빠짐(03 원인 ①)~~ → ✅v0.6.1 1호기: 3세트 경기 2번 모두 `finished=true` 로 처음 바뀐 파일에 하이라이트 3/3(세트 추가 → 하이라이트 → End 순서)'),
    ('❌ 옛 경기에 멈춤(03 원인 ②)', '~~❌ 옛 경기에 멈춤(03 원인 ②)~~ → ✅v0.6.1 1호기: 3/12 세이브를 다시 불러와 3/15 를 또 치름 → 새 경기 세트·하이라이트 그대로 · 리플레이 id 가 같은(1579) 두 세이브를 오가도 2:1 ↔ 1:2 바로 바뀜(배포 dll)'),
])
app('02_구현정보.md', '''
## v0.6.1 (2026-11-26) — 배포
- dll 877,568B `C412157D610D` · 산출물 2026-11-25 23:52:47 · 배포(메인 PC 워크샵 `3738958482`) 2026-11-26 00:08:53 · SHA256 일치 · 옛 dll `.bak_20261126_pre061fix` · mod_info version 0.6.1(deps `>=0.6.0` 그대로) · HTML 은 그대로. 유닛 4/4.
- 메인 PC 는 이 모드가 `mods.json` 에서 꺼져 있다(유저 설정 그대로). 1호기는 시험 뒤 원복(모드 없음).
- ⬜릴리스 zip·드라이브(현재 0.7.4 zip 은 v0.6.0) · ⬜갤러리에서 실제 생성(API 키).
- 알려진 것: 갤러리 자동 생성은 `series_id`(= 최신 리플레이 id)로 중복을 막는다 → 세이브를 되돌려 다시 치른 경기가 우연히 같은 id 면 자동 생성이 안 돌고 수동 「반응 불러오기」에서 「같은 경기」 확인 창이 뜬다(1호기에서 같은 id 1579 관측). 세트를 보는 도중 수동으로 부르면 아직 안 본 그 세트 결과가 들어 있다(게임이 관전 시작 때 결과를 넣기 때문 · v0.6.1 도 같음).
''')
print('ok')
