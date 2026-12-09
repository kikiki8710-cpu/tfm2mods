# REPORT RE 문서 생성: 머리(지시·요약·RVA 밖) + 판정 JSON 원문(가공 없이) — 2026-12-09
import json, os
HERE = os.path.dirname(os.path.abspath(__file__))
PD = os.path.dirname(HERE)
REP = os.path.join('F:' + chr(92), 'claude', 'tfm2', '.claude', 'worktrees', 'counterparty-swap-mechanics-341dd8', 'mods_report')

HEAD = {
'tfm2_comptest_unlock': """지시: 0.8.0 정식 마이그 G1 묶음(메인 세션 BRIEF_MIG.md · 2026-12-09) — tfm2_comptest_unlock 66 STALE·사람판정 8·CLONE 3·오프셋 이동 9함수 재핀 판정 + RVA 밖 수정.
요약: 엔트리 66건 전부 판정(미판정 0). 엔진값 그대로 58 · 정정 8(DRIVE·DRIVE_RESUME·:110·:147·:137·CT_REGION_HI·CT_CLIENT_LO·RUNNER_VT).
★DRIVE_RESUME 는 정렬값 0xc2a0a8 도 오답 — 신에서 스틸 2명령 뒤에 `mov [rbp+0x17fa0],-1` 이 새로 끼어 DRIVE+0x13(0xc2a09d) 이 정답.
RVA 밖 = DRIVE_ORIG 19B·shim 3줄(프레임 0x181d8→0x18298) · ★CMD_STRIDE 0x1e90→0x1ea0(즉값 — disp 비교로는 안 보임) · G_SEED/TICK/SCORE0/1 +0x18.
불변 확인: PLAYER_STRIDE 0x1a8(RPLY3 `mov rbx,[rax+0x38]; imul rcx,n,0x1a8`) · 러너 0x23b0/0x23a8/0x23a2/0x239c · OUT 0x748 · CTX 0x1e10 · G_OFF 0x1b40 · LIVE_SEED 0x2e8 · PAGE_SIG·TAKE_SIG.
check PASS 68/0 · 빌드 0.6.1 352,256B SHA256 1ABDE037…BFBB0 · 인게임 미검증.

## 1. RVA 밖 수정 (src_080.py 바이트 치환 · 각 1회 assert · 줄바꿈 보존)
| 상수 | 0.8.0b | 0.8.0 | 근거(신 exe 실측) |
|---|---|---|---|
| DRIVE_ORIG 앞 11B | `48 c7 85 c8 6d 01 00 ff…` | `48 c7 85 10 6e 01 00 ff…` | 0xc2a08a 19B = `48c785106e0100ffffffff 48c74520ffffffff` · 프레임 `mov eax,0x18298` |
| DRIVE_ORIG 뒤 8B | `48 c7 45 18 ff…` | `48 c7 45 20 ff…` | 같은 19B |
| shim p4 | `mov r8,[rbp+0x181d0]` | `mov r8,[rbp+0x18290]` | frame−8 규칙 · 구 0x181d0 은 신에서 `movaps [rbp+0x181d0],xmm7` 저장칸 |
| shim 스틸 1 | `[rbp+0x16dc8]` | `[rbp+0x16e10]` | 19B 와 동일 |
| shim 스틸 2 | `[rbp+0x18]` | `[rbp+0x20]` | 19B 와 동일 |
| CMD_STRIDE | 0x1e90 | 0x1ea0 | RUN·CSEND `imul`/`mov r8d` · 전역 imul 0x1e90 434→0 · 0x1ea0 0→447 |
| G_SEED/G_TICK/G_SCORE0/G_SCORE1 | 0x143c8/d0/d8/e0 | 0x143e0/e8/f0/f8 | World 고대역 +0x18(MOBATICK `[+0x143e8]` 16=16 · KILLS +0x18 · serpen 과 같은 이동) |
- DRIVE 신 진입부: `+6a mov [rbp+0x16e10],-1` · `+75 mov [rbp+0x20],-1` · `+7d mov [rbp+0x17fa0],-1`(신규) · `+88 mov [rbp+0x478],-1`. RESUME 을 정렬값(+0x88)으로 두면 +0x7d 초기화를 건너뛴다.
- dll 바이트 확인: `4c8b8590820100`(mov r8,[rbp+0x18290]) 1곳 · `48c785106e0100ffffffff` 2곳(shim+DRIVE_ORIG) · 구 `4c8b85d0810100` 0곳.
- 불변(소스 수정 없음): CMD_TAG …18 · OUT_SZ 0x748 · R_STATE 0x23a8 · 0x23a2/0x239c · CD_RC_OFF 0x2360 · LIVE_SEED_OFF 0x2e8 · 러너 0x23b0 · CTX_SZ 0x1e10 · ARRIVE 0x3d40/0x3cc0 · PAGE_SIG · TAKE_SIG · G_OFF 0x1b40 · E_SEED 0xa8 · E_BLUEWIN 0xd9 · ENTRY 0xe0(HPUSH imul 0xe0) · PLAYER_STRIDE 0x1a8.
- 게임 쪽 이동이지만 live 소스 미사용: ClientData(rc) +0xe8(0xef30→0xf018 · 0xfc84→0xfd6c · 0xa520→0xa608 · 0x2a88→0x2b68) · 챔피언 블록 0x7aa8→0x7ab0(SNAP_ON/RPLY2_ON=false 경로) · 스태미나 필드 0x768→0x618(no_stamina_cost 사이트 재핀으로 흡수).
- 0.8.0b 미해결 4(A15E20·SRV·CT_CLIENT_HI 죽은 상수 · ITEMCONV 인라인화) = 결론 승계(comptest_items.cfg 아이템 지정 기능은 계속 꺼짐).
- 패치노트 §2a: 구성 테스트 직접 항목 없음. SDK = mod-api-stable 차이가 감독(Manager*) API 추가뿐이고 이 모드는 StableClient·StableServerCtx·SceneKind·SettingTarget 만 씀 → 영향 없음. 게임 버전 게이트 없음(host.game_version() 은 로그용).

## 2. 판정 원문 (judge_G1_comptest.json 그대로)
""",
'tfm2_elemental_serpen': """지시: 0.8.0 정식 마이그 G1 묶음(메인 세션 BRIEF_MIG.md · 2026-12-09) — tfm2_elemental_serpen 18 STALE·사람판정 6·CLONE 1·SPAWN_HOOKS/MOBATICK 엔진 FAIL·LAUNCHER_RET_A~D 재핀 판정 + RVA 밖 수정. MOBATICK 은 G4(inhibitor·cannon_minion)와 독립 판정.
요약: 엔트리 18건 전부 판정(미판정 0). 엔진값 그대로 12 · 정정 6(RET_A·RET_B·RET_C·RET_D·SPAWN_HOOKS[0]·MOBATICK).
★RET_C 는 엔진(0x27624b9)·정렬(0x2764ae0) 둘 다 오답 → 공용 헬퍼 0x2761cc0 안 유일 LAUNCHER 콜 0x27662a1+5 = 0x27662a6. RET_D 엔진 오답 → 0x23f4d9e.
★MOBATICK 0x1ba2ab0→0x1c0da30 HIGH: 유일 문자열 \"game_core::simulation::game\" LEA + vtable 2벌 앞뒤 7슬롯 GM 7/7 + callee 240/240.
RVA 밖 = VIEW_TICK_REL 0x2d0→0x2e8 · SEED/SIM_TICK/CAMP×2/KILLS×4 +0x18 · P_TEAM/P_CHAMP_TAG/P_CHAMP_KEY +0xc0. check PASS 18/0 · 빌드 0.6.2 509,952B SHA256 A57591FE…66DE0 · 인게임 미검증.

## 1. RVA 밖 수정 (src_080.py 바이트 치환)
| 상수 | 0.8.0b | 0.8.0 | 근거(신 exe 실측) |
|---|---|---|---|
| SEED_OFF | 0x143c8 | 0x143e0 | World 고대역 +0x18 |
| SIM_TICK_OFF | 0x143d0 | 0x143e8 | MOBATICK `[+0x143e8]` 16 = 구 `[+0x143d0]` 16 · 신에 구 값 0 |
| CAMP_SPAWN_TICK / CAMP_WAVE_IDX | 0x149b0/0x149b8 | 0x149c8/0x149d0 | World init 0x1b1ba10→0x1b90620 · MOBATICK `mov r11,[r14+0x149c8]` |
| KILLS_BLUE / RED | 0x14a30/0x14a38 | 0x14a48/0x14a50 | `inc qword [r9+rcx*8+0x14a48]` · `mov r12d,[r14+0x14a48]; sub r12d,[r14+0x14a50]` |
| KILLS_PTR / LEN | 0x14a00/0x14a08 | 0x14a18/0x14a20 | `mov rax,[rdx+0x14a18]` · `mov rsi,[r9+0x14a20]; cmp rsi,[r9+0x14a10]` |
| P_TEAM / P_CHAMP_TAG / P_CHAMP_KEY | 0x880/0x918/0x920 | 0x940/0x9d8/0x9e0 | Player Δ+0xc0 · MOBATICK 0x918 16 → 0x9d8 16 · DMGB·ORACLE 같은 이동 |
| VIEW_TICK_REL | 0x2d0 | 0x2e8 | RENDER_STEP 0xd2f130 played_tick `[rbx+0x2e8]` 6곳(구 `[rsi+0x2d0]` 6곳) |
- 불변: 엔티티 0xc8/0x640/0x6f0/0x6a8/0x738/0x108/0x2a8/0x2b0/0x208 · CHAMP_STRIDE 0x788(imul 47=47) · W_CHAMP_DENSE 0x800 · SLOTS 0x818 · W_PLAYER_DENSE 0x920 · P_CHAMP_NAME 0x300/0x308 · provider 0x1b40 · 프롤로그 12B 전부 · DMGB 13인자.
- ★G3(ui_kit) 몫 알림: client_db `OFF_GAME_VIEW` 0xa40 은 그대로(게임 `cmp dword [rax+0xa58],-1`·`lea rcx,[rax+0xa58]` 0xe28910→0xba63c0 같은 자리). `OFF_REPLAY_PLAYED` = GAME_VIEW + VIEW_TICK_REL 항등이면 0xd10→0xd28(추정 MED — 직접 쓰기 명령 미확인). serpen 은 렌더스텝 정밀값(PLAYED_SRC 8) 우선 가드가 있어 틀려도 폴백만 영향.
- 패치노트 §2a: 세르펜 직접 항목 없음. 「매치 엔진 AI 변경」은 세르펜 처치 판정·스폰 경로와 무관(스폰 클로저 Location 줄 +155·열 동일). SDK = Manager* API 추가뿐 · 이 모드는 declare_stable_mod·LogLevel·SceneKind·client_db 만 → 영향 없음. 게임 버전 게이트 없음.

## 2. 판정 원문 (judge_G1_serpen.json 그대로)
""",
}
SRC = {'tfm2_comptest_unlock': 'judge_G1_comptest.json', 'tfm2_elemental_serpen': 'judge_G1_serpen.json'}
for mod, head in HEAD.items():
    raw = open(os.path.join(PD, SRC[mod]), encoding='utf-8').read()
    body = head + '```json\n' + raw.rstrip('\n') + '\n```\n'
    p = os.path.join(REP, mod, 'RE', '2026-12-09_0.8.0-재핀판정.md')
    open(p, 'w', encoding='utf-8', newline='\n').write(body)
    bad = [c for c in body if ord(c) < 32 and c not in '\n\t']
    print(p, len(body.encode('utf-8')), 'ctrl', len(bad))
