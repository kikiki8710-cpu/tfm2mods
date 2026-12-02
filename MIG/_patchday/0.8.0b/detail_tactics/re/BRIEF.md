# 0.8.0b 상세전술 창 판정 — 공통 지침 (2026-12-03)

## 상황
- TFM2 가 0.7.4 → **0.8.0 베타(0.8.0b)** 로 올라갔다. 경기 AI 가 0.7.x 회차들보다 **실제로 많이 바뀌었다**(AI 계층 aidiff EDITED 92 · 새 함수 110 · 0.7.4 회차는 EDITED 0). 바뀐 판단 목록과 뜻은 이미 정적 조사가 끝났다(아래 「이미 있는 것」).
- 구 exe = `F:\claude\tfm2\tfm2_0.7.4\TeamfightManager2.exe` · 신 exe = `F:\claude\tfm2\tfm2_0.8.0b\TeamfightManager2.exe` (image base 0x140000000, RVA = abs − base).
- 모드 `tfm2_detail_tactics`(상세전술 v0.2.9 · 전술 104 · 창 227)는 게임 AI 판단함수 안의 **비교 상수 창**(예: `cmp rax, 0x23` = HP 35%)을 런타임에 내 팀 선수에 한해 바꾼다. 창마다 ①위치(RVA) ②창 바이트 ③값 필드 ④주체 `Src`(창 시점에 판단 대상 **Player 포인터**를 어디서 읽는지) ⑤`team_chk`(팀 번호를 어디서 읽는지·없을 수도) ⑥`dynamic_hex`(값 비교를 대신하는 손으로 쓴 조각) ⑦`tf`(값 변환 — `Compute` 면 Rust 콜백)가 있다.
- 자동 추적기 `track_update.py` 결과: **전술 104 = AUTO 22 · REVIEW 82** · 창 227 = SAME 48 · REG_RENAME 74 · LOGIC_CHANGED 68 · SITE_MISSING 34 · OWNER_MISSING 3. 파일 = `F:\claude\tfm2mods\MIG\_patchday\0.8.0b\detail_tactics\track.md`·`track.json`·`review_queue.json` · 초안 `track\draft_targets\*_0.8.0.json`.
- 추적기 상단의 「게임이 기본값을 바꾼 전술: 이동기 절약 보행 여유 60→0」은 **정렬 오류로 보인다**(신 코드에 `add rax/rcx,0x3c` 가 남아 있음 — W5:183). 확인하고 판정한다.
- 추적기는 **보수적으로** 표시한다(owner 소스가 어딘가 바뀌었고 창 주변이 달라지면 LOGIC_CHANGED). 동시에 그럴듯한 제안이 오답인 경우도 많았다(0.7.0 회차 · 0.7.3 회차 손 정정 16줄). 추적기 결론을 그대로 믿지도, 반대로 가정하지도 말고 **독립적으로** 판정한다.
- **0.8.0 은 아직 베타다.** 정식이 다른 빌드로 나오면 RVA 는 다시 맞춰야 한다 — 그래도 「무엇이 바뀌었고 전술 뜻이 그대로인가」 판정은 그대로 쓰인다. 그래서 판정 근거(소스 행·조건)를 RVA 와 함께 남긴다.

