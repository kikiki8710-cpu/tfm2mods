# bsim — Ghidra BSim 으로 AI 계층 함수 버전간 대응 (aidiff 보완)

> 2026-09-30 시범 · 0.6.1 → 0.6.2 · Ghidra 12.1.2 내장 BSim(추가 설치 없음) · 결과 = `out_061_062\`

## 왜
`aidiff.py` 는 패닉 Location 으로 AI 함수를 짝짓는다. 자매 함수도 가르기 때문에 정확하다.
하지만 **Location 이 없는 함수는 보지 못한다**(AI 주소범위 안에서 0.6.2 기준 약 4,460개 · 1.07MB).
BSim(디컴파일러 P-code 특징 벡터의 코사인 유사도)이 그 빈칸을 채운다.

## 역할 분담 (실측 근거 = 아래 결과)
- **Location 있는 함수 = aidiff 가 정본.** BSim 은 교차검증용으로만 쓴다(raw top-1 약 80% — 자매 복제가 유사도 1.0 동률이 되기 때문).
- **Location 없는 함수 = BSim.** 채택 규칙은 `s1>=0.95 & (s1-s2)>=0.02 & 상호최선`.
- **aidiff NEW 판정** = BSim top1 이 높으면 「복제·이동된 기존 코드」, 낮으면 진짜 신규.

## 실행 (전체 약 15분 · GUI 프로젝트와 무관한 별도 임시 프로젝트)
```
python -X utf8 MIG\bsim\prep.py <구exe> <신exe>      # funcs0xx.txt(비-chained pdata · AI범위±64K) + truth.json(aidiff 짝)
set GHIDRA_HEADLESS_MAXMEM=12G
analyzeHeadless <tmp>\gproj BSIMP -import <tmp>\old.exe <tmp>\new.exe -noanalysis        # 약 1.5분
analyzeHeadless <tmp>\gproj BSIMP -process new.exe -noanalysis -scriptPath MIG\bsim ^
    -postScript BsimPilot.java <작업폴더(/구분)> old.exe funcs062.txt funcs061.txt        # 약 13분(8스레드)
python -X utf8 MIG\bsim\evalb.py                      # 작업폴더의 bsim_out.tsv + truth.json 평가
```
- ⚠prep 의 출력 파일명은 `funcs061/062.txt` 로 고정돼 있다(태그 하드코딩). 다른 버전이면 prep.py 의 tag 를 고칠 것.
- `-noanalysis` 여도 된다. 로더가 .pdata 로 함수를 이미 만들어 둔다(스크립트의 함수 생성 = 0건).
- exe 두 개를 **다른 파일명으로 복사해서** 임포트할 것(같은 이름이면 프로젝트 안에서 충돌).

## 0.6.1 → 0.6.2 결과 (2026-09-30)
| 항목 | 값 |
|---|---|
| 벡터 생성 | 신 5,289 / 구 4,677 (구 쪽은 트랜잭션 탓에 느림 · 합계 793s) |
| Location 정답쌍 raw top-1 | IDENTICAL 79.1% · SHIFTED 84.5% · EDITED 74.4% |
| 오답 성격 | 거의 전부 **자매 복제**(유사도 1.0 동률 · 정답이 top3 안) = aidiff 문서의 실측과 같음 |
| 채택규칙 `s1>=0.95 & 격차>=0.02` | 810쌍 중 459 채택 · **정밀도 99.8%** |
| Location 없는 함수 채택(+상호최선) | **725개**(벡터 40 이상 512) — aidiff 로는 0 |
| 벡터 크기 분포(Location 없음) | <10: 1,912 · <40: 1,518 · <200: 932 · ≥200: 98 → 작은 함수는 신뢰 불가 |
| NEW 38 중 기존 코드 대응 | `0xe08ba0`(ganker.rs) = 구 `0xf641e0`/신 `0xe06f50`(cover.rs 713B) **유사도 1.0 복제** · `0xd57780`(handler.rs) ≈ 구 `0xd59bb0`(Location 없던 함수) 0.979 · `0xda4a90` ≈ 구 `0xdd5020` 0.913 · 나머지 대부분 <0.7 = 진짜 신규 |

## 한계
- 정밀도 99.8% 는 **Location 있는 함수에서 잰 값**이다. Location 없는 함수는 대체로 더 작고 제네릭해서 실제 정밀도는 이보다 낮을 수 있다(**미검증**).
- 이름을 옮기려면 구버전 쪽에 이름이 있어야 한다. 0.6.x 는 SDK IR 이 없으므로 이름의 원천은 0.5.8 dllmatch/aimap 을 버전마다 사슬로 이어 받는 것뿐이다.
- 「코드가 바뀌었는지」는 알려 주지만 「무엇으로 바뀌었는지」는 알려 주지 않는다. EDITED/NEW 의 본문은 여전히 디스어셈이나 디컴파일로 읽어야 한다.

## 주간 루틴 1단계 (09-30 0.6.2 첫 운영)
1. `aidiff.py 구 신` (3분) → 2. BSim(위 절차 · 15분) → 3. `specdiff.py --old 구 --new 신 -o …` (명세 원장 대비)
4. `triage.py` (specdiff 대상 × 원장 × judge_verify 상태원장 DIFF=0 기록) → 5. `lostfind.py` (LOST/GUESS 를 BSim 으로 역조회)
- 0.6.2 실측: 재분석 111(EDITED 44 · CODECHG 45 · LOST 18 · GUESS 4) + 원장 밖 NEW 38 · LOST 중 ≥0.9 복구 6 · 0.7~0.9 후보 5 · 쌍둥이 6 은 BSim 불가
