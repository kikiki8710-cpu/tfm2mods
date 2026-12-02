# NEW_B — 상세전술 0.8.0b 새 전술 후보 N10~N19 창 확정 (2026-12-03)

대상 exe = `F:\claude\tfm2\tfm2_0.8.0b\TeamfightManager2.exe`(SHA256 `2EAC6113…5DA3` = 현행 `sites.rs`). 기계판 = `NEW_B.json`(NEW4.json 스키마 + 후보 번호 `candidate` · N14 `alt_variant`).
검사 도구(읽기 전용) = 스크래치 `C:\Users\jungs\AppData\Local\Temp\claude\80629c358b0eb6b3\be02832a-9fd8-48e1-8a59-d781acfc0bc8\scratchpad\dt080\NEW_B\newb.py`(창 바이트를 exe 에서 직접 읽어 JSON 생성) · `finalize.py` · `imm.py`(movabs 즉치 전수) · `b250.py`·`dscan.py`(토글 off 값 근거).

## 요약

| # | id(가칭) | 판정 | 창 | 주체 Src / team_chk | 기본값 등가(200표본) | 권고·막힌 곳 |
|---|---|---|---|---|---|---|
| N10 | `siege_base_front_radius` | READY | 2 (`0x11207e2` 25만 · `0x1120907` 60만) | Caller `0x48`: ret `0x11bef58`→`stack:0x38` · ret `0xfb6105`→`mem:rbp:0x32f0` / Caller: `reg:r12` · `mem:rbp:0x3298` | 2/2 일치 | 60만 갈래(표지 없음)도 같은 판단의 다른 갈래라 함께 넣음 |
| N11 | `lane_pressure_wait_radius` | READY | 3 (`0x11ec4ab` · `0xf87ea1` · `0xf8a33a`) | `mem:rbp:0x740`/`0x698` · `mem:rbp:0xf0`/`0x198` · f8a250 = Caller `0x48` 5갈래(꼬리호출 2 포함) / `reg:r14` | 3/3 | 「팀 단위」 f8a250 도 **부르는 쪽 Player** 가 모든 반환 갈래에서 회수됨 → Player 범위 가능 |
| N12 | `lane_wait_minion_attack_margin` | READY | 1 (`0x1178fdb`) | Caller `0x48`: ret `0x119b6a5`·`0x119b768` → `stack:0x80` / 없음 | 1/1 | **호출처 18곳 중 2곳(line_wait retain)만** case — 나머지 16곳은 반환주소 불일치로 원본 |
| N13 | `tower_lasthit_safe_hp_margin` | READY | 1 (`0x117be07`) | Caller `0x1b8`: ret `0x117d6e8`→(2단 Caller `0x1f8` 3갈래) · ret `0x107e8c8`→`stack:0x1b0` / 없음 | 1/1 | **#48 창(`0x117be0e`)과 겹치지 않는 방법 = 바로 앞 `mov rax,[rcx+0x6a8]`(최대HP 읽기)** · #48 은 ret `117f096` 만 → 두 전술이 갈래로 나뉨 |
| N14 | `finish_engine_attacker_radius` | READY | 1 (`0x11a6038`) (+alt 1 `0x1175bc0`) | `stack:0x20`(클로저+0x20 = 1174af0 A2) / `stackmem:0x90:0x140` | 1/1 (+alt 1/1) | 주체 확정. 가담자 목록의 이후 쓰임은 추정 |
| N15 | `self_skill_enemy_area_cap` | READY | 3 (`0xf75a2f` · `0xf761bf` · `0xf761d6`) | `mem:rbp:0x510` / 없음 | 3/3 | cmp+mov 두 칸을 한 창에서 같은 값으로 |
| N16 | `self_skill_slow_cleanse_cap` | READY | 1 (`0xf73905`) | `mem:rbp:0x510` | 1/1 | 32비트 비교 |
| N17 | `rewind_refuse_penalty` | READY | 1 (`0xf75bad`) | `mem:rbp:0x510` | 1/1 | ★원본 값은 **−99999**(`0xfffffffffffe7961`) — 문서의 −100000 은 반올림 |
| N18 | `finish_race_min_margin_gate` | READY | 4 (`0x11bef15` · `0xfb609d` · `0xfd5c91` · `0xfd91ed`) | `reg:rsi`/`reg:r12` · `mem:rbp:0x32f0`/`0x3298` · `reg:rdi`/없음 · `mem:rbp:0xbe0`/`0xbb8` | 4/4 | 값이 아니라 **토글**(문턱 10 → 끔 127). AI 버전 V=13 고정이라 값형은 무의미 |
| N19 | `recall_channel_guard` | READY | 3 (`0x11fb7cf` · `0x11fd444` · `0x12029b9`) | `reg:rdi`/`reg:rbx` · `reg:r9` · `reg:rdi` | 3/3 | 토글. W6 ⑥-B 의 사본 3곳 전부 |

