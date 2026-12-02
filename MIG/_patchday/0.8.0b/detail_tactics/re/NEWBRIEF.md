# 0.8.0b 상세전술 새 전술 후보 — 창 확정 RE 지침 (2026-12-03)

## 상황
- 상세전술 v0.3.0(게임 0.8.0 베타)이 기존 104전술 이식을 마쳤다(창 236 · `F:\claude\tfm2mods\tfm2_detail_tactics\src\sites.rs` · targets `tools\targets\*_0.8.0.json`).
- 유저 지시(12-03): 「새 전술 후보는 테스트할 준비 해봐」. 이번 일 = 0.8.0 에서 새로 생긴 AI 판단 상수를 **전술로 열 수 있게 창을 확정**하는 것. 실제 넣을지·이름은 시험 뒤 유저가 정한다.
- 후보 출처 = 창 판정 6묶음 `re\G1~G6.md`·`.json` 의 「새 전술 후보」(자리·주체 후보까지 일부 잡힘) + 종합 `F:\claude\tfm2\.claude\worktrees\counterparty-swap-mechanics-341dd8\mods_report\_0.8.0b_AI변경점_종합.md` §6 + 함수별 근거 `F:\claude\tfm2mods\MIG\_patchday\0.8.0b\aiwide\W*.md`·`U*.md`.
- **선례(형식·검증 방법 그대로 따른다)**: 0.7.2 회차 새 전술 4개 = `F:\claude\tfm2mods\MIG\_patchday\0.7.2\detail_tactics\re\NEW4.md`·`NEW4.json`(맨 위 요약표 · 전술별 근거 · sites 스키마 · calc rust/port). 먼저 읽어라.
- 0.7.4→0.8.0b 공통: Player 칸 athlete `+0x870` · team `+0x880` · position `+0x910` · 엔티티 HP/최대HP `+0x6f0/+0x6a8` · 캐시 `+0x210/+0x260`.

