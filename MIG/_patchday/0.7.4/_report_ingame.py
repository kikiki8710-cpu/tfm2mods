# -*- coding: utf-8 -*-
import os, sys
sys.stdout.reconfigure(encoding='utf-8')
R = r'F:\claude\tfm2\.claude\worktrees\salary-transfer-fee-analysis-1bf168\mods_report'
def rd(p): return open(os.path.join(R, p), encoding='utf-8').read()
def wr(p, t):
    open(os.path.join(R, p), 'w', encoding='utf-8', newline='\n').write(t)
    assert not [c for c in t if ord(c) < 32 and c not in '\n\t'], p

# banpick 03
p = r'banpick_view_plus\03_시행착오.md'
t = rd(p).rstrip('\n') + '''

## [2026-11-25 / 0.7.4] 픽 카드 글자가 네모(□)·흐린 +0% — 부모에 건 글꼴 스타일이 라벨로 안 내려온다
- 증상: 1호기 0.7.4 스왑 단계에서 카드 호버 툴팁의 「챔피언 숙련도」 제목과 「주 사용 포지션」의 포지션 이름이 □□ · 카드의 「+0%」가 얇고 흐림. 0.7.3 화면(`MIG\\_patchday\\0.7.3\\subpc_stage\\shots2\\b22_ok`)은 정상.
- 처음 확인(틀린 방향): 폰트·ui·style 레코드가 바뀌었는지 — 번들 0.7.3↔0.7.4 는 같다(`subpc_stage\\bdiff.py`). 우리 `.ui` 도 11-04 판 그대로(메인 = 1호기 해시).
- 원인: `blue/red_pick_slot.ui` 는 `@"asset/base/style/main#(bold_)label"` 을 부모 `:empty` 에 걸고 자식 `:label` 에는 글꼴이 없었다(각 8곳: proficiency_top×2 · proficiency_badge · position_row · proficiency_header · most_row · row1 · row2). 바닐라는 라벨 자신에 건다. 0.7.3 까지는 물려받아 그려졌고 0.7.4 에서 안 된다 = exe 쪽 변화(추정 · RE 안 함). 물려받지 못하면 라틴 글꼴만 잡혀 한글이 □ 가 된다(추정).
- 수정: 스타일을 라벨 자신으로 옮김(`MIG\\_patchday\\0.7.4\\subpc_stage\\fix_font.py` · 줄 수 그대로). 1호기 재기동 3/25 밴픽에서 정상 확인(`shots\\q01f`·`q02f`). dll 은 안 바뀜.
- 전수: 활성 모드 `.ui` 21개 + Rust 문자열 UI 11파일에서 「글꼴 없는 라벨」 다른 곳 0(`inh2.py`).
- 교훈:
  - 우리 `.ui` 의 라벨은 **자기 블록에 글꼴 스타일을 직접** 건다(바닐라 방식). 부모에서 물려받는 것에 기대지 않는다 — 재베이스할 때 `inh2.py` 로 0 확인.
  - 번들 ui 변경 0 ≠ 우리 override 화면 불변. 게임 코드의 스타일 해석이 바뀌면 화면이 바뀐다 — 정적 축(RVA·오프셋·레이아웃)으로는 안 잡히고 인게임 육안으로만 나온다.
'''
wr(p, t)

p = r'banpick_view_plus\02_구현정보.md'
t = rd(p).rstrip('\n') + '''

## 2026-11-25 (0.7.4) 픽 카드 라벨 글꼴
- `blue_pick_slot.ui` 13,522B `7C7471E428DF` · `red_pick_slot.ui` 13,527B `5A308A88CEAB`(메인 PC·1호기 배포 · dll 그대로 823,296B `1905E56036D9`). 글꼴 스타일 8곳씩을 부모 `:empty` → 자식 `:label` 로 옮김.
- 검증 항목: 스왑·밴픽 카드에 호버 → 「챔피언 숙련도」 제목·「주 사용 포지션」 아래 포지션 이름·카드 「+N%」 글자가 또렷한지(한글 □ 없음).
- ⬜`daram2_view_plus`(창작마당 통합판)는 다음 빌드 때 이 `.ui` 로 다시 묶을 것. ⬜신규 화이트·다크 스타일 화면 미확인.
'''
wr(p, t)