- 창 **20개**(+alt 1) 전부 `gen_extras.build_site` 통과(≥5B · call/ret/RIP 상대 없음 · 함수 안 직접 분기·점프표 유입 없음) + `.text` rel32 우연 유입 0 + 기존 236창·묶음 안 겹침 0 + Caller 반환주소 전부 「그 함수를 부르는 call 다음」(꼬리호출 2갈래는 `fd1c00` 의 `jmp f8a250`@`fd1d43` 까지 확인).
- 기본값 등가: `verify_default_equiv.py` 의 `relocated()`·Unicorn 하네스(같은 메모리 패턴·`[rsp-0x10]` 값 슬롯)로 창마다 200표본 — **16레지스터·플래그·출구·메모리쓰기 21/21 일치**. 비기본 값(50·200 / 토글 off)에서 바뀌는 것은 값 레지스터 또는 플래그뿐(음성 대조).
- ★**창 수 상한**: 236 + NEW_B 20 = **256 = `micro.rs CAP`**(alt 넣으면 257). NEW_A(N1~N9)까지 넣으면 **CAP 을 올려야 한다**(승격 쪽 몫 · `micro.rs:21 const CAP:usize=256`).

---

## N10 공성 기지 근접 반경 — `0x1120780`(objective_handlers.rs NEW)

```
1120780 push r14,rsi,rdi,rbx ; sub rsp,0x28            ; 창 rsp = 진입−0x48 → return_off 0x48
1120789 cmp byte [rcx+0xee9],4 ; jne 거짓               ; Nexus 목표
112079b cmp byte [rsp+0x78],0 ; je 11208a4              ; A6 플래그
11207a6 cmp byte [rcx+0xee6],0 ; je 거짓                 ; siege_kind ≠ 0
11207b3 rcx = 1−[r8+0x880](적팀) ; 11207d0 r8 ← 내 챔프 y (Player 소실)
11207e2 movabs r9,0xe8d51f221                           ; ▶창1 250001² — 적 넥서스(112082c cmp rdi,r9; jb 참) · 남은 넥서스 포탑 루프(112089d cmp r14,r9; jae 다음) 공용
11208a4~ (플래그 없음) 적 넥서스 거리²
1120907 movabs rax,0x53d1ac1001 ; cmp rcx,rax ; setb al  ; ▶창2 600000²+1
```
- 뜻(W6:123·337 · W1:158): 「Nexus 목표일 때 적 기지 앞에 섰나」. 처리기 `fb6100`(인자 플래그 `mov byte [rsp+0x28],1` 고정 → 창1 만) 참 → `fb6108 jne fb4ff7` = 귀환 결심(`+0x2a14`) 해제. active_recall `11bef53`(플래그 = `!(*r14)`) 참 → ActiveRecall 끝.
- 창1 비교는 E001 과 같은 `거리² < (R+1)²` 꼴 → 값 `(250000×v/100+1)²`. 창2 는 `< R²+1` 꼴 → `(600000×v/100)²+1`. (W6 의 「360000」 은 `0x53d1ac1001 = 600000²+1` 의 오기.)
- 호출처 전수 2 (E8 2 · rip-상대 참조는 그 2곳뿐).
- 주체: 피호출에 Player 없음(r8 덮임) → Caller `0x48`.
  - ret `0x11bef58`(11bed70): 호출 시 `rsi = A4`(`11bed94 mov rsi,r9` · Player = `[r9+0x880]`/`+0x910` 읽음) → 피호출이 push 한 rsi 자리 **`stack:0x38`** / 팀 `r12 = [A4+0x880]`(`11bed83`) — 피호출은 r12 를 안 씀 → **`reg:r12`**.
  - ret `0xfb6105`(처리기 facb00): `fb60f2 mov r8,[rbp+0x32f0]`(A4 · 단일 쓰기 `facb93`) · 피호출은 rbp 를 안 건드림 → **`mem:rbp:0x32f0`** / 팀 **`mem:rbp:0x3298`**(단일 쓰기 `facf0a` · flow `<- [A4+880]`).
