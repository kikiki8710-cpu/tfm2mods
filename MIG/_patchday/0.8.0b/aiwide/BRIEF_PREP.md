# 0.8.0 베타 AI 판단함수 변경 — 준비 단계 지침 (2026-12-02)

## 목표
게임 0.7.4 → **0.8.0 베타**(스팀 베타 브랜치 · exe 101,949,952B · sha256 `2EAC6113C30D17C0…`)에서 경기 AI 판단함수가
**실제로 바뀐 곳을 빠짐없이 골라내고**, 다음 단계(묶음별 의미 조사 에이전트들)가 바로 집을 수 있는 **묶음 목록**과
**공통 원인(구조체 배치·vtable 슬롯 이동처럼 뜻 없는 차이) 표**를 만든다. 함수 하나하나의 뜻 해석은 이 단계 몫이 아니다.

## 재료
- 구 exe = `F:\claude\tfm2\tfm2_0.7.4\TeamfightManager2.exe` (0.7.4 · sha256 `C74955E1…`)
- 신 exe = `F:\claude\tfm2\tfm2_0.8.0b\TeamfightManager2.exe`
- image base 0x140000000 · RVA = abs − base.
- 콜그래프 = `F:\claude\tfm2mods\_cg_074.pkl` · `F:\claude\tfm2mods\_cg_080b.pkl`
- 자동 대조(aidiff, Location 기준) = `F:\claude\tfm2mods\MIG\_patchday\0.8.0b\aidiff.md`
  요약: AI 계층 931 → 1024 · EDITED 92 · SHIFTED 475 · IDENTICAL 347 · 사라짐 17 · 새로 생김 110.
