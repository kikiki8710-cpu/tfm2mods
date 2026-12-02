# NEW_A — 상세전술 0.8.0b 새 전술 후보 N1~N9 창 확정 (2026-12-03)

대상 exe = `F:\claude\tfm2\tfm2_0.8.0b\TeamfightManager2.exe`(SHA256 `2EAC6113…5DA3` = 현행 `sites.rs` 와 같음). 기계판 = `NEW_A.json`. 읽기 전용(게임 실행·targets/src 수정 없음).

## 요약

| # | id(가칭) | 상태 | 창 | 주체 Src / team_chk | 값(기본) | 기본값 등가 | 권고·막힌 곳 |
|---|---|---|---|---|---|---|---|
| N1 | `lane_ambush_min_hp` 매복 최소 체력 | READY | 3 (`0xfb9191` 시작 · `0x1246ddf`/`0x1246ea6` 유지 64/32) | 핸들러 `mem:rbp:0x32f0`/`0x3298` · 1246ca0 `reg:r9`/`reg:r13` | HP% 그대로(41) · Add(0) | 3/3 ✓ | gank_abort_hp 와 **따로** 두기 권고 |
| N2 | `lane_ambush_same_lane_retry_seconds` 매복 같은 라인 재시도 | READY | 1 (`0xfc003e`) | `mem:rbp:0x32f0`/`0x3298` | 초 그대로(10) · `same_lane_retry` 재사용 | 1/1 ✓ | C008 과 같은 창·dyn·calc |
| N3 | `lane_ambush_counter_target_min_hp` 매복 발각 응전 대상 최소 체력 | READY | **4** (`0x1248781`·`0x124887e` 첫 후보 + `0x1106a7b`·`0x1106a8c` 접기) | 1247a00 `mem:rbp:0xd50`/`0xbe8` · 1106900 `stack:0x50`/`stackmem:0x60:0xbe8` | HP% 그대로(40) · Add(−1)/Add(0) | 4/4 ✓ | 브리프의 「미확정」 해소: Player = 클로저+0x28 = 1247a00 A5. 첫 후보 2창도 함께 넣어야 일관 |
| N4 | `regen_gap_gank_open_score` 리젠 빈틈 갱 켜는 점수 | READY | **2** (`0x1079685` + `0x107981d`) | `mem:rbp:0x530`/`0x4a8` | 30×v/100 (v=100) | 2/2 ✓ | `0x1079685` 하나만 바꾸면 내릴 때 [T,30) 점수 라인이 버려진다 → 같은 a10 갈래의 30 두 곳을 묶음 권고 |
| N5 | `regen_gap_gank_score_floor` 리젠 빈틈 갱 점수 하한 | READY | 1 (`0x10797d4`) | 같음 | −(40×v/100) (v=100) | 1/1 ✓ | N4 와 **따로** 권고(뜻·부호 다름) |
| N6+N7 | `economy_lead_bonus_scale` 경제 우위 배율 세기 | READY | 2 (`0x114c8fb` 기울기 · `0x114c926` 상한) | Caller(`0x78`) 5사례(아래) — Team | 기울기 1500×v/100 · 상한 1000+400×v/100 | 2/2 ✓ | **한 전술로 묶음 권고**(v=0 = 경제 배율 끔 = 0.7.4) |
| N8 | `objective_economy_multiplier` 오브젝트 판단 경제 배율 켜기 | READY | **5** (판정 버전 문턱 `0x1121e38`·`0x1126d80`·`0x111e741`·`0x1130e0a`·`0x111409c`) | 사이트별(아래) — Team · Toggle Map{on 4, off 127} | 켬 | 5/5 ✓ | `0x1121e38` 하나는 배율 쓰는 5곳 중 1곳뿐. **N6+N7(v=0)과 효과가 같아 둘 다 넣을 필요는 없음** |
| N9 | `recall_cancel_nexus_range` 수리 귀환 해제 반경 | READY | 4 (engage `0xfd92a6`·`0xfd92da` · 사본 fd5bb0 `0xfd5d3d`·`0xfd5d6b`) | engage `mem:rbp:0xbe0`/`0xbb8` · fd5bb0 `reg:rdi`/없음 | (250000×v/100+1)² · `finish_reach_lt/le` 재사용 | 4/4 ✓ | 브리프의 「사본 주체 미확정」 해소: fd5bb0 A3(rdi)=Player(호출처 2곳 모두) |

