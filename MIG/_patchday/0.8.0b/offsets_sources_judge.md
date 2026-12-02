# 0.8.0b `offsets.py sources` 잔여 36곳 판정 (2026-12-03)

재료: 구 `F:\claude\tfm2\tfm2_0.7.4\TeamfightManager2.exe` ↔ 신 `F:\claude\tfm2\tfm2_0.8.0b\TeamfightManager2.exe` (capstone · `MIG\aidiff.Img`) + 각 모드 `mods_report\<MOD>\RE\2026-12-02_0.8.0b-재핀판정.md`.
입력: `offsets_sources.log` (도구는 「여러 함수에서 같은 (구,신) 쌍 관측」만 보고 지목 → 다른 구조체의 같은 수를 많이 잡는다).

**결론: 36곳 = 오탐 34 · 진짜지만 죽은 경로라 안 고침 2 · 판정 불가 0.**
**곁가지로 진짜 1건 수정**: `tfm2_ingame_lab\src\native_replay.rs:111` 앱 씬 태그 InGame **6 → 7** (지목된 110행 `state+0x68` 바로 다음 줄 · 같은 필드를 ui_kit 은 이미 7 로 고쳐 둠).

지목 근거로 쓰인 함수쌍이 뜻하는 구조체(전부 이 36곳과 다른 구조체):
- KEYRES 구 0x238b840 → 신 0x2f1d7a0: `lea rcx,[rdx+0x50]`·`mov rdx,[rdx+0x58]`·`mov r8,[rax+0x60]` → `[rdx+0xf0]`·`[rdx+0xf8]`·`[r8+0x100]` = 스킨 키를 읽는 **뷰 엔티티**(serpen G1: 「소스 미사용」).
- DMGA·ADD_ENTITY 0x68→0xc8 = **엔티티 kind**. SERPEN·TOWER_UPDATE 0x70→0xe8 = 엔티티 앞대역. MOBATICK 0xa0→0x110·0x8b0→0x920 = 엔티티/World. RENDER_STEP·DRAW_UPDATE 0x238→0x278·0x168→0x1a8 = game_view.