## 이미 있는 것 (먼저 읽기 — 같은 일을 두 번 하지 말 것)
- ★**0.8.0b AI 변경 정적 조사(완료)**: 종합 = `F:\claude\tfm2\.claude\worktrees\counterparty-swap-mechanics-341dd8\mods_report\_0.8.0b_AI변경점_종합.md`(§2 영역별 변화 · §4 모드 영향의 상세전술 줄 · §6 새 전술 후보). 원문(함수별 근거) = `F:\claude\tfm2mods\MIG\_patchday\0.8.0b\aiwide\W1~W9b.md`·`U1~U4.md`(★U 가 W 의 추정을 정정한 곳은 U 가 맞다) · 공통 원인(뜻 없는 차이) = `aiwide\공통원인.md`.
  - 묶음 배정표 `re\groups.json` 의 전술마다 `ai_refs` = 그 전술 owner 함수가 원문에 나오는 줄(`W4.md:13` 꼴 · 「행동변화」가 붙은 줄 우선). **창을 보기 전에 그 줄을 먼저 읽는다.** 단 owner 에 행동변화가 있다고 그 창의 뜻이 바뀐 것은 아니다 — 창 주변이 바뀐 것인지 직접 확인한다.
  - 분류표 = `F:\claude\tfm2mods\MIG\_patchday\0.8.0b\detail_tactics\classify.md`(전술별 owner 구→신 · Location 판정 · 원문 근거).
  - 종합 §4 에 이미 나온 것: 전술 69(`extra_c042` 이동기 여유 60틱)은 인라인으로 자리가 6본체×2(+104ba30·104ce20)로 늘었고 **`Src::Caller`(호출자 반환 주소) 방식을 쓸 수 없다**(반환 주소가 인라인으로 사라짐 · W5:183) → 처리기 본체 안 프레임 변위로 재설계 · 전술 34 `extra_c003` = `f828f0`→`11b2a80`(상수 남음 · W5:184) · `extra_c002` = `104f070` 이 `1133080` 에 인라인(W6:472) · `extra_c007` = `ea6240`→`1121b30`, **+200 앞에 경제 배율 곱셈 생김**(W6:473) · `extra_n008` hide 첫 사이트 = `0x2540be401`+`jb` 꼴(+1 보정 · W3:306) · `extra_c034` = `100dc30`→`11def60`(W3:308) · 핸들러·BattlePlan·PassiveLinePlan 칸 대거 이동(W1 ⑥·W2 C2 표).
