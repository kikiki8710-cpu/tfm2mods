# 0.8.0 정식 상세전술 창 판정 — 공통 지침 (2026-12-09)

## 상황
- TFM2 가 **0.8.0 베타(0.8.0b) → 0.8.0 정식**으로 올라갔다(12-09). 정식 패치노트가 「매치 엔진 AI 변경」·「자동 패치 로직 전체 개선」을 명시했고, 실제로 경기 AI 코드가 **크게 재구성**됐다:
  - aidiff(패닉 Location 기준) = AI 계층 1024→1059 함수 · **EDITED 289** · SHIFTED 357 · IDENTICAL 136 · 사라짐 242 · 새로 생김 277 (베타 회차는 EDITED 92).
  - 소스 모듈 분할·이름 변경: `plan\big_plan\battle.rs` → `battle\{focus,canon,reach,continuation,stake,dive}.rs` · `fight_model.rs` → `fight_model\cascade.rs` · `team_plan\objective_handlers.rs` → `objective_handlers\{nexus,open_power,take,line_objectives,commit,slot_objectives,threat,acquire}.rs` · `sub_plan\line_defense.rs` → `line_defense\lane_value.rs` · `finish_race.rs` → `finish_race\focus.rs` · 새 모듈 `free_dist.rs`(26) · `passive_line\recall_rules.rs` · `sub_plan\act_gates.rs` · `big_plan\lite_battle.rs` · `big_plan\obj_scene.rs` · **`ai_utils.rs` 새 함수 120개**(헬퍼 추출 추정).
  - ⟹ 모듈이 옮겨진 함수는 aidiff 에서 「사라짐+새로 생김」으로 잡혀 EDITED 수가 실제보다 클 수 있다(**추정**). 반대로 큰 함수가 쪼개져 비교 상수가 다른 함수로 옮겨간 실례가 있다: `lane_retreat_final` 의 owner `0x11f7c20`(5,737B)→`0x11f1fb0`(1,568B) 안에 `cmp …,0x32` 가 없다.
- 구 exe = `F:\claude\tfm2\tfm2_0.8.0b\TeamfightManager2.exe` · 신 exe = `F:\claude\tfm2\tfm2_0.8.0\TeamfightManager2.exe` (image base 0x140000000, RVA = abs − base).
- 모드 `tfm2_detail_tactics`(상세전술 v0.3.1 · 전술 106 · 창 242)는 게임 AI 판단함수 안의 **비교 상수 창**(예: `cmp rax, 0x23` = HP 35%)을 런타임에 내 팀 선수에 한해 바꾼다. 창마다 ①위치(RVA) ②창 바이트 ③값 필드 ④주체 `Src`(창 시점에 판단 대상 **Player 포인터**를 어디서 읽는지) ⑤`team_chk`(팀 번호를 어디서 읽는지·없을 수도) ⑥`dynamic_hex`(값 비교를 대신하는 손으로 쓴 조각) ⑦`tf`(값 변환 — `Compute` 면 Rust 콜백)가 있다.
- 자동 추적기 `track_update.py` 결과(0.8.0b→0.8.0): **전술 106 = AUTO 11 · REVIEW 95** · 창 242 = SAME 22 · REG_RENAME 21 · LOGIC_CHANGED 103 · SITE_MISSING 81 · OWNER_MISSING 15 · 「기본값 변경」2건(기지 방어 출동 기준 6→5·6→7 — ⚠추적기 스스로 「정렬 의심」 표시 · 0.7.2 회차엔 같은 전술의 「6→2」가 범위검사 오짝이었다). 전역 함수 대응맵 28% 뿐 — 재링크가 크다.
  파일 = `F:\claude\tfm2mods\MIG\_patchday\0.8.0\detail_tactics\track.md`·`track.json`·`review_queue.json` · 초안 `draft_targets\*_0.8.0.json`.
- 추적기는 **보수적으로** 표시한다. 동시에 그럴듯한 제안이 오답인 경우도 많았다(0.7.x 회차마다 손 정정 수십 줄 · 0.8.0b 회차 오짝 6건). 추적기 결론을 그대로 믿지도, 반대로 가정하지도 말고 **독립적으로** 판정한다.

