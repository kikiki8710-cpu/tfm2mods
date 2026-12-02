# 0.8.0 베타 AI 변경 — 미확정 항목 해소(IDA) 공통 지침 (2026-12-02)

## 배경
0.7.4 → 0.8.0b AI 판단 변경을 묶음 W1~W9b·W7a·W7b 로 정적 조사했다(capstone 위주). 결론은 대부분 났지만 **뜻이 「추정」·「미확정」으로 남은 항목**이 있다. 너는 그중 네 갈래를 **IDA 9.4 디컴파일**로 확정한다.
- 종합 = `F:\claude\tfm2\.claude\worktrees\counterparty-swap-mechanics-341dd8\mods_report\_0.8.0b_AI변경점_종합.md`(§5 남은 불확실)
- 묶음 원문 = `F:\claude\tfm2mods\MIG\_patchday\0.8.0b\aiwide\W1.md`…`W9b.md`·`W7a.md`·`W7b.md`(각 ⑤절 = 무엇을 보면 풀리는지)
- 공통 원인·구조체 이동 = 같은 폴더 `공통원인.md` · 지침 원본 `BRIEF_AI.md`(규칙 동일)
- 0.7.4 판단 명세(구 기준 · 읽기만) = `F:\claude\tfm2\.claude\worktrees\teamfarmacy2-decompile-c7ab05\mods_report\tfm2_judge_verify\명세_074\`(함수목록.csv · 01~14 구역 md · 이름표.md · 공식이름.md)
- 0.7.4 IDA 디컴(구 쪽 대조용) = `F:\claude\tfm2\_tmp\ida_074\raw\<0.7.4 rva hex>.c`(AI 2,157개 · 없을 수 있음)

## IDA 도구 (0.8.0b)
- **이미 떠 둔 디컴 덤프** = `F:\claude\tfm2\_tmp\ida_080b\raw\<0.8.0b rva 소문자 hex, 0x 없이>.c` (2,374개). 먼저 여기서 찾아라.
- **없거나 xref·디스어셈·즉치 검색이 필요하면 질의 도구**:
  요청 JSON 을 네 스크래치 폴더에 Write 로 만들고 실행:
  `powershell -NoProfile -ExecutionPolicy Bypass -File F:\claude\tfm2\_tmp\ida_080b\run_query.ps1 -DbPath F:\claude\tfm2\_tmp\ida_080b\q\<네 갈래>.i64 -Req <요청.json> -Out <출력 폴더>`
  요청 키(전부 선택 · RVA 는 `"0x..."` 문자열): `decompile`·`disasm`·`xrefs_to`(코드·데이터 참조 + 참조 함수 시작)·`func_of`·`imm_search`(`{"value","start","end"}` · 즉치/변위 검색)·`bytes`(`{"rva","n"}`). 형식 상세 = `F:\claude\tfm2\_tmp\ida_080b\ida_query.py` 머리 주석.
  한 번에 ~16초 + 항목 수. **여러 항목을 한 요청에 몰아서** 보낼 것. **반드시 네 갈래 DB(`U1`~`U4`)만** 쓸 것(같은 DB 동시 사용 = 잠금 실패). 원본 `F:\claude\tfm2\tfm2_0.8.0b\TeamfightManager2.exe.i64` 는 절대 열지 말 것.
- capstone 도구도 그대로 쓸 수 있다: `F:\claude\tfm2mods\MIG\_patchday\0.8.0b\aiwide\tools\`(cdiff.py 등 · 그 폴더에서 `python -X utf8` · `-I` 금지).
- 구 exe 0.7.4 = `F:\claude\tfm2\tfm2_0.7.4\TeamfightManager2.exe` · 0.7.4 IDA DB 는 쓰지 말 것(다른 세션 자산).
- Ghidra 는 쓰지 말 것(아직 분석 중).

## 출력
- 결과 원문 = `F:\claude\tfm2mods\MIG\_patchday\0.8.0b\aiwide\<갈래>.md`(Write · BOM 없는 UTF-8). 구성:
  ① 항목별 판정 표 — `항목 · 이전 상태(추정/미확정) · 새 판정(확정/추정 유지/뒤집힘) · 근거(RVA + 디컴 줄 인용) · 쉬운 말 한 줄`
  ② 항목별 상세(디컴 인용은 필요한 부분만 · 변수 뜻을 주석으로)
  ③ **앞 묶음 판정의 정정**(묶음·행·옛 서술 → 새 사실) — 뒤집힌 게 있으면 반드시
  ④ 여전히 못 푼 것과 이유(무엇이 더 필요한지 — 런타임이면 런타임이라고)
- 최종 응답 = ①표 + ③정정만(≤50줄). 한국어.

## 규칙
- 읽기 전용(게임 실행 금지 · 모드 소스·MIG 정본·명세·지식베이스 쓰기 금지). 이 폴더 밖 쓰기는 네 스크래치 폴더만.
- 모든 주장에 근거(RVA + 디컴/디스어셈 줄). 디컴 변수 이름은 IDA 가 붙인 것이니 뜻은 네가 근거로 밝힐 것. 근거 없으면 「추정」.
- 「불가능」 단정 금지 — 「정적으로는 A 까지 확인, B 는 런타임 값 필요」처럼 범위를 쓴다.
- 역슬래시 든 텍스트를 Bash heredoc 으로 쓰지 말 것(깨짐) — Write 도구 사용.
