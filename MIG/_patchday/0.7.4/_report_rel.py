# -*- coding: utf-8 -*-
import sys
sys.stdout.reconfigure(encoding='utf-8')
R = r'F:\claude\tfm2\.claude\worktrees\salary-transfer-fee-analysis-1bf168\mods_report' + '\\'
p = R + '_0.7.4_마이그.md'
t = open(p, encoding='utf-8').read()
add = '''### 5a. 상세전술 v0.2.9 — 1호기 인게임 (2026-11-25 19:55~20:24 · 유저 「확인하고 다 하면 릴리스해」)
- 범위: 상세전술 마이그·배포는 별도 세션(정본 = 브랜치 `claude/detail-tactics-074-ef71d8` 의 `tfm2_detail_tactics\\26_0.7.4_마이그.md`). 이 절은 1호기 설치·실측만.
- 설치: `subpc_stage\\install_dt029.ps1`(모드의 `install.ps1` · 옛 파일 = 1호기 `C:\\tfm2_stage\\074\\dt_bak\\` · 모드 폴더 밖) · dll 586,752B `6E860D7EF508` = 메인 배포본 · mod_info `4110F0A2F3D9` 첫 바이트 7b · cfg 104절 그대로.
- 결과(로그 = `subpc_stage\\logs\\dt_run1~3.txt` · 화면 = `shots\\dt*`·`tab*`·`en*`):
  - 로드: 모드 로딩 경고 0 · `설치` 103줄(104 중 「라인 기회 상대 수 상한」 = 「이번 버전 미지원」 · 전 회차와 같음) · `값 202개 적용 · 경고 0건` · `원본 유지`·`EXE SHA256 불일치`·패닉 0(3번 기동).
  - 새 문구: 한국어 63전술 8탭 · 영어 8탭 전부 설명 두 줄 안 · 영어 화면에 한글 0.
  - 0.7.3 세이브의 설정 3개가 이어짐(`세이브 설정 로드: 전술 3개`) → #27 「기지 방어 출동 기준 적 미니언 수」를 낮게·4 로 바꿔 확인 → `전술 확인: … base_defense_min_enemies 0 0 0 0 0 1` · `세이브 기록 OK: 128B` · 다시 열어도 유지 · 게임 저장 후 **재기동 뒤에도 유지**(`전술 4개`).
  - ★이번에 창 모양이 바뀐 #27 세 창(실경기 여러 판 뒤): `@0xfd02ac` applied 46,405 · `@0xfd036c` 32,108 · `@0xfd043c` 57,921 · 셋 다 subject_reject 0. #3 `@0x113e301` 252,133 · #8 `@0xf76165` 17,855(+`@0xf76b73` 1,155) · #41 `@0x10350ed` 51,583 · 거절 0.
  - #81·#83(주체 칸 이동 · 화면 비표시라 값은 못 바꿈): `extra_c057@0xebacb4` 호출 127,790·내 팀 8,793·거절 0 · `@0xebaf70` 1,175·172·0.
  - 호출 0 창 35/227 = 0.7.3 회차와 **같은 35창** · 거절 있는 창도 같은 3개(`extra_n006`·`extra_c030` ×2 — 설계상 일부 호출자만).
- 부가: 같은 세이브가 6/22 메이저 패치(v2026.4.0)를 지났다 — 미출시 68 · 제외 68 → 새 챔피언 0명(밸런스만).
- 원복: mods.json·base.json(언어)·두 cfg = 백업과 동일 · crash·WER 0 · 게임 로그 error·panic 0 · 게임 메뉴로 종료. 1호기에 v0.2.9 는 설치된 채로 둔다.
- ⬜값을 바꾼 뒤의 경기 행동 변화(적용 횟수까지만 봄) · 신규 화이트/다크.

## 5b. 릴리스 (2026-11-25 20:3x · 유저 「확인하고 다 하면 릴리스해」)
- 생성기 = `MIG\\_rel074.py`(원천 `release\\0.7.3` · `_rel073` 사본 + banpick `*_pick_slot.ui` 2개를 소스로 교체 + mod_info 배포본 대조·testzip) · 상세전술 zip = 별도 세션이 19:12 에 생성.

| zip | 크기 | sha256 앞 12 | 비고 |
|---|---|---|---|
| tfm2_level_cap | 100,803B | `0bdf809926c9` | README 0.7.4 |
| tfm2_champion_exclude | 179,986B | `3004a1a4b0fa` | |
| banpick_view_plus | 1,185,655B | `4fbc2cfcd354` | 픽 카드 글꼴 수정 · bvp.i18n 은 옛판 그대로(범위 밖) |
| tfm2_comptest_unlock | 152,960B | `60b7f43d8a61` | |
| tfm2_elemental_serpen | 1,185,023B | `3914e1c9d8bd` | elder_stacks 4 |
| tfm2_champ_pos_lock | 345,478B | `179b7ce12f14` | |
| daram2_viewplus | 4,931,735B | `4496cfafe9d9` | 훈련·시설·티어 교체 |
| tfm2_transfer_fix | 129,134B | `6689d410626e` | 이름 (0.7.4) |
| tfm2_detail_tactics (+`-0.2.9`·`.sha256`) | 252,635B | `f32c2785c86c` | v0.2.9 |
| Spectator_Chat · community_reaction_mod · tfm2_mod_order | — | — | 0.7.3 zip 바이트 그대로 |

- 검증: `_rel074.py` 이상 0(엔트리 수·testzip·PII·BOM·deps `>=0.7.4, <0.7.5`·dll·mod_info·ui = 배포본·i18n = 게임·class_tank/role_tank 17·serpen elder_stacks 4·probe 280B) · deploy-verify DV_PLACEHOLDER
- 구글 드라이브 `G:\\내 드라이브\\TFM2\\latest\\`: DRIVE_PLACEHOLDER
- 안 한 것: 창작마당 통합판(`daram2_view_plus`) 재빌드 · 디시 게시글 · 푸시.

'''
i = t.index('## 6. 교훈')
assert '### 5a' not in t
t = t[:i] + add + t[i:]
open(p, 'w', encoding='utf-8', newline='\n').write(t)
p = R + '_검증_체크리스트_0.7.4.md'
t = open(p, encoding='utf-8').read().rstrip('\n')
t += '''
- **상세전술 v0.2.9**(같은 날 20시 회차): 설치 103 · 거절 새로 생긴 창 0 · #27 세 창 적용 · 저장·재기동 유지 · 한/영 문구 두 줄 · 크래시 0 — `_0.7.4_마이그.md §5a`.
'''
open(p, 'w', encoding='utf-8', newline='\n').write(t)
print([c for c in add if ord(c) < 32 and c not in '\n'])