```rust
// extra_ops.rs
fn base_front(v:i64,base:u64)->Option<u64> {Some(scale(base,valid(v,25,400)?))}
pub(crate) fn base_front_reach(_: &Frame,v:i64)->Option<u64> {let r=base_front(v,250_000)?+1;Some(r*r)}   // 0x11207e2
pub(crate) fn base_front_reach_far(_: &Frame,v:i64)->Option<u64> {let r=base_front(v,600_000)?;Some(r*r+1)} // 0x1120907
```
PORT: `(250000 * n(v, 25, 400) // 100 + 1) ** 2` · `(600000 * n(v, 25, 400) // 100) ** 2 + 1`
- 사본 판정: 같은 250001² 는 `111f5f0`/`111f730`(E001 넥서스 직행 · 기존) · `fd5bb0`/`fd7970`(N9 · NEW_A) · `1166010`×19 · `1193cd0` 에도 있으나 판단이 다르다(G6 [100]). 이 함수 안 사본은 위 2개뿐.

## N11 라인 압박 기준 거리 — 90001² 전수 4곳(`imm.py`)

| 창 | 함수 | 명령 → 소비 | 주체 / 팀 |
|---|---|---|---|
| `0x11ec4ab` | line_defense `11e9220` | `movabs rcx,0x1e2cef021 ; cmp rax,rcx ; jae 11ec14b` — 상대 선두 유닛(`rsi`)↔대기점 `[world+0x6dc0+라인*0xe0+팀*0x70+0x30/38]` | `mem:rbp:0x740`(A5 · 기존 #78 과 같음) / `mem:rbp:0x698`(`<- [A5+880]`) |
| `0xf87ea1` | lane_ops `f872b0`(처리기 `faf1aa` 가 부름 · f8a250 인라인) | `movabs rax,… ; cmp rcx,rax ; setb al ; test r15b,al` | `mem:rbp:0xf0`(flow `<- A3` · 처리기가 `r8=[rbp+0x32f0]` 로 넘김) / `mem:rbp:0x198`(단일 쓰기 `f872ee`) |
| `0xf8a33a` | lane_ops `f8a250`(팀·라인 술어) | `movabs rdx,0x1e2cef020 ; cmp rcx,rdx ; ja 거짓` | 아래 Caller / **`reg:r14`**(`f8a2ab mov r14,r8` = 넘겨받은 팀 · 모든 호출자가 `[Player+0x880]` 을 넘김) |

- 남은 1곳 `165f9e0`(ai_interface.rs · 반경 안 개수 질의)은 다른 판단 — 제외.
- **f8a250 주체 설계(Team 단위 술어지만 부르는 Player 가 늘 있다)**: 프레임 = push r14,rsi,rdi,rbp,rbx + 0x20 → return_off `0x48` · push 한 r14 = `stack:0x40`, rbp = `stack:0x28`. ⚠창까지 오는 갈래 `f8a2e8→f8a352` 에서 `mov ebp,edx` 로 rbp 가 덮이므로 **호출자 rbp 는 저장 칸으로 읽는다(`stackmem:0x28:…`)**.
  | ret | 경로 | Player |
  |---|---|---|
  | `0xfb6eda` | 처리기 `fb6ed5`(r8=`[rbp+0x3298]`) | `stackmem:0x28:0x32f0` |
  | `0x118bef0` | `118be20` ← 처리기 `fb63f3`(rdx=`[rbp+0x32f0]` · 118be20 은 rbp 불변 · 호출처 1) | `stackmem:0x28:0x32f0` |
  | `0xfd0f28` | assign `fd0ed0`(r14=A4 Player · r8=`[A4+0x880]`) | `stack:0x40` |
  | `0xfcd5f5`·`0xfcdc26` | `fcd000` → `fd1c00` → **꼬리호출 `jmp f8a250`@`fd1d43`**(pop 으로 fcd000 의 rbp 복원) | `stackmem:0x28:0x1500`(fcd000 A5 · fd1c00 에 r8 로 넘긴 값) |
- 값: 셋 다 `(R+1)²` 꼴(`<` 0x…021 / `≤` 0x…020). `R=90000×v/100`.
```rust
// extra_lane.rs
fn lane_press(v:i64)->Option<u64>{if !(25..=400).contains(&v){return None;}let r=90000u64*v as u64/100+1;Some(r*r)}
pub(crate) fn lane_press_reach(_f:&Frame,v:i64)->Option<u64>{lane_press(v)}             // 0x11ec4ab·0xf87ea1
pub(crate) fn lane_press_reach_le(_f:&Frame,v:i64)->Option<u64>{Some(lane_press(v)?-1)}  // 0xf8a33a
```
- 범위: **Player** 권고(세 자리 모두 「어느 선수의 판단 중」에 불림). Team 으로 해도 같은 Src·team_chk 로 된다(그때는 팀 값 하나).
- 뜻 세부(추정 표기): line_defense 는 새 조건(G3 :95 · W3 #7). f8a250 참 → assign `fd0f2a` 그 라인 배정(`bl=4`) · 118be20 `xor al,1`(압박 아니면 …) · 처리기 `fb6edb xor al,1 … and dil,al` — 소비 갈래의 정확한 이름은 미독해.

## N12 라인 대기 비챔피언 공격 여유 — `0x1178db0`(호출 18곳)

```
1178db0 push r15,r14,rsi,rdi,rbx ; sub rsp,0x20      ; return_off 0x48
1178fc3 r14 += [rdi+0x510] ; call [r8+0x2b8] ; 1178fd4 add r14,r15(성장) ; lea r8,[rax+r14]
1178fdb add r8,0x1f40                                ; ▶창 사거리 + 8000
117903d add rcx,r8 … 양쪽 반경(+0x708·+0x4e0 보정) 더해 거리 비교
```
- **호출자 거르기(확정)**: case = `0x119b6a5`·`0x119b768` 둘뿐 → `micro.rs src_depth` 가 반환주소를 못 찾으면 None → 원본. 나머지 16곳(`f465c0`×7 · `faa950` · `1183bc0` · `1213ce0`×7)은 손대지 않는다.
- 두 호출은 `119b5d0`(retain · 호출처 1 = line_wait `10fc140` @`10fc85f`) 의 두 루프. 호출자 `[rsp+0x30]` = 클로저+0x10 = line_wait `rsi = A5`(`10fc84c mov [rbp+0x20],rsi` · flow `rsi <- A5`) = **Player**(line_wait 기존 창 2개도 `Mem(5,0x1c0)`=A5). `119b686 cmp rcx,[rdx+0x880]` 이 같은 칸으로 팀을 본다. 창 rsp + 0x48 + 8 + 0x30 = **`stack:0x80`**.
- 걸러지는 대상: retain 이 `[kind]&~3 == 0xc`(유닛) ∧ 적 ∧ `[+0xc8]≠0xf`(챔피언 아님) 인 원소 중 사거리 밖이면 제거(`119b6a7 je 119b771`).
- `0x1178f4b mov r8d,0x1f40`(평타칸 없음 갈래)은 같은 상수지만 line_wait 가 `10fc831 cmp [rax+0x530],-1; je` 로 미리 걸러 **이 두 호출에서는 도달 불가** → 넣지 않음.
- 동적 = `add r8,[rsp-0x10]`(`4c 03 44 24 f0`) — 콜백은 덧셈 항만 내므로 플래그까지 원본과 같다.
```rust
// extra_lane.rs
pub(crate) fn lane_wait_attack_margin(_f:&Frame,v:i64)->Option<u64>{if !(0..=400).contains(&v){return None;}Some(8000u64*v as u64/100)}
```

## N13 포탑 막타 안전 체력 여유 — #48 과 겹치지 않는 창

- 판단(U2 2a·2b): `117af50` 끝 `HP > 적 포탑 화력 합 + 최대HP/4`.
```
117be02 mov rcx,[rsp+0x60]        ; 내 챔피언(A4)
117be07 mov rax,[rcx+0x6a8]       ; ▶N13 창(7B) 최대HP
117be0e shr rax,2 ; add rax,r8    ; ◀#48 기존 사본 창(7B · case ret 117f096 만)
117be15 cmp [rcx+0x6f0],rax ; seta al
```
- **겹침 없이 넣는 방법 = 최대HP 읽기를 바꾼다**: 동적 `mov rax,[rsp-0x10]`, 콜백 = `[rcx+0x6a8]×v/100` → 뒤 `shr 2` 는 그대로 → 여유 = 최대HP/4×v/100. 유입: `117be08~117be0d` 분기 0 · 창 끝 = #48 창 시작(인접 · 겹침 아님).
- **갈래 분담**: #48 = ret `0x117f096`(117ee50 · 1타 처치 일반 갈래). N13 = 나머지 4 경로. ret `117f096` 은 N13 case 에 없어 원본 → 두 전술이 같은 판단을 이중으로 건드리지 않는다.
  | 경로 | U2 | Player |
  |---|---|---|
  | ret `0x117d6e8`(래퍼 117d680 · sub 0x38 만, 콜리세이브 불변) → 2단 Caller `0x1f8`: ret `0x10fb309` attack_nexus `10f9dc0` | 2e | 호출자 rbp 저장칸(피호출 117af50 이 `mov rbp,rdx` 로 덮음) `stackmem:0x180:0x2a0`(=A5) |
  | 〃 ret `0x11bf6d1` line_defense 제거 술어 `11bf140` | 2f | r8=r14=A4 → 117af50 이 push 한 r14 `stack:0x1a8` |
  | 〃 ret `0x11eccdb` line_defense `11e9220` | 2f | `stackmem:0x180:0x740`(=A5) |
  | ret `0x107e8c8` path_finder `107d4a0` 직접(30초 창) | 2g | r8=r15=A3 → push 한 r15 `stack:0x1b0` |
  - 2단 오프셋: 117af50 진입 = 창+0x1b8 · 117d680 진입 = +0x38+8 → **창+0x1f8**. push 자리(진입−): r15 −8=`+0x1b0` · r14 `+0x1a8` · rbp `+0x180`. `parse_src`·`micro.rs src_depth` 모두 2단까지 허용.
  - `117d680` 호출처 = 3(E8 3 · `0x11927f6` 은 바이트 우연). `117af50` 호출처 = 3(`117d6e3`·`117f091`·`107e8c3`).
- team_chk 없음(117af50 창 시점 rsi 는 이미 덮임 — flow `rsi <- [A2+0]`). Player 의 team/pos 는 dispatch 가 다시 확인.
- 「#48 로 충분한가」 → **아니다**(#48 은 117ee50 경로만). 대안 = #48 의 case 를 같은 4 경로로 넓히기(창 추가 없음 · 그러면 #48 분모 값이 이 4 상황에도 걸린다 — 뜻이 「기본공격 교환」에서 넓어짐).
```rust
// extra_combat.rs
pub(crate) fn tower_lasthit_hp_margin(f: &Frame, v: i64) -> Option<u64> {
    let hp = f.scalar(crate::micro::Src::Mem(1, 0x6a8))?;
    Some(((hp as u128 * n(v, 0, 400)? as u128) / 100) as u64)
}
```
PORT: `f.mem(1, 0x6a8) * n(v, 0, 400) // 100`

## N14 끝내기 엔진 공격자 반경 — `0x11a5f50`(← `1174af0` ← `1165250`)

```
1174af0 (rcx, rdx=Player A2, r8=ctx, r9b) ; [rbp+0x120]=A2 · [rbp+0x140]=[A2+0x880] · [rbp+0x148]=적 넥서스(cache+적팀*8+0x1a0)
1174c4e 클로저 [rbp+0x28..0x57] = {내팀 챔프칸 시작·끝(cache+팀*0x28+0x210/0x238), cache, &플래그, A2, 적 넥서스}
1174c85 call 11a5f50 ; 1174c8b cmp qword [rbp+0xf8],0 ; je 11751d5   ; 목록 비면 다른 갈래
11a5f50 push rbp,r15..rbx ; sub 0x58 ; lea rbp,[rsp+0x50] ; [rbp-0x30]=[rsp+0x20]=클로저+0x20(A2)
11a5fb0 루프: 내 팀 챔피언 rbx → 선수(f482d0) → 제외 포지션·나 아님 → 거리²(rbx↔적 넥서스 rsi)
11a6038 movabs rax,0x53d1be5f81 ; cmp r8,rax ; jb 담기     ; ▶창 600001²
```
- 주체: **`stack:0x20`**(flow `[winrsp+0x20] <- [A2+0x20]` = 클로저 칸 = 1174af0 A2 · `11a5f50` 호출처 1). 팀 = 11a5f50 이 첫 push 한 호출자 rbp 자리 `stack:0x90` → **`stackmem:0x90:0x140`**(1174af0 `[rbp+0x140]` 단일 쓰기 `1174b33`).
- 값 `(600000×v/100+1)²`, 범위 25~200(최대 R=1.2e6 → R²≈1.44e12 · u64 여유).
- 범위 **Team** 권고(E002 와 같은 이유 — 팀 끝내기 결정을 선수마다 평가).
- 600001² 전수 5곳: 이 창 · `1175bc0`(같은 1174af0 · **적 방어자**가 자기 넥서스 60만 안인지 → `alt_variant`, 주체 `mem:rbp:0x120`/`0x140`) · `11671c1`(1166d30)·`1168193`/`116b2e2`(11678a0) — 다른 함수(finish_race 다른 줄) · 뜻 미확인 · 제외.
- #94(`enemy_base_allies_radius`, 일반 경로 600000² ≤)와 같은 뜻이다(G1 4-3). 대안 = N14 를 #94 의 사본 창으로 붙이기(값 = 원 거리 R → 콜백 `(R+1)²`) — 그러면 「구·신 끝내기 모두 한 노브」. 메인 판단.
```rust
// extra_ops.rs
pub(crate) fn finish_attacker_reach(_: &Frame,v:i64)->Option<u64> {let r=scale(600_000,valid(v,25,200)?)+1;Some(r*r)}
```

## N15·N16·N17 자기 대상 기술(`f73280` action_score) — 주체 `mem:rbp:0x510`

- 프레임: push 8 + 0x638 · rbp 쓰기 0(`pro.py`) · `[rbp+0x510]` 단일 쓰기 `f732d1 <- [A1+0]`(Player · `+0x880`/`+0x910` 읽음) · 5창 모두 flow 같음. 기존 #49 창(`f735ee`·`f73607`)과 같은 Src.
- **N15 적 광역 가치 상한 160**(W4 :312 「새 c」): 사본 3(함수 안 `cmp …,0xa0` 3곳 전부 · `imm cmp 0xa0 0->3`).
  - `0xf75a2f` `cmp rax,0xa0 ; mov edi,0xa0`(11B) → `cmovl rdi,rax`(창 밖). 동적 `push r11; mov r11,[rsp-8]; cmp rax,r11; mov edi,r11d; pop r11`.
  - `0xf761bf` `cmp rbx,0xa0 ; mov edi,0xa0`(12B) → `cmovge rbx,rdi`. 동적 같은 꼴(cmp rbx).
  - `0xf761d6` `cmp rax,0xa0`(6B) → `cmovl rdi,rax`(rdi 의 160 은 앞 창이 넣음). 동적 cmp 만.
  - 원소별 상한 80(`f76194 cmp rax,0x50`)은 넣지 않았다(「160」 노브 범위 밖).
- **N16 둔화 해제 상한 60**(W4 :310): `0xf73905` `cmp edx,0x3c ; mov eax,0x3c`(8B · 창 첫 바이트는 분기 도착점 = 허용) → `cmovl eax,edx ; add [rbp+0x328],eax`. 동적 `cmp edx,r11d; mov eax,r11d`.
- **N17 대역행 거부**(W4 :313): `0xf75bad` `mov rax,0xfffffffffffe7961`(7B) ; `jmp f762bd`(반환). 동적 `mov rax,[rsp-0x10]`. ★값은 **−99999**(첫 시험에서 −100000 으로 넣었다가 등가 0/200 으로 잡혀 고침). 로그 칸 `f75b98` 의 같은 값은 기록용이라 그대로.
```rust
// extra_combat.rs
pub(crate) fn self_area_cap(_f: &Frame, v: i64) -> Option<u64> {Some(160 * n(v, 0, 400)? / 100)}
pub(crate) fn self_slow_cleanse_cap(_f: &Frame, v: i64) -> Option<u64> {Some(60 * n(v, 0, 400)? / 100)}
pub(crate) fn self_rewind_refuse(_f: &Frame, v: i64) -> Option<u64> {Some((99_999 * n(v, 0, 200)? / 100).wrapping_neg())}
```
- v=0 이면 N15·N16 은 그 항이 0 = 0.7.4 식과 같은 값(새 항만 빠짐), N17 은 거부 대신 0점 반환(0.7.4 는 이 조기 반환 자체가 없었다 — 완전 복원은 아님).

## N18 마무리 경주 최소 여유 문턱(토글) — 사본 4

| 창 | 함수 | 명령(8B) | 동적 | 주체 / 팀 |
|---|---|---|---|---|
| `0x11bef15` | active_recall `11bed70` | `cmp rdi,0xa ; cmovb r9,rax`(first 4) | `cmp rdi,r11` | `reg:rsi`(G5 · 단일 쓰기 `11bed94`) / `reg:r12` |
| `0xfb609d` | 처리기 `facb00` | `cmp qword [rbp+0x32d8],0xa` | `cmp [rbp+0x32d8],r11` | `mem:rbp:0x32f0` / `mem:rbp:0x3298` |
| `0xfd5c91` | `fd5bb0`(finish_race · 호출 `fc8267`·`fda474`) | `cmp r14,0xa ; cmovb`(first 4) | `cmp r14,r11` | `reg:rdi`(A3 · `fd5c46 mov r8,[rdi+0x880]`) / 없음 |
| `0xfd91ed` | engage `fd7970` | `cmp rcx,0xa ; cmovb`(first 4) | `cmp rcx,r11` | `mem:rbp:0xbe0` / `mem:rbp:0xbb8` |
- 공통 꼴(G5 :89·:120): `r9 = TPS ; rax = 성향별 여유(0·2×TPS·3×TPS) ; r9 = max(r9,rax) ; cmp V,10 ; cmovb r9,rax` → `1124b00`(넥서스 경주). V = AI 판정 버전 = **13 고정**(U1 :8 — 17곳 모두 `mov edx,0xD`) → 문턱 값을 %로 여는 건 무의미. **토글**: 켬 = 10(원본) · 끔 = 127 → `V<127` → 0.7.4 여유(성향 0 이면 0).
- `Tf::Map{on:10, off:127}` + 동적 조각(값 슬롯을 읽는 cmp) — gen_extras.build_site 는 Map 에도 동적 조각을 요구하므로 분기 토글 꼴이 아니라 값 꼴이다.
- 범위 **Team** 권고(팀 경주 판단).

## N19 귀환 채널 보호(토글) — W6 ⑥-B 사본 3

| 창 | 함수 | 명령 | 켬/끔 | 주체 / 팀 |
|---|---|---|---|---|
| `0x11fb7cf` | passive_line 후퇴 판정 `11fb650` | `cmp byte [rcx+0x250],1`(7B) ; `jne`(rel32 · 창 밖) | 1 / 2 | `reg:rdi`(A4 · `11fb68e mov rdi,r9`) / `reg:rbx`(`[A4+0x880]`) |
| `0x11fd444` | PassiveLine 새로 만들 때 이어받기 `11fd440`(처리기 `fb69ba`) | `cmp byte [r8+0x250],1`(8B) | 1 / 2 | `reg:r9`(Player · `[r9+0x880]`/`+0x910`) / 없음 |
| `0x12029b9` | 하위 플랜 `1202930`(in_recall 갈래) | `cmp dword [rax+0xc8],0xf`(7B) ; `jne` | 0xf / 0x7fffffff | `reg:rdi`(A5 · `1202953`) / 없음 |
- `+0x250` = in_recall(bool · W6 :278). `.text` 전체에서 이 칸 byte 쓰기는 상태 구조체 쪽 `mov …,1`(`11fd491`·`11fffef`)뿐이고 비교는 0/1(`b250.py`) → Rust bool 이라 **2 는 절대 같지 않다** → 끔 = 항상 jne = 0.7.4 동작.
- `12029b9` 는 rax = 캐시 챔피언 칸(`12029ac`)이라 kind 는 늘 0xf → 끔 값 ≠ 0xf 면 jne → 옛 「HP<최대 면 유지」만 남음(0x7fffffff 는 enum 범위 밖 — `dscan.py` 의 `+0xc8` 즉치 분포 최대 0x1b).
- 범위 Player.

---

## 승격 메모 (메인)
1. **CAP**: 236 + 20 = 256(= CAP) → NEW_A 와 함께 넣으려면 `micro.rs CAP` 상향 + `gen_extras.records()` 의 `len(rows)==…` assert · `verify_default_equiv.py` `assert len(tacs)==104` · `visible_extras.json` 개수 갱신.
2. `verify_default_equiv.py` PORT 에 콜백 11개(+alt 1) 추가(`NEW_B.json` calc[].port). 토글 2개(N18·N19)는 Map 이라 PORT 불필요.
3. 탭은 기존 범주 이름(`푸시·타워`·`라인·이동`·`위치·기술`)으로 제안. low/high/min/max 제안값.
4. N13 은 #48 과 **같은 함수의 인접 창** — #48 설명에 「117ee50 경로 한정」, N13 설명에 「넥서스 공격·라인 방어·30초 창」을 적어야 사용자가 둘을 구분한다.
5. NEW_A N9 의 「사본 `fd5bb0` 주체 미확정」: 이 함수의 Player 는 `rdi`(A3 · fd5c91 시점 flow `rdi <- A3` · `fd5c46 [rdi+0x880]`) — 창 시점이 다르면 NEW_A 쪽 flow 로 다시 볼 것.

## 위험·한계
- 전부 정적 판정. 승격 뒤 런타임 `HITS>0 · BAD_SUBJECT`(N12·N13 은 거르는 호출이 많아 BAD_SUBJECT 가 크게 나오는 게 정상) 확인 필요.
- N11 f8a250 소비 갈래 이름 · N14 가담자 목록의 이후 쓰임 · N13 `+0x784`/`2026e80` 뜻(U2 미확인)은 추정/미확인.
- N18·N19 끔은 「0.7.4 동작」으로 가는 토글이지 새 값 조절이 아니다.