## 이미 있는 것 (먼저 읽기 — 같은 일을 두 번 하지 말 것)
- ★**직전 회차(0.7.4→0.8.0b) 창 판정 원문** = `F:\claude\tfm2\mods_report\tfm2_detail_tactics\RE\2026-12-03_0.8.0b-창판정_G<n>_*.md`(네 묶음과 같은 번호) + 기계판 `F:\claude\tfm2mods\MIG\_patchday\0.8.0b\detail_tactics\re\G<n>.json` — **구(0.8.0b) 창의 뜻·Src 근거·콜백 입력의 출발점**이다. 새 전술 E005/E006 의 근거 = 같은 폴더 `RE\2026-12-03_0.8.0b-창판정_NEW_B_새전술후보_N10-N19.md`(N11·N19).
- 회차 요약 = `F:\claude\tfm2\mods_report\tfm2_detail_tactics\28_0.8.0b_대응조사.md`(§2 판정 · §2-D 추적기를 믿었으면 틀렸을 곳 · §2-E 전술 69 재설계 · §2-F 콜백 입력) · 함정 = 같은 폴더 `03_시행착오.md` 의 0.8.0b 절(착수 전 필독).
- 묶음 배정 = `F:\claude\tfm2mods\MIG\_patchday\0.8.0\detail_tactics\re\groups.json`(전술마다 창 수·추적기 코드·owner 구→신·`aidiff` = 그 owner 의 aidiff.md 절 줄번호 — null 이면 aidiff 의 AI 계층 밖이거나 대응을 못 찾은 owner).
- AI 함수별 소스 변경(사라진/생긴 패닉 행) = `F:\claude\tfm2mods\MIG\_patchday\0.8.0\aidiff.md`(크다 — grep 으로 해당 함수만). 「사라진 함수」·「새로 생긴 함수」 목록에서 owner 가 어디로 갔는지 단서를 찾는다(같은 모듈의 새 하위 파일·`ai_utils.rs` 새 함수).
- **디컴**: 구 = IDA 0.8.0b 덤프 `F:\claude\tfm2\_tmp\ida_080b\raw\<rva 소문자 16진 0x 없이>.c`(예: `f81400.c`). 신 = 메인 세션이 IDA 자동분석 중(`F:\claude\tfm2\tfm2_0.8.0\`) — 덤프 `F:\claude\tfm2\_tmp\ida_080\raw\` 가 생기면 쓰고, 없으면 capstone 도구만으로 판정한다(IDA·Ghidra 를 직접 띄우지 말 것). 디컴은 읽기 쉬우나 스택 변위·레지스터는 **기계어(capstone)로 확정**한다. Ghidra MCP 는 0.8.0 정식이 아닐 수 있다 — 쓰지 말 것.

## 확인 안 된 것 (★G1 만 먼저 확인해서 G1.md 맨 위에 적는다 · 다른 묶음은 결론을 가정하지 말고 Src 판정에 필요한 범위만 본다)
- 캐시 조회 헬퍼(0.8.0b `0xf482d0` · 캐시 칸 `+0x210` 챔프 · `+0x260` Player)의 신 자리와 바이트가 같은가. 엔티티 id `+0x640`·HP `+0x6f0`/최대HP `+0x6a8`(0.8.0b) 그대로인가.
- Player `+0x870`(선수) · `+0x880`(팀) · `+0x910`(포지션)(0.8.0b · GamePlayer Debug `0x194a810`)이 그대로인가. 도구 = `F:\claude\tfm2mods\MIG\_patchday\0.7.2\aiwide\tools\dbgfield.py`·`s13.py`(구 회차 · 버전 경로만 바꿔 복사해 쓴다). 모드 사용처 = `F:\claude\tfm2mods\tfm2_detail_tactics\src\micro.rs`·`platform.rs`·`verified_candidates.rs`(상수 검색 `0x870`·`0x880`·`0x910`·`0x640`·`0x260`·`0x210`).

## 도구 (읽기 전용 · 파일을 안 쓴다)
```
cd F:\claude\tfm2mods\MIG\_patchday\0.8.0\detail_tactics
python -X utf8 sbs.py <tactic_id | 창 이름 일부 | 구RVA> [-n 40]
```
- 창마다 ①추적기 판정·사유·제안 ②0.8.0b targets 원래 의미(asm·operand_meaning·branch·src·team_chk) ③구 owner 창 ±n 명령(`LOC 파일:행:열` = 패닉 Location, ▶=창) ④신 후보 ±n 명령.
- `re\tools\` (old|new 인자 = 0.8.0b|0.8.0):
  - `flow.py <old|new> <func_start> <func_end> <win_rva>...` : 진입 인자 라벨이 창 시점에 어디 있는지 전 경로 추적(Src 확정의 기본 도구 · chkstk 프롤로그 처리됨). `..\widen\fl.py <ret_rva>...` = 콜사이트 시점 flow.
  - `d.py`·`dz.py <old|new> START END` 디스어셈 · `dz.py <old|new> func RVA` 함수 전체 · `fcmp.py`·`fdiff.py`·`ndiff.py` 구/신 함수 비교 · `callers.py <old|new> <rva>...` E8 호출처 · `xref.py` 분기 포함 참조 · `dispscan.py <old|new> DISP` 변위 검색 · `hpscan.py` HP 패턴 검색 · `wincheck.py` 창 바이트 검사(신 exe).
  - `..\widen\pro.py <rva>` 프롤로그·rbp 덮어쓰기 · `..\widen\slotw.py <fn>:<disp>` 슬롯 쓰기/읽기 수(둘 다 신 exe).
  - (처음 실행 때 Location 캐시 pkl 을 만드느라 수 분 걸릴 수 있다 — 여러 묶음이 동시에 만들면 느리니 오래 걸려도 기다린다.)
- 직접 스크립트: `import sys; sys.path.insert(0, r'F:\claude\tfm2mods\MIG'); import aidiff as A` → `A.Img(path).code(rva, n)` · `.owner(rva)` · `A.find_locations(img)`. ⚠`python -I` 금지(`-X utf8` 사용).
- 구 0.8.0b targets 원본 = `F:\claude\tfm2mods\MIG\_patchday\0.8.0\detail_tactics\targets_080b\*_0.8.0.json`(★`tools\targets\*_0.8.0.json` 은 승격 때 덮일 수 있으니 이 사본을 읽는다) · 추적기 초안 = `...\0.8.0\detail_tactics\draft_targets\*_0.8.0.json`.
- 콜백 입력표: `python -X utf8 calc_table.py` → `calc_table.md`(현행 v0.3.1 sites.rs 기준 · 묶음 하나가 이미 만들었으면 그대로 읽는다). 콜백 소스 = `F:\claude\tfm2mods\tfm2_detail_tactics\src\extra_*.rs`·`verified_candidates.rs`.
- 임시 파일 = `C:\Users\jungs\AppData\Local\Temp\claude\s\462977279786\scratchpad\dt080\<네 묶음>\` 에만(큰 출력 금지).
- ★**파일 쓰기**: Write 도구가 없으면 python 으로 쓴다. 이때 **경로는 슬래시(`F:/claude/...`)** 로 쓰고 Bash heredoc 안에 역슬래시를 넣지 않는다(heredoc 이 `\\`→`\` 로 줄여 경로가 제어문자로 깨진다 — 재발 4회+). 쓴 뒤 제어문자(\x00-\x08,\x0b,\x0c,\x0e-\x1f) 스캔.

## Src 표기 (micro.rs)
레지스터 번호 0=rax 1=rcx 2=rdx 3=rbx 4=rsp 5=rbp 6=rsi 7=rdi 8~15=r8~r15.
`reg:r`=레지스터 값 · `stack:d`=[rsp+d] · `mem:r:d`=[reg+d] · `stackmem:a:b`=[[rsp+a]+b] · `mem2`=[[reg+a]+b] · `{"kind":"caller","return_off":off,"cases":[{"ret_rva","src"}]}`=[rsp+off] 의 반환주소(콜사이트 RVA)로 경우를 골라 그 Src · `CachePlayer`/`CacheSlot` = 캐시에서 Player 를 찾는 형식. 모두 창 시점 rsp 기준이다(프레임 크기가 바뀌면 스택 변위가 바뀐다).
- 인라인·함수 분할로 **호출자 반환 주소(`caller`)가 사라지거나 새로 생길 수 있다**(0.8.0b 전술 69 선례). 사라졌으면 창이 들어간 본체의 자기 프레임에서 주체를 읽는 Src 를 찾는다. 본체가 여러 벌이면 본체마다 창을 따로 잡는다(사본 = 지점 추가 · `add_windows`).

## 할 일 — 배정된 전술의 **모든 창**에 대해
1. **위치**: 신 후보가 맞는가(같은 비교·같은 의미의 값). 없거나 틀리면 신 owner 안(또는 **쪼개져 나간 새 함수** — owner 의 신 callee·aidiff 「새로 생긴 함수」의 같은 모듈 하위 파일·`ai_utils.rs`·`free_dist.rs`)에서 진짜 자리를 찾는다. SITE_MISSING·OWNER_MISSING 은 특히 — 같은 판단이 다른 함수로 옮겨갔는지 콜그래프·Location 행·디컴으로 끝까지 찾는다.
2. **의미**: 비교 대상 값·소비 분기의 taken/not_taken 이 0.8.0b 기록과 같은가. 창 주변 소스가 실제로 바뀌었다면 **무엇이** 바뀌었는지(조건 추가/삭제·비교 대상 교체·이동·삭제·상수값 변경).
3. **주체 Src·team_chk**: 신 코드에서 같은 대상을 가리키는지. ★**호출자 프레임을 읽는 Src**(`stackmem`·`caller` 하위·rbp 없는 owner 의 `mem:rbp`)는 추적기가 AUTO 로 통과시키는 사각지대다 — 직접 본다. Caller 는 ret_rva 전부·return_off(=프롤로그 push 수×8 + sub) 전부를 신 값으로 다시 계산하고, 호출처 수가 달라졌으면 새 호출처를 보고한다.
4. **dynamic_hex**: 창 명령의 레지스터·형태·변위가 바뀌었으면 다시 쓴다(다른 레지스터 오염 없는지 포함).
5. ★**calc 콜백 입력**(`calc_table.md`): 그 전술의 `Compute` 콜백이 읽는 레지스터·프레임 슬롯·구조체 변위가 신 창 시점에도 같은 값인가. **창이 SAME 이어도 반드시 본다**(콜백 입력은 targets·추적기 어디에도 없다). 틀리면 새 입력을 제시한다.
6. **AUTO 전술**(추적기 전 창 SAME)도 3·5·7항은 확인한다(창 재조사 불요). 문제없으면 grade=AUTO.
7. ★**사양 변화 평가**(유저가 가장 궁금해하는 것): 그 전술이 게임 안에서 하는 일이 0.8.0b → 0.8.0 에서 달라졌는가. 창 안뿐 아니라 그 판단 함수의 **창 밖 로직**이 바뀌어 체감 효과가 달라지는지도 본다(새 조건·문턱 변화·새 우회 경로). 행번호만 밀리거나 함수가 옮겨진 것은 변화가 아니다.
   - `spec` = `NONE`(변화 없음) / `MINOR`(주변 변화, 효과 거의 같음) / `MAJOR`(전술의 효과·범위가 실제로 달라짐 — 전술 설명 수정이나 유저 판단 필요) / `DEAD`(더 쓸 수 없음 — 판단 삭제 등).
   - `spec_note` = 게임을 아는 사람에게 쉬운 말 한두 문장. 추정이면 「추정」이라고 쓴다.
   - ★**게임이 기본값(비교 상수)을 바꿨으면** 반드시 `value_change` 에 구→신 값과 근거를 적는다(기획 판단 = 유저 몫). 추적기 「6→5」·「6→7」(기지 방어)은 G5 가 확정한다.
8. ★**처리 제안**: 전술마다 하나 — `PORT` 그대로 이식 · `REDEFINE` 의미 수정(이름·설명·범위·기본값을 바꿔야 함) · `REDESIGN` 새 지점으로 재설계(후보 지점 제시) · `DISABLE` 이번 버전 비활성(왜 더 의미가 없는지). PORT 가 아니면 `user_text` 에 유저에게 보여 줄 한 문장(쉬운 말).
9. **새 경로·새 전술 후보**: 0.8.0 이 같은 판단을 새 자리에서 부르면 `new_paths` 에. 네 묶음 함수들 안에 정식에서 **새로 생긴 판단 상수**가 있고 전술로 노출할 가치가 있으면 `new_candidates` 에(이번 회차의 주 목적은 아니다 — 눈에 띈 것만).

창 판정 어휘(하나만):
- `EQUIV` — 같은 의미 · 추적기 제안(rva/src/team_chk/dyn) 그대로 써도 됨
- `EQUIV_FIX` — 같은 의미 · 단 rva/src/team_chk/dynamic/win/calc 중 고칠 것이 있음(정확한 신 값 제시)
- `CHANGED` — 창은 있으나 게임 로직이 바뀌어 전술 의미가 달라짐(무엇이 어떻게 · 대응 제안)
- `MOVED` — 로직이 다른 곳으로 옮겨감(신 위치·형태 제시 — fix 에 신 창 전 필드)
- `GONE` — 해당 로직이 0.8.0 에서 사라짐(근거 제시)
- `UNSURE` — 정적으로 확정 불가(무엇이 막는지 · 런타임으로 무엇을 보면 되는지)

## 규칙
- **읽기 전용**: 게임 실행 금지 · targets/src/sites.rs/매니페스트/기준선 수정 금지. 쓰는 파일은 아래 결과 파일 2개 + 네 스크래치 폴더뿐.
- 모든 주장에 근거(구/신 RVA + 명령 인용, 또는 LOC 행, 또는 aidiff 줄). 근거 없는 것은 「추정」이라고 쓴다.
- 판정에는 적용 범위를 쓴다(「A 방식으로는」처럼 · "불가능" 단정 금지).
- 지점 교차: 창이 들어갈 바이트 길이(≥5 · E9 rel32)·분기 유입 안전(창 안으로 점프 유입 없음, call/ret/RIP 상대 명령을 창이 품지 않음)은 `gen_sites.py` 가 검증하지만 후보를 고를 때 미리 본다. 창을 다시 잡을 땐 0.8.0b 창과 같은 규칙으로 잡는다.
- 같은 가설로 2번 실패하면 그 창은 `UNSURE` 로 남기고 다음으로 간다(무엇이 막는지만 적는다).

## 결과 파일 (BOM 없는 UTF-8)
**`F:/claude/tfm2mods/MIG/_patchday/0.8.0/detail_tactics/re/<묶음>.md`** — 맨 위 전술별 요약표(전술·창 수·창 판정 목록·등급·spec·처리 제안), 그 아래 창별 상세(근거 명령 인용), 끝에 새 전술 후보.

**`.../re/<묶음>.json`** — 메인이 승격 스크립트에 그대로 쓰는 기계용 판정(0.8.0b 회차와 같은 스키마 + `value_change`):
```json
{"tactics": {"<tactic_id>": {
  "grade": "AUTO|A|B|C|D",
  "spec": "NONE|MINOR|MAJOR|DEAD",
  "spec_note": "쉬운 말",
  "value_change": null,
  "proposal": {"action": "PORT|REDEFINE|REDESIGN|DISABLE", "why": "근거 요지", "user_text": "PORT 가 아니면 유저용 한 문장"},
  "windows": {"<track.json 창 이름>": {"verdict": "EQUIV|EQUIV_FIX|CHANGED|MOVED|GONE|UNSURE", "fix": {}}},
  "add_windows": [{"from": "<기존 창 이름>", "fix": {"rva": "0x...", "...": "새 사본 창 전 필드"}, "why": "사본이 늘어난 근거"}],
  "drop_windows": [{"name": "<창 이름>", "why": "사본이 줄어 지울 근거"}],
  "calc_fix": [{"fn": "gank_deadline", "file": "extra_lane.rs", "old": "Mem(5,0xb8)", "new": "Mem(5,0xc8)", "why": "근거"}],
  "new_paths": ["ret 0x...: 설명"],
  "new_candidates": [{"where": "0x...", "asm": "cmp ..., N", "src": "주체 Src 후보", "meaning": "쉬운 말", "default": "N 의 뜻", "why": "노출 가치"}]
}}}
```
- `value_change` = 게임 기본값이 바뀌었을 때만 `{"window": "<창 이름>", "old": N, "new": M, "meaning": "쉬운 말", "evidence": "근거"}`(여러 개면 배열).
- 등급: `AUTO` 추적기 자동확정 그대로 / `A` 추적기 제안 그대로 승격 / `B` 값 고친 뒤 승격 / `C` 재설계 필요 / `D` 이번 버전 비활성 권고.
- `fix` 는 **추적기 제안과 달라지는 필드만** 쓴다(EQUIV 면 빈 객체). 쓸 수 있는 키 = 초안 스키마 그대로: 노브 창 `rva`·`asm`·`imm_at`·`src`·`team_chk`·`patch_start`·`prefix_hex` · extra 창 `rva`·`win_hex`·`first_len`·`first_asm`·`src`·`team_chk`·`dynamic_hex`·`function`·`tf`. 값 표기도 초안과 같게(rva 는 `"0x..."` 문자열, hex 는 공백 구분, src 는 위 표기 문자열 또는 caller 객체). ★추적기 제안이 비어 있거나 틀린 창(SITE_MISSING·OWNER_MISSING·오짝)은 승격에 필요한 필드를 **전부** 쓴다(초안 `draft_targets\*.json` 의 그 창 항목을 보고 빈 칸을 다 채운다).
- 창 이름은 `track.json` 의 `windows[].name`(구 RVA 가 든 이름)을 그대로 쓴다. 배정 전술의 창이 하나도 빠지면 안 된다(AUTO 전술은 창 판정 생략 가능).
- JSON 은 쓴 뒤 `python -X utf8 -c "import json;json.load(open(r'<경로>',encoding='utf-8'))"` 로 파싱을 확인한다.

## 최종 응답
**요약표 + 눈에 띄는 발견 3~5줄 + PORT 가 아닌 처리 제안 목록 + 기본값이 바뀐 전술 + UNSURE 창 목록**만(상세는 파일에). 한국어.