## 후보 (배정은 프롬프트에서 · 번호로 부른다)
| # | 가칭 | 자리(후보) | 기본값 | 주체 후보·막힌 곳 | 출처 |
|---|---|---|---|---|---|
| N1 | 매복 최소 체력 | 핸들러 `0xfb9191`(매복 시작) · `0x1246ddf`(64)·`0x1246ea6`(32)(유지) `cmp rax,0x29` | 41% | 핸들러 `mem:rbp:0x32f0`(팀 `0x3298`) · 1246ca0 `reg:r9`(팀 `reg:r13`) | G4·G3 |
| N2 | 매복 같은 라인 재시도 | `0xfc003e` `lea rax,[rax+rax*4]; cmp rcx,rax; jbe` | 10초 | `mem:rbp:0x32f0` · C008(`same_lane_gank_retry_seconds`)과 같은 꼴 | G4 |
| N3 | 매복 발각 응전 대상 최소 체력 | 새 함수 `0x1106900` @`0x1106a7b`/`0x1106a8c` `cmp rax,0x28` | 40% | **미확정** — 호출자 ret `0x12488a9`(`0x1247a00`) 프레임에서 Player 회수 | G4 |
| N4 | 리젠 빈틈 갱 켜는 점수 | `0x1079685` `cmp r12d,0x1e; jge` | 30 | `mem:rbp:0x530`(1079340 인자5) | G4·G5 |
| N5 | 리젠 빈틈 갱 점수 하한 | `0x10797d4` `cmp r12d,-0x28; jl` | −40 | 같음 | G4·G5 |
| N6 | 경제 우위 배율 상한 | `0x114c926` `cmp rax,0x578; mov ecx,0x578` | 1400‰ | Caller(0x78 · ret `0x1121e59`→`stack:0x168`) · 나머지 호출처 `111e76b`·`11140b8`·`1126d98`·`1130e2d` 프레임 계산 필요 · team `reg:r15` | G6 |
| N7 | 경제 우위 배율 기울기 | `0x114c8fb` `imul rax,r8,0x5dc` | 1500 | N6 과 같음 | G6 |
| N8 | 오브젝트 판단 경제 배율 켜기 | `0x1121e38` `cmp qword [rsp+0x40],4` | 4(끄려면 14+) | `stack:0xe8` | G6 |
| N9 | 수리 귀환 해제 반경 | `0xfd92a6`·`0xfd92da` `movabs …0xe8d51f221/…220` · 사본 `0xfd5bb0` @`fd5d3d`·`fd5d6b` | 250000 | `mem:rbp:0xbe0` · 사본 주체 미확정 | G3 |
| N10 | 공성 기지 근접 반경 | `0x11207e2` `movabs r9,0xe8d51f221` | 250000 | Caller(0x48 · ret `0x11bef58`→`stack:0x38` · ret `0xfb6105`→`mem:rbp:0x32f0`) | G6 |
| N11 | 라인 압박 기준 거리 | `0x11ec4ab` `movabs rcx,0x1e2cef021`(라인 방어 자리잡기) · `0xf8a33a` `movabs rdx,0x1e2cef020`(라인 레코드 · 팀 단위 · Player 없음) | 90000 | `mem:rbp:0x740` / 두 번째는 주체 설계 필요 | G3 |
| N12 | 라인 대기 비챔피언 공격 여유 | `0x1178fdb` `add r8,0x1f40` | 8000 | Caller(0x48 · ret `0x119b6a5`·`0x119b768` → `stack:0x80`) 추정 · **호출처 18곳 공용 — 반드시 호출자로 거른다** | G3 |
| N13 | 포탑 막타 안전 체력 여유 | `0x117be0e` `shr rax,2` 와 같은 꼴(넥서스 공격·라인 방어·막판 30초 공용 — U2 2a·2e·2f·2g) | 최대HP/4 | ⚠`0x117be0e` 는 이미 #48(`basic_trade_hp_divisor`) 사본 창으로 쓰임 — **겹침 금지**: 같은 판단의 다른 자리가 있는지, 아니면 #48 로 충분한지 판정 | G1 |
| N14 | 끝내기 엔진 공격자 반경 | `0x11a6038` `movabs rax,0x53d1be5f81; cmp r8,rax; jb` | 600000 | **미확정**(11a5f50 ← 1174af0 ← 1165250) | G1 |
| N15 | 자기 대상 기술: 적 광역 가치 상한 | `0xf75a2f`(사본 `0xf761bf`·`0xf761d6`) `cmp rax,0xa0; mov edi,0xa0; cmovl` | 160 | `mem:rbp:0x510` | G1 |
| N16 | 자기 대상 기술: 둔화 해제 가치 상한 | `0xf73905` `cmp edx,0x3c; mov eax,0x3c; cmovl` | 60 | `mem:rbp:0x510` | G1 |
| N17 | 대역행 거부 감점 | `0xf75bad` `mov rax,-100000` | −100000 | `mem:rbp:0x510` | G1 |
| N18 | 마무리 여유 최소(TPS) 문턱 | `0x11bef15` `cmp rdi,0xa; cmovb`(사본 3곳 같은 꼴) | 10 | `reg:rsi` | G5 |
| N19 | 귀환 채널 보호 | `0x11fb7cf` `cmp byte [rcx+0x250],1; jne`(rel32) | 켬 | `reg:rdi` · 토글형(값 1→2 면 끔) | G5 |