- 창 22개 전부 `gen_extras.build_site` 통과(≥5B · call/ret/RIP 상대 없음 · 함수 안 직접 분기·점프표 유입 없음) + `.text` 전체 rel32 우연 유입 0 + 기존 236창·서로 겹침 0.
- 기본값 등가: `verify_default_equiv.py` 의 `relocated()`·`F`·메모리 배치·Unicorn 실행을 그대로 불러 창마다 **200표본**(절반은 문턱 근처 −130..130 값·메모리 비교 창은 비교 칸에 0..19 를 써 분기 양쪽을 밟게) — 16레지스터·플래그·출구·메모리쓰기 **22/22 일치**. 비기본값에서 바뀌는 것은 플래그(비교 창) 또는 값 레지스터 1개뿐(`rax`/`rcx`/`r8`/`r10`/`r9`/`r11`).
- ⚠ **창 수**: 236 + 22 = **258 > `micro.rs` `CAP` 256**. N8 을 빼면 17창(253). NEW_B 까지 넣으려면 `CAP` 을 올려야 한다(배열 크기 상수 하나 — `micro.rs:21`).
- 도구(스크래치 `C:\Users\jungs\AppData\Local\Temp\claude\80629c358b0eb6b3\be02832a-9fd8-48e1-8a59-d781acfc0bc8\scratchpad\dt080\NEW_A\`): `sites_def.py`(창 원천) · `gen_check.py`(build_site·rel32·겹침·Unicorn 등가) · `mkjson.py`(JSON 생성) · `dom.py`(CFG 지배 검사) · `scan.py`·`into.py`(즉치·분기 유입 전수).

---

## N1 매복 최소 체력 — 핸들러 `0xfacb00` · 갱커 진행 점검 `0x1246ca0`

### 자리(전수)
- `.text` 전체 `cmp r?,0x29` 소유 함수 = 핸들러 2 · 1246ca0 4 · 그 밖 매복 관련 함수(125fd30·125e680·12ac6d0·125d5a0·125b860·fa8ef0·ff0690) 0.
- 핸들러 2곳 중 `0xfc0ffc` 는 **기존 전술 `liner_roam_self_hp_41@0xfc0ffc`(로밍)** 다(sites.rs 76행). G3 표의 「매복 HP 하한 `0xfb9191`·`0xfc0ffc`」 중 뒤쪽은 매복이 아니다.
- 1246ca0 4곳 중 `0x1246e4e`·`0x12470ab` 는 기존 `gank_abort_hp_41`. 남은 `0x1246ddf`·`0x1246ea6` 이 매복 갈래.
```
fb2dc0 mov r8,[rdi+0x6a8] … imul rax,[rdi+0x6f0],0x64 ; or/shr ; fb2de1 je fb918c(32비트) ; div r8 ; fb2dec jmp fb9191
fb918c xor edx,edx ; div r8d
fb9191 cmp rax,0x29 ; jb 0xfb2edd            ▶창(64·32 갈래 합류점 — 유입은 창 첫 바이트뿐)   rdi=[[rbp+0x3260]+[rbp+0x32c0]*8] 내 챔프
1246d0d cmp qword [rsi],0 ; je 1246e22         ; 매복 없음 → 옛 갈래(gank_abort_hp)
1246dd4 je 1246ea2(32비트) ; div rcx
1246ddf cmp rax,0x29 ; jae 0x1246eb0           ▶창(64)  아니면 1246de9: [rsi+0xb0]=1 · dbg_cancel [rsi+0xb5]=0x0D
1246ea2 div ecx ; 1246ea6 cmp rax,0x29 ; jb 0x1246de9   ▶창(32)
```
- 근거: W1:153 「내 HP% ≥ 41(`fb9191 cmp rax,0x29`)」 · W6:194 「HP 41% 미만(@1246ddf) → phase=1, dbg_cancel=0x0D」.

### 주체
- 핸들러: flow(`flow.py new 0xfacb00 0xfc25e3 0xfb9191`) `[rbp+0x32f0] <- A4` · `[rbp+0x3298] <- [A4+880]`, rbp 쓰기 0(`pro.py`). `liner_roam_self_hp`·C008 과 같은 Src.
- 1246ca0: flow 두 창 `r9 <- A4` · `r13 <- [A4+880]`(gank_abort_hp 와 같은 Src). HP 엔티티 r14 = cache+0x210[팀][A4+0x910].

### 값·콜백
- HP% 그대로(gank_abort_hp·liner_roam_self_hp 와 같은 단위). tf `Add(0)` · dyn `push r11; mov r11,[rsp-8]; cmp rax,r11; pop r11`(gank_abort_hp 창과 같은 바이트). 콜백 없음.
- 범위 제안 41 / 30·55 / 0·100. v=0 = 체력 무관 매복, v=100 = 만피일 때만.

### 쉬운 말
「라인 부쉬 매복 특성 선수가 매복을 시작·유지하는 최소 체력(%)입니다. 원래 41%. 올리면 체력이 넉넉할 때만 매복하고 매복 중에도 일찍 접습니다.」

---

## N2 매복 같은 라인 재시도 — 핸들러 `0xfc003e`
```
fbfffc movzx eax,[h+0x2a2b] ; fc0003 cmp al,[rbp+0x32d6](=[h+0x1e35] 매복 라인, fb2d78) ; jne fc004b(통과)
fc000b rax=now ; sub rax,[h+0x2870] ; cmovae → rcx=경과
fc0029 rax=[[ [rbp+0x32e0]+8 ]+0x12f8](TPS) ; add rax,rax
fc003e lea rax,[rax+rax*4] ; cmp rcx,rax       ▶창 7B(first 4)
fc0045 jbe 0xfb2edd                            ; 경과 ≤ 10×TPS → 매복 생략
```
- C008 창 `0xfb3922` 와 바이트·앞뒤 꼴이 같다(차이: C008 은 `cmp al,0xff` 검사가 앞에 있음). 핸들러 안 같은 바이트 3곳 중 `0xfad14c` 는 `5×TPS`(add rax,rax 없음)라 다른 판단.
- 주체 flow `[rbp+0x32f0] <- A4` · `[rbp+0x3298] <- [A4+880]`.
- 값 = 초(10). calc `extra_lane::same_lane_retry` **재사용**(rax=2×TPS → TPS×v) · dyn `mov rax,r11` 꼴(C008 과 같은 바이트). 범위 C008 과 같게 10 / 6·14 / 1·30.
- 쉬운 말: 「방금 갱이 있었던 라인에는 이 초가 지나야 다시 매복합니다(원래 10초).」 근거 W1:255.

---

## N3 매복 발각 응전 대상 최소 체력 — 1247a00(발각 처리) + 1106900(접기)

### 흐름
```
1247a00 「발각」 루프(124879e~): 적 5칸 [rsi+r13] — 아는 적(vt+0xf8 ∨ 최근 목격+0x78) ∧ 124883e 거리² ≤ 250000² ∧
   1248873 je 124877d(32비트) → 1248781 cmp rax,0x27 ; ja 1248888     ▶창(32)  적 HP% ≥ 40 이면 첫 후보
   124887b div rcx → 124887e cmp rax,0x27 ; jbe 1248790                 ▶창(64)  HP% ≤ 39 면 다음 적
1248888 [rbp+0x530]=남은 목록 · 12488a4 call 1106900(rcx=&[rbp+0x530], rdx=거리², r8=첫 후보)
1106900: 남은 적마다 같은 조건 → 1106a7b / 1106a8c cmp rax,0x28 ; jb 1106970   ▶창 2(64/32)  HP% < 40 이면 건너뜀
         → 가장 가까운 적 반환 → 12488ea call f41ce0(Battle) …
```
- **첫 후보 검사(1247a00 안 `0x27`)도 같은 문턱**이다. 1106900 만 바꾸면 v<40 일 때 39% 이하 적은 첫 후보로는 안 뽑히고, v>40 일 때 첫 후보가 v 미만이어도 남는다 → 4창을 한 전술로.
- 1247a00 의 다른 `cmp rax,0x28/0x27`(1248a52·1248d98 등)은 아군 수 세기 등 다른 판단이라 넣지 않았다.

### 주체(브리프 「미확정」 해소)
- 1106900 은 rbp 를 적 엔티티로 덮는다(`110697c mov rbp,[r12+rdi*8]`). 대신 `110694d mov rax,[rcx+0x28] ; 1106951 mov [rsp+0x50],rax`(쓰기 1곳) → `1106985 mov rax,[rsp+0x50] ; mov rdx,[rax+0x880]`(팀) — [rsp+0x50] = Player.
- 클로저 = 1247a00 `[rbp+0x530]` → +0x28 = `[rbp+0x558]`. flow(`flow.py new 0x1247a00 0x124bea9 0x12488a4`) `[rbp+0x558] <- A5` · `[rbp+0xbe8] <- [A5+880]`.
- 1247a00 A5 = 1117730 A5(`11177e1 [rsp+0x20]=rdi=[entry+0x28]`) = 핸들러 `fb3686 [rsp+0x20]=[rbp+0x32f0]`(Player). 호출처는 각각 1곳(`callers.py`: 1106900←12488a4 · 1247a00←11177e9 · 1117730←fb36a7).
- ⟹ 1106900 창: Src **`stack:0x50`** · team **`stackmem:0x60:0xbe8`**(1106900 이 push 한 호출자 rbp = 창 rsp+0x60 → 1247a00 `[rbp+0xbe8]`).
- 1247a00 창: flow `[rbp+0xd50] <- A5` · `[rbp+0xbe8] <- [A5+880]` → `mem:rbp:0xd50` / `mem:rbp:0xbe8`.

### 값
- HP% 그대로(40) · `0x27` 창 Add(−1) · `0x28` 창 Add(0)(C044 와 같은 처리). 범위 C044 와 같게 40 / 30·50 / 1·90.
- 쉬운 말: 「매복이 들켰을 때 맞받아칠 적의 최소 체력(%)입니다(원래 40%). 올리면 튼튼한 적만 상대해 응전이 줄고(대상 없으면 매복을 접음), 내리면 다친 적에게도 응전합니다.」 근거 W6:216·242.
- (범위 밖 메모) 같은 판단의 거리 250000²(`0x124883e`·`0x1106a3f`)는 기존 C027(`ambush_engage_radius`, 창 `0x12e3b6e`·`0x110416c`)이 덮지 않는다 — 별도 후보.

---

## N4·N5 리젠 빈틈 갱 — `0x1079340`(ganker.rs · 정글 갱 평가)

### 흐름(최고 라인 점수 r12d, a10=`[rbp+0x558]` 플래그)
```
107966a cmp byte [rbp+0x558],0 ; je 1079806
1079685 cmp r12d,0x1e ; jge 1079806                ▶N4 창1  a10≠0 ∧ 점수<30 → 리젠 빈틈 갈래
   … 125d330/125eab0/1098b60 → 10797c9 call f9c0d0(캠프 복귀 관문) ; cmp rax,1 ; jne 1079806
10797d4 cmp r12d,-0x28 ; jl 10798d5(포기)          ▶N5 창   → 갱(일정 = max(R−이동−지금, TPS))
1079806 cmp a10,0 ; je 107982c
   107980f [rbp+0x480]==0 → 포기
107981d cmp r12d,0x1e ; jl 10798d5(포기)            ▶N4 창2  a10≠0 정상 갱 문턱(0.7.4 f78838 와 같음)
107982c cmp r12d,-0x28 ; jl 10798d5                 ; a10=0 갈래(0.7.4 f7886a 와 같음) — 넣지 않음
```
- 0.7.4 `f78500` 에도 `f78838 cmp r12d,0x1e ; jl`(a11≠0)·`f7886a cmp r12d,-0x28`(a11=0)이 있다(직접 확인). 새로 생긴 것은 `1079685`·`10797d4` 두 곳(W6:270·374).

### N4 를 두 창으로 묶는 이유
- `1079685` 하나만 T 로 바꾸면: T<30 일 때 점수 [T,30) 라인은 빈틈 갈래를 건너뛰고 `107981d`(30)에서 **포기** — 빈틈 갱도 정상 갱도 안 가는 구간이 생긴다. T>30 일 때는 [30,T) 가 빈틈 갈래로 가지만 관문 실패 시 `jne 1079806` → 정상 갱으로 돌아가 「일정만 바뀌는」 효과뿐이다.
- `107981d` 를 같은 값으로 묶으면 뜻이 「점수 ≥ T 면 바로 갱, < T 면 리젠 빈틈이 맞을 때만(하한 N5 이상)」으로 깔끔해진다. **권고 = 2창**. 1창판이 필요하면 JSON 의 `0x107981d` 항목만 빼면 된다(두 창 모두 독립 검증됨).

### N4·N5 를 따로 두는 이유
- N4 는 「어디부터 빈틈 판정을 하나」, N5 는 「빈틈이 맞을 때 얼마나 나쁜 라인까지 가나」 — 뜻이 다르고 기본값 부호가 달라 한 값으로 묶기 어렵다(묶으면 「점수 이동량」 같은 인위적 단위가 됨). **권고 = 2전술.**

### 주체
- flow 세 창 `[rbp+0x530] <- A5`(r14 도) · `[rbp+0x4a8] <- [A5+880]`(쓰기 1곳 `1079468`, `dom.py`: 1079468 이 1079685 를 지배). rbp 쓰기 0.
- A5 = 1076d20(passive_jungle) `[rbp+0x240]` = A5(`1077154 mov [rsp+0x20],[rbp+0x240]`) — 기존 `jg_gank_hp_floor_40@0x1076e7d` 의 Src `mem:rbp:0x240` 과 같은 Player. 호출처 1곳(`1077166`).

### 값·콜백(백분율 v=100 원본 · 음수 값 없이)
```rust
// extra_lane.rs
pub(crate) fn regen_gank_open_score(_f:&Frame,v:i64)->Option<u64>{if !(0..=300).contains(&v){return None;}Some((30*v/100) as u64)}      // 1079685·107981d
pub(crate) fn regen_gank_score_floor(_f:&Frame,v:i64)->Option<u64>{if !(0..=250).contains(&v){return None;}Some((-(40*v/100)) as u64)} // 10797d4 (하위 32비트만 씀)
```
PORT: `'regen_gank_open_score': lambda f, v: 30 * n(v, 0, 300) // 100` · `'regen_gank_score_floor': lambda f, v: -(40 * n(v, 0, 250) // 100)`
- dyn `push r11; mov r11,[rsp-8]; cmp r12d,r11d; pop r11`(`45 39 dc`) — 32비트 비교라 −40 = `0xffffffd8` 이 원본 `cmp r12d,-0x28` 과 같은 플래그.
- 범위: N4 100 / 50·200 / 0·300(=점수 0~90) · N5 100 / 50·200 / 0·250(=0~−100). 라인 점수(1099120)의 실제 분포는 **미확인** — 런타임에 r12d 를 찍어 보고 범위를 좁힐 것.
- 쉬운 말: N4 「정글 일정 우선일 때, 이 점수 이상 라인은 바로 갱, 미만이면 캠프 리젠 빈틈이 맞을 때만 갑니다. 낮추면 바로 가는 갱이 늘고, 높이면 리젠에 맞춰 가는 갱이 늘어납니다.」 · N5 「리젠 빈틈 갱이 허용하는 가장 나쁜 라인 점수(원래 −40). 높이면 더 불리한 라인에도 빈틈 갱을 갑니다.」
- a10 의 뜻(「정글 일정 우선이거나 막바지」)은 W6:257 의 **추정**. 런타임 확인 = `[rbp+0x558]` 값과 전략 설정 대조.

---

## N6·N7 경제 우위 배율 — `0x114c690`(game.rs:252)

### 본문(근거)
```
114c690 push×8 ; sub rsp,0x38                     ; 창 rsp = 진입−0x78 → 반환 [rsp+0x78]
114c6a8 rsi=rdx(cache) ; r15=rcx(팀) ; r13d=r9d(마스크)
… 114c771 r14 = 1−팀 ; 114c797 mov r15,rax(목록 — 비지 않으면 팀이 덮임)
114c8f6 sub r8,rcx(우리−상대) ; jbe 114c915(1000)
114c8fb imul rax,r8,0x5dc                          ▶창 7B  기울기 1500
114c902~114c920 ÷상대 ; add rax,0x3e8
114c926 cmp rax,0x578 ; mov ecx,0x578               ▶창 11B 상한 1400(cmovb 는 창 밖)
```
- 근거 W6:88·300 · W9a:139·184.
- ⚠ G6 의 「team `reg:r15`」는 틀리다 — 목록이 비지 않으면 `114c797` 에서 r15 가 목록 포인터로 덮인다. 창 시점 팀은 `1−r14` 뿐이라 Src 로 못 쓴다 → 호출자 사례로 잡았다.

### 주체 = Caller(`return_off 0x78`) 5사례(E8 호출 5곳 전부 · 함수 포인터 경유는 미확인)
114c690 push 자리: rbp=창+0x40 · r12=+0x58 · r14=+0x68 · 호출자 rsp = 창+0x80.

| ret | 호출 함수(뜻) | Player Src | team_chk | 근거(flow) |
|---|---|---|---|---|
| `0x1121e59` | 1121b30 장면 유지·포기 HP% 비교 | `stack:0x168`(호출자 [rsp+0xe8]=A8) | `stack:0xb0`(호출자 [rsp+0x30]=[A8+880]) | G6 [38] · flow `[winrsp+0xe8]<-A8`·`[winrsp+0x30]<-[A8+880]` |
| `0x111e76b` | 111dbe0 오브젝트 확정 인원 비교 | `stack:0x828`(호출자 [rsp+0x7a8]=[rbp+0x728]=A8) | `stackmem:0x828:0x880`(Player 자기 팀 — 이 프레임엔 팀 칸이 없어 동어반복) | `111e74b mov rax,[rbp+0x728] ; mov rcx,[rax+0x880]` |
| `0x1126d98` | 1126a60 장면 진행 HP% 비교 | **cache_slot**{cache `reg:rsi`, team `stack:0x68`, pos `const:0`} — 팀 대표(캐시 [팀][0] 선수) | `stack:0x68`(push 된 r14=[A3+880]) | A3(Player)는 `1126a73 mov r9,r8` 뒤 덮여 창 시점에 없음. 1126a60 호출처 13곳이라 2단 Caller 대신 팀 대표로 |
| `0x1130e2d` | 112e420 오브젝트 본체 | `stack:0x58`(push 된 r12=A4) | `stackmem:0x40:0x638`([rbp+0x638]=[A4+880], 쓰기 1곳 `112ec08` · `dom.py` 지배 확인) | flow `r12 <- A4` |
| `0x11140b8` | 1113490 모르가드 처치 경주 | `stackmem:0x40:0x1f8`([rbp+0x1f8]=[A1+0x18]) | `stackmem:0x40:0x1b8`([[A1+18]+880]) | flow 두 칸 · 1113490 rbp 쓰기 0 |
- 5곳 모두 114c690 의 팀 인자 = 그 Player 의 팀(같은 사례의 team_chk 와 같은 값)이다.
- **Team 범위**: 팀 오브젝트 판단이고 호출자마다 「평가한 선수」가 다르다. Team 범위면 값은 COL_TEAM 칸 하나라 대표 선수(pos 0)를 써도 결과가 같다. cache_slot+pos 상수 꼴은 `subjects_0.8.0.json` `0xf6535e` 에 선례가 있다.

### 묶음 권고 = 한 전술 「경제 우위 가산 세기」(v=100 원본)
- 기울기 = 1500×v/100, 상한 = 1000+400×v/100 → 가산(배율−1000)이 대략 v/100 배. v=0 → 기울기 0·상한 1000 → 배율 항상 1000 = **경제 배율 끔(0.7.4 동작)**. v=200 → 1% 앞설 때 +3%, 최대 1.8배.
- 따로 두면 상한만 올려도 기울기가 그대로라 「26.7% 이상 앞서야 상한」 같은 숨은 상호작용을 유저가 맞춰야 한다. 둘로 나누고 싶으면 JSON 의 두 창을 각자 전술로 옮기면 된다(콜백이 이미 둘).
```rust
// extra_ops.rs
pub(crate) fn economy_lead_slope(_: &Frame,v:i64)->Option<u64> {Some(scale(1500,valid(v,0,300)?))}    // 114c8fb
pub(crate) fn economy_lead_cap(_: &Frame,v:i64)->Option<u64> {Some(1000+scale(400,valid(v,0,300)?))}  // 114c926
```
PORT: `'economy_lead_slope': lambda f, v: 1500 * n(v, 0, 300) // 100` · `'economy_lead_cap': lambda f, v: 1000 + 400 * n(v, 0, 300) // 100`
- dyn: 기울기 `push r11; mov r11,[rsp-8]; mov rax,r8; imul rax,r11; pop r11` · 상한 `push r11; mov r11,[rsp-8]; cmp rax,r11; mov ecx,r11d; pop r11`. 2항 imul 과 3항 imul 의 플래그까지 같음(등가 200표본).
- 범위 100 / 50·150 / 0·300. r8(우리−상대 전력) × 4500(v=300) 도 u64 여유(팀 전력 ~수십만).
- 쉬운 말: 「팀이 경제에서 앞설 때 오브젝트 판단에서 우리 팀을 얼마나 더 세게 쳐 줄지. 100 = 원래(1%당 +1.5%, 최대 1.4배), 0 = 경제 우위 무시, 200 = 두 배로 과감.」

---

## N8 오브젝트 판단 경제 배율 켜기 — 판정 버전 문턱 `cmp …,4` 5곳

| 창 | 함수 | 명령 | Src | team_chk |
|---|---|---|---|---|
| `0x1121e38`(6B) | 1121b30 | `cmp qword [rsp+0x40],4`(A3 판정 버전) | `stack:0xe8` | `stack:0x30` |
| `0x1126d80`(8B) | 1126a60 | `cmp qword [rcx+0xe18],4` | cache_slot{`reg:r12`, `reg:r14`, `const:0`} | `reg:r14` |
| `0x111e741`(8B) | 111dbe0 | `cmp qword [rbp+0x720],4`(A7) | `mem:rbp:0x728`(A8) | `mem2:rbp:0x728:0x880`(동어반복) |
| `0x1130e0a`(6B · `jb` rel8 창 안) | 112e420 | `cmp rcx,4 ; jb 0x1130e3b` | `mem:rbp:0x620`(A4) | `mem:rbp:0x638` |
| `0x111409c`(8B) | 1113490 | `cmp qword [rbp+0x178],4` | `mem:rbp:0x1f8` | `mem:rbp:0x1b8` |
- flow: 1126d80 `r12 <- [A4+0]`(cache)·`r14 <- [A3+880]` · 111409c `[rbp+0x1f8] <- [A1+18]`·`[rbp+0x1b8] <- [[A1+18]+880]` · 1130e0a `[rbp+0x620] <- A4` · 111e741 `[rbp+0x728] <- A8`.
- Toggle `Map{on:4, off:127}` · dyn = 같은 비교를 r11 로(`cmp …,r11`). 기존 `support_minion_block_role_4`(Map{4,127}+dyn) 와 같은 꼴. 현행 판정 버전 13(U1) < 127 → 끄면 `jb` 쪽 = 배율 1000.
- **권고**: 브리프 원안(`0x1121e38` 1창)은 배율을 쓰는 5곳 중 장면 유지·포기 비교 하나만 끈다. 켜기/끄기 전술이 필요하면 5창판으로. 그러나 **N6+N7 을 v=0 으로 두면 5곳 모두 같은 효과(배율 1000)** 라서 N8 은 넣지 않아도 된다(창 5개 절약 — CAP 문제와 직결).
- 쉬운 말: 「팀 오브젝트 판단에 경제 우위 배율을 쓸지 켜고 끕니다. 끄면 0.7.4 처럼 인원·체력만으로 판단합니다.」

---

## N9 수리 귀환 해제 반경 — engage `0xfd7970` + 사본 `0xfd5bb0`

```
engage fd9207 call 1124b00 → 참이면 fd933b
fd921e cmp [TP+0xfe9],4(Nexus) ; jne · fd922b cmp [TP+0xfe6],0(siege_kind=Tactic) ; je
fd92a6 movabs r8,0xe8d51f221 ; cmp r11,r8 ; jb fd933b          ▶창  적 넥서스 거리² < 250001²
fd92da movabs r10,0xe8d51f220 ; 루프 cmp rbx,r10 ; ja 다음        ▶창  남은 적 구조물 하나라도 ≤ 250001²−1
fd933b mov byte [h+0x2a14],0(recover_commit 해제) ; sil=1
fd5bb0 (fc80e0 수리귀환 @fc8267 · engage @fda474): 1124b00 참 → 1 ; 아니면 같은 Nexus·siege_kind 조건
fd5d3d movabs r9,0xe8d51f221 ; cmp rsi,r9 ; jb 참                ▶창
fd5d6b movabs r11,0xe8d51f220 ; 루프 cmp r14,r11 ; ja            ▶창
```
- 근거: W1:17·166~167·178·256(구 0.7.4 engage `e6f9fc` 600000² → 신 250001²). E001 `nexus_finish_start_range`(헬퍼 `0x111f600`, 창 `0x111f687`·`0x111f6b1`)와 **같은 꼴의 다른 함수**다(겹침 없음).
- 주체:
  - engage: flow `[rbp+0xbe0] <- A4` · `[rbp+0xbb8] <- [A4+880]`(C017·E003 과 같은 Src).
  - fd5bb0: `fd5bc1 mov rdi,r8`(A3) 이후 두 창까지 rdi 쓰기 없음 · `fd5cd1 sub rcx,[rdi+0x880]`. 호출처 2곳 r8: engage `fda46a mov r8,r15`(flow `r15 <- A4` Player) · fc80e0 `fc8108 mov r8,rdx`(A2) ← 핸들러 `fb74d9 mov rdx,[rbp+0x32f0]`(Player). ⟹ Src **`reg:rdi`**. 팀 칸은 프레임에 없어 team_chk 없음(Src 자체가 그 팀의 Player — C044 선례).
- 값: (250000×v/100+1)² · −1(≤). **`extra_ops::finish_reach_lt`/`finish_reach_le` 재사용**(E001 과 같은 식 · 새 코드 없음). v=100 → `0xe8d51f221`/`0xe8d51f220` ✓. 0.7.4 값 600000 ≈ v=240.
- 범위 100 / 70·150 / 25·400.
- 쉬운 말: 「넥서스를 노리는 공성 중 수리 귀환을 결심했어도, 적 넥서스나 남은 적 구조물이 이 거리 안이면 귀환을 취소하고 남습니다. 100 = 원래(25만), 240 = 0.7.4(60만). 높일수록 더 멀리서도 귀환을 미룹니다.」

---

## 메인이 알아야 할 것
1. **CAP**: 236 + 22 = 258 > 256. N8 을 빼면 253. NEW_B 를 더하면 `micro.rs` `CAP` 상향이 필수.
2. **승격 시 손볼 곳**: `gen_extras.records()` 의 개수 assert(56·16·72) · `verify_default_equiv.py` 의 `len(tacs)==104` · PORT 에 새 콜백 4개(`regen_gank_open_score`·`regen_gank_score_floor`·`economy_lead_slope`·`economy_lead_cap`) — 나머지 3개(`same_lane_retry`·`finish_reach_lt/le`)는 이미 있다.
3. **N3 은 4창**(첫 후보 검사 2 + 접기 2) · **N4 는 2창** 권고 — 브리프 원안(각 2·1)보다 늘었다. 이유는 위 각 절.
4. **새 Src 꼴**: Team 범위 대표 선수 = `cache_slot` + `pos const:0`(N6/7 사례 1126d98 · N8 1126d80). 동어반복 team_chk 2곳(111dbe0). 런타임에서 `BAD_SUBJECT=0`·`MINE>0` 확인 필요.
5. 모든 판정은 정적이다. 인게임 확인 권장 지점: N1 `0xfb9191`(lane_ambush 특성 선수에서 HITS>0) · N4/N5 라인 점수 r12d 분포 · N6/7 사례별 HITS(1126d98 경로가 실제 도는지).