p = r'_0.7.4_마이그.md'
t = rd(p)
a, b = t.index('## 5. 인게임 검증 (⬜ 전부)'), t.index('## 6. 교훈')
t = t[:a] + '''## 5. 인게임 검증 (~~⬜ 전부~~ → 2026-11-25 1호기 · 유저 「나머지 모드만 1호기에」)
회차 사본 = `_검증_체크리스트_0.7.4.md`. RESULT_PLACEHOLDER
- 설치: `MIG\\_patchday\\0.7.4\\subpc_stage\\install074.ps1`(게임 4파일 + 10모드 dll·mod_info) · 해시 24/24 일치 · 1호기는 이제 0.7.4. 0.7.3 되돌리기 재료 = 1호기 `C:\\tfm2_stage\\073\\`. 상세전술(v0.2.8)은 deps 로 자동 비활성 · `tfm2_vr_bridge` 는 0.7.3 dll 그대로(꺼짐).
- 0.7.4 에서 고친 지점 런타임 확인: comptest DRIVE(현황판·블루 3:2·0/5 유지) · serpen RET 4/4·`★★재생경기 선택 포착 0x99a3e8`(RET_B)·처치이력=화면이력 3건(MOBATICK) · ui_kit 4상수(훈련 13명·시설 130건·티어 45개) · transfer_fix PASS 7/7·배율 410,474 · level 14 · 강시 탱커(목록·pos_lock 6/7·훈련 25%).
- ★**회귀 1건 발견·수정**: banpick_view_plus 픽 카드 글꼴(§6 교훈 · banpick 03). 메인 PC·1호기 `.ui` 2개 재배포 + 재기동 확인.
- 런타임 판정 주의: `◆킬적립★` 은 `CFG_PROBE_LOG`(배포판 OFF) 뒤라 안 찍힌다 → `[처치이력]`·`[화면이력]` 줄로 본다.
- 1호기 조작: `vnc_ctl.py shot` 이 커서만 그려진 검은 첫 프레임을 정상으로 돌려줄 때가 있다 → `subpc_stage\\vd.py`(상시 접속 데몬 · 5912)+`v.py` 로 해결. `drive072.py` 는 0.7.4 에서도 화면 판별 정상 · 날짜 읽기는 계속 안 됨.
- ⬜장로 칸·화면 처형(장로 미등장) · 맵 스프라이트 색 대조(육안만) · 신규 화이트/다크 · 전환 안내 순간(「챔피언 스왑 단계」 오버레이)에 상대 카드 숙련도 %가 잠깐 보이는 것(정지 화면은 숨김 · 0.7.3 에도 그랬는지 모름).

''' + t[b:]
t = t.rstrip('\n') + '''
- **글꼴 물려받기에 기댄 override 는 깨진다**(0.7.4): 부모 `:empty` 에 건 label 스타일이 자식 라벨로 안 내려온다 → 라벨 자신에 건다(banpick 03 · 검사 `subpc_stage\\inh2.py`). 정적 축으로는 안 보이고 인게임에서만 나왔다.
'''
t = t.replace('⬜1호기 설치 · ⬜릴리스 zip·드라이브 · ⬜인게임 전부(유저 지시 대기)', '~~⬜1호기 설치~~ → ✅§5 · ⬜릴리스 zip·드라이브 · ~~⬜인게임 전부~~ → ✅§5(상세전술 제외)')
t = t.replace('강시가 탱커 묶음으로 옮겨 간다(화면 확인 ⬜)', '강시가 탱커 묶음으로 옮겨 간다(화면 확인 ~~⬜~~ → ✅§5)')
wr(p, t)
print('ok')