| # | 모드 · 파일:줄 | 지목(구→신) | 소스가 읽는 것 | 판정 | 근거(신 exe RVA · 명령 / 구 대조) |
|---|---|---|---|---|---|
| 1 | comptest `tfm2_comptest_unlock.rs:1142` | 0x68→0xc8 | `PKT_SEED_OFF` 커맨드 패킷 안 seed | 오탐 | RUN 0x280e6dc `mov r8d,0x748`→alloc→0x280e700 `movups [rax+0x68],xmm0`(seed=[rbp+0x1f10]=rdx) · 구 0x208fe70 같은 명령 |
| 2 | comptest `:1917` | 0x58→0xf8 | `cd6()` 진단 해시 **길이** `fnv1a(rc+0xa948, 0x58)` | 오탐(길이 인자) | 오프셋이 아니라 길이. rc 내부 기준점(0xa948 등)은 ClientData 재배치로 구값이지만 [rply3]/[liveb] 진단 로그 n<8 전용 · `fnv1a` 가 readable 가드(G1 의도적 유지) |
| 3 | comptest `:2074` | 0x248→0x2b8 | `cd_probe` 해시 길이 `fnv1a(rc+0xd9f8, 0x248)` | 오탐(길이 인자) | `CD_PROBE_ON=false`(1379행) 진단 전용 |
| 4 | comptest `:2084` | 0x60→0x100 | `cd_probe` `deep_fp(rc+0xa948, 0x60)` 길이 | 오탐(길이 인자) | 같은 `cd_probe`(OFF) |
| 5 | comptest `:2272` | 0x238→0x278 | `runner_of` node+0x238 러너 vtable | 오탐 | RPLY3 신 0x2813ce5 `mov rcx,[rdx+0x230]` · 0x2813cec `mov rax,[rdx+0x238]` = 구 0x20950dd/0x20950e4 동일 |
| 6 | comptest `:2273` | 0x238→0x278 | 〃 | 오탐 | 〃 |
| 7 | comptest `:2987` | 0x50→0xf0 | `RCH_OFF` 러너 결과채널 | 오탐 | ARRIVE 신 0x2821ae2 `cmp dword [r15+0x50],-1` · 0x2821af4 `lea rcx,[r14+0x50]` = 구 0x20a6bc0/0x20a6bcf 동일 |
| 8 | comptest `:3954` | 0x8b0→0x920 | oracle_detour A2 주입: 엔티티 e+0x8b0(position)·+0x218 | **진짜 구값 · 죽은 경로 → 안 고침** | `oracle_detour` 는 `install_oracle_probe()`(4355행 `SIM_PROBE_ON=false`)로만 설치 · `A2_WRITE_ON` 은 false 선언뿐(store 0곳). 게다가 base=`engine+0x840`·stride 0x8d0 이 0.6.3 이전 값(0.7.4 에서도 이미 W_PLAYER_DENSE=0x850·원소=Box 포인터) → 필드 하나만 고치는 건 무의미. 신 Player 는 0x820→0x880·0x8b0→0x910(ORACLE 0x1feba80 쌍 · G1 §2) |
| 9 | comptest `:3956` | 0x8b0→0x920 | 〃 | **진짜 구값 · 죽은 경로 → 안 고침** | 〃 |
| 10 | comptest `ui_inject.rs:228` | 0x50→0xf0 | NodeTemplate 자식 Vec ptr | 오탐 | 노드 생성자 PARSER 구 0x1fedb0 ↔ 신 0x1f0020: 명령 742=742 · 니모닉 차이 0 · 메모리 변위 차이는 TLS 2곳(`[rax+0x21978]`→`[rax+0x23530]`)뿐 ⟹ 노드 레이아웃(cap +0x48/ptr +0x50/len +0x58 · NT_SIZE 0x90) 불변 |
| 11 | comptest `ui_inject.rs:229` | 0x58→0xf8 | 자식 Vec len | 오탐 | 〃 |
| 12 | comptest `ui_inject.rs:250` | 0x50→0xf0 | 〃 ptr | 오탐 | 〃 |
| 13 | comptest `ui_inject.rs:251` | 0x58→0xf8 | 〃 len | 오탐 | 〃 |
| 14 | comptest `ui_inject.rs:259` | 0x50→0xf0 | 〃 ptr 쓰기 | 오탐 | 〃 |
| 15 | comptest `ui_inject.rs:261` | 0x58→0xf8 | 〃 len 쓰기 | 오탐 | 〃 |
| 16 | serpen `lib.rs:108` | 0x58→0xf8 | `TMPL_STAT_OFF = O_SERPEN_TEMPLATE(0x108) + 0x58` 템플릿 안 스탯블록 | 오탐(KEYRES 쌍 무관) | 템플릿 기준 상대값. 템플릿 0x120 그대로: MOBATICK 0x1ba7bc8 `mov r8d,0x120` alloc+memcpy · 박스 vtable 0x47abbd0 `[0,0x120,8,…]` = 구 0x4221b50 같은 꼴 · 템플릿 Debug 슬롯 구 0x1c05f00 ↔ 신 0x1b89320 바이트 동형. ⚠스탯블록 안 배치를 직접 읽는 함수 대조는 못 함(G1 「추정」 그대로) |
| 17 | serpen `lib.rs:406` | 0x818→0x878 | `W_CHAMP_SLOTS` | 오탐(이미 0.8.0b 값) | MOBATICK 0x1ba3514 `mov rdx,[rdx+0x818]` · 0x1ba3504 `cmp r15,[r9+0x820]`(len) |
| 18 | serpen `lib.rs:717` | 0x50→0xf0 | NodeTemplate 자식 Vec ptr | 오탐 | #10 과 같은 PARSER(UIPARSER 0x1f0020) |
| 19 | serpen `lib.rs:718` | 0x58→0xf8 | 〃 len | 오탐 | 〃 |
| 20 | serpen `lib.rs:741` | 0x50→0xf0 | 〃 | 오탐 | 〃 |
| 21 | serpen `lib.rs:742` | 0x58→0xf8 | 〃 | 오탐 | 〃 |
| 22 | serpen `lib.rs:752` | 0x50→0xf0 | 〃 | 오탐 | 〃 |
| 23 | serpen `lib.rs:754` | 0x58→0xf8 | 〃 | 오탐 | 〃 |
| 24 | serpen `lib.rs:1147` | 0xa0→0x110 | VEH `ctx+0xA0` | 오탐(OS ABI) | Windows x64 `CONTEXT.Rbp`=0xA0(같은 블록 Rsp 0x98 · Rip 0xF8) — 게임 exe 와 무관 |
| 25 | transfer_fix `lib.rs:82` | 0x50→0xf0 | `SLOT_LO` | 오탐(모드 자체 메모리) | 모드가 할당한 통계 페이지 슬롯(0x00~0x50 · 스텁 0x100) — 게임 구조체 아님 |
| 26 | ui_kit `client_db_stable.rs:51` | 0x68→0xc8 | ClientState → scene | 오탐 | stable player_team_id 구현 신 0x3a5f3d7 `mov rcx,[rcx+0x68]`; 0x3a5f3e0 `cmp dword [rcx],7`; `[rcx+0x38]`; `[rcx+0x10]` borrow = 구 0x349e897 같은 +0x68(태그만 6→7 · ui_kit 은 `SCENE_APP_INGAME=7` 로 이미 반영) |
| 27 | ui_kit `draft_scene_stable.rs:18` | 0x168→0x1a8 | `OFF_PICK1` 드래프트 씬 | 오탐 | RVA_UPDATE 구 0x219a6f0 ↔ 신 0x2926c60 씬 변위 빈도 0x168 22=22 · 0xce 14=14 · 0x180 34→35 · 0x198 1=1 (예: 신 0x2927ab3 `mov rsi,[rdi+0x168]`) — 0x1a8 로 옮겨 간 흔적 없음 |
| 28 | ingame_lab `native_replay.rs:110` | 0x68→0xc8 | ClientState → scene | 오탐(+0x68 그대로) — **단 111행 태그 진짜 → 수정** | #26 과 같은 함수: +0x68 그대로 · `cmp dword [rcx],6`→`7`. 111행 `!= 6` → `!= 7` 수정(scene+0x38·borrow+0x10 도 같은 함수로 확인 — G2 가 「미확인」으로 남긴 경로) |
| 29 | ingame_lab `native_replay.rs:113` | 0x50→0xf0 | `range_ok(owner+MATCH_MAP, 0x50)` **길이** | 오탐(길이 인자) | MATCH_MAP 자체는 G2 가 0xf7c8 로 반영 |
| 30 | ingame_lab `native_replay.rs:179` | 0x68→0xc8 | MatchReplayData 버전 String ptr | 오탐 | 복제 신 0x2cfbc70 `mov r15,[rdi+0x68]` = 구 0x2de5cc0 (앞 0x328/0x338·0x350 은 +0x30 이동, 0x18/0x30/0x48/0x68/0x70 은 그대로) |
| 31 | ingame_lab `native_replay.rs:179` | 0x70→0xe8 | 〃 len | 오탐 | 신 0x2cfbc5a `mov rbx,[rdi+0x70]` = 구 0x2de5caa |
| 32 | inhibitor `game.rs:26` | 0x818→0x878 | `W_SLOTS_PTR` | 오탐(이미 0.8.0b 값) | #17 과 같은 근거 |
| 33 | inhibitor `mem.rs:42` | 0xa0→0x110 | VEH `ctx+0xA0` | 오탐(OS ABI) | #24 와 같음 |
| 34 | custom_playoffs `native.rs:94` | 0x70→0xe8 | ClientState → root | 오탐 | UI_STATE_GET 신 0x3a60cfa `mov rdi,[rcx+0x70]` = 구 0x34a04ba · runner_name 신 0x3a5d2b9 `mov rbx,[rdi+0x70]` = 구 0x349d189 |
| 35 | custom_playoffs `native.rs:275` | 0x58→0xf8 | SeedCache 엔트리 보폭 | 오탐 | 신 0x1b2be3c `imul rdx,rdx,0x58`(구 0x17c78d3) · 앞 0x1b2be35 `mov rdi,[rsi+0x16e58]` |
| 36 | custom_playoffs `native.rs:289` | 0x50→0xf0 | 엔트리 season | 오탐 | 신 0x1b2be60 `cmp byte [rdi+r15+0x50],al` · year 0x1b2be59 `[rdi+r15+0x48]`(구 0x17c78f0/0x17c78e9) |

## 수정·빌드
- `F:\claude\tfm2mods\tfm2_ingame_lab\src\native_replay.rs:111-112` `!= 6` → `!= 7` (+ `★0.8.0b` 근거 주석). 영향 = 네이티브 리플레이 목록(R1)의 `database()` — 현재 R1 은 `valid_layout` 가드(복제 호출 소멸)로 꺼져 있어 런타임 변화 없음. 가드가 되살아날 때를 대비한 정정.
- 다시 빌드: 기본판 `F:\cache\igl_080b_basic\release\tfm2_ingame_lab.dll` · 사일러스판 `F:\cache\igl_080b_sylas\release\tfm2_ingame_lab.dll`. `mig_verify check tfm2_ingame_lab --exe 0.8.0b` = PASS 33 / STALE 0.
- 매니페스트 `MIG\manifest\tfm2_ingame_lab.json` offsets 「SDK client scene / database owner」 값 `tag=6` 은 구값 — snap 때 `tag=7` 반영 필요(이 점검에선 매니페스트 안 건드림).