- **0.8.0b 디컴(IDA 9.4)**: AI 2,374 함수 디컴 덤프 `F:\claude\tfm2\_tmp\ida_080b\raw\<rva 소문자 16진 0x 없이>.c`(예: `f81400.c`) · DB `F:\claude\tfm2\tfm2_0.8.0b\TeamfightManager2.exe.i64`. 0.7.4 DB = `F:\claude\tfm2\tfm2_0.7.4\TeamfightManager2.exe.i64`(덤프 없음 — 필요하면 capstone 도구로 본다). 디컴은 읽기 쉬우나 스택 변위·레지스터는 **기계어(capstone)로 확정**한다.
- **직전 회차(0.7.4) 상세전술 문서**(이 브랜치에만 있어 사본을 둠) = `F:\claude\tfm2mods\MIG\_patchday\0.8.0b\detail_tactics\ref074\`: `26_0.7.4_마이그.md`(회차 요약) · `27_명세검토_전술정의.md`(★전술마다 실제 판단 정의 · 방향 반대·거의 안 닿음·빠진 사본 목록 §2·§6) · `2026-11-25_0.7.4-명세검토_S1~S4.md`(전술별 명세 대조 원문) · `2026-11-25_0.7.4-창판정_REVIEW4.md` · `03_시행착오.md`(함정 — 착수 전 필독).
- **0.7.2 회차 창 판정(창별 의미·Src 근거·콜백 입력의 출발점)** = `F:\claude\tfm2\mods_report\tfm2_detail_tactics\RE\2026-11-11_0.7.2-창판정_<G1~G6>_*.md`·`2026-11-11_0.7.2-새전술4_창RE.md` + 기계판 `F:\claude\tfm2mods\MIG\_patchday\0.7.2\detail_tactics\re\<묶음>.json`. 0.7.2→0.7.3→0.7.4 는 창 뜻이 거의 그대로라(26 §1) 이것이 0.7.4 창의 뜻이다.
- 전술 설명 `F:\claude\tfm2\mods_report\tfm2_detail_tactics\00_기획_전술목록.md`·`19_실측12종_정식추가.md`·`22_0.7.0_승격구현.md`(§9 Caller 사례 구성 근거).
- 명세_074(0.7.4 AI 판단함수 명세 · 브랜치 `claude/teamfarmacy2-decompile-c7ab05` 의 `mods_report\tfm2_judge_verify\명세_074\`)는 필요할 때만 `git -C F:\claude\tfm2 show <브랜치>:<경로>` 로 읽는다.

## 확인 안 된 것 (★G1 만 먼저 확인해서 G1.md 맨 위에 적는다 · 다른 묶음은 결론을 가정하지 말고 Src 판정에 필요한 범위만 본다)
- 캐시 조회 헬퍼(0.7.4 `0xe83c00` · 캐시 `+0x238` 챔프 · `+0x288` Player · 엔티티 `+0x5b8`)의 신 자리와 바이트가 같은가. ⚠0.8.0b 는 챔피언 개체 필드가 Δ+0x78(앞)·Δ+0x88(뒤) 밀렸다(공통원인.md) — 엔티티 `+0x5b8` 류 변위가 그대로인지 특히 본다.
- Player `+0x810`(선수) · `+0x820`(팀) · `+0x8b0`(포지션)이 그대로인가(Athlete/GamePlayer Debug 표 구·신 대조 · 0.7.4 GamePlayer Debug `0x1a1bab0` · 0.7.2 회차 도구 `F:\claude\tfm2mods\MIG\_patchday\0.7.2\aiwide\tools\dbgfield.py`·`s13.py` 참고). 모드 사용처 = `F:\claude\tfm2mods\tfm2_detail_tactics\src\micro.rs`·`platform.rs`(상수 검색: `0x810`·`0x820`·`0x8b0`·`0x5b8`·`0x288`·`0x238`).

## 도구 (읽기 전용 · 파일을 안 쓴다)
```
cd F:\claude\tfm2mods\MIG\_patchday\0.8.0b\detail_tactics
python -X utf8 sbs.py <tactic_id | 창 이름 일부 | 구RVA> [-n 40]
```
- 창마다 ①추적기 판정·사유·제안 ②0.7.4 targets 원래 의미(asm·operand_meaning·branch taken/not_taken) ③구 owner 창 ±n 명령(`LOC 파일:행:열` = 패닉 Location, ▶=창) ④신 후보 ±n 명령. (처음 한 번은 Location 캐시를 만드느라 수 분 걸릴 수 있다)
- `re\tools\` (old|new 인자 = 0.7.4|0.8.0b):
  - `flow.py <old|new> <func_start> <func_end> <win_rva>...` : 진입 인자 라벨이 창 시점에 어디 있는지 전 경로 추적(Src 확정의 기본 도구 · chkstk 프롤로그 처리됨). `..\widen\fl.py <ret_rva>...` = 콜사이트 시점 flow.
  - `d.py`·`dz.py <old|new> START END` 디스어셈 · `dz.py <old|new> func RVA` 함수 전체 · `fcmp.py`·`fdiff.py`·`ndiff.py` 구/신 함수 비교 · `callers.py <old|new> <rva>...` E8 호출처 · `xref.py` 분기 포함 참조 · `dispscan.py <old|new> DISP` 변위 검색 · `hpscan.py` HP 패턴 검색 · `wincheck.py` 창 바이트 검사(신 exe).
  - `..\widen\pro.py <rva>` 프롤로그·rbp 덮어쓰기 · `..\widen\slotw.py <fn>:<disp>` 슬롯 쓰기/읽기 수(둘 다 신 exe).
- 직접 스크립트: `import sys; sys.path.insert(0, r'F:\claude\tfm2mods\MIG'); import aidiff as A` → `A.Img(path).code(rva, n)` · `.owner(rva)` · `A.find_locations(img)`. ⚠`python -I` 금지(`-X utf8` 사용). ⚠역슬래시 든 텍스트를 Bash heredoc 으로 파일에 쓰지 말 것(Write 도구를 쓴다 · 파이썬 안에선 `chr(92)`/`os.path.join`).
- AI 함수별 소스 변경(사라진/생긴 패닉 행·상수 변화) = `F:\claude\tfm2mods\MIG\_patchday\0.8.0b\aidiff.md`(크다 — grep 으로 해당 함수만).
- 0.7.4 targets 원본 = `F:\claude\tfm2mods\tfm2_detail_tactics\tools\targets\*_0.7.4.json` · 추적기 초안 = `F:\claude\tfm2mods\MIG\_patchday\0.8.0b\detail_tactics\track\draft_targets\*_0.8.0.json`.
- 콜백 입력표: `python -X utf8 calc_table.py` 를 돌리면 `calc_table.md` 가 생긴다(현행 0.7.4 sites.rs 기준 · 창×콜백 127 중 입력 있는 54 · 묶음 하나가 이미 만들었으면 그대로 읽는다). 콜백 소스 = `F:\claude\tfm2mods\tfm2_detail_tactics\src\extra_*.rs`·`verified_candidates.rs`.
- 임시 파일 = `C:\Users\jungs\AppData\Local\Temp\claude\80629c358b0eb6b3\be02832a-9fd8-48e1-8a59-d781acfc0bc8\scratchpad\dt080\<네 묶음>\` 에만(큰 출력 금지).
- Ghidra MCP `ghidra_beta`(8081)는 0.8.0b 가 아닐 수 있다 — 쓰지 말고 capstone 도구 + IDA 덤프로 충분하다.

## Src 표기 (micro.rs)
레지스터 번호 0=rax 1=rcx 2=rdx 3=rbx 4=rsp 5=rbp 6=rsi 7=rdi 8~15=r8~r15.
`reg:r`=레지스터 값 · `stack:d`=[rsp+d] · `mem:r:d`=[reg+d] · `stackmem:a:b`=[[rsp+a]+b] · `mem2`=[[reg+a]+b] · `{"kind":"caller","return_off":off,"cases":[{"ret_rva","src"}]}`=[rsp+off] 의 반환주소(콜사이트 RVA)로 경우를 골라 그 Src · `CachePlayer`/`CacheSlot` = 캐시에서 Player 를 찾는 형식. 모두 창 시점 rsp 기준이다(프레임 크기가 바뀌면 스택 변위가 바뀐다).
- ★0.8.0b 는 인라인이 늘어 **호출자 반환 주소(`caller`)가 사라진 경우**가 있다(전술 69). 그 경우 `caller` 를 고치려 하지 말고, 창이 들어간 본체의 자기 프레임에서 주체를 읽는 Src(`stack`·`stackmem`·`mem`)를 찾아 제시한다. 본체가 여러 벌이면 본체마다 창을 따로 잡는다(사본 = 지점 추가).

## 할 일 — 배정된 전술의 **모든 창**에 대해
1. **위치**: 신 후보가 맞는가(같은 비교·같은 의미의 값). 없거나 틀리면 신 owner 안(또는 다른 함수)에서 진짜 자리를 찾는다. 함수 분할·인라인·아웃라인·사본 복제 여부도 본다. SITE_MISSING·OWNER_MISSING 은 특히 — 같은 판단이 다른 함수로 옮겨갔는지 콜그래프·Location 행·IDA 덤프로 끝까지 찾는다.
2. **의미**: 비교 대상 값·소비 분기의 taken/not_taken 이 0.7.4 기록과 같은가. 창 주변 소스가 실제로 바뀌었다면 **무엇이** 바뀌었는지(조건 추가/삭제·비교 대상 교체·이동·삭제). aiwide 원문이 그 함수의 변화를 이미 설명하면 인용하고 창과의 관계만 판정한다.
3. **주체 Src·team_chk**: 신 코드에서 같은 대상을 가리키는지. ★**호출자 프레임을 읽는 Src**(`stackmem`·`caller` 하위·rbp 없는 owner 의 `mem:rbp`)는 추적기가 AUTO 로 통과시키는 사각지대다 — 호출자 슬롯이 그대로인지 직접 본다. Caller 는 ret_rva 전부·return_off(=프롤로그 push 수×8 + sub) 전부를 신 값으로 다시 계산하고, 호출처 수(콜사이트 전수)가 달라졌으면 새 호출처를 보고한다. ★Player/엔티티 구조체 변위(`+0x5b8` 등)를 Src 경로에 쓰면 0.8.0b 의 Δ+0x78/+0x88 이동에 걸리는지 본다.
4. **dynamic_hex**: 창 명령의 레지스터·형태·변위가 바뀌었으면 다시 쓴다(다른 레지스터 오염 없는지 포함).
5. ★**calc 콜백 입력**(`calc_table.md`): 그 전술의 `Compute` 콜백이 읽는 레지스터·프레임 슬롯·구조체 변위가 신 창 시점에도 같은 값인가. **창이 SAME 이어도 반드시 본다**(콜백 입력은 targets·추적기 어디에도 없다). 틀리면 새 입력을 제시한다. BattlePlan(0x4d8→0x518)·Blackboard 보폭(0x1010→0x1018)·핸들러 칸 이동(W1 ⑥·W2 C2 표)에 걸리는 변위는 특히.
6. **AUTO 전술**(추적기 전 창 SAME)도 배정돼 있으면 3·5·7항만 확인한다(창 재조사 불요). 문제없으면 grade=AUTO.
7. ★**사양 변화 평가**(유저가 가장 궁금해하는 것 — 이번 회차는 게임 AI 가 실제로 바뀌었다): 그 전술이 게임 안에서 하는 일이 0.7.4 → 0.8.0b 에서 달라졌는가. 창 안뿐 아니라 그 판단 함수의 **창 밖 로직**이 바뀌어 체감 효과가 달라지는지도 본다(aiwide 원문의 행동변화·새 조건·문턱 변화). 행번호만 밀린 것은 변화가 아니다.
   - `spec` = `NONE`(변화 없음) / `MINOR`(주변 변화, 효과 거의 같음) / `MAJOR`(전술의 효과·범위가 실제로 달라짐 — 전술 설명 수정이나 유저 판단 필요) / `DEAD`(더 쓸 수 없음 — 판단 삭제 등).
   - `spec_note` = 게임을 아는 사람에게 쉬운 말 한두 문장. 추정이면 「추정」이라고 쓴다.
   - ★27 문서 §2·§6 에 그 전술의 기존 정의 문제(방향 반대·거의 안 닿음·빠진 사본)가 있으면, 0.8.0b 에서 그 사정이 **달라졌는지**도 한 줄 적는다(예: 「빠진 사본이 0.8.0b 에선 한 함수로 합쳐져 창 하나로 다 듣게 됨」). 고칠지는 유저가 정한다.
8. ★**처리 제안**: 전술마다 하나 —
   - `PORT` 그대로 이식(의미·이름·범위 그대로) · `REDEFINE` 의미 수정(이름·설명·범위·기본값을 바꿔야 함 — 무엇을 어떻게) · `REDESIGN` 새 지점으로 재설계(같은 의도를 0.8.0b 의 다른 판단에서 구현 — 후보 지점 제시) · `DISABLE` 삭제·비활성(왜 더 의미가 없는지).
   - PORT 가 아니면 `user_text` 에 유저에게 보여 줄 한 문장(쉬운 말 · 바꾸는 이유와 바뀐 뒤 효과).
9. **새 경로·새 전술 후보**: 0.8.0b 가 같은 판단을 새 자리에서 부르면(새 호출처·새 사본) `new_paths` 에 적는다. 네 묶음 함수들 안에 0.8.0b 에서 **새로 생긴 판단 상수**(새 조건·새 문턱)가 있고 전술로 노출할 가치가 있으면 `new_candidates` 에 적는다 — 종합 §6 목록에 이미 있는 것이면 그 항목 이름을 쓰고 **창으로 잡을 수 있는 정확한 자리**(rva·asm·주체 Src 후보)를 보태는 것이 이번 회차의 가치다(값을 넣을지는 메인이 유저 승인 뒤 정한다).

창 판정 어휘(하나만):
- `EQUIV` — 같은 의미 · 추적기 제안(rva/src/team_chk/dyn) 그대로 써도 됨
- `EQUIV_FIX` — 같은 의미 · 단 rva/src/team_chk/dynamic/win/calc 중 고칠 것이 있음(정확한 신 값 제시)
- `CHANGED` — 창은 있으나 게임 로직이 바뀌어 전술 의미가 달라짐(무엇이 어떻게 · 대응 제안: 재정의/유지/비활성)
- `MOVED` — 로직이 다른 곳으로 옮겨감(신 위치·형태 제시 — 가능하면 fix 에 신 창 전 필드)
- `GONE` — 해당 로직이 0.8.0b 에서 사라짐(근거 제시)
- `UNSURE` — 정적으로 확정 불가(무엇이 막는지 · 런타임으로 무엇을 보면 되는지)

## 규칙
- **읽기 전용**: 게임 실행 금지 · targets/src/sites.rs/매니페스트/기준선 수정 금지. 쓰는 파일은 아래 결과 파일 2개 + 네 스크래치 폴더뿐.
- 모든 주장에 근거(구/신 RVA + 명령 인용, 또는 LOC 행, 또는 aiwide 원문 줄). 근거 없는 것은 「추정」이라고 쓴다.
- 판정에는 적용 범위를 쓴다("이 창은 …라서 CHANGED" — "불가능" 같은 단정 금지 · 「A 방식으로는」처럼 범위를 붙인다).
- 지점 교차: 창이 들어갈 바이트 길이(≥5 · E9 rel32)·분기 유입이 안전한지(창 안으로 점프 유입 없음, call/ret/RIP 상대 명령을 창이 품지 않음)는 `gen_sites.py` 가 검증하지만, 후보를 고를 때 미리 본다. 창을 다시 잡을 땐 0.7.4 창과 같은 규칙으로 잡는다.
- 같은 가설로 2번 실패하면 그 창은 `UNSURE` 로 남기고 다음으로 간다(무엇이 막는지만 적는다).

## 결과 파일 (둘 다 Write 도구로 · BOM 없는 UTF-8)
**`F:\claude\tfm2mods\MIG\_patchday\0.8.0b\detail_tactics\re\<묶음>.md`** — 맨 위 전술별 요약표(전술·창 수·창 판정 목록·등급·spec·처리 제안), 그 아래 창별 상세(근거 명령 인용), 끝에 새 전술 후보.

**`...\re\<묶음>.json`** — 메인이 승격 스크립트에 그대로 쓰는 기계용 판정:
```json
{"tactics": {"<tactic_id>": {
  "grade": "AUTO|A|B|C|D",
  "spec": "NONE|MINOR|MAJOR|DEAD",
  "spec_note": "쉬운 말",
  "def_note": "27 문서 기존 정의 문제가 0.8.0b 에서 달라졌는지(해당 없으면 빈 문자열)",
  "proposal": {"action": "PORT|REDEFINE|REDESIGN|DISABLE", "why": "근거 요지", "user_text": "PORT 가 아니면 유저용 한 문장"},
  "windows": {"<track.json 창 이름>": {
    "verdict": "EQUIV|EQUIV_FIX|CHANGED|MOVED|GONE|UNSURE",
    "fix": {}
  }},
  "add_windows": [{"from": "<기존 창 이름>", "fix": {"rva": "0x...", "...": "새 사본 창 전 필드"}, "why": "사본이 늘어난 근거"}],
  "calc_fix": [{"fn": "gank_deadline", "file": "extra_lane.rs", "old": "Mem(5,0xb8)", "new": "Mem(5,0xc8)", "why": "근거"}],
  "new_paths": ["ret 0x...: 설명"],
  "new_candidates": [{"where": "0x...", "asm": "cmp ..., N", "src": "주체 Src 후보", "meaning": "쉬운 말", "default": "N 의 뜻", "why": "노출 가치", "summary_ref": "종합 §6 항목 이름 또는 새것"}]
}}}
```
- 등급: `AUTO` 추적기 자동확정 그대로 / `A` 추적기 제안 그대로 승격 / `B` 값 고친 뒤 승격 / `C` 재설계 필요 / `D` 이번 버전 비활성 권고.
- `fix` 는 **추적기 제안과 달라지는 필드만** 쓴다(EQUIV 면 빈 객체). 쓸 수 있는 키 = 초안 스키마 그대로: 노브 창 `rva`·`asm`·`imm_at`·`src`·`team_chk`·`patch_start`·`prefix_hex` · extra 창 `rva`·`win_hex`·`first_len`·`first_asm`·`src`·`team_chk`·`dynamic_hex`·`function`·`tf`. 값 표기도 초안과 같게(rva 는 `"0x..."` 문자열, hex 는 공백 구분, src 는 위 표기 문자열 또는 caller 객체). SITE_MISSING 창처럼 추적기 제안이 비어 있으면 승격에 필요한 필드를 **전부** 쓴다.
- `add_windows` = 사본이 늘어 창을 더 잡아야 할 때만(전술 69 등). 없으면 빈 배열.
- 창 이름은 `track.json` 의 `windows[].name`(구 RVA 가 든 이름)을 그대로 쓴다. 배정 전술의 창이 하나도 빠지면 안 된다(AUTO 전술은 창 판정 생략 가능).
- JSON 은 쓴 뒤 `python -X utf8 -c "import json;json.load(open(r'<경로>',encoding='utf-8'))"` 로 파싱을 확인한다.

## 최종 응답
**요약표 + 눈에 띄는 발견 3~5줄 + PORT 가 아닌 처리 제안 목록 + 새 전술 후보**만(상세는 파일에). 한국어.