- 도구 = `F:\claude\tfm2mods\MIG\_patchday\0.8.0b\aiwide\tools\` (0.7.2 회차 도구 사본 · 버전 문자열만 치환됨).
  ⚠`python -X utf8` 로, **그 폴더에서** 실행 · `-I` 금지(같은 폴더 모듈 import).
  - `full074.pkl`·`full080b.pkl`·`s1.pkl` = `mkfull.py` 산출물(메인 세션이 이미 돌림 — 없으면 `mkfull.py` 를 먼저).
  - ⚠**0.7.2 전용 규칙이 남아 있다 — 반드시 0.8.0b 값으로 다시 정할 것**:
    `rev\semlib.py` 의 `NORM`(비워 둠) · `rev\triage080b.py`·`rev\rbpv080b.py` 의 `slot_new`·`SLOT`·`LAYOUT`·`LAYOUT_WEAK`
    (지금 값은 0.7.1→0.7.2 의 vtable 4메서드 삽입·Blackboard 보폭 0xf18→0x1010 등 — 이번 회차엔 틀린 값이다).
- 이전 회차 본보기(형식·절차를 그대로 따를 것):
  - 절차·산출물 형식 = `F:\claude\tfm2mods\MIG\_patchday\0.7.2\aiwide\공통원인.md` (맨 위 「다시 돌리는 순서」, ①통계 ②공통원인 ③묶음표)
  - 묶음 목록 형식 = `F:\claude\tfm2mods\MIG\_patchday\0.7.2\aiwide\lists\W1.txt` 등 · 공통 지침 = `…\0.7.2\aiwide\BRIEF_AI.md`
- **기존 분석(명세_074)** = `F:\claude\tfm2\.claude\worktrees\teamfarmacy2-decompile-c7ab05\mods_report\tfm2_judge_verify\명세_074\함수목록.csv`
  (0.7.4 판단 함수 2,015개 · 열 `rva_0.7.4`·`파일`·`구역`·`이름` …). 읽기만 할 것(다른 브랜치 워크트리 — 쓰기 금지).

## 할 일
1. 파이프라인을 0.7.2 `공통원인.md` 맨 위 순서대로 돈다:
   `rev\gmap.py` → `rev\sweep080b.py`(1차) → `rev\unk.py` → `rev\sweep080b.py`(2차) → (공통 원인 확정·표 채우기) → `rev\triage080b.py` → `rev\rbpv080b.py` → `rev\orph.py > ..\lists\orphans.txt` → `rev\bucket080b.py` → `mkw9.py`.
2. **공통 원인을 이번 회차 값으로 찾는다**: 1차 sweep 의 토큰 차이 빈도(「구에서 사라진 값 ↔ 신에서 생긴 값, 개수 같음」 함수 수)로
   - Blackboard 팀별 보폭·BigPlan 크기 같은 `imul`/memcpy 크기 이동 → `NORM`
   - 효과(엔티티) trait 등 vtable 슬롯 이동 → `slot_new` (0.7.2 처럼 `.rdata` vtable 메서드 지문 정렬로 **근거를 잡고** 넣을 것. 근거 없는 추정 사상 금지)
   - 필드 기준 오프셋 이동 → `LAYOUT`(확실) / `LAYOUT_WEAK`(작은 수)
   각 항목마다 **표본 RVA(구·신)와 명령**을 적는다. 근거가 약하면 표에 넣지 말고 「미판정 후보」로 적는다.
3. 묶음 나누기: 0.7.2 처럼 W1~ 로(한 묶음 = 에이전트 한 명이 반나절에 읽을 양 · 모듈 경계 존중). game-core 의 AI 관련(시뮬·Blackboard·이적·아이템 구매) 변화는 W9 계열로 따로. **새로 생긴 game-ai 함수 110개도 모듈별로 묶음에 넣는다**(새 모듈 `relocation.rs` · 크게 불어난 `finish_race.rs`·`tick_memo.rs`·`action_score.rs`·`line_gank\ganker.rs`·`passive_line.rs`·`objective_handlers.rs`·`game_finish.rs` 주목).
   묶음 수는 **8개 이하**로(다음 단계 에이전트 수 상한).
4. **명세_074 대응표**: `함수목록.csv` 2,015행 각각에 0.8.0b 짝 RVA 와 판정을 붙인 `…\0.8.0b\aiwide\spec074_map.csv` 를 만든다
   (열 추가: `rva_0.8.0b`, `aidiff판정`(EDITED/SHIFTED/IDENTICAL/GONE/위치정보없음), `의미토큰`(차이없음/잡음/재검/짝없음), `묶음`).
   Location 없는 보조 함수는 gmap 해시 짝·unk 투표 짝으로 잇는다. 못 이은 것은 `짝없음` 으로 남기고 수를 센다.

## 산출물 (전부 `F:\claude\tfm2mods\MIG\_patchday\0.8.0b\aiwide\` 아래)
- `공통원인.md` — 0.7.2 판과 같은 꼴(①대조 통계 ②공통 원인 표(근거 포함) ③묶음표) + **④명세_074 대응 요약**(구역 01~14 별: 짝 있음/재검/잡음/짝없음/사라짐 수).
- `lists\W*.txt`·`lists\orphans.txt` · `spec074_map.csv`.
- 도구를 고쳤으면 그 파일 안 주석에 「0.8.0b: 무엇을 왜」.

## 지킬 것
- 정적 분석만(capstone). 게임 실행 금지. Ghidra/IDA 는 지금 분석 중이라 쓰지 말 것(DB 잠금).
- 이 폴더 밖에는 쓰지 말 것(지식베이스·메모리·다른 워크트리 쓰기 금지 — 기록은 메인 세션이 한다).
- 역슬래시 든 텍스트를 Bash heredoc 으로 쓰지 말 것(`\\`→`\` 로 깨짐). 파일은 Write/Edit 도구로.
- 각 주장엔 근거(표본 RVA·명령·빈도). 근거 없으면 「추정」.

## 반환
최종 보고는 짧게: ①통계(공통원인.md ① 꼴) ②확정한 공통 원인 표 요약 ③묶음별 행 수·주제 한 줄 ④명세_074 대응 요약 ⑤막힌 것·미판정.
