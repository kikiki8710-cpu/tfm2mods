# -*- coding: utf-8 -*-
import sys
sys.stdout.reconfigure(encoding='utf-8')
R = r'F:\claude\tfm2\.claude\worktrees\salary-transfer-fee-analysis-1bf168\mods_report' + '\\'


def save(p, n):
    assert not [c for c in n if c < 32 and c not in (9, 10, 13)], p
    open(p, 'wb').write(n)


def app(p, s):
    b = open(p, 'rb').read()
    nl = b'\r\n' if b.count(b'\r\n') * 2 > b.count(b'\n') else b'\n'
    save(p, b.rstrip(b'\r\n') + nl + s.encode('utf-8').replace(b'\n', nl))


def rep(p, pairs):
    b = open(p, 'rb').read()
    for x, y in pairs:
        x, y = x.encode('utf-8'), y.encode('utf-8')
        assert b.count(x) == 1, (p, x.decode(), b.count(x))
        b = b.replace(x, y)
    save(p, b)


app(R + r'daram2_view_plus\02_구현정보.md', '''
### 통합판에서 밴픽뷰 제외 — 6종 (2026-11-25 · 유저 「그냥 통합판에서 밴픽뷰를 빼줘」)
- ~~7종(dll `BFA95A259B86` · 위 두 절)~~ → **6종**: training · facility · custom_tier · roster · coaching_staff · recruitment. 단독판 `banpick_view_plus`(소스·배포본·릴리스 zip)는 그대로다.
- 바꾼 것(`MIG\\_patchday\\0.7.4\\_drop_banpick.py`): `Cargo.toml` 의존 · `src\\lib.rs` `SPECS` 7→6·`LEGACY_CFG` 6→5(`splash.cfg` 이관 없음) · `mod.override_info`(밴픽 레이아웃 3개 override 제거, `asset/base/text/ui` merge 만) · `mod.mod_info` 설명 「Six …」 · `pack.py`(ui·png·`bvp.i18n` 제거 · dll 에 `banpick_view_plus` 문자열이 남으면 실패). 버전 1.0.0 그대로(창작마당에 올린 적 없음).
- 창작마당: `description.bbcode.txt`(Six · Ban/Pick 절·그림 안내 삭제 · 「Ban/Pick View Plus 는 별도 모드」 한 줄 · 훈련 역할에 Tank) · `preview.png` 선수단 화면으로 교체 · `images\\` 밴픽 4장 삭제(git 이력에 남음) → `01_roster`~`06_custom_tiers`(내용 같음, 이름만).
- 빌드: rc 0 · 유닛 3/3 · dll **1,049,600B** @2026-11-25 22:30 sha256 `CA954F56E0B9`(= 묶음 dll). 묶음 4파일 1,078,224B · `pack.py` 검사 통과.
- ⬜인게임(6종판) — 위 7종판 인게임 결과는 같은 6모듈 코드지만 이 dll 로 다시 본 것은 아니다. ⬜단독판 밴픽뷰 + 통합판을 같이 켠 화면(이제 이 조합이 정상 사용법). ⬜창작마당 업로드(유저 몫).
''')
rep(R + '_0.7.4_마이그.md', [('단독판과 같이 켜면 7모듈 off · 크래시 0) · `daram2_view_plus\\02`)', '단독판과 같이 켜면 7모듈 off · 크래시 0) → 같은 날 밴픽뷰를 빼 **6종**으로 재빌드(1,049,600B `CA954F56E0B9` · 인게임 ⬜) · `daram2_view_plus\\02`)')])
W = r'F:\claude\tfm2mods\workshop\README.md'
n = len(open(r'F:\claude\tfm2mods\workshop\daram2_view_plus\description.bbcode.txt', encoding='utf-8').read())
rep(W, [('| `daram2_view_plus` | View Plus (Integrated) | 5659 | `REPORT\\daram2_view_plus\\01_구조.md`·`02_구현정보.md` · `REPORT\\banpick_view_plus\\01_구조.md` · ', '| `daram2_view_plus` | View Plus (Integrated) | ~~5659~~ → %d(2026-11-25 밴픽뷰 제외 · 6종 · 0.7.4) | `REPORT\\daram2_view_plus\\01_구조.md`·`02_구현정보.md` · ' % n),
        ('- 통합판 밴픽 화면은 **새 구독자 상태**', '- ~~통합판 밴픽 화면~~(2026-11-25 밴픽뷰 제외 — 밴픽 그림 4장 삭제 · 미리보기 = 선수단 화면) 은 **새 구독자 상태**')])
print('ok', n)