(제외: G5 「캠프 복귀 여유」(덧셈 항 추가형 · 창 시점 주체 없음) · #41 등 「빠진 사본 잇기」 — 별건.)

## 할 일 — 배정 후보마다
1. **자리 확정**: 후보 rva 의 명령·뜻을 0.8.0b 기계어로 확인(IDA 덤프 `F:\claude\tfm2\_tmp\ida_080b\raw\<rva>.c` + capstone). 같은 판단의 **사본**(인라인·32/64비트 갈래)을 전수로 찾는다. 창 규칙 = 0.7.4 창과 같음(≥5B · E9 rel32 · call/ret/RIP 상대 없음 · 창 안 분기 유입 없음 · 기존 236창과 겹침 없음 — 검사는 `F:\claude\tfm2mods\tfm2_detail_tactics\tools\gen_extras.py` 의 `build_site` 를 그대로 불러 쓴다).
2. **주체 Src·team_chk 확정**: 창 시점에 판단 대상 Player 가 어디 있는지 flow 로 확정(도구 `F:\claude\tfm2mods\MIG\_patchday\0.8.0b\detail_tactics\re\tools\flow.py new <fs> <fe> <rva>` · `..\widen\fl.py` · `pro.py` · `slotw.py`). 팀 단위 판단(Player 없음)이면 그렇게 적고 **Team scope 설계안**(팀 번호를 어디서 읽어 내 팀만 바꿀지)을 낸다. 확정 못 하면 UNSURE 로 남기고 무엇이 막는지 적는다(추측 금지).
3. **값 설계**: 0.7.2 NEW4 처럼 **v=100 이 원본**인 백분율 스케일을 기본으로(거리면 R×v/100 의 제곱 꼴까지 원본과 비트 같게 · 예: `(R+1)²` vs `R²+1` 함정 — NEW4 §1). 토글형은 Map. low/high/min/max·tab·scope 제안.
4. **calc 콜백**: 필요한 Rust 콜백 본문(`rust`)과 등가 검사기용 파이썬(`port`)을 NEW4 형식으로. 콜백 이름은 기존 `extra_*.rs`·`verified_candidates.rs` 의 함수와 겹치지 않게(grep).
5. **기본값 등가**: `F:\claude\tfm2mods\tfm2_detail_tactics\tools\verify_default_equiv.py` 의 `relocated()`·Unicorn 하네스를 불러, 창마다 무작위 표본(≥100)으로 원본 경로 ↔ 동적 경로(기본값)의 레지스터·플래그·출구가 같은지 확인. 결과 수를 적는다.
6. **뜻·효과 한두 문장**(게임 아는 사람용 쉬운 말): 값을 올리면/내리면 AI 가 어떻게 달라지나. 근거 줄(aiwide W/U · 디컴 줄).

## 규칙
- 읽기 전용: targets·src·sites.rs·매니페스트 수정 금지 · 게임 실행 금지. 쓰는 파일 = 결과 2개 + 스크래치 `C:\Users\jungs\AppData\Local\Temp\claude\80629c358b0eb6b3\be02832a-9fd8-48e1-8a59-d781acfc0bc8\scratchpad\dt080\<묶음>\` 만.
- 모든 주장에 근거(rva + 명령 인용 / 디컴 줄 / 원문 줄). 같은 가설 2번 실패하면 UNSURE 로 두고 넘어간다.
- 역슬래시 든 텍스트를 Bash heredoc 으로 쓰지 말 것(Write 도구 · 파이썬은 `chr(92)`/`os.path.join`). `python -X utf8` 사용(`-I` 금지).

## 결과 파일 (Write 도구 · BOM 없는 UTF-8)
- `F:\claude\tfm2mods\MIG\_patchday\0.8.0b\detail_tactics\re\<묶음>.md` — 맨 위 요약표(후보·창 수·주체·기본값 등가·권고/막힌 곳) + 후보별 근거.
- `...\re\<묶음>.json` — NEW4.json 과 같은 스키마: `{"game_version":"0.8.0","exe_sha256":"…","note":"…","tactics":[{id, audit_id:"", name:"", desc:"", tab, scope, kind, default, low, high, min, max, pos_mask, sites:[{rva, win_hex, first_len, first_asm, src, team_chk, dynamic_hex, tf, function, notes}], calc:[{fn, file, rust, port}], "status":"READY|UNSURE", "meaning":"쉬운 말", "blocked":"UNSURE 면 무엇이"}]}`. id 는 가칭 영문 snake_case.
- JSON 은 쓴 뒤 파싱 확인.

## 최종 응답
요약표(후보·READY/UNSURE·창 수·등가 결과) + 막힌 것 + 메인이 알아야 할 것 3~5줄. 한국어.
