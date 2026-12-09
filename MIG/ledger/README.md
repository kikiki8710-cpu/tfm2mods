# MIG\ledger — 분석 지식 버전 승계 (2026-12-09 신설)

> 설계·이유 = REPORT `F:\claude\tfm2\mods_report\_분석지식_버전승계_설계.md`.
> 한 줄: **지식이 정본이고 주소는 버전마다 기계로 다시 만든다.** 옛 문서를 새 주소로 고쳐 쓰지 않고,
> 패치마다 「그 문서가 기대는 함수가 바뀌었나」만 판정해 재검증 대기열을 만든다.

## 도구
| 파일 | 하는 일 |
|---|---|
| `carry.py run` | 기준 주소록(`MIG\patchday\addrbook_<기준>.json` = 문서에서 수확한 주소)의 함수를 신 exe 로 옮기고 함수별 판정 → `carry.md`(문서별 승계 표·재검증 대기열) · `carry.json` |
| `carry.py affinity` | 신 exe 가 정식(0.7.4)·베타(0.8.0b) 중 어느 쪽에서 갈라졌나 — 게임 크레이트 함수의 같음 비율 |
| `grade_repin.py` | 사람이 확정한 재핀 맵(`MIG\repin_map_*.final.json`)을 정답지로 carry 대응을 채점(무표시 오답 = 0 이어야 쓴다) |
| `rehearse.py` | 위 셋 + 재료 만들기를 한 쌍에 묶는다: 그 시점 매니페스트 → kb_harvest·addrbook build → addrbook map → carry → 채점 → **`REHEARSALS.md`(경험 기록)에 한 줄**. `--old A --new B` · `--chain v1 v2 …` · `--live`(실전 = 출력 `MIG\_patchday\<신>\carry_from_<기준>\`) · `--force`(재료도 다시) |

판정 원리 = `aidiff.py` 와 같다(Rust 패닉 Location = 함수 신원 · 유사도 금지). 범위만 `game-ai` → `game-`(core·ai·view 전체).
Location 이 없는 작은 함수는 fnindex 골격(skel)이 신 exe 에서 유일하게 같을 때만 SKEL_SAME, 아니면 AMBIG/NOLOC(재검증).
첫 실행은 exe 마다 함수 신원 수집 몇 분(캐시 `MIG\_aidiff_<sha>_<prefix>_v6.pkl`), 이후 즉시.

⚠**쌍둥이 가드(TWIN)**: Location 집합이 똑같은 함수가 한쪽에 둘 이상이면(공용 인라인 코드) Location 이 신원을 못 가른다.
골격+크기가 양쪽에서 유일하게 같을 때만 믿고 아니면 TWIN(재검증). 이 가드가 없을 때 리허설에서 무표시 오답 1건이 났다.

**리허설 채점 (2026-12-09 · 정답 = 사람 확정 재핀 맵)** — 무표시 오답 0 일 때만 이 도구를 쓴다. 고치면 다시 돌릴 것:
```
python -X utf8 MIG\ledger\carry.py run --base-ver 0.7.3 --new-exe F:\claude\tfm2\tfm2_0.7.4\TeamfightManager2.exe --new-label 0.7.4 --addrmap MIG\_patchday\_rehearsal_carry_073_to_074\addrmap\addrmap.json --out MIG\_patchday\_rehearsal_carry_073_to_074
python -X utf8 MIG\ledger\grade_repin.py MIG\_patchday\_rehearsal_carry_073_to_074\carry.json MIG\repin_map_074.final.json --truth-old _fnidx_073.pkl --truth-new _fnidx_074.pkl
```
정식 0.7.3→0.7.4: 58쌍 맞음 44·재검증 표시 14·**무표시 오답 0** / 거꾸로 0.8.0b→0.7.4(`repin_map_080b_G1~4.final.json --reverse`): 125쌍 77·48·**0**.

**주소 힌트·교차 검사 (`--addrmap`, 2026-12-09)** — 기존 `addrbook.py map`(콜그래프·바이트 사영 엔진)의 결과를 함께 준다.
- 재검증 함수에 「주소 힌트」 열(채택/후보)을 붙인다. 판정은 바꾸지 않는다 — 볼 곳만 알려 준다.
- **CONFLICT**: 신원 대조는 유효인데 엔진이 채택한 주소와 다르면 재검증. 정답지 없이 매 패치 도는 자기 검사다.
- **WEAK**: 겹친 Location 1개 + 행 밀림(약한 짝)은 엔진 주소가 같은 곳일 때만 유효. `--addrmap` 없이 돌리면 약한 짝은 전부 WEAK.
- 엔진 `cands` 가 둘 이상인 행은 등급(SAME 포함)과 무관하게 **후보**로만 센다 — 바이트 동일 클론(drop glue)에서 엔진이 엉뚱한 사본을 SAME 으로 골랐다(0.6.3→0.6.4 CTX_DROP, 12-09 체인 리허설에서 발견한 첫 채택 오답).

| 리허설 | 재검증 중 힌트 | 힌트 채점(채택 맞음/틀림 · 후보 맞음/틀림) | 유효 판정 교차 검사 | CONFLICT 실제 |
|---|---|---|---|---|
| 정식 0.7.3→0.7.4 | 315 중 294 | 12/0 · 2/0 | 유효 772 중 불일치 0 | — |
| 베타 0.8.0b→0.7.4 | 2,990 중 ≈1,590 | 25/0 · 17/1 | CONFLICT 4 · WEAK 14 | carry 오답 3(entity.rs 2함수 맞바꿈 등)·엔진 오답 1 |
| 체인 0.5.8→0.7.4 열한 쌍 + 실전 0.8.0 (`rehearse.py`) | — | 합계 채택 167/0 · 후보 69/6 | 무표시 오답 0 (채점 11회) | 회차별 = `REHEARSALS.md` |

```
python -X utf8 MIG\patchday\addrbook.py map --book MIG\patchday\addrbook_<기준>.json --old-exe <기준exe> --new-exe <신exe> --new-ver <라벨> --old-pkl _fnidx_<기준tok>.pkl --new-pkl _fnidx_<신tok>.pkl --old-cg _cg_<기준tok>.pkl --new-cg _cg_<신tok>.pkl --out <폴더>\addrmap
```
(종료코드 1 = 검토 행 있음 · 정상. 실측 0.7.3 1,946행 3.5분 · 0.8.0b 10,236행 6분 · 프로세스당 메모리 2GB 안쪽)

## 재료가 준비돼 있어야 하는 것 (회차 끝 ⑧-2 — 이번부터 매 회차)
```
python -X utf8 MIG\patchday\kb_harvest.py --ver <버전> --exe <exe> --prev-exe <직전 exe> --since <설치 시각> [--manifest-dir <그 시점 매니페스트>] --out MIG\patchday\kb_rows_<버전>.json
python -X utf8 MIG\patchday\addrbook.py build --ver <버전> --exe <exe> --pkl _fnidx_<tok>.pkl --cg _cg_<tok>.pkl --extra MIG\patchday\kb_rows_<버전>.json --out MIG\patchday\addrbook_<버전>.json
```
- kb_harvest 는 2026-12-09 에 0.7~0.9·베타 꼬리(0.8.0b)를 읽게 고쳤다(그 전엔 정규식이 0.1~0.6 만 알아 0.7.0 이후 수확이 불가능했다 — 0.6.5 판 이후 주소록이 멈춘 까닭 중 하나로 **추정**. 다른 까닭은 ⑧-2 가 회차 끝 체크리스트에서 빠짐).
- 그 시점 매니페스트: 정식 갈래처럼 현행 매니페스트가 다른 버전 값이면 `run_patchday.materialize_manifests(<rev>, <버전>)` 로 꺼낸 폴더를 `--manifest-dir`(kb_harvest)·`MIG_MANIFEST_DIR`(addrbook) 로 준다.
- 2026-12-09 현재 있는 주소록: `addrbook_0.7.3.json`(1,946행) · `addrbook_0.7.4.json`(4,041행) · `addrbook_0.8.0b.json`(10,236행) · (구) `addrbook_0.6.5.json`.

## 패치날 (정식이든 베타든 같은 순서)
1. `run_patchday.py`(갈래 자동) — 모드 쪽은 기존 런북.
2. 갈래 확인: `python -X utf8 MIG\ledger\carry.py affinity --new-exe <신exe>` — 버전 문자열과 다른 결론이면 기준을 바꿔 다시.
3. 승계: `python -X utf8 MIG\ledger\rehearse.py --old <기준> --new <라벨> --live` (신 exe 백업 폴더 `F:\claude\tfm2\tfm2_<라벨>` 이 있어야 한다 — 매니페스트·map·carry 를 한 번에, `REHEARSALS.md` 에 「(실전)」 줄)
   - 손으로 할 때 = 위 `addrbook.py map` 다음 `carry.py run --base-ver <기준> --new-exe <신exe> --new-label <라벨> --addrmap <map 폴더>\addrmap.json --out <폴더>`.
   - 베타의 분석 지식을 정식에 사영할 때도 같은 명령(`--old 0.8.0b --new 0.7.5`).
   - 첫 실전 = 2026-12-09 0.8.0b→0.8.0(15:01 패치): 갈래 = 베타(같음 68.2% vs 정식 60.1%), 5,931 함수 중 유효 3,269(55%) · 경기 AI 플랜 계층 대량 변경. 보고서 `MIG\_patchday\0.8.0\carry_from_0.8.0b\carry.md`.
   - 그 회차 재핀(`repin_map_<신>.final.json`)이 끝나면 `rehearse.py --old <기준> --new <라벨> --live` 를 다시 돌리면 채점까지 붙는다.
4. `carry.md` 의 「문서별 승계」에서 ⚠ 문서만 담당 영역 세션(경기 AI·밴픽·이적)에 재검증 대기열과 함께 넘긴다. ✅ 문서는 손대지 않는다.
5. 경기 AI 는 게임 밖 실행 대조(시험 2,015개)를 신 exe 로 다시 돌린다 — 주소 대응보다 강한 「지식이 아직 참」 증거.
6. 회차가 끝나면 신버전 `kb_rows`·`addrbook` 을 만든다(위 「재료」) — 다음 회차의 기준.
