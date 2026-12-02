# 상세전술 패치데이 추적 — 0.7.4 → 0.8.0

- 생성 2026-12-03T03:13:53 · track_update.py v1
- 구 exe `F:/claude/tfm2/tfm2_0.7.4/TeamfightManager2.exe` sha256 `C74955E11F4845F93DCB73F90C5CDD442615AC72F40ED642A1FDEB5F41DEF01E`
- 신 exe `F:/claude/tfm2/tfm2_0.8.0b/TeamfightManager2.exe` sha256 `2EAC6113C30D17C0DA875035F2C0F3F7DC2167C06F3869DF857377E529EC5DA3`
- 입력 해시: `baseline_0.7.4.json` 9C9DE0C0111D7B77 · `_fnidx_074.pkl` CE1A9867998EE88C · `_fnidx_080b.pkl` 417F3CC2780E076E · `_cg_074.pkl` 2BC3BC08C89A2560 · `_cg_080b.pkl` C1A34D9240C35A5F

## 요약

**전술 104개 = AUTO(자동확정) 22 · REVIEW(검토 필요) 82** · 창 227개 중 자동확정 48

| 판정 | 뜻 | 전술 수(가장 나쁜 창 기준) | 창 수 |
|---|---|---|---|
| SAME | 그대로(이동만) | 22 | 48 |
| REG_RENAME | 레지스터·스택·프레임만 바뀜 → 주체 재지정 | 31 | 74 |
| VALUE_CHANGED | 게임이 기본값을 바꿈 | 0 | 0 |
| COPIES | 사본 수가 바뀜 | 0 | 0 |
| LOGIC_CHANGED | 로직(비교·분기) 바뀜 | 34 | 68 |
| SITE_MISSING | 창(또는 Caller 콜사이트) 못 찾음 | 15 | 34 |
| OWNER_MISSING | 함수 자체를 못 찾음 | 2 | 3 |

owner 131개 — Location 판정: EDITED 28 · EDITED* 1 · IDENTICAL 32 · LOC_GONE 5 · LOC_NA 1 · LOC_NONE 8 · SHIFTED* 56 · repin 일치 93 / 불일치 4 / repin 없음 34

## 게임이 기본값을 바꾼 전술

| 탭 | 이름 | 구 기본값 → 신 | 창 |
|---|---|---|---|
| 위치·기술 | 이동기 절약 보행 여유(틱) | 60 → **0** (즉치 60→0, imm) | `extra_c042@0xf4723c` |

## 검토 필요 전술

### [1] 포탑 위험 피하기 체력(%) (`line_chase_retreat_hp`) — 전투·생존 · LOGIC_CHANGED

- line_chase_retreat_hp_45@0x1034476: REG_RENAME: owner 프레임 변화 pushes ['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx']→['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'] · sub 0xc8→0xd8 · rbp_off None→None
- line_chase_retreat_hp_45@0x1034476: REG_RENAME: 주체 src rsi 대응 근거 부족 — 사람 확인 (근거 명령 대응 없음(정의 0x1034405 `mov rsi, rdx`))
- line_chase_retreat_hp_45@0x103448d: LOGIC_CHANGED: 창 안 분기 대상 0x103464b → 신 0x10d067d ≠ 기대 0x10d0682 (owner 내부)
- line_chase_retreat_hp_45@0x103448d: REG_RENAME: owner 프레임 변화 pushes ['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx']→['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'] · sub 0xc8→0xd8 · rbp_off None→None
- line_chase_retreat_hp_45@0x103448d: REG_RENAME: 주체 src rsi 대응 근거 부족 — 사람 확인 (근거 명령 대응 없음(정의 0x1034405 `mov rsi, rdx`))
- 제안 `line_chase_retreat_hp_45@0x1034476`: rva 0x10d048d · src `"reg:rsi"` · team_chk `"reg:rdi"`
- 제안 `line_chase_retreat_hp_45@0x103448d`: rva 0x10d04a2 · src `"reg:rsi"` · team_chk `"reg:rdi"`

### [2] 포탑에 맞은 뒤 위험 피하기 체력(%) (`line_chase_target_guard_hp`) — 전투·생존 · REG_RENAME

- line_chase_target_guard_hp_65@0x10348f7: REG_RENAME: 창 0번째 명령 스택 변위 0xb8 → 0x40
- line_chase_target_guard_hp_65@0x10348f7: REG_RENAME: owner 프레임 변화 pushes ['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx']→['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'] · sub 0xc8→0xd8 · rbp_off None→None
- line_chase_target_guard_hp_65@0x10348f7: REG_RENAME: 주체 src rsi 대응 근거 부족 — 사람 확인 (근거 명령 대응 없음(정의 0x1034771 `mov rsi, r15`))
- line_chase_target_guard_hp_65@0x10348f7: REG_RENAME: 주체 team_chk rdi 대응 근거 부족 — 사람 확인 (근거 명령 대응 없음(정의 0x103476e `mov rdi, rsi`))
- 제안 `line_chase_target_guard_hp_65@0x10348f7`: rva 0x10d091a · src `"reg:rsi"` · team_chk `"reg:rdi"`

### [3] 라인 후퇴 점수 문턱 (`lane_retreat_final`) — 라인·이동 · LOGIC_CHANGED

- lane_retreat_final_50@0x113babf: 참고: repin MID_OWNER_CG_NONE → 0x11f90df ≠ 정렬 0x11f90cb (repin 은 동일 오프셋 가정일 수 있음)
- lane_retreat_final_50@0x113babf: REG_RENAME: 창 1번째 명령 레지스터 bl → sil
- lane_retreat_final_50@0x113babf: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED · 행 시프트 갈림: ['single_line.rs:108:17', 'single_line.rs:108:95', 'single_line.rs:121:20'] 등은 그대로, 나머지 행만 밀림 = 함수 중간 편집 의심) + 창 주변 변화
- lane_retreat_final_50@0x113babf: REG_RENAME: 주체 src 0x1a8 → 0x178 재지정 제안 (단0 지역 슬롯 슬롯 6표 +0x228→+0x1f8 (소수표 [(592, 3)]) (단0 rbp_off 0x80→0x80))
- lane_retreat_final_50@0x113e301: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['passive_line.rs:1189:17', 'passive_line.rs:1189:95', 'passive_line.rs:1206:20'] · 생긴 행 ['passive_line.rs:1492:17', 'passive_line.rs:1492:95', 'passive_line.rs:1513:20'])
- lane_retreat_final_50@0x113e301: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x298→0x2a8 · rbp_off 128→128
- lane_retreat_final_50@0x113e301: REG_RENAME: 주체 src.return_off 0x2d8 → 0x2e8 재지정 제안 (단0 frame 0x2d8→0x2e8 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'])
- lane_retreat_final_50@0x113e301: REG_RENAME: Caller 콜사이트 0x11407dc → 0x11ff60c 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 712, 776, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 904, 968, 128); caller 콜사이트 ±24 명령 다름
- lane_retreat_final_50@0x113e301: REG_RENAME: 주체 src.cases[0].src 0x1c8 → 0x1e8 재지정 제안 (단0 지역 슬롯 슬롯 9표 +0x248→+0x268 (단0 rbp_off 0x80→0x80))
- lane_retreat_final_50@0x113e301: REG_RENAME: Caller 콜사이트 0x113e7ec → 0x11fd227 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'rsi', 'rdi', 'rbx'), 776, 824, 128) → (('rbp', 'r15', 'r14', 'rsi', 'rdi', 'rbx'), 1096, 1144, 128); caller 콜사이트 ±24 명령 다름
- lane_retreat_final_50@0x113e301: REG_RENAME: 주체 src.cases[1].src 0x1c8 → 0x1e8 재지정 제안 (단0 지역 슬롯 슬롯 9표 +0x248→+0x268 (단0 rbp_off 0x80→0x80))
- lane_retreat_final_50@0x113e301: REG_RENAME: 주체 team_chk 0x1b8 → 0x1c0 재지정 제안 (단0 지역 슬롯 슬롯 6표 +0x238→+0x240 (단0 rbp_off 0x80→0x80))
- 제안 `lane_retreat_final_50@0x113babf`: rva 0x11f90cb · src `"mem:rbp:0x178"` · team_chk `null`
- 제안 `lane_retreat_final_50@0x113e301`: rva 0x11fcd74 · src `{"kind": "caller", "return_off": "0x2e8", "cases": [{"ret_rva": "0x11ff60c", "src": "mem:rbp:0x1e8"}, {"ret_rva": "0x11fd227", "src": "mem:rbp:0x1e8"}]}` · team_chk `"mem:rbp:0x1c0"`

### [5] 도주 중 궁극기 사용 체력(%) (`combat_avoid_hp`) — 전투·생존 · SITE_MISSING

- combat_avoid_hp_41@0x10ccfc8: SITE_MISSING: owner 0x10c9d20→0xf67fe0 안에서 창 대응 실패 (꼴 후보 4개 ['0xf692dc', '0xf6ae28', '0xf6b776', '0xf6c965'])

### [6] 도주 중 궁극기 사용 인원 차(명) (`combat_avoid_count_margin`) — 전투·생존 · LOGIC_CHANGED

- combat_avoid_count_margin_2@0x10ccfce: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['battle.rs:396:28', 'battle.rs:407:97', 'battle.rs:411:57', 'battle.rs:413:66', 'battle.rs:422:52', 'battle.rs:511:97'] · 생긴 행 ['battle.rs:382:28', 'battle.rs:393:97', 'battle.rs:397:57', 'battle.rs:399:66', 'battle.rs:408:52', 'battle.rs:497:97'])
- combat_avoid_count_margin_2@0x10ccfce: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x408→0x418 · rbp_off 128→128
- combat_avoid_count_margin_2@0x10ccfce: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- combat_avoid_count_margin_2@0x10ccfce: REG_RENAME: 주체 src 0x3f0 → 0x400 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- combat_avoid_count_margin_2@0x10ccfce: REG_RENAME: 주체 team_chk 0x320 → 0x330 재지정 제안 (단0 지역 슬롯 슬롯 10표 +0x3a0→+0x3b0 (단0 rbp_off 0x80→0x80))
- 제안 `combat_avoid_count_margin_2@0x10ccfce`: rva 0xf6ab86 · src `"mem:rbp:0x400"` · team_chk `"mem:rbp:0x330"`

### [7] 본진 위협 중 위험 무시 체력(%) (`self_risk_ignore_hp`) — 전투·생존 · LOGIC_CHANGED

- self_risk_ignore_hp_35@0x11d88cb: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['action_score.rs:2204:15', 'action_score.rs:2304:9', 'action_score.rs:2304:35'] · 생긴 행 ['action_score.rs:2374:9', 'action_score.rs:2374:35'])
- self_risk_ignore_hp_35@0x11d88cb: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x5a8→0x5b8 · rbp_off 128→128
- self_risk_ignore_hp_35@0x11d88cb: REG_RENAME: 주체 src 0x250 → 0x258 재지정 제안 (단0 지역 슬롯 슬롯 2표 +0x2d0→+0x2d8 (단0 rbp_off 0x80→0x80))
- 제안 `self_risk_ignore_hp_35@0x11d88cb`: rva 0xf815e9 · src `"mem:rbp:0x258"` · team_chk `null`

### [8] 눈에 띈 적 갱 시작 체력(%) (`jg_gank_hp_start`) — 정글 · LOGIC_CHANGED

- jg_gank_hp_start_50@0xf76165: REG_RENAME: 창 0번째 명령 스택 변위 0x160 → 0x1c0
- jg_gank_hp_start_50@0xf76165: LOGIC_CHANGED: 소비 분기 `jb 0xf761b6` 대상 0xf761b6 → 신 0x1077026 ≠ 기대 ? (대상 명령 정렬 안 됨)
- jg_gank_hp_start_50@0xf76165: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x1f8→0x258 · rbp_off 128→128
- jg_gank_hp_start_50@0xf76165: REG_RENAME: 주체 src 0x1e0 → 0x240 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- jg_gank_hp_start_50@0xf76165: REG_RENAME: 주체 team_chk 0x148 → 0x1a8 재지정 제안 (단0 지역 슬롯 슬롯 12표 +0x1c8→+0x228 (소수표 [(544, 1)]) (단0 rbp_off 0x80→0x80))
- jg_gank_hp_start_50@0xf76b73: LOGIC_CHANGED: 창 1번째 명령 꼴 변화 `jb 0xf7642b` → `mov rdx, qword ptr [rbp + 0x1c0]`
- jg_gank_hp_start_50@0xf76b73: LOGIC_CHANGED: 창 안 분기 대상 0xf7642b → 신 ? ≠ 기대 ? (대상 명령 정렬 안 됨)
- jg_gank_hp_start_50@0xf76b73: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x1f8→0x258 · rbp_off 128→128
- jg_gank_hp_start_50@0xf76b73: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- jg_gank_hp_start_50@0xf76b73: REG_RENAME: 주체 src 0x1e0 → 0x240 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- jg_gank_hp_start_50@0xf76b73: REG_RENAME: 주체 team_chk 0x148 → 0x1a8 재지정 제안 (단0 지역 슬롯 슬롯 12표 +0x1c8→+0x228 (소수표 [(544, 1)]) (단0 rbp_off 0x80→0x80))
- 제안 `jg_gank_hp_start_50@0xf76165`: rva 0x1076fd5 · src `"mem:rbp:0x240"` · team_chk `"mem:rbp:0x1a8"`
- 제안 `jg_gank_hp_start_50@0xf76b73`: rva 0x10779cd · src `"mem:rbp:0x240"` · team_chk `"mem:rbp:0x1a8"`

### [9] 갱 출발 최소 체력(%) (`jg_gank_hp_floor`) — 정글 · LOGIC_CHANGED

- jg_gank_hp_floor_40@0xf7600a: LOGIC_CHANGED: 창 안 분기 대상 0xf76035 → 신 0x1076ea9 ≠ 기대 ? (대상 명령 정렬 안 됨)
- jg_gank_hp_floor_40@0xf7600a: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x1f8→0x258 · rbp_off 128→128
- jg_gank_hp_floor_40@0xf7600a: REG_RENAME: 주체 src 0x1e0 → 0x240 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- jg_gank_hp_floor_40@0xf7600a: REG_RENAME: 주체 team_chk 0x148 → 0x1a8 재지정 제안 (단0 지역 슬롯 슬롯 12표 +0x1c8→+0x228 (소수표 [(544, 1)]) (단0 rbp_off 0x80→0x80))
- jg_gank_hp_floor_40@0xf7602f: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x1f8→0x258 · rbp_off 128→128
- jg_gank_hp_floor_40@0xf7602f: REG_RENAME: 주체 src 0x1e0 → 0x240 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- jg_gank_hp_floor_40@0xf7602f: REG_RENAME: 주체 team_chk 0x148 → 0x1a8 재지정 제안 (단0 지역 슬롯 슬롯 12표 +0x1c8→+0x228 (소수표 [(544, 1)]) (단0 rbp_off 0x80→0x80))
- 제안 `jg_gank_hp_floor_40@0xf7600a`: rva 0x1076e7d · src `"mem:rbp:0x240"` · team_chk `"mem:rbp:0x1a8"`
- 제안 `jg_gank_hp_floor_40@0xf7602f`: rva 0x1076ea3 · src `"mem:rbp:0x240"` · team_chk `"mem:rbp:0x1a8"`

### [10] 갱 포기 체력(%) (`gank_abort_hp`) — 갱·로밍 · LOGIC_CHANGED

- gank_abort_hp_41@0xf7e516: 참고: repin MID_OWNER_CG_NONE → 0x1246d16 ≠ 정렬 0x1246e4e (repin 은 동일 오프셋 가정일 수 있음)
- gank_abort_hp_41@0xf7e516: COPIES: 같은 꼴 사본 1→2개 (신 ['0x1246ddf', '0x1246e4e'])
- gank_abort_hp_41@0xf7e516: COPIES: 값 조각 사본 2→4개 (구 `cmp rax, 0x29` · 신 `cmp rax, 0x29` 위치 ['0x1246ddf', '0x1246e4e', '0x1246ea6', '0x12470ab']) — 갈라진 사본마다 지점 추가/삭제 판단
- gank_abort_hp_41@0xf7e516: REG_RENAME: 창 1번째 명령 인코딩 변화 `jae 0xf7e559` → `jae 0x12470b5` (창 재구성 필요)
- gank_abort_hp_41@0xf7e516: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 [] · 생긴 행 ['ganker.rs:476:7'])
- gank_abort_hp_41@0xf7e516: LOGIC_CHANGED: 창 안 분기 대상 0xf7e559 → 신 0x12470b5 ≠ 기대 ? (대상 명령 정렬 안 됨)
- gank_abort_hp_41@0xf7e516: REG_RENAME: owner 프레임 변화 pushes ['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x30→0x1e8 · rbp_off None→128
- gank_abort_hp_41@0xf7e516: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- gank_abort_hp_41@0xf7e516: REG_RENAME: 주체 team_chk rbx → r13 재지정 제안 (근거 1표(rbx→r13) · 정렬 안 된 근거 2)
- gank_abort_hp_41@0xf7e553: 참고: repin MID_OWNER_CG_NONE → 0x1246d53 ≠ 정렬 0x1246ea6 (repin 은 동일 오프셋 가정일 수 있음)
- gank_abort_hp_41@0xf7e553: COPIES: 같은 꼴 사본 1→2개 (신 ['0x1246ea6', '0x12470ab'])
- gank_abort_hp_41@0xf7e553: COPIES: 값 조각 사본 2→4개 (구 `cmp rax, 0x29` · 신 `cmp rax, 0x29` 위치 ['0x1246ddf', '0x1246e4e', '0x1246ea6', '0x12470ab']) — 갈라진 사본마다 지점 추가/삭제 판단
- gank_abort_hp_41@0xf7e553: REG_RENAME: 창 1번째 명령 인코딩 변화 `jb 0xf7e51c` → `jb 0x1246de9` (창 재구성 필요)
- gank_abort_hp_41@0xf7e553: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 [] · 생긴 행 ['ganker.rs:476:7'])
- gank_abort_hp_41@0xf7e553: LOGIC_CHANGED: 창 안 분기 대상 0xf7e51c → 신 0x1246de9 ≠ 기대 0x1246e58 (owner 내부)
- gank_abort_hp_41@0xf7e553: REG_RENAME: owner 프레임 변화 pushes ['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x30→0x1e8 · rbp_off None→128
- gank_abort_hp_41@0xf7e553: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- gank_abort_hp_41@0xf7e553: REG_RENAME: 주체 team_chk rbx → r13 재지정 제안 (근거 1표(rbx→r13) · 정렬 안 된 근거 2)
- 제안 `gank_abort_hp_41@0xf7e516`: rva 0x1246e4e · src `"reg:r9"` · team_chk `"reg:r13"`
- 제안 `gank_abort_hp_41@0xf7e553`: rva 0x1246ea6 · src `"reg:r9"` · team_chk `"reg:r13"`

### [11] 로밍 중 내 라인 포탑 공격받으면 중단 (`gank_abort_tower`) — 갱·로밍 · LOGIC_CHANGED

- gank_abort_tower_reason9@0xf7e64e: 참고: repin MID_OWNER_CG_NONE → 0x1246e4e ≠ 정렬 0x124731b (repin 은 동일 오프셋 가정일 수 있음)
- gank_abort_tower_reason9@0xf7e64e: COPIES: 같은 꼴 사본 1→2개 (신 ['0x124731b', '0x124755e'])
- gank_abort_tower_reason9@0xf7e64e: REG_RENAME: 창 1번째 명령 구조체 필드 변위 0x28 → 0xb0
- gank_abort_tower_reason9@0xf7e64e: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 [] · 생긴 행 ['ganker.rs:476:7'])
- gank_abort_tower_reason9@0xf7e64e: REG_RENAME: owner 프레임 변화 pushes ['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x30→0x1e8 · rbp_off None→128
- gank_abort_tower_reason9@0xf7e64e: REG_RENAME: 주체 src.cache rdi 대응 근거 부족 — 사람 확인 (표 갈림 {'rdi': 1, 'r12': 3} (다수 r12 를 제안))
- gank_abort_tower_reason9@0xf7e64e: REG_RENAME: 주체 src.team rbx → r13 재지정 제안 (근거 3표(rbx→r13) · 정렬 안 된 근거 1)
- gank_abort_tower_reason9@0xf7e64e: REG_RENAME: 주체 src.pos r8 → r9 재지정 제안 (근거 1표(r8→r9))
- gank_abort_tower_reason9@0xf7e64e: REG_RENAME: 주체 team_chk rbx → r13 재지정 제안 (근거 3표(rbx→r13) · 정렬 안 된 근거 1)
- 제안 `gank_abort_tower_reason9@0xf7e64e`: rva 0x124731b · src `{"kind": "cache_slot", "cache": "reg:r12", "team": "reg:r13", "pos": "reg:r9", "entity": "reg:r14"}` · team_chk `"reg:r13"`

### [12] 갱 콜 수락 최소 체력(%) (`gank_call_accept_hp`) — 갱·로밍 · REG_RENAME

- gank_call_accept_hp_60@0xe7a349: REG_RENAME: owner 프레임 변화 pushes ['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx']→['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'] · sub 0x548→0x588 · rbp_off None→None
- 제안 `gank_call_accept_hp_60@0xe7a349`: rva 0xfe4009 · src `"reg:r12"` · team_chk `null`

### [13] 상대 정글 매복 안전 반경 (`jungle_safe_radius`) — 정글 · REG_RENAME

- jungle_safe_radius_150000@0xf8dd8c: REG_RENAME: Caller 콜사이트 0xf7a20f → 0x107b0b3 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 14392, 14456, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 14600, 14664, 128); caller 콜사이트 ±24 명령 다름
- jungle_safe_radius_150000@0xf8dd8c: REG_RENAME: 주체 src.cases[0].src 0x3820 → 0x38f0 재지정 제안 (단1 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단1 rbp_off 0x80→0x80))
- jungle_safe_radius_150000@0xf8dd8c: REG_RENAME: Caller 콜사이트 0xf77f94 → 0x1078dd4 변화 — caller 콜사이트 ±24 명령 다름
- 제안 `jungle_safe_radius_150000@0xf8dd8c`: rva 0x10983cc · src `{"kind": "caller", "return_off": "0x28", "cases": [{"ret_rva": "0x107b0b3", "src": "mem:rbp:0x38f0"}, {"ret_rva": "0x1078dd4", "src": "stackmem:0x100:0x3820"}]}` · team_chk `null`

### [14] 정글링 중단 체력(%) (`jungle_stop_hp`) — 정글 · SITE_MISSING

- jungle_stop_hp_41@0xf8f1b9: REG_RENAME: Caller 콜사이트 0xf75fda → 0x1076e4b 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 504, 568, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 600, 664, 128); caller 콜사이트 ±24 명령 다름
- jungle_stop_hp_41@0xf8f1b9: REG_RENAME: 주체 src.cases[0].src 0x1e0 → 0x240 재지정 제안 (단1 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단1 rbp_off 0x80→0x80))
- jungle_stop_hp_41@0xf8f1b9: REG_RENAME: Caller 콜사이트 0xf7951b → 0x107a2c0 변화 — caller 콜사이트 ±24 명령 다름
- jungle_stop_hp_41@0xf8f1b9: REG_RENAME: Caller 콜사이트 0xf7a0e5 → 0x107af12 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 14392, 14456, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 14600, 14664, 128); caller 콜사이트 ±24 명령 다름
- jungle_stop_hp_41@0xf8f1b9: REG_RENAME: 주체 src.cases[2].src 0x3820 → 0x38f0 재지정 제안 (단1 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단1 rbp_off 0x80→0x80))
- jungle_stop_hp_41@0xf8f1b9: REG_RENAME: Caller 콜사이트 0xf7a9e4 → 0x107b83a 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 14392, 14456, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 14600, 14664, 128); caller 콜사이트 ±24 명령 다름
- jungle_stop_hp_41@0xf8f1b9: REG_RENAME: 주체 src.cases[3].src 0x3820 → 0x38f0 재지정 제안 (단1 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단1 rbp_off 0x80→0x80))
- jungle_stop_hp_41@0xf8f1b9: LOGIC_CHANGED: Caller 콜사이트 0xf7acd4 → 0x107bb36 호출 대상 불일치 — 호출 대상 0x1078890 ≠ 기대 0x10998c0(창 owner); caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 14392, 14456, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 14600, 14664, 128); caller 콜사이트 ±24 명령 다름
- jungle_stop_hp_41@0xf8f1b9: REG_RENAME: 주체 src.cases[4].src 0x3820 → 0x38f0 재지정 제안 (단1 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단1 rbp_off 0x80→0x80))
- jungle_stop_hp_41@0xf8f1b9: REG_RENAME: Caller 콜사이트 0xf8e6ba → 0x109901a 변화 — caller 콜사이트 ±24 명령 다름
- jungle_stop_hp_41@0xf8f1b9: SITE_MISSING: Caller 반환 콜사이트 0xe4b0e3 소실 — call 정렬 실패 · 같은 꼴 후보 652 → 호출 대상 0x1098fa0 로 거르면 3
- jungle_stop_hp_41@0xf8f1b9: REG_RENAME: 주체 src.cases[5].src.cases[0].src 0x2fa0 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- jungle_stop_hp_41@0xf8f1b9: SITE_MISSING: Caller 반환 콜사이트 0xe4b955 소실 — call 정렬 실패 · 같은 꼴 후보 652 → 호출 대상 0x1098fa0 로 거르면 3
- jungle_stop_hp_41@0xf8f1b9: REG_RENAME: 주체 src.cases[5].src.cases[1].src 0x2fa0 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- jungle_stop_hp_41@0xf8f1b9: SITE_MISSING: Caller 반환 콜사이트 0xe4c122 소실 — call 정렬 실패 · 같은 꼴 후보 652 → 호출 대상 0x1098fa0 로 거르면 3
- jungle_stop_hp_41@0xf8f1b9: REG_RENAME: 주체 src.cases[5].src.cases[2].src 0x2fa0 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- jungle_stop_hp_41@0xf8f1b9: REG_RENAME: Caller 콜사이트 0xe4307c → 0xfaac1c 변화 — caller 콜사이트 ±24 명령 다름
- jungle_stop_hp_41@0xf8f1ad: REG_RENAME: Caller 콜사이트 0xf75fda → 0x1076e4b 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 504, 568, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 600, 664, 128); caller 콜사이트 ±24 명령 다름
- jungle_stop_hp_41@0xf8f1ad: REG_RENAME: 주체 src.cases[0].src 0x1e0 → 0x240 재지정 제안 (단1 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단1 rbp_off 0x80→0x80))
- jungle_stop_hp_41@0xf8f1ad: REG_RENAME: Caller 콜사이트 0xf7951b → 0x107a2c0 변화 — caller 콜사이트 ±24 명령 다름
- jungle_stop_hp_41@0xf8f1ad: REG_RENAME: Caller 콜사이트 0xf7a0e5 → 0x107af12 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 14392, 14456, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 14600, 14664, 128); caller 콜사이트 ±24 명령 다름
- jungle_stop_hp_41@0xf8f1ad: REG_RENAME: 주체 src.cases[2].src 0x3820 → 0x38f0 재지정 제안 (단1 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단1 rbp_off 0x80→0x80))
- jungle_stop_hp_41@0xf8f1ad: REG_RENAME: Caller 콜사이트 0xf7a9e4 → 0x107b83a 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 14392, 14456, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 14600, 14664, 128); caller 콜사이트 ±24 명령 다름
- jungle_stop_hp_41@0xf8f1ad: REG_RENAME: 주체 src.cases[3].src 0x3820 → 0x38f0 재지정 제안 (단1 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단1 rbp_off 0x80→0x80))
- … 외 44건 (review_queue.json)
- 제안 `jungle_stop_hp_41@0xf8f1b9`: rva 0x1099b19 · src `{"kind": "caller", "return_off": "0x188", "cases": [{"ret_rva": "0x1076e4b", "src": "mem:rbp:0x240"}, {"ret_rva": "0x107a2c0", "src": "mem:rbp:0xd0"}, {"ret_rva": "0x107af12", "src": "mem:rbp:0x38f0"}, {"ret_rva": "0x107b83a", "src": "mem:rbp:0x38f0"}, {"ret_rva": "0x107bb36", "src": "mem:rbp:0x38f0"}, {"ret_rva": "0x109901a", "src": {"kind": "caller", "return_off": "0x1b8", "cases": [{"ret_rva": "0xe4b0e3", "src": "mem:rbp:0x2fa0"}, {"ret_rva": "0xe4b955", "src": "mem:rbp:0x2fa0"}, {"ret_rva": "0xe4c122", "src": "mem:rbp:0x2fa0"}]}}, {"ret_rva": "0xfaac1c", "src": "stack:0x160"}]}` · team_chk `null`
- 제안 `jungle_stop_hp_41@0xf8f1ad`: rva 0x1099b0d · src `{"kind": "caller", "return_off": "0x188", "cases": [{"ret_rva": "0x1076e4b", "src": "mem:rbp:0x240"}, {"ret_rva": "0x107a2c0", "src": "mem:rbp:0xd0"}, {"ret_rva": "0x107af12", "src": "mem:rbp:0x38f0"}, {"ret_rva": "0x107b83a", "src": "mem:rbp:0x38f0"}, {"ret_rva": "0x107bb36", "src": "mem:rbp:0x38f0"}, {"ret_rva": "0x109901a", "src": {"kind": "caller", "return_off": "0x1b8", "cases": [{"ret_rva": "0xe4b0e3", "src": "mem:rbp:0x2fa0"}, {"ret_rva": "0xe4b955", "src": "mem:rbp:0x2fa0"}, {"ret_rva": "0xe4c122", "src": "mem:rbp:0x2fa0"}]}}, {"ret_rva": "0xfaac1c", "src": "stack:0x160"}]}` · team_chk `null`
- 제안 `jungle_stop_hp_41@0xf8f0f9`: rva 0x1099a57 · src `{"kind": "caller", "return_off": "0x188", "cases": [{"ret_rva": "0x1076e4b", "src": "mem:rbp:0x240"}, {"ret_rva": "0x107a2c0", "src": "mem:rbp:0xd0"}, {"ret_rva": "0x107af12", "src": "mem:rbp:0x38f0"}, {"ret_rva": "0x107b83a", "src": "mem:rbp:0x38f0"}, {"ret_rva": "0x107bb36", "src": "mem:rbp:0x38f0"}, {"ret_rva": "0x109901a", "src": {"kind": "caller", "return_off": "0x1b8", "cases": [{"ret_rva": "0xe4b0e3", "src": "mem:rbp:0x2fa0"}, {"ret_rva": "0xe4b955", "src": "mem:rbp:0x2fa0"}, {"ret_rva": "0xe4c122", "src": "mem:rbp:0x2fa0"}]}}, {"ret_rva": "0xfaac1c", "src": "stack:0x160"}]}` · team_chk `null`
- 제안 `jungle_stop_hp_41@0xf8f0f1`: rva 0x1099a51 · src `{"kind": "caller", "return_off": "0x188", "cases": [{"ret_rva": "0x1076e4b", "src": "mem:rbp:0x240"}, {"ret_rva": "0x107a2c0", "src": "mem:rbp:0xd0"}, {"ret_rva": "0x107af12", "src": "mem:rbp:0x38f0"}, {"ret_rva": "0x107b83a", "src": "mem:rbp:0x38f0"}, {"ret_rva": "0x107bb36", "src": "mem:rbp:0x38f0"}, {"ret_rva": "0x109901a", "src": {"kind": "caller", "return_off": "0x1b8", "cases": [{"ret_rva": "0xe4b0e3", "src": "mem:rbp:0x2fa0"}, {"ret_rva": "0xe4b955", "src": "mem:rbp:0x2fa0"}, {"ret_rva": "0xe4c122", "src": "mem:rbp:0x2fa0"}]}}, {"ret_rva": "0xfaac1c", "src": "stack:0x160"}]}` · team_chk `null`

### [16] 라인 배정 체력(%) (`lane_assign_hp`) — 라인·이동 · REG_RENAME

- lane_assign_hp_30@0x1137b48: REG_RENAME: Caller 콜사이트 0x1148ee0 → 0xf876ed 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 600, 664, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 632, 696, 128); caller 콜사이트 ±24 명령 다름
- lane_assign_hp_30@0x1137b48: REG_RENAME: Caller 콜사이트 0x1148f2a → 0xf87737 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 600, 664, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 632, 696, 128); caller 콜사이트 ±24 명령 다름
- lane_assign_hp_30@0x1137b48: REG_RENAME: Caller 콜사이트 0x1148f70 → 0xf8777d 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 600, 664, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 632, 696, 128); caller 콜사이트 ±24 명령 다름
- lane_assign_hp_30@0x1137b48: REG_RENAME: Caller 콜사이트 0x111d091 → 0x1262f41 변화 — caller 콜사이트 ±24 명령 다름
- lane_assign_hp_30@0x1137b48: REG_RENAME: Caller 콜사이트 0x111d127 → 0x1262fd7 변화 — caller 콜사이트 ±24 명령 다름
- 제안 `lane_assign_hp_30@0x1137b48`: rva 0xf6535e · src `{"kind": "caller", "return_off": "0x28", "cases": [{"ret_rva": "0xf876ed", "src": {"kind": "cache_slot", "cache": "mem:r10:0x8", "team": "mem2:r10:0x10:0x0", "pos": "const:0"}}, {"ret_rva": "0xf87737", "src": {"kind": "cache_slot", "cache": "mem:r10:0x8", "team": "mem2:r10:0x10:0x0", "pos": "const:2"}}, {"ret_rva": "0xf8777d", "src": {"kind": "cache_slot", "cache": "mem:r10:0x8", "team": "mem2:r10:0x10:0x0", "pos": "const:3"}}, {"ret_rva": "0x1262f41", "src": {"kind": "cache_slot", "cache": "mem:r10:0x8", "team": "mem2:r10:0x10:0x0", "pos": "reg:r14"}}, {"ret_rva": "0x1262fd7", "src": {"kind": "cache_slot", "cache": "mem:r10:0x8", "team": "mem2:r10:0x10:0x0", "pos": "reg:r12"}}]}` · team_chk `"mem2:r10:0x10:0x0"`

### [19] 원딜·서폿 짝 동행 확인 (`bot_duo_partner`) — 라인·이동 · SITE_MISSING

- bot_duo_partner_required@0xf8f27b: SITE_MISSING: owner 0xf8f1d0→0x125d1e0 안에서 창 대응 실패 (꼴 후보 0개 [])

### [20] 로밍 최소 자기 체력(%) (`liner_roam_self_hp`) — (숨김) · LOGIC_CHANGED

- liner_roam_self_hp_41@0xe4f09d: COPIES: 정렬 실패 · 같은 꼴 후보 2개 ['0xfb9191', '0xfc0ffc'] (구 owner 안 1개)
- liner_roam_self_hp_41@0xe4f09d: 참고: repin MID_OWNER_HEAD_UNIQUE → 0xfb6f2d ≠ 정렬 0xfb9191 (repin 은 동일 오프셋 가정일 수 있음)
- liner_roam_self_hp_41@0xe4f09d: COPIES: 값 조각 사본 1→2개 (구 `cmp rax, 0x29` · 신 `cmp rax, 0x29` 위치 ['0xfb9191', '0xfc0ffc']) — 갈라진 사본마다 지점 추가/삭제 판단
- liner_roam_self_hp_41@0xe4f09d: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['handler.rs:463:10', 'handler.rs:748:26', 'handler.rs:894:60', 'handler.rs:1015:10', 'handler.rs:1113:14', 'handler.rs:1123:12'] · 생긴 행 ['handler.rs:483:10', 'handler.rs:776:26', 'handler.rs:922:60', 'handler.rs:1049:10', 'handler.rs:1156:14', 'handler.rs:1166:12'])
- liner_roam_self_hp_41@0xe4f09d: LOGIC_CHANGED: 창 안 분기 대상 0xe4a7ec → 신 0xfb2edd ≠ 기대 0xfb27e7 (owner 내부)
- liner_roam_self_hp_41@0xe4f09d: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x30a8→0x33f8 · rbp_off 128→128
- liner_roam_self_hp_41@0xe4f09d: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- liner_roam_self_hp_41@0xe4f09d: REG_RENAME: 주체 src 0x2fa0 → 0x32f0 재지정 제안 (단0 지역 슬롯 슬롯 27표 +0x3020→+0x3370 (소수표 [(13408, 1)]) (단0 rbp_off 0x80→0x80))
- liner_roam_self_hp_41@0xe4f09d: REG_RENAME: 주체 team_chk 0x2f30 → 0x3298 재지정 제안 (단0 지역 슬롯 슬롯 5표 +0x2fb0→+0x3318 (소수표 [(13408, 1)]) (단0 rbp_off 0x80→0x80))
- liner_roam_self_hp_41@0xe4b92f: COPIES: 정렬 실패 · 같은 꼴 후보 205개 ['0xfacdfb', '0xface52', '0xfad021', '0xfad0aa', '0xfad35d', '0xfad38f', '0xfad7aa', '0xfad7d5'] (구 owner 안 201개)
- liner_roam_self_hp_41@0xe4b92f: 참고: repin MID_OWNER_HEAD_UNIQUE → 0xfb37bf ≠ 정렬 0xfb3c81 (repin 은 동일 오프셋 가정일 수 있음)
- liner_roam_self_hp_41@0xe4b92f: REG_RENAME: 창 0번째 명령 레지스터 rsi → rax
- liner_roam_self_hp_41@0xe4b92f: REG_RENAME: 창 0번째 명령 레지스터 rsi → rax
- liner_roam_self_hp_41@0xe4b92f: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['handler.rs:463:10', 'handler.rs:748:26', 'handler.rs:894:60', 'handler.rs:1015:10', 'handler.rs:1113:14', 'handler.rs:1123:12'] · 생긴 행 ['handler.rs:483:10', 'handler.rs:776:26', 'handler.rs:922:60', 'handler.rs:1049:10', 'handler.rs:1156:14', 'handler.rs:1166:12'])
- liner_roam_self_hp_41@0xe4b92f: LOGIC_CHANGED: 창 안 분기 대상 0xe4af92 → 신 0xfb41f8 ≠ 기대 ? (대상 명령 정렬 안 됨)
- liner_roam_self_hp_41@0xe4b92f: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x30a8→0x33f8 · rbp_off 128→128
- liner_roam_self_hp_41@0xe4b92f: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- liner_roam_self_hp_41@0xe4b92f: REG_RENAME: 주체 src 0x2fa0 → 0x32f0 재지정 제안 (단0 지역 슬롯 슬롯 10표 +0x3020→+0x3370 (소수표 [(13144, 1), (13408, 1)]) (단0 rbp_off 0x80→0x80))
- liner_roam_self_hp_41@0xe4b92f: REG_RENAME: 주체 team_chk 0x2f30 → 0x3298 재지정 제안 (단0 지역 슬롯 슬롯 3표 +0x2fb0→+0x3318 (단0 rbp_off 0x80→0x80))
- 제안 `liner_roam_self_hp_41@0xe4f09d`: rva 0xfb9191 · src `"mem:rbp:0x32f0"` · team_chk `"mem:rbp:0x3298"`
- 제안 `liner_roam_self_hp_41@0xe4b92f`: rva 0xfb3c81 · src `"mem:rbp:0x32f0"` · team_chk `"mem:rbp:0x3298"`

### [22] 로밍 팀 콜 확률(/1000) (`liner_roam_call_chance`) — (숨김) · LOGIC_CHANGED

- liner_roam_call_chance_700@0xe593e1: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['handler.rs:463:10', 'handler.rs:748:26', 'handler.rs:894:60', 'handler.rs:1015:10', 'handler.rs:1113:14', 'handler.rs:1123:12'] · 생긴 행 ['handler.rs:483:10', 'handler.rs:776:26', 'handler.rs:922:60', 'handler.rs:1049:10', 'handler.rs:1156:14', 'handler.rs:1166:12'])
- liner_roam_call_chance_700@0xe593e1: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x30a8→0x33f8 · rbp_off 128→128
- liner_roam_call_chance_700@0xe593e1: REG_RENAME: 주체 src 0x2fa0 → 0x32f0 재지정 제안 (단0 지역 슬롯 슬롯 7표 +0x3020→+0x3370 (단0 rbp_off 0x80→0x80))
- 제안 `liner_roam_call_chance_700@0xe593e1`: rva 0xfc1e0b · src `"mem:rbp:0x32f0"` · team_chk `null`

### [24] 교전 뒤 푸시 시작 최소 인원(명) (`push_sustain_min_healthy`) — 푸시·타워 · LOGIC_CHANGED

- push_sustain_min_healthy_3@0xebf568: COPIES: 값 조각 사본 2→3개 (구 `cmp r8, 3` · 신 `cmp r8, 3` 위치 ['0x1136280', '0x1136539', '0x1137f90']) — 갈라진 사본마다 지점 추가/삭제 판단
- push_sustain_min_healthy_3@0xebf568: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['objective_handlers.rs:48:8', 'objective_handlers.rs:58:8', 'objective_handlers.rs:83:8', 'objective_handlers.rs:116:12', 'objective_handlers.rs:117:12', 'objective_handlers.rs:211:12'] · 생긴 행 ['objective_handlers.rs:49:8', 'objective_handlers.rs:59:8', 'objective_handlers.rs:84:8', 'objective_handlers.rs:117:12', 'objective_handlers.rs:118:12', 'objective_handlers.rs:255:12'])
- push_sustain_min_healthy_3@0xebf568: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x668→0x778 · rbp_off 128→128
- push_sustain_min_healthy_3@0xebf568: REG_RENAME: 주체 src r13 → r12 재지정 제안 (근거 1표(r13→r12) · 정렬 안 된 근거 3)
- push_sustain_min_healthy_3@0xebf568: REG_RENAME: 주체 team_chk r10 대응 근거 부족 — 사람 확인 (표 갈림 {'r10': 2, 'r13': 1} (다수 r10 를 제안))
- 제안 `push_sustain_min_healthy_3@0xebf568`: rva 0x1136539 · src `"reg:r12"` · team_chk `"reg:r10"`

### [25] 교전 뒤 푸시 시작 인원 여유(명) (`push_sustain_margin`) — 푸시·타워 · LOGIC_CHANGED

- push_sustain_margin_2@0xebf52e: COPIES: 같은 꼴 사본 2→5개 (신 ['0x113505d', '0x11364ff', '0x11370de', '0x11372a8', '0x11376b6'])
- push_sustain_margin_2@0xebf52e: COPIES: 값 조각 사본 2→5개 (구 `mov eax, 3` · 신 `mov eax, 3` 위치 ['0x113505d', '0x11364ff', '0x11370de', '0x11372a8', '0x11376b6']) — 갈라진 사본마다 지점 추가/삭제 판단
- push_sustain_margin_2@0xebf52e: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['objective_handlers.rs:48:8', 'objective_handlers.rs:58:8', 'objective_handlers.rs:83:8', 'objective_handlers.rs:116:12', 'objective_handlers.rs:117:12', 'objective_handlers.rs:211:12'] · 생긴 행 ['objective_handlers.rs:49:8', 'objective_handlers.rs:59:8', 'objective_handlers.rs:84:8', 'objective_handlers.rs:117:12', 'objective_handlers.rs:118:12', 'objective_handlers.rs:255:12'])
- push_sustain_margin_2@0xebf52e: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x668→0x778 · rbp_off 128→128
- push_sustain_margin_2@0xebf52e: REG_RENAME: 주체 src r13 → r12 재지정 제안 (근거 1표(r13→r12) · 정렬 안 된 근거 3)
- 제안 `push_sustain_margin_2@0xebf52e`: rva 0x11364ff · src `"reg:r12"` · team_chk `null`

### [27] 기지 방어 출동 기준 적 미니언 수 (`base_defense_min_enemies`) — 기지 방어 · SITE_MISSING

- base_defense_min_enemies_6@0xfd02ac: 참고: repin MID_OWNER_HEAD_UNIQUE → 0x1013f3c ≠ 정렬 0x1013f1c (repin 은 동일 오프셋 가정일 수 있음)
- base_defense_min_enemies_6@0xfd02ac: LOGIC_CHANGED: 창 1번째 명령 꼴 변화 `mov rsi, qword ptr [rbp + 0x78]` → `jae 0x10140b2`
- base_defense_min_enemies_6@0xfd02ac: SITE_MISSING: Caller 반환 콜사이트 0xe49f98 소실 — call 정렬 실패 · 같은 꼴 후보 652 → 호출 대상 0x10137d0 로 거르면 0
- base_defense_min_enemies_6@0xfd02ac: REG_RENAME: 주체 src.cases[0].src 0x170 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- base_defense_min_enemies_6@0xfd02ac: REG_RENAME: Caller 콜사이트 0xe61f6d → 0xfcaccd 변화 — caller 콜사이트 ±24 명령 다름
- base_defense_min_enemies_6@0xfd02ac: REG_RENAME: Caller 콜사이트 0xe7707c → 0xfe0c2f 변화 — caller 프레임 (('r15', 'r14', 'r12', 'rsi', 'rdi', 'rbx'), 1272, 1320, None) → (('r15', 'r14', 'r12', 'rsi', 'rdi', 'rbx'), 1336, 1384, None); caller 콜사이트 ±24 명령 다름
- base_defense_min_enemies_6@0xfd02ac: REG_RENAME: 주체 src.cases[2].src 0x150 대응 근거 부족 — 사람 확인 (신 단0 이 rcx 를 저장하지 않음 ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'])
- base_defense_min_enemies_6@0xfd02ac: REG_RENAME: Caller 콜사이트 0xe78698 → 0xfe22eb 변화 — caller 프레임 (('r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'), 1288, 1352, None) → (('r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'), 1352, 1416, None); caller 콜사이트 ±24 명령 다름
- base_defense_min_enemies_6@0xfd02ac: REG_RENAME: 주체 src.cases[3].src 0x168 대응 근거 부족 — 사람 확인 (신 단0 이 rcx 를 저장하지 않음 ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'])
- base_defense_min_enemies_6@0xfd02ac: REG_RENAME: Caller 콜사이트 0xeaf44e → 0x1125ad8 변화 — caller 프레임 (('r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'), 1352, 1416, None) → (('r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'), 1432, 1496, None); caller 콜사이트 ±24 명령 다름
- base_defense_min_enemies_6@0xfd02ac: REG_RENAME: 주체 src.cases[4].src 0x170 대응 근거 부족 — 사람 확인 (단0 저장 rbp ← 단1 표 갈림 {'rbx': 1, 'rbp': 1} (다수 rbx 를 제안))
- base_defense_min_enemies_6@0xfd02ac: REG_RENAME: Caller 콜사이트 0xeafd04 → 0x11263d4 변화 — caller 프레임 (('r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'), 1368, 1432, None) → (('r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'), 1432, 1496, None); caller 콜사이트 ±24 명령 다름
- base_defense_min_enemies_6@0xfd02ac: REG_RENAME: Caller 콜사이트 0xebcc2d → 0x113378f 변화 — 정렬 0x1133770 대신 호출 대상(0x10137d0)이 같은 유일 call 채택 · caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 1640, 1704, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 1912, 1976, 128); caller 콜사이트 ±24 명령 다름
- base_defense_min_enemies_6@0xfd02ac: REG_RENAME: 주체 src.cases[6].src 0x140 → 0x150 재지정 제안 (단0 저장 rdi ← 단1 근거 1표(rdi→r12) · 정렬 안 된 근거 1)
- base_defense_min_enemies_6@0xfd02ac: SITE_MISSING: Caller 반환 콜사이트 0xec317d 소실 — caller 함수 대응 없음(NONE skel 후보0 / head후보 0 | cg 판별실패 (1위 6.99 2위 6.86, 후보 67) (caller제한 67->67) | midpin A:POOL_SMALL)
- base_defense_min_enemies_6@0xfd02ac: REG_RENAME: 주체 src.cases[7].src 0x140 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- base_defense_min_enemies_6@0xfd02ac: REG_RENAME: Caller 콜사이트 0xfdf351 → 0x109a691 변화 — caller 콜사이트 ±24 명령 다름
- base_defense_min_enemies_6@0xfd036c: 참고: repin MID_OWNER_HEAD_UNIQUE → 0x1013ffc ≠ 정렬 0x1013fdc (repin 은 동일 오프셋 가정일 수 있음)
- base_defense_min_enemies_6@0xfd036c: COPIES: 같은 꼴 사본 2→1개 (신 ['0x1013fdc'])
- base_defense_min_enemies_6@0xfd036c: LOGIC_CHANGED: 창 1번째 명령 꼴 변화 `mov rsi, qword ptr [rbp + 0x78]` → `ja 0x10140b2`
- base_defense_min_enemies_6@0xfd036c: SITE_MISSING: Caller 반환 콜사이트 0xe49f98 소실 — call 정렬 실패 · 같은 꼴 후보 652 → 호출 대상 0x10137d0 로 거르면 0
- base_defense_min_enemies_6@0xfd036c: REG_RENAME: 주체 src.cases[0].src 0x170 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- base_defense_min_enemies_6@0xfd036c: REG_RENAME: Caller 콜사이트 0xe61f6d → 0xfcaccd 변화 — caller 콜사이트 ±24 명령 다름
- base_defense_min_enemies_6@0xfd036c: REG_RENAME: Caller 콜사이트 0xe7707c → 0xfe0c2f 변화 — caller 프레임 (('r15', 'r14', 'r12', 'rsi', 'rdi', 'rbx'), 1272, 1320, None) → (('r15', 'r14', 'r12', 'rsi', 'rdi', 'rbx'), 1336, 1384, None); caller 콜사이트 ±24 명령 다름
- … 외 29건 (review_queue.json)
- 제안 `base_defense_min_enemies_6@0xfd02ac`: rva 0x1013f1c · src `{"kind": "caller", "return_off": "0x178", "cases": [{"ret_rva": "0xe49f98", "src": "stackmem:0x170:0x2fa0"}, {"ret_rva": "0xfcaccd", "src": "stack:0x148"}, {"ret_rva": "0xfe0c2f", "src": "stack:0x150"}, {"ret_rva": "0xfe22eb", "src": "stack:0x168"}, {"ret_rva": "0x1125ad8", "src": "stack:0x138"}, {"ret_rva": "0x11263d4", "src": "stack:0x138"}, {"ret_rva": "0x113378f", "src": "stack:0x150"}, {"ret_rva": "0xec317d", "src": "stack:0x140"}, {"ret_rva": "0x109a691", "src": "stack:0x158"}]}` · team_chk `"stack:0x100"`
- 제안 `base_defense_min_enemies_6@0xfd036c`: rva 0x1013fdc · src `{"kind": "caller", "return_off": "0x178", "cases": [{"ret_rva": "0xe49f98", "src": "stackmem:0x170:0x2fa0"}, {"ret_rva": "0xfcaccd", "src": "stack:0x148"}, {"ret_rva": "0xfe0c2f", "src": "stack:0x150"}, {"ret_rva": "0xfe22eb", "src": "stack:0x168"}, {"ret_rva": "0x1125ad8", "src": "stack:0x138"}, {"ret_rva": "0x11263d4", "src": "stack:0x138"}, {"ret_rva": "0x113378f", "src": "stack:0x150"}, {"ret_rva": "0xec317d", "src": "stack:0x140"}, {"ret_rva": "0x109a691", "src": "stack:0x158"}]}` · team_chk `"stack:0x100"`
- 제안 `base_defense_min_enemies_6@0xfd043c`: rva 0x10140ac · src `{"kind": "caller", "return_off": "0x178", "cases": [{"ret_rva": "0xe49f98", "src": "stackmem:0x170:0x2fa0"}, {"ret_rva": "0xfcaccd", "src": "stack:0x148"}, {"ret_rva": "0xfe0c2f", "src": "stack:0x150"}, {"ret_rva": "0xfe22eb", "src": "stack:0x168"}, {"ret_rva": "0x1125ad8", "src": "stack:0x138"}, {"ret_rva": "0x11263d4", "src": "stack:0x138"}, {"ret_rva": "0x113378f", "src": "stack:0x150"}, {"ret_rva": "0xec317d", "src": "stack:0x140"}, {"ret_rva": "0x109a691", "src": "stack:0x158"}]}` · team_chk `"stack:0x100"`

### [32] 갱 콜 수락 난수 (`gank_call_rng`) — (숨김) · REG_RENAME

- extra_c001@0xe7a385: REG_RENAME: owner 프레임 변화 pushes ['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx']→['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'] · sub 0x548→0x588 · rbp_off None→None
- 제안 `extra_c001@0xe7a385`: rva 0xfe4045 · src `"reg:r12"` · team_chk `null`

### [33] 픽오프 저체력 기준(%) (`pickoff_hp_bands`) — (숨김) · OWNER_MISSING

- extra_c002@0x105047b: OWNER_MISSING: owner 0x104f070 대응 없음 (Location LOC_GONE · repin NONE skel 후보0 / head후보 0 | midpin A:ALIGN_AMBIG 0.07/0.06)
- extra_c002@0x1050487: OWNER_MISSING: owner 0x104f070 대응 없음 (Location LOC_GONE · repin NONE skel 후보0 / head후보 0 | midpin A:ALIGN_AMBIG 0.07/0.06)

### [34] 추격 중 포탑에 맞았을 때 후퇴 체력(%) (`structure_retreat_keep_hp`) — (숨김) · OWNER_MISSING

- extra_c003@0xf851a7: OWNER_MISSING: owner 0xf828f0 대응 없음 (Location LOC_GONE · repin NONE skel 후보0 / head후보 0 | midpin A:ALIGN_AMBIG 0.05/0.05)

### [35] 갱 도착 전 라인 선공 (`pre_gank_engage_profile`) — (숨김) · SITE_MISSING

- extra_c004@0xe751d8: SITE_MISSING: owner 0xe6e090→0xfd7970 안에서 창 대응 실패 (꼴 후보 2개 ['0xfd8290', '0xfdbded'])
- extra_c004@0xe752a9: SITE_MISSING: owner 0xe6e090→0xfd7970 안에서 창 대응 실패 (꼴 후보 2개 ['0xfd8290', '0xfdbded'])
- extra_c004@0xe7537d: SITE_MISSING: owner 0xe6e090→0xfd7970 안에서 창 대응 실패 (꼴 후보 2개 ['0xfd8290', '0xfdbded'])
- extra_c004@0xe75443: SITE_MISSING: owner 0xe6e090→0xfd7970 안에서 창 대응 실패 (꼴 후보 2개 ['0xfd8290', '0xfdbded'])
- extra_c004@0xe75509: SITE_MISSING: owner 0xe6e090→0xfd7970 안에서 창 대응 실패 (꼴 후보 2개 ['0xfd8290', '0xfdbded'])
- extra_c004@0xe7429d: SITE_MISSING: owner 0xe6e090→0xfd7970 안에서 창 대응 실패 (꼴 후보 39개 ['0xfd7c03', '0xfd7d2a', '0xfd8aa9', '0xfd8c01', '0xfd92a6', '0xfd92da', '0xfd9bb7', '0xfd9bc1'])

### [36] 정글 갱 이동 기한 (`gank_travel_deadline`) — (숨김) · REG_RENAME

- extra_c005@0xf76daa: REG_RENAME: 창 1번째 명령 레지스터 r13/ → rbx/
- extra_c005@0xf76daa: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x1f8→0x258 · rbp_off 128→128
- extra_c005@0xf76daa: REG_RENAME: 주체 src 0x1e0 → 0x240 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- extra_c005@0xf76daa: REG_RENAME: 주체 team_chk 0x148 → 0x1a8 재지정 제안 (단0 지역 슬롯 슬롯 12표 +0x1c8→+0x228 (소수표 [(544, 1)]) (단0 rbp_off 0x80→0x80))
- 제안 `extra_c005@0xf76daa`: rva 0x1077c1f · src `"mem:rbp:0x240"` · team_chk `"mem:rbp:0x1a8"`

### [37] 교전 콜 응답 시간 (`battle_call_response_seconds`) — (숨김) · LOGIC_CHANGED

- extra_c006@0xe79ceb: COPIES: 정렬 실패 · 같은 꼴 후보 2개 ['0xfe31b4', '0xfe33ab'] (구 owner 안 2개)
- extra_c006@0xe79ceb: 참고: repin MID_OWNER_CG_NONE → 0xfe31b4 ≠ 정렬 0xfe33ab (repin 은 동일 오프셋 가정일 수 있음)
- extra_c006@0xe79ceb: REG_RENAME: 창 0번째 명령 레지스터 rdx → rcx
- extra_c006@0xe79ceb: REG_RENAME: 창 1번째 명령 레지스터 rax → r8
- extra_c006@0xe79ceb: REG_RENAME: 창 1번째 명령 레지스터 rdx → rcx
- extra_c006@0xe79ceb: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0xb48→0xbe8 · rbp_off 128→128
- extra_c006@0xe79ceb: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_c006@0xe79ceb: REG_RENAME: 주체 src.return_off 0xb88 → 0xc28 재지정 제안 (단0 frame 0xb88→0xc28 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'])
- extra_c006@0xe79ceb: REG_RENAME: 주체 src.cases[0].src 0xb80 → 0xc20 재지정 제안 (단0 저장 rbp ← 단1 근거 4표(rbp→rbp))
- extra_c006@0xe79ceb: dynamic 재생성 실패: ValueError('unsupported lea')
- extra_c006@0xe79ceb: REG_RENAME: dynamic_hex 는 손으로 만든 형식 — 신 조각 `lea rcx, [rcx + rcx*4]` 에 맞춰 재작성 필요
- extra_c006@0xe795f2: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0xb48→0xbe8 · rbp_off 128→128
- extra_c006@0xe795f2: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_c006@0xe795f2: REG_RENAME: 주체 src r15 → r13 재지정 제안 (근거 1표(r15→r13))
- extra_c006@0xe79750: 참고: repin MID_OWNER_CG_NONE → 0xfe33d0 ≠ 정렬 0xfe3532 (repin 은 동일 오프셋 가정일 수 있음)
- extra_c006@0xe79750: REG_RENAME: 창 0번째 명령 레지스터 r12 → rdi
- extra_c006@0xe79750: REG_RENAME: 창 1번째 명령 레지스터 rdi → rsi
- extra_c006@0xe79750: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0xb48→0xbe8 · rbp_off 128→128
- extra_c006@0xe79750: REG_RENAME: 주체 src r8 → rcx 재지정 제안 (근거 1표(r8→rcx))
- extra_c006@0xe79750: dynamic 재생성 실패: ValueError('unsupported lea')
- extra_c006@0xe79750: REG_RENAME: dynamic_hex 는 손으로 만든 형식 — 신 조각 `lea rdi, [rax + rax*4]` 에 맞춰 재작성 필요
- 제안 `extra_c006@0xe79ceb`: rva 0xfe33ab · src `{"kind": "caller", "return_off": "0xc28", "cases": [{"ret_rva": "0xfe1cdf", "src": "stackmem:0xc20:0x180"}]}` · team_chk `null`
- 제안 `extra_c006@0xe795f2`: rva 0xfe33ab · src `"reg:r13"` · team_chk `null`
- 제안 `extra_c006@0xe79750`: rva 0xfe3532 · src `"reg:rcx"` · team_chk `null`

### [38] 오브젝트 전력 보완값 (`objective_power_allowance`) — (숨김) · SITE_MISSING

- extra_c007@0xea6332: COPIES: 정렬 실패 · 같은 꼴 후보 2개 ['0x1121e72', '0x1121f4a'] (구 owner 안 3개)
- extra_c007@0xea6332: COPIES: 값 조각 사본 3→2개 (구 `mov r12d, 0xc8` · 신 `mov eax, 0xc8` 위치 ['0x1121e72', '0x1121f4a']) — 갈라진 사본마다 지점 추가/삭제 판단
- extra_c007@0xea6332: REG_RENAME: 창 0번째 명령 레지스터 r12d → eax
- extra_c007@0xea6332: LOGIC_CHANGED: 소비 명령 변화 `jmp 0xea664b` → `` (flow→none)
- extra_c007@0xea6332: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'] · sub 0x118→0x68 · rbp_off 128→None
- extra_c007@0xea6332: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_c007@0xea6332: REG_RENAME: 주체 src.return_off 0x158 → 0xa8 재지정 제안 (단0 frame 0x158→0xa8 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'])
- extra_c007@0xea6332: SITE_MISSING: Caller 반환 콜사이트 0xea9a38 소실 — call 정렬 실패 · 같은 꼴 후보 41 → 호출 대상 0x1121b30 로 거르면 0
- extra_c007@0xea6332: REG_RENAME: 주체 src.cases[0].src 0x78 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- extra_c007@0xea6332: LOGIC_CHANGED: Caller 콜사이트 0xeb4fa9 → 0x112b728 호출 대상 불일치 — 호출 대상 0x111b970 ≠ 기대 0x1121b30(창 owner); caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 2152, 2216, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 2232, 2296, 128); caller 콜사이트 ±24 명령 다름
- extra_c007@0xea6332: REG_RENAME: 주체 src.cases[1].src 0x78 대응 근거 부족 — 사람 확인 (신 단0 에 rbp 프레임 없음)
- extra_c007@0xea6332: LOGIC_CHANGED: Caller 콜사이트 0xeba5ee → 0x1130efc 호출 대상 불일치 — 호출 대상 0x111b970 ≠ 기대 0x1121b30(창 owner); caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 1656, 1720, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 1768, 1832, 128); caller 콜사이트 ±24 명령 다름
- extra_c007@0xea6332: REG_RENAME: 주체 src.cases[2].src 0x78 대응 근거 부족 — 사람 확인 (신 단0 에 rbp 프레임 없음)
- extra_c007@0xea6332: LOGIC_CHANGED: Caller 콜사이트 0xea6b17 → 0x111bf07 호출 대상 불일치 — 호출 대상 0x111b970 ≠ 기대 0x1121b30(창 owner)
- extra_c007@0xea6332: REG_RENAME: 주체 src.cases[3].src 0x78 대응 근거 부족 — 사람 확인 (신 단0 에 rbp 프레임 없음)
- extra_c007@0xea6332: dynamic 재생성 실패: ValueError("'r12d' is not in list")
- extra_c007@0xea6332: REG_RENAME: dynamic_hex 는 손으로 만든 형식 — 신 조각 `mov eax, 0xc8` 에 맞춰 재작성 필요
- extra_c007@0xea6430: REG_RENAME: 창 0번째 명령 레지스터 r12 → rdx
- extra_c007@0xea6430: LOGIC_CHANGED: 소비 명령 변화 `jmp 0xea64a4` → `cmp rdx, rax` (flow→reg)
- extra_c007@0xea6430: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'] · sub 0x118→0x68 · rbp_off 128→None
- extra_c007@0xea6430: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_c007@0xea6430: REG_RENAME: 주체 src.return_off 0x158 → 0xa8 재지정 제안 (단0 frame 0x158→0xa8 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'])
- extra_c007@0xea6430: SITE_MISSING: Caller 반환 콜사이트 0xea9a38 소실 — call 정렬 실패 · 같은 꼴 후보 41 → 호출 대상 0x1121b30 로 거르면 0
- extra_c007@0xea6430: REG_RENAME: 주체 src.cases[0].src 0x78 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- … 외 6건 (review_queue.json)
- 제안 `extra_c007@0xea6332`: rva 0x1121e72 · src `{"kind": "caller", "return_off": "0xa8", "cases": [{"ret_rva": "0xea9a38", "src": "mem:rbp:0x78"}, {"ret_rva": "0x112b728", "src": "mem:rbp:0x78"}, {"ret_rva": "0x1130efc", "src": "mem:rbp:0x78"}, {"ret_rva": "0x111bf07", "src": "mem:rbp:0x78"}]}` · team_chk `null`
- 제안 `extra_c007@0xea6430`: rva 0x1121f59 · src `{"kind": "caller", "return_off": "0xa8", "cases": [{"ret_rva": "0xea9a38", "src": "mem:rbp:0x78"}, {"ret_rva": "0x112b728", "src": "mem:rbp:0x78"}, {"ret_rva": "0x1130efc", "src": "mem:rbp:0x78"}, {"ret_rva": "0x111bf07", "src": "mem:rbp:0x78"}]}` · team_chk `null`

### [39] 같은 라인 갱 재시도 (`same_lane_gank_retry_seconds`) — (숨김) · LOGIC_CHANGED

- extra_c008@0xe4bd4e: COPIES: 정렬 실패 · 같은 꼴 후보 6개 ['0xfad14c', '0xfb3922', '0xfb42cc', '0xfbbee7', '0xfbc0ce', '0xfc003e'] (구 owner 안 5개)
- extra_c008@0xe4bd4e: 참고: repin MID_OWNER_HEAD_UNIQUE → 0xfb3bde ≠ 정렬 0xfb42cc (repin 은 동일 오프셋 가정일 수 있음)
- extra_c008@0xe4bd4e: REG_RENAME: 창 1번째 명령 레지스터 rcx → rdx
- extra_c008@0xe4bd4e: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['handler.rs:463:10', 'handler.rs:748:26', 'handler.rs:894:60', 'handler.rs:1015:10', 'handler.rs:1113:14', 'handler.rs:1123:12'] · 생긴 행 ['handler.rs:483:10', 'handler.rs:776:26', 'handler.rs:922:60', 'handler.rs:1049:10', 'handler.rs:1156:14', 'handler.rs:1166:12'])
- extra_c008@0xe4bd4e: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x30a8→0x33f8 · rbp_off 128→128
- extra_c008@0xe4bd4e: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_c008@0xe4bd4e: REG_RENAME: 주체 src 0x2fa0 → 0x32f0 재지정 제안 (단0 지역 슬롯 슬롯 11표 +0x3020→+0x3370 (소수표 [(13144, 1), (13408, 1)]) (단0 rbp_off 0x80→0x80))
- extra_c008@0xe4bd4e: REG_RENAME: 주체 team_chk 0x2f30 → 0x3298 재지정 제안 (단0 지역 슬롯 슬롯 2표 +0x2fb0→+0x3318 (단0 rbp_off 0x80→0x80))
- 제안 `extra_c008@0xe4bd4e`: rva 0xfb42cc · src `"mem:rbp:0x32f0"` · team_chk `"mem:rbp:0x3298"`

### [40] 추격 속도비 기준(10분율) (`chase_speed_ratio`) — (숨김) · REG_RENAME

- extra_c010@0x105daf2: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x2c8→0x2b8 · rbp_off 128→128
- extra_c010@0x105daf2: REG_RENAME: 주체 src 0x218 → 0x208 재지정 제안 (단0 지역 슬롯 슬롯 37표 +0x298→+0x288 (소수표 [(608, 1)]) (단0 rbp_off 0x80→0x80))
- 제안 `extra_c010@0x105daf2`: rva 0xf292c5 · src `"mem:rbp:0x208"` · team_chk `null`

### [41] 타워 탱킹 필요 체력(타) (`tower_tank_hits`) — 푸시·타워 · LOGIC_CHANGED

- extra_c011@0x10350ed: 참고: repin MID_OWNER_HEAD_UNIQUE → 0x11789bd ≠ 정렬 0x11789b3 (repin 은 동일 오프셋 가정일 수 있음)
- extra_c011@0x10350ed: REG_RENAME: 창 1번째 명령 구조체 필드 변위 0x668 → 0x6f0
- extra_c011@0x10350ed: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x178→0x198 · rbp_off 128→128
- extra_c011@0x10350ed: REG_RENAME: 주체 src.return_off 0x1b8 → 0x1d8 재지정 제안 (단0 frame 0x1b8→0x1d8 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'])
- extra_c011@0x10350ed: REG_RENAME: Caller 콜사이트 0xf29aeb → 0x11dae8b 변화 — caller 콜사이트 ±24 명령 다름
- extra_c011@0x10350ed: REG_RENAME: 주체 src.cases[0].src.return_off 0x208 → 0x228 재지정 제안 (단1 frame 0x48→0x48 pushes ['r14', 'rsi', 'rdi', 'rbx']→['r14', 'rsi', 'rdi', 'rbx'])
- extra_c011@0x10350ed: REG_RENAME: Caller 콜사이트 0xed35f1 → 0x114c651 변화 — caller 콜사이트 ±24 명령 다름
- extra_c011@0x10350ed: REG_RENAME: 주체 src.cases[0].src.cases[0].src 0x1f0 → 0x210 재지정 제안 (단1 저장 rdi ← 단2 근거 3표(rdi→rdi) · 정렬 안 된 근거 1)
- extra_c011@0x10350ed: REG_RENAME: Caller 콜사이트 0xf3f21a → 0x11e9990 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 1832, 1896, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 1880, 1944, 128); caller 콜사이트 ±24 명령 다름
- extra_c011@0x10350ed: REG_RENAME: 주체 src.cases[0].src.cases[1].src 0x1b0 대응 근거 부족 — 사람 확인 (단0 저장 rbp ← 단1 호출자 상속값 rbp(callee-saved) — 호출자 확인 필요)
- extra_c011@0x10350ed: REG_RENAME: Caller 콜사이트 0x1144386 → 0x1202ede 변화 — call 정렬 실패 · 같은 꼴 후보 24 → 호출 대상 0x11dade0 로 거르면 1 → 유일 후보 채택 · caller 프레임 (('r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'), 248, 312, None) → (('r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'), 632, 696, None); caller 콜사이트 ±24 명령 다름
- extra_c011@0x10350ed: REG_RENAME: 주체 src.cases[0].src.cases[2].src 0x1f0 → 0x210 재지정 제안 (단1 저장 rdi ← 단2 근거 2표(rdi→rdi) · 정렬 안 된 근거 2)
- extra_c011@0x10350ed: REG_RENAME: Caller 콜사이트 0xf4239a → 0x11ecb3e 변화 — call 정렬 실패 · 같은 꼴 후보 158 → 호출 대상 0x1178450 로 거르면 1 → 유일 후보 채택 · caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 1832, 1896, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 1880, 1944, 128); caller 콜사이트 ±24 명령 다름
- extra_c011@0x10350ed: REG_RENAME: 주체 src.cases[1].src 0x1b0 → 0x1d0 재지정 제안 (단0 저장 rbp ← 단1 근거 1표(rbp→rbp) · 정렬 안 된 근거 3)
- extra_c011@0x10350ed: REG_RENAME: Caller 콜사이트 0x11a3df7 → 0x12bfa2b 변화 — call 정렬 실패 · 같은 꼴 후보 200 → 호출 대상 0x1178450 로 거르면 1 → 유일 후보 채택 · caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 3032, 3096, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 3048, 3112, 128); caller 콜사이트 ±24 명령 다름
- extra_c011@0x10350ed: REG_RENAME: 주체 src.cases[2].src 0x1b0 대응 근거 부족 — 사람 확인 (단0 저장 rbp ← 단1 근거 명령 대응 없음(정의 0x11a0d83 `lea rbp, [rsp + 0x80]`))
- extra_c011@0x10350ed: REG_RENAME: Caller 콜사이트 0x103946e → 0x117f55c 변화 — caller 콜사이트 ±24 명령 다름
- extra_c011@0x10350ed: LOGIC_CHANGED: Caller 콜사이트 0x10396be → 0x117d6e8 호출 대상 불일치 — 호출 대상 0x117af50 ≠ 기대 0x1178450(창 owner); caller 프레임 (('r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'), 184, 248, None) → ((), 56, 56, None); caller 콜사이트 ±24 명령 다름
- extra_c011@0x10350ed: REG_RENAME: 주체 src.cases[4].src 0x240 대응 근거 부족 — 사람 확인 (단1 지역 슬롯 슬롯 근거 1표뿐(꼴 정렬) +0x80→+0x20 후보 — 약한 근거, 사람 확인)
- extra_c011@0x10350ed: REG_RENAME: 주체 team_chk 0x158 → 0x178 재지정 제안 (단0 지역 슬롯 슬롯 5표 +0x158→+0x178)
- 제안 `extra_c011@0x10350ed`: rva 0x11789b3 · src `{"kind": "caller", "return_off": "0x1d8", "cases": [{"ret_rva": "0x11dae8b", "src": {"kind": "caller", "return_off": "0x228", "cases": [{"ret_rva": "0x114c651", "src": "stack:0x210"}, {"ret_rva": "0x11e9990", "src": "stackmem:0x1d0:0x710"}, {"ret_rva": "0x1202ede", "src": "stack:0x210"}]}}, {"ret_rva": "0x11ecb3e", "src": "stackmem:0x1d0:0x710"}, {"ret_rva": "0x12bfa2b", "src": "stackmem:0x1d0:0xa30"}, {"ret_rva": "0x117f55c", "src": "stack:0x220"}, {"ret_rva": "0x117d6e8", "src": "stack:0x260"}]}` · team_chk `"stack:0x178"`

### [42] 처치 가산점 상한 (`kill_bonus_cap`) — 전투·생존 · SITE_MISSING

- extra_c013@0x11cf52e: owner: owner 대응 불일치: Location 0xf76cb0 ≠ repin 0xf78540 (Location 채택)
- extra_c013@0x11cf52e: SITE_MISSING: owner 0x11cef10→0xf76cb0 안에서 창 대응 실패 (꼴 후보 5개 ['0xf7706b', '0xf7740a', '0xf775be', '0xf77cdd', '0xf77d86'])
- extra_c013@0x11cf5db: owner: owner 대응 불일치: Location 0xf76cb0 ≠ repin 0xf78540 (Location 채택)
- extra_c013@0x11cf5db: SITE_MISSING: owner 0x11cef10→0xf76cb0 안에서 창 대응 실패 (꼴 후보 5개 ['0xf7706b', '0xf7740a', '0xf775be', '0xf77cdd', '0xf77d86'])
- extra_c013@0x11cf605: owner: owner 대응 불일치: Location 0xf76cb0 ≠ repin 0xf78540 (Location 채택)
- extra_c013@0x11cf605: SITE_MISSING: owner 0x11cef10→0xf76cb0 안에서 창 대응 실패 (꼴 후보 5개 ['0xf7706b', '0xf7740a', '0xf775be', '0xf77cdd', '0xf77d86'])
- extra_c013@0x11cf6d4: owner: owner 대응 불일치: Location 0xf76cb0 ≠ repin 0xf78540 (Location 채택)
- extra_c013@0x11cf6d4: SITE_MISSING: owner 0x11cef10→0xf76cb0 안에서 창 대응 실패 (꼴 후보 5개 ['0xf7706b', '0xf7740a', '0xf775be', '0xf77cdd', '0xf77d86'])
- extra_c013@0x11cf7be: owner: owner 대응 불일치: Location 0xf76cb0 ≠ repin 0xf78540 (Location 채택)
- extra_c013@0x11cf7be: SITE_MISSING: owner 0x11cef10→0xf76cb0 안에서 창 대응 실패 (꼴 후보 5개 ['0xf7706b', '0xf7740a', '0xf775be', '0xf77cdd', '0xf77d86'])
- extra_c013@0x11cf885: owner: owner 대응 불일치: Location 0xf76cb0 ≠ repin 0xf78540 (Location 채택)
- extra_c013@0x11cf885: SITE_MISSING: owner 0x11cef10→0xf76cb0 안에서 창 대응 실패 (꼴 후보 5개 ['0xf7706b', '0xf7740a', '0xf775be', '0xf77cdd', '0xf77d86'])

### [43] 아군 간격 반경 (`ally_spacing_radius`) — (숨김) · REG_RENAME

- extra_c014@0x1016f4b: REG_RENAME: 주체 team_chk 0x1b8 → 0x1c8 재지정 제안 (단0 지역 슬롯 슬롯 11표 +0x238→+0x248 (단0 rbp_off 0x80→0x80))
- extra_c014@0x1016f6b: REG_RENAME: 주체 team_chk 0x1b8 → 0x1c8 재지정 제안 (단0 지역 슬롯 슬롯 11표 +0x238→+0x248 (단0 rbp_off 0x80→0x80))
- extra_c014@0x10171ed: REG_RENAME: 주체 team_chk 0x1b8 → 0x1c8 재지정 제안 (단0 지역 슬롯 슬롯 11표 +0x238→+0x248 (단0 rbp_off 0x80→0x80))
- extra_c014@0x1017208: REG_RENAME: 주체 team_chk 0x1b8 → 0x1c8 재지정 제안 (단0 지역 슬롯 슬롯 11표 +0x238→+0x248 (단0 rbp_off 0x80→0x80))
- extra_c014@0x1017241: REG_RENAME: 주체 team_chk 0x1b8 → 0x1c8 재지정 제안 (단0 지역 슬롯 슬롯 11표 +0x238→+0x248 (단0 rbp_off 0x80→0x80))
- 제안 `extra_c014@0x1016f4b`: rva 0xfa020b · src `"mem:rbp:0x290"` · team_chk `"mem:rbp:0x1c8"`
- 제안 `extra_c014@0x1016f6b`: rva 0xfa022b · src `"mem:rbp:0x290"` · team_chk `"mem:rbp:0x1c8"`
- 제안 `extra_c014@0x10171ed`: rva 0xfa04bf · src `"mem:rbp:0x290"` · team_chk `"mem:rbp:0x1c8"`
- 제안 `extra_c014@0x1017208`: rva 0xfa04da · src `"mem:rbp:0x290"` · team_chk `"mem:rbp:0x1c8"`
- 제안 `extra_c014@0x1017241`: rva 0xfa0513 · src `"mem:rbp:0x290"` · team_chk `"mem:rbp:0x1c8"`

### [45] 라인 공격 위험 허용치(%) (`line_defense_approval_profile`) — 라인·이동 · REG_RENAME

- extra_c016@0xefff17: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x238→0x278 · rbp_off 128→128
- extra_c016@0xefff17: REG_RENAME: 주체 src 0x160 → 0x1a0 재지정 제안 (단0 지역 슬롯 슬롯 3표 +0x1e0→+0x220 (단0 rbp_off 0x80→0x80))
- extra_c016@0xefff35: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x238→0x278 · rbp_off 128→128
- extra_c016@0xefff35: REG_RENAME: 주체 src 0x160 → 0x1a0 재지정 제안 (단0 지역 슬롯 슬롯 3표 +0x1e0→+0x220 (단0 rbp_off 0x80→0x80))
- extra_c016@0xefffab: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x238→0x278 · rbp_off 128→128
- extra_c016@0xefffab: REG_RENAME: 주체 src 0x160 → 0x1a0 재지정 제안 (단0 지역 슬롯 슬롯 3표 +0x1e0→+0x220 (단0 rbp_off 0x80→0x80))
- 제안 `extra_c016@0xefff17`: rva 0x11bf948 · src `"mem:rbp:0x1a0"` · team_chk `null`
- 제안 `extra_c016@0xefff35`: rva 0x11bf963 · src `"mem:rbp:0x1a0"` · team_chk `null`
- 제안 `extra_c016@0xefffab`: rva 0x11bf9df · src `"mem:rbp:0x1a0"` · team_chk `null`

### [46] 기지 교전 콜 허용 폭 (`base_battle_call_range`) — (숨김) · LOGIC_CHANGED

- extra_c017@0xe74ee4: LOGIC_CHANGED: 소비 분기 `ja 0xe74f4c` 대상 0xe74f4c → 신 0xfde11c ≠ 기대 ? (대상 명령 정렬 안 됨)
- extra_c017@0xe74ee4: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['engage.rs:263:103', 'engage.rs:274:15', 'engage.rs:283:95', 'engage.rs:296:58', 'engage.rs:335:20', 'engage.rs:407:17'] · 생긴 행 ['engage.rs:299:95', 'engage.rs:312:58', 'engage.rs:374:20', 'engage.rs:465:17', 'engage.rs:465:95', 'engage.rs:950:16'])
- extra_c017@0xe74ee4: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0xc08→0xc98 · rbp_off 128→128
- extra_c017@0xe74ee4: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_c017@0xe74ee4: REG_RENAME: 주체 src 0xb48 → 0xbe0 재지정 제안 (단0 지역 슬롯 슬롯 4표 +0xbc8→+0xc60 (소수표 [(3104, 1), (3112, 1)]) (단0 rbp_off 0x80→0x80))
- extra_c017@0xe74ee4: REG_RENAME: 주체 team_chk 0xb10 → 0xbb8 재지정 제안 (단0 지역 슬롯 슬롯 2표 +0xb90→+0xc38 (단0 rbp_off 0x80→0x80))
- 제안 `extra_c017@0xe74ee4`: rva 0xfde0b4 · src `"mem:rbp:0xbe0"` · team_chk `"mem:rbp:0xbb8"`

### [47] 집중 대상 따르기 최소 인원(명) (`shared_battle_role_markers`) — 갱·로밍 · SITE_MISSING

- extra_c018@0xe6c551: owner: owner 대응 불일치: Location 0xfa87f0 ≠ repin 0xfd4a50 (Location 채택)
- extra_c018@0xe6c551: SITE_MISSING: owner 0xe6c4c0→0xfa87f0 안에서 창 대응 실패 (꼴 후보 0개 [])

### [48] 기본공격 교환 체력 여유(분모) (`basic_trade_hp_divisor`) — (숨김) · SITE_MISSING

- extra_c019@0x1039916: owner: owner 대응 불일치: Location 0x117d680 ≠ repin 0x117ee50 (Location 채택)
- extra_c019@0x1039916: SITE_MISSING: owner 0x1039620→0x117d680 안에서 창 대응 실패 (꼴 후보 0개 [])

### [49] 회복·실드 평가 허용 배수 (`support_cap_multiplier`) — 위치·기술 · LOGIC_CHANGED

- extra_c020@0x11dab40: 참고: repin MID_OWNER_CG_NONE → 0xf83860 ≠ 정렬 0xf83b36 (repin 은 동일 오프셋 가정일 수 있음)
- extra_c020@0x11dab40: REG_RENAME: 창 0번째 명령 레지스터 rcx/r8 → rcx/rsi
- extra_c020@0x11dab40: REG_RENAME: 창 1번째 명령 레지스터 rdi → rdx
- extra_c020@0x11dab40: REG_RENAME: 창 1번째 명령 스택 변위 0x4e0 → 0x4c8
- extra_c020@0x11dab40: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['action_score.rs:2204:15', 'action_score.rs:2304:9', 'action_score.rs:2304:35'] · 생긴 행 ['action_score.rs:2374:9', 'action_score.rs:2374:35'])
- extra_c020@0x11dab40: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x5a8→0x5b8 · rbp_off 128→128
- extra_c020@0x11dab40: REG_RENAME: 주체 src 0x500 대응 근거 부족 — 사람 확인 (단0 지역 슬롯 슬롯 표 갈림 [(1400, 6), (1440, 4), (728, 1), (1416, 1)] (단0 rbp_off 0x80→0x80))
- extra_c020@0x11dab40: dynamic 재생성 실패: ValueError('unsupported lea')
- extra_c020@0x11dab40: REG_RENAME: dynamic_hex 는 손으로 만든 형식 — 신 조각 `lea rcx, [rcx + rsi*2]` 에 맞춰 재작성 필요
- extra_c020@0x11dab52: 참고: repin MID_OWNER_CG_NONE → 0xf83872 ≠ 정렬 0xf83b4f (repin 은 동일 오프셋 가정일 수 있음)
- extra_c020@0x11dab52: REG_RENAME: 창 0번째 명령 레지스터 r8/r8 → rsi/rsi
- extra_c020@0x11dab52: REG_RENAME: 창 1번째 명령 레지스터 r14 → r8
- extra_c020@0x11dab52: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['action_score.rs:2204:15', 'action_score.rs:2304:9', 'action_score.rs:2304:35'] · 생긴 행 ['action_score.rs:2374:9', 'action_score.rs:2374:35'])
- extra_c020@0x11dab52: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x5a8→0x5b8 · rbp_off 128→128
- extra_c020@0x11dab52: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_c020@0x11dab52: REG_RENAME: 주체 src 0x500 대응 근거 부족 — 사람 확인 (단0 지역 슬롯 슬롯 표 갈림 [(1400, 6), (1440, 4), (728, 1), (1416, 1)] (단0 rbp_off 0x80→0x80))
- extra_c020@0x11dab52: dynamic 재생성 실패: ValueError('unsupported lea')
- extra_c020@0x11dab52: REG_RENAME: dynamic_hex 는 손으로 만든 형식 — 신 조각 `lea rcx, [rsi + rsi*2]` 에 맞춰 재작성 필요
- extra_c020@0x11cdd9d: COPIES: 같은 꼴 사본 1→2개 (신 ['0xf735ee', '0xf748c5'])
- extra_c020@0x11cdd9d: REG_RENAME: 창 1번째 명령 레지스터 r15 → r12
- extra_c020@0x11cdd9d: REG_RENAME: 창 1번째 명령 스택 변위 0x3d8 → 0x498
- extra_c020@0x11cdd9d: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 [] · 생긴 행 ['action_score.rs:2079:6', 'action_score.rs:2082:3', 'action_score.rs:2544:9', 'action_score.rs:2544:16', 'action_score.rs:2661:20', 'action_score.rs:2665:23'])
- extra_c020@0x11cdd9d: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x4b8→0x638 · rbp_off 128→128
- extra_c020@0x11cdd9d: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- … 외 6건 (review_queue.json)
- 제안 `extra_c020@0x11dab40`: rva 0xf83b36 · src `"mem:rbp:0x500"` · team_chk `null`
- 제안 `extra_c020@0x11dab52`: rva 0xf83b4f · src `"mem:rbp:0x500"` · team_chk `null`
- 제안 `extra_c020@0x11cdd9d`: rva 0xf735ee · src `"mem:rbp:0x510"` · team_chk `null`
- 제안 `extra_c020@0x11cddaf`: rva 0xf73607 · src `"mem:rbp:0x510"` · team_chk `null`

### [50] 지원 기술 도착 가치 기간(초) (`buff_arrival_value_seconds`) — (숨김) · LOGIC_CHANGED

- extra_c021@0x11db149: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['action_score.rs:2204:15', 'action_score.rs:2304:9', 'action_score.rs:2304:35'] · 생긴 행 ['action_score.rs:2374:9', 'action_score.rs:2374:35'])
- extra_c021@0x11db149: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x5a8→0x5b8 · rbp_off 128→128
- extra_c021@0x11db149: REG_RENAME: 주체 src 0x500 대응 근거 부족 — 사람 확인 (단0 지역 슬롯 슬롯 표 갈림 [(1400, 6), (1440, 4), (728, 1), (1416, 1)] (단0 rbp_off 0x80→0x80))
- 제안 `extra_c021@0x11db149`: rva 0xf83fd8 · src `"mem:rbp:0x500"` · team_chk `null`

### [51] 푸시 개시 기본 점수 (`push_start_base`) — (숨김) · REG_RENAME

- extra_c022@0x104eae0: REG_RENAME: owner 프레임 변화 pushes ['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx']→['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'] · sub 0xd8→0xc8 · rbp_off None→None
- 제안 `extra_c022@0x104eae0`: rva 0x114eaff · src `"reg:r8"` · team_chk `null`

### [53] 갱·매복 결정 뒤 쉬는 시간(초) (`gank_reevaluate_seconds`) — 갱·로밍 · REG_RENAME

- extra_c025@0xf75f09: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x1f8→0x258 · rbp_off 128→128
- extra_c025@0xf75f09: REG_RENAME: 주체 src 0x1e0 → 0x240 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- 제안 `extra_c025@0xf75f09`: rva 0x1076d75 · src `"mem:rbp:0x240"` · team_chk `null`

### [54] 갱 후보 인원 여유 (`gank_candidate_margin`) — (숨김) · REG_RENAME

- extra_c026@0xf76c6d: REG_RENAME: 창 1번째 명령 레지스터 rdi → r15
- extra_c026@0xf76c6d: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x1f8→0x258 · rbp_off 128→128
- extra_c026@0xf76c6d: REG_RENAME: 주체 src 0x1e0 → 0x240 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- 제안 `extra_c026@0xf76c6d`: rva 0x1077ac1 · src `"mem:rbp:0x240"` · team_chk `null`

### [55] 매복 교전 대상 반경 (`ambush_engage_radius`) — (숨김) · LOGIC_CHANGED

- extra_c027@0x112ce41: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['hide.rs:38:95', 'hide.rs:41:24', 'hide.rs:144:17', 'hide.rs:144:95', 'hide.rs:224:67', 'hide.rs:224:119'] · 생긴 행 ['hide.rs:45:95', 'hide.rs:48:24', 'hide.rs:151:17', 'hide.rs:151:95', 'hide.rs:250:67', 'hide.rs:250:119'])
- extra_c027@0x112ce41: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x25b8→0x25a8 · rbp_off 128→128
- extra_c027@0x112ce41: REG_RENAME: 주체 src 0x25a0 → 0x2590 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- 제안 `extra_c027@0x112ce41`: rva 0x12e3b6e · src `"mem:rbp:2590"` · team_chk `null`

### [56] 오브젝트 전 라인 압박 문턱 (`objective_lane_pressure_profile`) — (숨김) · REG_RENAME

- extra_c028@0xed8a3d: REG_RENAME: Caller 콜사이트 0xeb0c75 → 0x11273b5 변화 — caller 콜사이트 ±24 명령 다름
- extra_c028@0xed8a3d: REG_RENAME: Caller 콜사이트 0xeb1e14 → 0x1128554 변화 — caller 콜사이트 ±24 명령 다름
- extra_c028@0xed8a4b: REG_RENAME: Caller 콜사이트 0xeb0c75 → 0x11273b5 변화 — caller 콜사이트 ±24 명령 다름
- extra_c028@0xed8a4b: REG_RENAME: Caller 콜사이트 0xeb1e14 → 0x1128554 변화 — caller 콜사이트 ±24 명령 다름
- extra_c028@0xed8a54: REG_RENAME: Caller 콜사이트 0xeb0c75 → 0x11273b5 변화 — caller 콜사이트 ±24 명령 다름
- extra_c028@0xed8a54: REG_RENAME: Caller 콜사이트 0xeb1e14 → 0x1128554 변화 — caller 콜사이트 ±24 명령 다름
- extra_c028@0xed8aa9: REG_RENAME: Caller 콜사이트 0xeb0c75 → 0x11273b5 변화 — caller 콜사이트 ±24 명령 다름
- extra_c028@0xed8aa9: REG_RENAME: Caller 콜사이트 0xeb1e14 → 0x1128554 변화 — caller 콜사이트 ±24 명령 다름
- extra_c028@0xed8ab3: REG_RENAME: Caller 콜사이트 0xeb0c75 → 0x11273b5 변화 — caller 콜사이트 ±24 명령 다름
- extra_c028@0xed8ab3: REG_RENAME: Caller 콜사이트 0xeb1e14 → 0x1128554 변화 — caller 콜사이트 ±24 명령 다름
- extra_c028@0xed8abc: REG_RENAME: Caller 콜사이트 0xeb0c75 → 0x11273b5 변화 — caller 콜사이트 ±24 명령 다름
- extra_c028@0xed8abc: REG_RENAME: Caller 콜사이트 0xeb1e14 → 0x1128554 변화 — caller 콜사이트 ±24 명령 다름
- extra_c028@0xed8ae9: REG_RENAME: Caller 콜사이트 0xeb0c75 → 0x11273b5 변화 — caller 콜사이트 ±24 명령 다름
- extra_c028@0xed8ae9: REG_RENAME: Caller 콜사이트 0xeb1e14 → 0x1128554 변화 — caller 콜사이트 ±24 명령 다름
- extra_c028@0xed8af6: REG_RENAME: Caller 콜사이트 0xeb0c75 → 0x11273b5 변화 — caller 콜사이트 ±24 명령 다름
- extra_c028@0xed8af6: REG_RENAME: Caller 콜사이트 0xeb1e14 → 0x1128554 변화 — caller 콜사이트 ±24 명령 다름
- extra_c028@0xed8aff: REG_RENAME: Caller 콜사이트 0xeb0c75 → 0x11273b5 변화 — caller 콜사이트 ±24 명령 다름
- extra_c028@0xed8aff: REG_RENAME: Caller 콜사이트 0xeb1e14 → 0x1128554 변화 — caller 콜사이트 ±24 명령 다름
- 제안 `extra_c028@0xed8a3d`: rva 0x1232dfd · src `{"kind": "caller", "return_off": "0x68", "cases": [{"ret_rva": "0x11273b5", "src": "stack:0x90"}, {"ret_rva": "0x1128554", "src": "stack:0xc8"}, {"ret_rva": "0x1128867", "src": "stack:0x60"}]}` · team_chk `null`
- 제안 `extra_c028@0xed8a4b`: rva 0x1232e0b · src `{"kind": "caller", "return_off": "0x68", "cases": [{"ret_rva": "0x11273b5", "src": "stack:0x90"}, {"ret_rva": "0x1128554", "src": "stack:0xc8"}, {"ret_rva": "0x1128867", "src": "stack:0x60"}]}` · team_chk `null`
- 제안 `extra_c028@0xed8a54`: rva 0x1232e14 · src `{"kind": "caller", "return_off": "0x68", "cases": [{"ret_rva": "0x11273b5", "src": "stack:0x90"}, {"ret_rva": "0x1128554", "src": "stack:0xc8"}, {"ret_rva": "0x1128867", "src": "stack:0x60"}]}` · team_chk `null`
- 제안 `extra_c028@0xed8aa9`: rva 0x1232e69 · src `{"kind": "caller", "return_off": "0x68", "cases": [{"ret_rva": "0x11273b5", "src": "stack:0x90"}, {"ret_rva": "0x1128554", "src": "stack:0xc8"}, {"ret_rva": "0x1128867", "src": "stack:0x60"}]}` · team_chk `null`
- 제안 `extra_c028@0xed8ab3`: rva 0x1232e73 · src `{"kind": "caller", "return_off": "0x68", "cases": [{"ret_rva": "0x11273b5", "src": "stack:0x90"}, {"ret_rva": "0x1128554", "src": "stack:0xc8"}, {"ret_rva": "0x1128867", "src": "stack:0x60"}]}` · team_chk `null`
- 제안 `extra_c028@0xed8abc`: rva 0x1232e7c · src `{"kind": "caller", "return_off": "0x68", "cases": [{"ret_rva": "0x11273b5", "src": "stack:0x90"}, {"ret_rva": "0x1128554", "src": "stack:0xc8"}, {"ret_rva": "0x1128867", "src": "stack:0x60"}]}` · team_chk `null`
- 제안 `extra_c028@0xed8ae9`: rva 0x1232ea9 · src `{"kind": "caller", "return_off": "0x68", "cases": [{"ret_rva": "0x11273b5", "src": "stack:0x90"}, {"ret_rva": "0x1128554", "src": "stack:0xc8"}, {"ret_rva": "0x1128867", "src": "stack:0x60"}]}` · team_chk `null`
- 제안 `extra_c028@0xed8af6`: rva 0x1232eb6 · src `{"kind": "caller", "return_off": "0x68", "cases": [{"ret_rva": "0x11273b5", "src": "stack:0x90"}, {"ret_rva": "0x1128554", "src": "stack:0xc8"}, {"ret_rva": "0x1128867", "src": "stack:0x60"}]}` · team_chk `null`
- 제안 `extra_c028@0xed8aff`: rva 0x1232ebf · src `{"kind": "caller", "return_off": "0x68", "cases": [{"ret_rva": "0x11273b5", "src": "stack:0x90"}, {"ret_rva": "0x1128554", "src": "stack:0xc8"}, {"ret_rva": "0x1128867", "src": "stack:0x60"}]}` · team_chk `null`

### [57] 로밍 재시도 추가 간격 (`roam_retry_extra_seconds`) — (숨김) · LOGIC_CHANGED

- extra_c029@0xe4adae: COPIES: 정렬 실패 · 같은 꼴 후보 6개 ['0xfb1c87', '0xfb391f', '0xfb42c9', '0xfbbee4', '0xfc003b', '0xfc0f15'] (구 owner 안 5개)
- extra_c029@0xe4adae: 참고: repin MID_OWNER_HEAD_UNIQUE → 0xfb2c3e ≠ 정렬 0xfb391f (repin 은 동일 오프셋 가정일 수 있음)
- extra_c029@0xe4adae: REG_RENAME: 창 0번째 명령 레지스터 rcx → rax
- extra_c029@0xe4adae: REG_RENAME: 창 0번째 명령 레지스터 rcx → rax
- extra_c029@0xe4adae: REG_RENAME: 창 1번째 명령 레지스터 r14 → rax
- extra_c029@0xe4adae: REG_RENAME: 창 1번째 명령 레지스터 rcx/rcx → rax/rax
- extra_c029@0xe4adae: LOGIC_CHANGED: 소비 명령 변화 `add rax, r14` → `cmp rcx, rax` (reg→reg)
- extra_c029@0xe4adae: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['handler.rs:463:10', 'handler.rs:748:26', 'handler.rs:894:60', 'handler.rs:1015:10', 'handler.rs:1113:14', 'handler.rs:1123:12'] · 생긴 행 ['handler.rs:483:10', 'handler.rs:776:26', 'handler.rs:922:60', 'handler.rs:1049:10', 'handler.rs:1156:14', 'handler.rs:1166:12'])
- extra_c029@0xe4adae: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x30a8→0x33f8 · rbp_off 128→128
- extra_c029@0xe4adae: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_c029@0xe4adae: REG_RENAME: 주체 src 0x2fa0 → 0x32f0 재지정 제안 (단0 지역 슬롯 슬롯 12표 +0x3020→+0x3370 (소수표 [(13144, 1)]) (단0 rbp_off 0x80→0x80))
- extra_c029@0xe4adae: REG_RENAME: 주체 team_chk 0x2f30 → 0x3298 재지정 제안 (단0 지역 슬롯 슬롯 3표 +0x2fb0→+0x3318 (단0 rbp_off 0x80→0x80))
- extra_c029@0xe4adae: REG_RENAME: dynamic_hex 는 손으로 만든 형식 — 신 조각 `add rax, rax ; lea rax, [rax + rax*4]` 에 맞춰 재작성 필요
- 제안 `extra_c029@0xe4adae`: rva 0xfb391f · src `"mem:rbp:0x32f0"` · team_chk `"mem:rbp:0x3298"`

### [58] 방어 계획 이탈 체력(%) (`defense_leave_hp`) — (숨김) · REG_RENAME

- extra_c030@0xfd44ed: REG_RENAME: Caller 콜사이트 0xfc3f1a → 0x1011fca 변화 — caller 콜사이트 ±24 명령 다름
- extra_c030@0xfd44f8: REG_RENAME: Caller 콜사이트 0xfc3f1a → 0x1011fca 변화 — caller 콜사이트 ±24 명령 다름
- 제안 `extra_c030@0xfd44ed`: rva 0x1015ead · src `{"kind": "caller", "return_off": "0x48", "cases": [{"ret_rva": "0x1011fca", "src": "reg:r14"}]}` · team_chk `null`
- 제안 `extra_c030@0xfd44f8`: rva 0x1015eb8 · src `{"kind": "caller", "return_off": "0x48", "cases": [{"ret_rva": "0x1011fca", "src": "reg:r14"}]}` · team_chk `null`

### [59] 구조물 기술 후보 가산 (`structure_skill_bonus`) — (숨김) · REG_RENAME

- extra_c031@0x1129753: REG_RENAME: 창 1번째 명령 구조체 필드 변위 0x4f8 → 0x570
- extra_c031@0x11297b1: REG_RENAME: 창 1번째 명령 구조체 필드 변위 0x4c0 → 0x538
- 제안 `extra_c031@0x1129753`: rva 0x10fbb26 · src `"reg:rdi"` · team_chk `null`
- 제안 `extra_c031@0x11297b1`: rva 0x10fbb87 · src `"reg:rdi"` · team_chk `null`

### [60] 에픽 최종 아군 인원 문턱 (`epic_final_allies_min`) — (숨김) · REG_RENAME

- extra_c032@0xfdb094: 참고: repin MID_OWNER_HEAD_UNIQUE → 0x122e564 ≠ 정렬 0x122e567 (repin 은 동일 오프셋 가정일 수 있음)
- extra_c032@0xfdb094: REG_RENAME: 창 0번째 명령 레지스터 r8 → rcx
- extra_c032@0xfdb094: REG_RENAME: 창 1번째 명령 레지스터 cl → r8b
- extra_c032@0xfdb094: REG_RENAME: Caller 콜사이트 0xeb005c → 0x112672b 변화 — caller 프레임 (('r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'), 1368, 1432, None) → (('r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'), 1432, 1496, None)
- 제안 `extra_c032@0xfdb094`: rva 0x122e567 · src `{"kind": "caller", "return_off": "0x178", "cases": [{"ret_rva": "0x112672b", "src": "stack:0x138"}]}` · team_chk `"stackmem:0x70:0x820"`

### [61] 보스 리스폰 대기(초) (`boss_respawn_wait_seconds`) — (숨김) · REG_RENAME

- extra_c033@0x105e898: REG_RENAME: Caller 콜사이트 0xfdbb8f → 0x122f06b 변화 — caller 콜사이트 ±24 명령 다름
- extra_c033@0x105e898: REG_RENAME: Caller 콜사이트 0x10c75c7 → 0x1116dc7 변화 — caller 콜사이트 ±24 명령 다름
- extra_c033@0x105e898: REG_RENAME: Caller 콜사이트 0xe455f5 → 0xfad4aa 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 12456, 12520, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 13304, 13368, 128); caller 콜사이트 ±24 명령 다름
- extra_c033@0x105e898: REG_RENAME: 주체 src.cases[2].src.cases[0].src 0x2fa0 → 0x32f0 재지정 제안 (단2 지역 슬롯 슬롯 31표 +0x3020→+0x3370 (단2 rbp_off 0x80→0x80))
- extra_c033@0x105e898: REG_RENAME: Caller 콜사이트 0xe517ba → 0xfb9757 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 12456, 12520, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 13304, 13368, 128); caller 콜사이트 ±24 명령 다름
- extra_c033@0x105e898: REG_RENAME: 주체 src.cases[2].src.cases[1].src 0x2fa0 → 0x32f0 재지정 제안 (단2 지역 슬롯 슬롯 34표 +0x3020→+0x3370 (단2 rbp_off 0x80→0x80))
- extra_c033@0x1188ba5: REG_RENAME: Caller 콜사이트 0xed5e3c → 0x1191435 변화 — caller 콜사이트 ±24 명령 다름
- extra_c033@0x1188ba5: REG_RENAME: 주체 src.cases[1].src 0x38 대응 근거 부족 — 사람 확인 (단0 저장 rdi ← 단1 표 갈림 {'r13': 1, 'rsi': 1, 'r9': 1} (다수 r13 를 제안))
- extra_c033@0x1188ba5: REG_RENAME: Caller 콜사이트 0x10c75eb → 0x1116deb 변화 — caller 콜사이트 ±24 명령 다름
- extra_c033@0x1188ba5: REG_RENAME: Caller 콜사이트 0xe455f5 → 0xfad4aa 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 12456, 12520, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 13304, 13368, 128); caller 콜사이트 ±24 명령 다름
- extra_c033@0x1188ba5: REG_RENAME: 주체 src.cases[2].src.cases[0].src 0x2fa0 → 0x32f0 재지정 제안 (단2 지역 슬롯 슬롯 31표 +0x3020→+0x3370 (단2 rbp_off 0x80→0x80))
- extra_c033@0x1188ba5: REG_RENAME: Caller 콜사이트 0xe517ba → 0xfb9757 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 12456, 12520, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 13304, 13368, 128); caller 콜사이트 ±24 명령 다름
- extra_c033@0x1188ba5: REG_RENAME: 주체 src.cases[2].src.cases[1].src 0x2fa0 → 0x32f0 재지정 제안 (단2 지역 슬롯 슬롯 34표 +0x3020→+0x3370 (단2 rbp_off 0x80→0x80))
- 제안 `extra_c033@0x105e898`: rva 0x129e438 · src `{"kind": "caller", "return_off": "0x68", "cases": [{"ret_rva": "0xfd0e1b", "src": "stack:0x40"}, {"ret_rva": "0x122f06b", "src": "stack:0x58"}, {"ret_rva": "0x1116dc7", "src": {"kind": "caller", "return_off": "0xb8", "cases": [{"ret_rva": "0xfad4aa", "src": "mem:rbp:0x32f0"}, {"ret_rva": "0xfb9757", "src": "mem:rbp:0x32f0"}]}}]}` · team_chk `null`
- 제안 `extra_c033@0x1188ba5`: rva 0xf2a045 · src `{"kind": "caller", "return_off": "0x68", "cases": [{"ret_rva": "0xfd0dd7", "src": "stack:0x40"}, {"ret_rva": "0x1191435", "src": "stack:0x50"}, {"ret_rva": "0x1116deb", "src": {"kind": "caller", "return_off": "0xb8", "cases": [{"ret_rva": "0xfad4aa", "src": "mem:rbp:0x32f0"}, {"ret_rva": "0xfb9757", "src": "mem:rbp:0x32f0"}]}}]}` · team_chk `null`

### [62] 보스 사냥 재배치 개선값 (`boss_reposition_improvement`) — 오브젝트 · SITE_MISSING

- extra_c034@0x1011677: owner: owner 대응 불일치: Location 0x11e3700 ≠ repin 0x11def60 (Location 채택)
- extra_c034@0x1011677: SITE_MISSING: owner 0x100dc30→0x11e3700 안에서 창 대응 실패 (꼴 후보 0개 [])

### [63] 보스 견제 예상피해 가중치 (`boss_poke_damage_factor`) — (숨김) · LOGIC_CHANGED

- extra_c035@0x11176e1: 참고: repin MID_OWNER_HEAD_UNIQUE → 0xf6dd81 ≠ 정렬 0xf6de11 (repin 은 동일 오프셋 가정일 수 있음)
- extra_c035@0x11176e1: REG_RENAME: 창 1번째 명령 구조체 필드 변위 0x668 → 0x6f0
- extra_c035@0xfb256f: LOGIC_CHANGED: 창 1번째 명령 꼴 변화 `cmp rax, qword ptr [rbx + 0x668]` → `mov r8, qword ptr [rbp + 0x68]`
- extra_c035@0xfb256f: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0xe8→0xf8 · rbp_off 128→128
- extra_c035@0xfb256f: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_c035@0xfb256f: REG_RENAME: 주체 src 0xd0 → 0xe0 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- extra_c035@0x111e586: 참고: repin MID_OWNER_CG_NONE → 0xf9d846 ≠ 정렬 0xf9d8b2 (repin 은 동일 오프셋 가정일 수 있음)
- extra_c035@0x111e586: REG_RENAME: 창 1번째 명령 구조체 필드 변위 0x668 → 0x6f0
- extra_c035@0x111e586: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x1e8→0x1d8 · rbp_off 128→128
- extra_c035@0x111e586: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_c035@0x111e586: REG_RENAME: 주체 src 0x1d0 → 0x1c0 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- extra_c035@0xfb4637: REG_RENAME: 창 1번째 명령 구조체 필드 변위 0x668 → 0x6f0
- extra_c035@0xfb4637: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- 제안 `extra_c035@0x11176e1`: rva 0xf6de11 · src `"mem:rbp:90"` · team_chk `null`
- 제안 `extra_c035@0xfb256f`: rva 0x10c28f2 · src `"mem:rbp:e0"` · team_chk `null`
- 제안 `extra_c035@0x111e586`: rva 0xf9d8b2 · src `"mem:rbp:1c0"` · team_chk `null`
- 제안 `extra_c035@0xfb4637`: rva 0x10d640c · src `"mem:rbp:1e0"` · team_chk `null`

### [64] 마무리 전략의 귀환 종료 여유(초) (`active_recall_slack_profile`) — (숨김) · SITE_MISSING

- extra_c037@0x1144ba2: 참고: repin MID_OWNER_CG_NONE_caller → 0x11beee2 ≠ 정렬 0x11bef06 (repin 은 동일 오프셋 가정일 수 있음)
- extra_c037@0x1144ba2: REG_RENAME: 창 0번째 명령 레지스터 r15 → rax
- extra_c037@0x1144ba2: REG_RENAME: 창 0번째 명령 레지스터 r15/r15 → r9/r9
- extra_c037@0x1144ba2: LOGIC_CHANGED: 창 1번째 명령 꼴 변화 `mov rbx, qword ptr [rsp + 0x38]` → `jmp 0x11bef0e`
- extra_c037@0x1144ba2: REG_RENAME: owner 프레임 변화 pushes ['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx']→['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'] · sub 0x88→0xb8 · rbp_off None→None
- extra_c037@0x1144ba2: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_c037@0x1144ba2: REG_RENAME: 주체 src.return_off 0xc8 → 0xf8 재지정 제안 (단0 frame 0xc8→0xf8 pushes ['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx']→['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'])
- extra_c037@0x1144ba2: REG_RENAME: Caller 콜사이트 0x10c763c → 0x1116e42 변화 — caller 콜사이트 ±24 명령 다름
- extra_c037@0x1144ba2: REG_RENAME: 주체 src.cases[0].src.return_off 0x118 → 0x148 재지정 제안 (단1 frame 0x48→0x48 pushes ['rsi', 'rdi']→['rsi', 'rdi'])
- extra_c037@0x1144ba2: REG_RENAME: Caller 콜사이트 0xe455f5 → 0xfad4aa 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 12456, 12520, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 13304, 13368, 128); caller 콜사이트 ±24 명령 다름
- extra_c037@0x1144ba2: REG_RENAME: 주체 src.cases[0].src.cases[0].src 0x90 대응 근거 부족 — 사람 확인 (단0 저장 rbp ← 단1 호출자 상속값 rbp(callee-saved) — 호출자 확인 필요)
- extra_c037@0x1144ba2: REG_RENAME: Caller 콜사이트 0xe517ba → 0xfb9757 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 12456, 12520, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 13304, 13368, 128); caller 콜사이트 ±24 명령 다름
- extra_c037@0x1144ba2: REG_RENAME: 주체 src.cases[0].src.cases[1].src 0x90 대응 근거 부족 — 사람 확인 (단0 저장 rbp ← 단1 호출자 상속값 rbp(callee-saved) — 호출자 확인 필요)
- extra_c037@0x1144ba2: REG_RENAME: 주체 team_chk rsi → r12 재지정 제안 (근거 4표(rsi→r12) · 정렬 안 된 근거 1)
- extra_c037@0x1144ba2: dynamic 재생성 실패: ValueError('unsupported lea')
- extra_c037@0x1144ba2: REG_RENAME: dynamic_hex 는 손으로 만든 형식 — 신 조각 `lea rax, [r9 + r9*2]` 에 맞춰 재작성 필요
- extra_c037@0x1144b9d: SITE_MISSING: owner 0x1144a30→0x11bed70 안에서 창 대응 실패 (꼴 후보 0개 [])
- 제안 `extra_c037@0x1144ba2`: rva 0x11bef06 · src `{"kind": "caller", "return_off": "0xf8", "cases": [{"ret_rva": "0x1116e42", "src": {"kind": "caller", "return_off": "0x148", "cases": [{"ret_rva": "0xfad4aa", "src": "stackmem:0xc0:0x2fa0"}, {"ret_rva": "0xfb9757", "src": "stackmem:0xc0:0x2fa0"}]}}]}` · team_chk `"reg:r12"`

### [65] 고립 위치 위험 가산(%) (`position_isolation_risk_percent`) — 위치·기술 · LOGIC_CHANGED

- extra_c038@0x11a9174: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['position_eval.rs:459:34', 'position_eval.rs:468:36'] · 생긴 행 ['position_eval.rs:457:34', 'position_eval.rs:466:36'])
- extra_c038@0x11a9174: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0xbd8→0xbe8 · rbp_off 128→128
- extra_c038@0x11a9174: REG_RENAME: 주체 src 0xa30 → 0xa90 재지정 제안 (단0 지역 슬롯 슬롯 3표 +0xab0→+0xb10 (단0 rbp_off 0x80→0x80))
- 제안 `extra_c038@0x11a9174`: rva 0x12c2af4 · src `"mem:rbp:0xa90"` · team_chk `null`

### [66] 튼튼한 아군보다 앞섬 억제(%) (`front_ally_risk_scale`) — 위치·기술 · LOGIC_CHANGED

- extra_c039@0x11aaa50: 참고: owner aidiff EDITED 이지만 창 ±24 명령은 불변
- extra_c039@0x11aaa50: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0xbd8→0xbe8 · rbp_off 128→128
- extra_c039@0x11aaa50: REG_RENAME: 주체 src 0xa30 → 0xa90 재지정 제안 (단0 지역 슬롯 슬롯 3표 +0xab0→+0xb10 (단0 rbp_off 0x80→0x80))
- extra_c039@0x11aaa61: 참고: owner aidiff EDITED 이지만 창 ±24 명령은 불변
- extra_c039@0x11aaa61: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0xbd8→0xbe8 · rbp_off 128→128
- extra_c039@0x11aaa61: REG_RENAME: 주체 src 0xa30 → 0xa90 재지정 제안 (단0 지역 슬롯 슬롯 3표 +0xab0→+0xb10 (단0 rbp_off 0x80→0x80))
- extra_c039@0x11aaad4: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['position_eval.rs:459:34', 'position_eval.rs:468:36'] · 생긴 행 ['position_eval.rs:457:34', 'position_eval.rs:466:36'])
- extra_c039@0x11aaad4: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0xbd8→0xbe8 · rbp_off 128→128
- extra_c039@0x11aaad4: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_c039@0x11aaad4: REG_RENAME: 주체 src 0xa30 → 0xa90 재지정 제안 (단0 지역 슬롯 슬롯 3표 +0xab0→+0xb10 (단0 rbp_off 0x80→0x80))
- 제안 `extra_c039@0x11aaa50`: rva 0x12c43b0 · src `"mem:rbp:0xa90"` · team_chk `null`
- 제안 `extra_c039@0x11aaa61`: rva 0x12c43c1 · src `"mem:rbp:0xa90"` · team_chk `null`
- 제안 `extra_c039@0x11aaad4`: rva 0x12c4434 · src `"mem:rbp:0xa90"` · team_chk `null`

### [67] 교전 기술 안전 거리 여유 (`battle_skill_safety_margin`) — (숨김) · REG_RENAME

- extra_c040@0x11af633: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x378→0x348 · rbp_off 128→128
- extra_c040@0x11af633: REG_RENAME: 주체 src 0x268 → 0x240 재지정 제안 (단0 지역 슬롯 슬롯 8표 +0x2e8→+0x2c0 (단0 rbp_off 0x80→0x80))
- extra_c040@0x11af633: REG_RENAME: 주체 team_chk 0x250 → 0x238 재지정 제안 (단0 지역 슬롯 슬롯 3표 +0x2d0→+0x2b8 (소수표 [(792, 1)]) (단0 rbp_off 0x80→0x80))
- extra_c040@0x11af7ba: 참고: repin MID_OWNER_CG_NONE → 0x12c97ca ≠ 정렬 0x12c993a (repin 은 동일 오프셋 가정일 수 있음)
- extra_c040@0x11af7ba: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x378→0x348 · rbp_off 128→128
- extra_c040@0x11af7ba: REG_RENAME: 주체 src 0x268 → 0x240 재지정 제안 (단0 지역 슬롯 슬롯 8표 +0x2e8→+0x2c0 (단0 rbp_off 0x80→0x80))
- extra_c040@0x11af7ba: REG_RENAME: 주체 team_chk 0x250 → 0x238 재지정 제안 (단0 지역 슬롯 슬롯 3표 +0x2d0→+0x2b8 (소수표 [(792, 1)]) (단0 rbp_off 0x80→0x80))
- extra_c040@0x11af9bd: 참고: repin MID_OWNER_CG_NONE → 0x12c99cd ≠ 정렬 0x12c9bc7 (repin 은 동일 오프셋 가정일 수 있음)
- extra_c040@0x11af9bd: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x378→0x348 · rbp_off 128→128
- extra_c040@0x11af9bd: REG_RENAME: 주체 src 0x268 → 0x240 재지정 제안 (단0 지역 슬롯 슬롯 8표 +0x2e8→+0x2c0 (단0 rbp_off 0x80→0x80))
- extra_c040@0x11af9bd: REG_RENAME: 주체 team_chk 0x250 → 0x238 재지정 제안 (단0 지역 슬롯 슬롯 3표 +0x2d0→+0x2b8 (소수표 [(792, 1)]) (단0 rbp_off 0x80→0x80))
- extra_c040@0x11afbb7: 참고: repin MID_OWNER_CG_NONE → 0x12c9bc7 ≠ 정렬 0x12c9e4f (repin 은 동일 오프셋 가정일 수 있음)
- extra_c040@0x11afbb7: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x378→0x348 · rbp_off 128→128
- extra_c040@0x11afbb7: REG_RENAME: 주체 src 0x268 → 0x240 재지정 제안 (단0 지역 슬롯 슬롯 8표 +0x2e8→+0x2c0 (단0 rbp_off 0x80→0x80))
- extra_c040@0x11afbb7: REG_RENAME: 주체 team_chk 0x250 → 0x238 재지정 제안 (단0 지역 슬롯 슬롯 3표 +0x2d0→+0x2b8 (소수표 [(792, 1)]) (단0 rbp_off 0x80→0x80))
- 제안 `extra_c040@0x11af633`: rva 0x12c96a1 · src `"mem:rbp:0x240"` · team_chk `"mem:rbp:0x238"`
- 제안 `extra_c040@0x11af7ba`: rva 0x12c993a · src `"mem:rbp:0x240"` · team_chk `"mem:rbp:0x238"`
- 제안 `extra_c040@0x11af9bd`: rva 0x12c9bc7 · src `"mem:rbp:0x240"` · team_chk `"mem:rbp:0x238"`
- 제안 `extra_c040@0x11afbb7`: rva 0x12c9e4f · src `"mem:rbp:0x240"` · team_chk `"mem:rbp:0x238"`

### [69] 이동기 절약 보행 여유(틱) (`movement_skill_period_margin`) — 위치·기술 · SITE_MISSING

- extra_c042@0xf46cb2: COPIES: 정렬 실패 · 같은 꼴 후보 2개 ['0x104c22d', '0x104c667'] (구 owner 안 1개)
- extra_c042@0xf46cb2: 참고: repin MID_OWNER_CG_NONE → 0x104c382 ≠ 정렬 0x104c22d (repin 은 동일 오프셋 가정일 수 있음)
- extra_c042@0xf46cb2: COPIES: 값 조각 사본 1→2개 (구 `add rcx, 0x3c` · 신 `add rax, 0x3c` 위치 ['0x104c22d', '0x104c667']) — 갈라진 사본마다 지점 추가/삭제 판단
- extra_c042@0xf46cb2: REG_RENAME: 창 0번째 명령 레지스터 rcx → rax
- extra_c042@0xf46cb2: REG_RENAME: 창 1번째 명령 레지스터 rcx → rax
- extra_c042@0xf46cb2: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x288→0x258 · rbp_off 128→128
- extra_c042@0xf46cb2: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_c042@0xf46cb2: REG_RENAME: 주체 src.return_off 0x2c8 → 0x298 재지정 제안 (단0 frame 0x2c8→0x298 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'])
- extra_c042@0xf46cb2: REG_RENAME: Caller 콜사이트 0xfedd11 → 0x1086e3d 변화 — caller 프레임 (('r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'), 1272, 1336, None) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 1512, 1576, 128); caller 콜사이트 ±24 명령 다름
- extra_c042@0xf46cb2: REG_RENAME: 주체 src.cases[0].src 0x2c0 → 0x258 재지정 제안 (단0 저장 rbp ← 단1 근거 1표(rbp→rbx) · 정렬 안 된 근거 3)
- extra_c042@0xf46cb2: REG_RENAME: Caller 콜사이트 0xfee729 → 0x10883ab 변화 — call 정렬 실패 · 같은 꼴 후보 36 → 호출 대상 0x104ba30 로 거르면 1 → 유일 후보 채택 · caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 1320, 1384, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 1592, 1656, 128); caller 콜사이트 ±24 명령 다름
- extra_c042@0xf46cb2: REG_RENAME: 주체 src.cases[1].src 0x2c0 → 0x290 재지정 제안 (단0 저장 rbp ← 단1 근거 1표(rbp→rbp) · 정렬 안 된 근거 3)
- extra_c042@0xf46cb2: SITE_MISSING: Caller 반환 콜사이트 0xf85163 소실 — caller 함수 대응 없음(NONE skel 후보0 / head후보 0 | midpin A:ALIGN_AMBIG 0.05/0.05)
- extra_c042@0xf46cb2: REG_RENAME: 주체 src.cases[2].src 0x2c0 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- extra_c042@0xf46cb2: REG_RENAME: Caller 콜사이트 0x118b7e5 → 0x124dacb 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 3944, 4008, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 3960, 4024, 128); caller 콜사이트 ±24 명령 다름
- extra_c042@0xf46cb2: REG_RENAME: 주체 src.cases[3].src 0x2c0 → 0x290 재지정 제안 (단0 저장 rbp ← 단1 근거 1표(rbp→rbp) · 정렬 안 된 근거 3)
- extra_c042@0xf46cb2: REG_RENAME: Caller 콜사이트 0x118d5d0 → 0x124f8a1 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 3944, 4008, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 3960, 4024, 128); caller 콜사이트 ±24 명령 다름
- extra_c042@0xf46cb2: REG_RENAME: 주체 src.cases[4].src 0x2c0 → 0x290 재지정 제안 (단0 저장 rbp ← 단1 근거 1표(rbp→rbp) · 정렬 안 된 근거 3)
- extra_c042@0xf46cb2: REG_RENAME: Caller 콜사이트 0x1192a45 → 0x12569fe 변화 — caller 콜사이트 ±24 명령 다름
- extra_c042@0xf46cb2: REG_RENAME: 주체 src.cases[5].src 0x2c0 → 0x290 재지정 제안 (단0 저장 rbp ← 단1 근거 3표(rbp→rbp) · 정렬 안 된 근거 1)
- extra_c042@0xf46cb2: REG_RENAME: Caller 콜사이트 0x11942f8 → 0x1258271 변화 — caller 콜사이트 ±24 명령 다름
- extra_c042@0xf46cb2: REG_RENAME: 주체 src.cases[6].src 0x2c0 → 0x290 재지정 제안 (단0 저장 rbp ← 단1 근거 1표(rbp→rbp) · 정렬 안 된 근거 3)
- extra_c042@0xf4723c: 참고: repin MID_OWNER_CG_NONE → 0x104c90c ≠ 정렬 0x104c5ee (repin 은 동일 오프셋 가정일 수 있음)
- extra_c042@0xf4723c: COPIES: 같은 꼴 사본 1→2개 (신 ['0x104c1b3', '0x104c5ee'])
- … 외 42건 (review_queue.json)
- 제안 `extra_c042@0xf46cb2`: rva 0x104c22d · src `{"kind": "caller", "return_off": "0x298", "cases": [{"ret_rva": "0x1086e3d", "src": "stack:0x258"}, {"ret_rva": "0x10883ab", "src": "stackmem:0x290:0x510"}, {"ret_rva": "0xf85163", "src": "stackmem:0x2c0:0xc80"}, {"ret_rva": "0x124dacb", "src": "stackmem:0x290:0xf50"}, {"ret_rva": "0x124f8a1", "src": "stackmem:0x290:0xf50"}, {"ret_rva": "0x12569fe", "src": "stackmem:0x290:0xcc0"}, {"ret_rva": "0x1258271", "src": "stackmem:0x290:0xcc0"}]}` · team_chk `null`
- 제안 `extra_c042@0xf4723c`: rva 0x104c5ee · src `{"kind": "caller", "return_off": "0x298", "cases": [{"ret_rva": "0x1086e3d", "src": "stack:0x258"}, {"ret_rva": "0x10883ab", "src": "stackmem:0x290:0x510"}, {"ret_rva": "0xf85163", "src": "stackmem:0x2c0:0xc80"}, {"ret_rva": "0x124dacb", "src": "stackmem:0x290:0xf50"}, {"ret_rva": "0x124f8a1", "src": "stackmem:0x290:0xf50"}, {"ret_rva": "0x12569fe", "src": "stackmem:0x290:0xcc0"}, {"ret_rva": "0x1258271", "src": "stackmem:0x290:0xcc0"}]}` · team_chk `null`
- 제안 `extra_c042@0xf5e461`: rva 0x1060e2a · src `{"kind": "caller", "return_off": "0x278", "cases": [{"ret_rva": "0xfe6476", "src": "stackmem:0x2b0:0xe70"}, {"ret_rva": "0xfed7f3", "src": "stackmem:0x2b0:0x730"}, {"ret_rva": "0xfef9a2", "src": "stackmem:0x2b0:0x750"}, {"ret_rva": "0x129e1dc", "src": "stackmem:0x270:0x520"}]}` · team_chk `null`

### [71] 캠프 경쟁 시간 여유(%) (`camp_time_margin_profile`) — (숨김) · REG_RENAME

- extra_c045@0xf792b2: REG_RENAME: 창 0번째 명령 스택 변위 0xfffffffffffffff0 → 0xfffffffffffffff8
- extra_c045@0xf797f9: REG_RENAME: 창 0번째 명령 스택 변위 0xfffffffffffffff0 → 0xfffffffffffffff8
- 제안 `extra_c045@0xf792b2`: rva 0x107a052 · src `"mem:rbp:d0"` · team_chk `null`
- 제안 `extra_c045@0xf797f9`: rva 0x107a58b · src `"mem:rbp:d0"` · team_chk `null`

### [72] 교전 위험 후퇴 문턱 (`battle_risk_retreat_threshold`) — 전투·생존 · LOGIC_CHANGED

- extra_c048@0x10ca3c6: 참고: repin MID_OWNER_CG_NONE → 0xf68686 ≠ 정렬 0xf68483 (repin 은 동일 오프셋 가정일 수 있음)
- extra_c048@0x10ca3c6: REG_RENAME: 창 0번째 명령 레지스터 rsi → rbx
- extra_c048@0x10ca3c6: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['battle.rs:396:28', 'battle.rs:407:97', 'battle.rs:411:57', 'battle.rs:413:66', 'battle.rs:422:52', 'battle.rs:511:97'] · 생긴 행 ['battle.rs:382:28', 'battle.rs:393:97', 'battle.rs:397:57', 'battle.rs:399:66', 'battle.rs:408:52', 'battle.rs:497:97'])
- extra_c048@0x10ca3c6: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x408→0x418 · rbp_off 128→128
- extra_c048@0x10ca3c6: REG_RENAME: 주체 src 0x3f0 → 0x400 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- extra_c048@0x10ca572: 참고: repin MID_OWNER_CG_NONE → 0xf68832 ≠ 정렬 0xf6862d (repin 은 동일 오프셋 가정일 수 있음)
- extra_c048@0x10ca572: REG_RENAME: 창 0번째 명령 레지스터 rsi → rbx
- extra_c048@0x10ca572: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['battle.rs:396:28', 'battle.rs:407:97', 'battle.rs:411:57', 'battle.rs:413:66', 'battle.rs:422:52', 'battle.rs:511:97'] · 생긴 행 ['battle.rs:382:28', 'battle.rs:393:97', 'battle.rs:397:57', 'battle.rs:399:66', 'battle.rs:408:52', 'battle.rs:497:97'])
- extra_c048@0x10ca572: LOGIC_CHANGED: 창 안 분기 대상 0x10ca5ca → 신 0xf68671 ≠ 기대 ? (대상 명령 정렬 안 됨)
- extra_c048@0x10ca572: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x408→0x418 · rbp_off 128→128
- extra_c048@0x10ca572: REG_RENAME: 주체 src 0x3f0 → 0x400 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- extra_c048@0x10ca59f: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['battle.rs:396:28', 'battle.rs:407:97', 'battle.rs:411:57', 'battle.rs:413:66', 'battle.rs:422:52', 'battle.rs:511:97'] · 생긴 행 ['battle.rs:382:28', 'battle.rs:393:97', 'battle.rs:397:57', 'battle.rs:399:66', 'battle.rs:408:52', 'battle.rs:497:97'])
- extra_c048@0x10ca59f: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x408→0x418 · rbp_off 128→128
- extra_c048@0x10ca59f: REG_RENAME: 주체 src 0x3f0 → 0x400 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- 제안 `extra_c048@0x10ca3c6`: rva 0xf68483 · src `"mem:rbp:0x400"` · team_chk `null`
- 제안 `extra_c048@0x10ca572`: rva 0xf6862d · src `"mem:rbp:0x400"` · team_chk `null`
- 제안 `extra_c048@0x10ca59f`: rva 0xf68653 · src `"mem:rbp:0x400"` · team_chk `null`

### [73] 시야 밖 자기 위험 할인(분모) (`unseen_self_risk_divisor`) — (숨김) · LOGIC_CHANGED

- extra_c049@0x11d8f1f: BLOCK: repin 바이트 유일검색 BYTES_UNIQUE(20B) → 0xf6776f ≠ 정렬 0xf81c35
- extra_c049@0x11d8f1f: REG_RENAME: 창 3번째 명령 레지스터 rax → r8
- extra_c049@0x11d8f1f: REG_RENAME: 창 3번째 명령 레지스터 rdx → r15
- extra_c049@0x11d8f1f: LOGIC_CHANGED: 창 4번째 명령 꼴 변화 `shr rax, 0x3f` → `mov r15, rdx`
- extra_c049@0x11d8f1f: LOGIC_CHANGED: 창 5번째 명령 꼴 변화 `add rax, rdx` → `shr r15, 0x3f`
- extra_c049@0x11d8f1f: LOGIC_CHANGED: 소비 명령 변화 `cmovne rax, rdi` → `add r15, rdx` (overwritten→reg)
- extra_c049@0x11d8f1f: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['action_score.rs:2204:15', 'action_score.rs:2304:9', 'action_score.rs:2304:35'] · 생긴 행 ['action_score.rs:2374:9', 'action_score.rs:2374:35'])
- extra_c049@0x11d8f1f: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x5a8→0x5b8 · rbp_off 128→128
- extra_c049@0x11d8f1f: REG_RENAME: 주체 src 0x250 → 0x258 재지정 제안 (단0 지역 슬롯 슬롯 2표 +0x2d0→+0x2d8 (단0 rbp_off 0x80→0x80))
- extra_c049@0x11d8f1f: REG_RENAME: dynamic_hex 는 손으로 만든 형식 — 신 조각 `movabs rdx, 0x5555555555555556 ; mov rax, rdi ; imul rdx ; mov r8, r15 ; mov r15, rdx ; shr r15, 0x3f` 에 맞춰 재작성 필요
- 제안 `extra_c049@0x11d8f1f`: rva 0xf81c35 · src `"mem:rbp:0x258"` · team_chk `null`

### [74] 교전 재배치 거리 폭(%) (`battle_reposition_distance_scale`) — 위치·기술 · LOGIC_CHANGED

- extra_c050@0x10cc7ad: COPIES: 정렬 실패 · 같은 꼴 후보 2개 ['0xf68d05', '0xf6c2a5'] (구 owner 안 2개)
- extra_c050@0x10cc7ad: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['battle.rs:396:28', 'battle.rs:407:97', 'battle.rs:411:57', 'battle.rs:413:66', 'battle.rs:422:52', 'battle.rs:511:97'] · 생긴 행 ['battle.rs:382:28', 'battle.rs:393:97', 'battle.rs:397:57', 'battle.rs:399:66', 'battle.rs:408:52', 'battle.rs:497:97'])
- extra_c050@0x10cc7ad: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x408→0x418 · rbp_off 128→128
- extra_c050@0x10cc7ad: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_c050@0x10cc7ad: REG_RENAME: 주체 src 0x3f0 → 0x400 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- extra_c050@0x10cd7e4: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['battle.rs:396:28', 'battle.rs:407:97', 'battle.rs:411:57', 'battle.rs:413:66', 'battle.rs:422:52', 'battle.rs:511:97'] · 생긴 행 ['battle.rs:382:28', 'battle.rs:393:97', 'battle.rs:397:57', 'battle.rs:399:66', 'battle.rs:408:52', 'battle.rs:497:97'])
- extra_c050@0x10cd7e4: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x408→0x418 · rbp_off 128→128
- extra_c050@0x10cd7e4: REG_RENAME: 주체 src 0x3f0 → 0x400 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- extra_c050@0x10cac5d: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['battle.rs:396:28', 'battle.rs:407:97', 'battle.rs:411:57', 'battle.rs:413:66', 'battle.rs:422:52', 'battle.rs:511:97'] · 생긴 행 ['battle.rs:382:28', 'battle.rs:393:97', 'battle.rs:397:57', 'battle.rs:399:66', 'battle.rs:408:52', 'battle.rs:497:97'])
- extra_c050@0x10cac5d: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x408→0x418 · rbp_off 128→128
- extra_c050@0x10cac5d: REG_RENAME: 주체 src 0x3f0 → 0x400 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- extra_c050@0x10cac75: 참고: repin MID_OWNER_CG_NONE → 0xf68f35 ≠ 정렬 0xf68d1d (repin 은 동일 오프셋 가정일 수 있음)
- extra_c050@0x10cac75: REG_RENAME: 창 0번째 명령 레지스터 rdx/rcx → rdi/rdx
- extra_c050@0x10cac75: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['battle.rs:396:28', 'battle.rs:407:97', 'battle.rs:411:57', 'battle.rs:413:66', 'battle.rs:422:52', 'battle.rs:511:97'] · 생긴 행 ['battle.rs:382:28', 'battle.rs:393:97', 'battle.rs:397:57', 'battle.rs:399:66', 'battle.rs:408:52', 'battle.rs:497:97'])
- extra_c050@0x10cac75: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x408→0x418 · rbp_off 128→128
- extra_c050@0x10cac75: REG_RENAME: 주체 src 0x3f0 → 0x400 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- extra_c050@0x10cac75: dynamic 재생성 실패: ValueError('unsupported lea')
- extra_c050@0x10cac75: REG_RENAME: dynamic_hex 는 손으로 만든 형식 — 신 조각 `lea rax, [rdi + rdx + 0x7530]` 에 맞춰 재작성 필요
- extra_c050@0x10cac7d: 참고: repin MID_OWNER_CG_NONE → 0xf68f3d ≠ 정렬 0xf68d25 (repin 은 동일 오프셋 가정일 수 있음)
- extra_c050@0x10cac7d: REG_RENAME: 창 0번째 명령 레지스터 rdx/rcx → rdi/rdx
- extra_c050@0x10cac7d: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['battle.rs:396:28', 'battle.rs:407:97', 'battle.rs:411:57', 'battle.rs:413:66', 'battle.rs:422:52', 'battle.rs:511:97'] · 생긴 행 ['battle.rs:382:28', 'battle.rs:393:97', 'battle.rs:397:57', 'battle.rs:399:66', 'battle.rs:408:52', 'battle.rs:497:97'])
- extra_c050@0x10cac7d: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x408→0x418 · rbp_off 128→128
- extra_c050@0x10cac7d: REG_RENAME: 주체 src 0x3f0 → 0x400 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- extra_c050@0x10cac7d: dynamic 재생성 실패: ValueError('unsupported lea')
- … 외 15건 (review_queue.json)
- 제안 `extra_c050@0x10cc7ad`: rva 0xf6c2a5 · src `"mem:rbp:0x400"` · team_chk `null`
- 제안 `extra_c050@0x10cd7e4`: rva 0xf6b392 · src `"mem:rbp:0x400"` · team_chk `null`
- 제안 `extra_c050@0x10cac5d`: rva 0xf68d05 · src `"mem:rbp:0x400"` · team_chk `null`
- 제안 `extra_c050@0x10cac75`: rva 0xf68d1d · src `"mem:rbp:0x400"` · team_chk `null`
- 제안 `extra_c050@0x10cac7d`: rva 0xf68d25 · src `"mem:rbp:0x400"` · team_chk `null`
- 제안 `extra_c050@0x10cad47`: rva 0xf68de1 · src `"mem:rbp:0x400"` · team_chk `null`
- 제안 `extra_c050@0x10cad6e`: rva 0xf68e08 · src `"mem:rbp:0x400"` · team_chk `null`

### [75] 챔피언 공격 후보 이동 여유(틱) (`candidate_move_budget_margin`) — 위치·기술 · LOGIC_CHANGED

- extra_c051@0xf0da83: COPIES: 정렬 실패 · 같은 꼴 후보 3개 ['0x12a2cc8', '0x12a3088', '0x12a325e'] (구 owner 안 3개)
- extra_c051@0xf0da83: 참고: repin MID_OWNER_CG_NONE → 0x12a2b43 ≠ 정렬 0x12a2cc8 (repin 은 동일 오프셋 가정일 수 있음)
- extra_c051@0xf0da83: REG_RENAME: 창 0번째 명령 레지스터 r8 → rdx
- extra_c051@0xf0da83: REG_RENAME: 창 2번째 명령 레지스터 r8 → rdx
- extra_c051@0xf0da83: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_c051@0xf0da83: REG_RENAME: 주체 src 0x190 → 0x198 재지정 제안 (단0 지역 슬롯 슬롯 2표 +0x210→+0x218 (단0 rbp_off 0x80→0x80))
- extra_c051@0xf0da83: REG_RENAME: dynamic_hex 는 손으로 만든 형식 — 신 조각 `lea rdx, [rcx + rcx] ; shl rcx, 5 ; sub rcx, rdx` 에 맞춰 재작성 필요
- extra_c051@0xf0df8c: 참고: repin MID_OWNER_CG_NONE → 0x12a304c ≠ 정렬 0x12a3088 (repin 은 동일 오프셋 가정일 수 있음)
- extra_c051@0xf0df8c: REG_RENAME: 주체 src 0x190 → 0x198 재지정 제안 (단0 지역 슬롯 슬롯 2표 +0x210→+0x218 (단0 rbp_off 0x80→0x80))
- extra_c051@0xf0e11c: 참고: repin MID_OWNER_CG_NONE → 0x12a31dc ≠ 정렬 0x12a325e (repin 은 동일 오프셋 가정일 수 있음)
- extra_c051@0xf0e11c: REG_RENAME: 주체 src 0x190 → 0x198 재지정 제안 (단0 지역 슬롯 슬롯 2표 +0x210→+0x218 (단0 rbp_off 0x80→0x80))
- 제안 `extra_c051@0xf0da83`: rva 0x12a2cc8 · src `"mem:rbp:0x198"` · team_chk `null`
- 제안 `extra_c051@0xf0df8c`: rva 0x12a3088 · src `"mem:rbp:0x198"` · team_chk `null`
- 제안 `extra_c051@0xf0e11c`: rva 0x12a325e · src `"mem:rbp:0x198"` · team_chk `null`

### [76] 전진 후 피해 상쇄 비율(%) (`forward_damage_credit_percent`) — (숨김) · LOGIC_CHANGED

- extra_c052@0x11d9981: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['action_score.rs:2204:15', 'action_score.rs:2304:9', 'action_score.rs:2304:35'] · 생긴 행 ['action_score.rs:2374:9', 'action_score.rs:2374:35'])
- extra_c052@0x11d9981: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x5a8→0x5b8 · rbp_off 128→128
- extra_c052@0x11d9981: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_c052@0x11d9981: REG_RENAME: 주체 src 0x250 → 0x258 재지정 제안 (단0 지역 슬롯 슬롯 2표 +0x2d0→+0x2d8 (단0 rbp_off 0x80→0x80))
- 제안 `extra_c052@0x11d9981`: rva 0xf826e0 · src `"mem:rbp:0x258"` · team_chk `null`

### [77] 압박 유지 시 도망 감점 (`battle_move_candidate_penalty`) — 전투·생존 · REG_RENAME

- extra_c053@0x1019896: 참고: repin MID_OWNER_CG_NONE → 0xfa2d76 ≠ 정렬 0xfa2d67 (repin 은 동일 오프셋 가정일 수 있음)
- extra_c053@0x1019896: REG_RENAME: 창 0번째 명령 레지스터 r13 → rbx
- extra_c053@0x1019896: REG_RENAME: 창 0번째 명령 레지스터 r12/ → rsi/
- extra_c053@0x1019896: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x108→0xf8 · rbp_off 128→128
- extra_c053@0x1019896: REG_RENAME: 주체 src 0xf0 → 0xe0 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- extra_c053@0x1019896: dynamic 재생성 실패: ValueError('unsupported lea')
- extra_c053@0x1019896: REG_RENAME: dynamic_hex 는 손으로 만든 형식 — 신 조각 `lea rbx, [rsi - 6]` 에 맞춰 재작성 필요
- 제안 `extra_c053@0x1019896`: rva 0xfa2d67 · src `"mem:rbp:0xe0"` · team_chk `null`

### [78] 라인 공격 접근 여유(틱) (`lane_attack_move_allowance`) — 라인·이동 · LOGIC_CHANGED

- extra_c054@0xf3f63f: BLOCK: repin 바이트 유일검색 BYTES_UNIQUE(12B) → 0x108dcf7 ≠ 정렬 0x11e9ddb
- extra_c054@0xf3f63f: REG_RENAME: 창 0번째 명령 레지스터 rbx/rbx → rdi/rdi
- extra_c054@0xf3f63f: REG_RENAME: 창 1번째 명령 레지스터 rbx → rdi
- extra_c054@0xf3f63f: REG_RENAME: 창 2번째 명령 레지스터 rbx → rdi
- extra_c054@0xf3f63f: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['line_defense.rs:284:40', 'line_defense.rs:375:19', 'line_defense.rs:375:97', 'line_defense.rs:506:97', 'line_defense.rs:712:58', 'line_defense.rs:783:113'] · 생긴 행 ['line_defense.rs:301:40', 'line_defense.rs:392:97', 'line_defense.rs:512:29', 'line_defense.rs:531:97', 'line_defense.rs:737:58', 'line_defense.rs:832:113'])
- extra_c054@0xf3f63f: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x728→0x758 · rbp_off 128→128
- extra_c054@0xf3f63f: REG_RENAME: 주체 src 0x710 → 0x740 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- extra_c054@0xf3f63f: REG_RENAME: dynamic_hex 는 손으로 만든 형식 — 신 조각 `lea rcx, [rdi + rdi] ; shl rdi, 5 ; sub rdi, rcx` 에 맞춰 재작성 필요
- 제안 `extra_c054@0xf3f63f`: rva 0x11e9ddb · src `"mem:rbp:0x740"` · team_chk `null`

### [79] 라인 방어 지원 인원 여유 (`lane_defense_support_margin`) — (숨김) · REG_RENAME

- extra_c055@0x10e6b83: owner: Location 대응 없음 → repin 단독
- extra_c055@0x10e6b83: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x298→0x2a8 · rbp_off 128→128
- extra_c055@0x10e6b83: REG_RENAME: 주체 src.return_off 0x2d8 → 0x2e8 재지정 제안 (단0 frame 0x2d8→0x2e8 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'])
- extra_c055@0x10e6b83: REG_RENAME: Caller 콜사이트 0xf40b8c → 0x11eb418 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 1832, 1896, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 1880, 1944, 128); caller 콜사이트 ±24 명령 다름
- 제안 `extra_c055@0x10e6b83`: rva 0x10d2c03 · src `{"kind": "caller", "return_off": "0x2e8", "cases": [{"ret_rva": "0x11eb418", "src": "reg:r15"}]}` · team_chk `null`

### [80] 라인 교환 시간 우위 (`lane_exchange_advantage_ticks`) — (숨김) · REG_RENAME

- extra_c056@0x11486c3: REG_RENAME: Caller 콜사이트 0xe4780f → 0xfaf152 변화 — call 정렬 실패 · 같은 꼴 후보 652 → 호출 대상 0xf86680 로 거르면 1 → 유일 후보 채택 · caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 12456, 12520, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 13304, 13368, 128); caller 콜사이트 ±24 명령 다름
- extra_c056@0x11486c3: REG_RENAME: 주체 src.cases[0].src 0x130 대응 근거 부족 — 사람 확인 (단0 저장 rbp ← 단1 근거 명령 대응 없음(정의 0xe44c89 `lea rbp, [rsp + 0x80]`))
- extra_c056@0x11486c3: REG_RENAME: Caller 콜사이트 0xe4780f → 0xfaf152 변화 — call 정렬 실패 · 같은 꼴 후보 652 → 호출 대상 0xf86680 로 거르면 1 → 유일 후보 채택 · caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 12456, 12520, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 13304, 13368, 128); caller 콜사이트 ±24 명령 다름
- extra_c056@0x11486c3: REG_RENAME: 주체 team_chk.cases[0].src 0x130 대응 근거 부족 — 사람 확인 (단0 저장 rbp ← 단1 근거 명령 대응 없음(정의 0xe44c89 `lea rbp, [rsp + 0x80]`))
- 제안 `extra_c056@0x11486c3`: rva 0xf86ec3 · src `{"kind": "caller", "return_off": "0x138", "cases": [{"ret_rva": "0xfaf152", "src": "stackmem:0x130:0x2fa0"}]}` · team_chk `{"kind": "caller", "return_off": "0x138", "cases": [{"ret_rva": "0xfaf152", "src": "stackmem:0x130:0x2f30"}]}`

### [81] 라인 수적우세 확정 신중도 (`lane_superiority_profile`) — (숨김) · LOGIC_CHANGED

- extra_c057@0xebac04: 참고: repin MID_OWNER_CG_NONE → 0x1131354 ≠ 정렬 0x113151f (repin 은 동일 오프셋 가정일 수 있음)
- extra_c057@0xebac04: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['cascade.rs:23:10', 'cascade.rs:321:12', 'cascade.rs:339:67', 'cascade.rs:347:14', 'cascade.rs:669:12', 'cascade.rs:672:14'] · 생긴 행 ['cascade.rs:23:10', 'cascade.rs:328:12', 'cascade.rs:346:67', 'cascade.rs:354:14', 'cascade.rs:676:12', 'cascade.rs:679:14'])
- extra_c057@0xebac04: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x678→0x6e8 · rbp_off 128→128
- extra_c057@0xebac04: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_c057@0xebac04: REG_RENAME: 주체 src 0x5e0 → 0x620 재지정 제안 (단0 지역 슬롯 슬롯 6표 +0x660→+0x6a0 (소수표 [(1744, 1)]) (단0 rbp_off 0x80→0x80))
- extra_c057@0xebac04: REG_RENAME: 주체 team_chk 0x5d0 → 0x638 재지정 제안 (단0 지역 슬롯 슬롯 20표 +0x650→+0x6b8 (소수표 [(1696, 4)]) (단0 rbp_off 0x80→0x80))
- extra_c057@0xebacb4: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['cascade.rs:23:10', 'cascade.rs:321:12', 'cascade.rs:339:67', 'cascade.rs:347:14', 'cascade.rs:669:12', 'cascade.rs:672:14'] · 생긴 행 ['cascade.rs:23:10', 'cascade.rs:328:12', 'cascade.rs:346:67', 'cascade.rs:354:14', 'cascade.rs:676:12', 'cascade.rs:679:14'])
- extra_c057@0xebacb4: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x678→0x6e8 · rbp_off 128→128
- extra_c057@0xebacb4: REG_RENAME: 주체 src 0x5e0 → 0x620 재지정 제안 (단0 지역 슬롯 슬롯 6표 +0x660→+0x6a0 (소수표 [(1744, 1)]) (단0 rbp_off 0x80→0x80))
- extra_c057@0xebacb4: REG_RENAME: 주체 team_chk 0x5d0 → 0x638 재지정 제안 (단0 지역 슬롯 슬롯 20표 +0x650→+0x6b8 (소수표 [(1696, 4)]) (단0 rbp_off 0x80→0x80))
- extra_c057@0xebaf70: 참고: repin MID_OWNER_CG_NONE → 0x11316c0 ≠ 정렬 0x1131a61 (repin 은 동일 오프셋 가정일 수 있음)
- extra_c057@0xebaf70: COPIES: 값 조각 사본 7→6개 (구 `cmp rbx, 2` · 신 `cmp rdi, 2` 위치 ['0x112ec15', '0x11314b8', '0x1131993', '0x1131a61', '0x1131bc5', '0x1132160']) — 갈라진 사본마다 지점 추가/삭제 판단
- extra_c057@0xebaf70: REG_RENAME: 창 0번째 명령 레지스터 rbx → rdi
- extra_c057@0xebaf70: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['cascade.rs:23:10', 'cascade.rs:321:12', 'cascade.rs:339:67', 'cascade.rs:347:14', 'cascade.rs:669:12', 'cascade.rs:672:14'] · 생긴 행 ['cascade.rs:23:10', 'cascade.rs:328:12', 'cascade.rs:346:67', 'cascade.rs:354:14', 'cascade.rs:676:12', 'cascade.rs:679:14'])
- extra_c057@0xebaf70: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x678→0x6e8 · rbp_off 128→128
- extra_c057@0xebaf70: REG_RENAME: 주체 src 0x5e0 → 0x620 재지정 제안 (단0 지역 슬롯 슬롯 6표 +0x660→+0x6a0 (소수표 [(1744, 1)]) (단0 rbp_off 0x80→0x80))
- extra_c057@0xebaf70: REG_RENAME: 주체 team_chk 0x5d0 → 0x638 재지정 제안 (단0 지역 슬롯 슬롯 20표 +0x650→+0x6b8 (소수표 [(1696, 4)]) (단0 rbp_off 0x80→0x80))
- 제안 `extra_c057@0xebac04`: rva 0x113151f · src `"mem:rbp:0x620"` · team_chk `"mem:rbp:0x638"`
- 제안 `extra_c057@0xebacb4`: rva 0x113179f · src `"mem:rbp:0x620"` · team_chk `"mem:rbp:0x638"`
- 제안 `extra_c057@0xebaf70`: rva 0x1131a61 · src `"mem:rbp:0x620"` · team_chk `"mem:rbp:0x638"`

### [82] 라인 갱 콜 이동 상한 (`lane_call_travel_seconds`) — (숨김) · REG_RENAME

- extra_c058@0xf8f256: REG_RENAME: owner 프레임 변화 pushes ['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['r15', 'r14', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x30→0x28 · rbp_off None→None
- extra_c058@0xf8f256: REG_RENAME: 주체 src.cache r15 대응 근거 부족 — 사람 확인 (근거 명령 대응 없음(정의 0xf8f21f `mov r15, qword ptr [r14]`))
- extra_c058@0xf8f256: REG_RENAME: 주체 src.team rsi → r14 재지정 제안 (근거 1표(rsi→r14) · 정렬 안 된 근거 2)
- extra_c058@0xf8f256: REG_RENAME: 주체 src.pos r12 대응 근거 부족 — 사람 확인 (근거 명령 대응 없음(정의 0xf8f218 `mov r12d, dword ptr [r15 + 0x8b0]`))
- extra_c058@0xf8f256: REG_RENAME: 주체 src.entity r13 대응 근거 부족 — 사람 확인 (표 갈림 {'r12': 1, 'rdi': 1} (다수 r12 를 제안))
- extra_c058@0xf8f256: REG_RENAME: 주체 team_chk rsi → r14 재지정 제안 (근거 1표(rsi→r14) · 정렬 안 된 근거 2)
- extra_c058@0xe7a450: REG_RENAME: owner 프레임 변화 pushes ['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx']→['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'] · sub 0x548→0x588 · rbp_off None→None
- 제안 `extra_c058@0xf8f256`: rva 0x125d254 · src `{"kind": "cache_slot", "cache": "reg:r15", "team": "reg:r14", "pos": "reg:r12", "entity": "reg:r12"}` · team_chk `"reg:r14"`
- 제안 `extra_c058@0xe7a450`: rva 0xfe4110 · src `"reg:r12"` · team_chk `null`

### [83] 실종 알림 신중도 (`mia_notice_caution_profile`) — 라인·이동 · REG_RENAME

- extra_c060@0xec6710: 참고: repin MID_OWNER_CG_NONE → 0x113ed00 ≠ 정렬 0x113ee03 (repin 은 동일 오프셋 가정일 수 있음)
- extra_c060@0xec6710: REG_RENAME: 창 1번째 명령 레지스터 r12/ → r14/
- extra_c060@0xec6710: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x3c8→0x3b8 · rbp_off 128→128
- extra_c060@0xec6710: REG_RENAME: 주체 src 0x2e0 → 0x2a0 재지정 제안 (단0 지역 슬롯 슬롯 11표 +0x360→+0x320 (단0 rbp_off 0x80→0x80))
- extra_c060@0xec673c: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x3c8→0x3b8 · rbp_off 128→128
- extra_c060@0xec673c: REG_RENAME: 주체 src 0x2e0 → 0x2a0 재지정 제안 (단0 지역 슬롯 슬롯 11표 +0x360→+0x320 (단0 rbp_off 0x80→0x80))
- extra_c060@0xec6750: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x3c8→0x3b8 · rbp_off 128→128
- extra_c060@0xec6750: REG_RENAME: 주체 src 0x2e0 → 0x2a0 재지정 제안 (단0 지역 슬롯 슬롯 11표 +0x360→+0x320 (단0 rbp_off 0x80→0x80))
- extra_c060@0xec6772: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x3c8→0x3b8 · rbp_off 128→128
- extra_c060@0xec6772: REG_RENAME: 주체 src 0x2e0 → 0x2a0 재지정 제안 (단0 지역 슬롯 슬롯 11표 +0x360→+0x320 (단0 rbp_off 0x80→0x80))
- 제안 `extra_c060@0xec6710`: rva 0x113ee03 · src `"mem:rbp:0x2a0"` · team_chk `"reg:r13"`
- 제안 `extra_c060@0xec673c`: rva 0x113ee2e · src `"mem:rbp:0x2a0"` · team_chk `"reg:r13"`
- 제안 `extra_c060@0xec6750`: rva 0x113ee42 · src `"mem:rbp:0x2a0"` · team_chk `"reg:r13"`
- 제안 `extra_c060@0xec6772`: rva 0x113ee64 · src `"mem:rbp:0x2a0"` · team_chk `"reg:r13"`

### [84] 운영 신호 불사 잔여 허용 (`relay_undying_limit_centiseconds`) — (숨김) · SITE_MISSING

- extra_c061@0xe771c2: REG_RENAME: owner 프레임 변화 pushes ['r15', 'r14', 'r12', 'rsi', 'rdi', 'rbx']→['r15', 'r14', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x4f8→0x538 · rbp_off None→None
- extra_c061@0xe771c2: REG_RENAME: 주체 src.return_off 0x528 → 0x568 재지정 제안 (단0 frame 0x528→0x568 pushes ['r15', 'r14', 'r12', 'rsi', 'rdi', 'rbx']→['r15', 'r14', 'r12', 'rsi', 'rdi', 'rbx'])
- extra_c061@0xe771c2: REG_RENAME: Caller 콜사이트 0xe4a7c9 → 0xfb27c4 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 12456, 12520, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 13304, 13368, 128); caller 콜사이트 ±24 명령 다름
- extra_c061@0xe771c2: REG_RENAME: 주체 src.cases[0].src 0x2fa0 → 0x32f0 재지정 제안 (단1 지역 슬롯 슬롯 34표 +0x3020→+0x3370 (소수표 [(13144, 1)]) (단1 rbp_off 0x80→0x80))
- extra_c061@0xe771c2: SITE_MISSING: Caller 반환 콜사이트 0xe4acfe 소실 — call 정렬 실패 · 같은 꼴 후보 652 → 호출 대상 0xfe0b40 로 거르면 2
- extra_c061@0xe771c2: REG_RENAME: 주체 src.cases[1].src 0x2fa0 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- extra_c061@0xe771c2: REG_RENAME: 주체 team_chk.return_off 0x528 → 0x568 재지정 제안 (단0 frame 0x528→0x568 pushes ['r15', 'r14', 'r12', 'rsi', 'rdi', 'rbx']→['r15', 'r14', 'r12', 'rsi', 'rdi', 'rbx'])
- extra_c061@0xe771c2: REG_RENAME: Caller 콜사이트 0xe4a7c9 → 0xfb27c4 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 12456, 12520, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 13304, 13368, 128); caller 콜사이트 ±24 명령 다름
- extra_c061@0xe771c2: REG_RENAME: 주체 team_chk.cases[0].src 0x2f30 → 0x3298 재지정 제안 (단1 지역 슬롯 슬롯 9표 +0x2fb0→+0x3318 (단1 rbp_off 0x80→0x80))
- extra_c061@0xe771c2: SITE_MISSING: Caller 반환 콜사이트 0xe4acfe 소실 — call 정렬 실패 · 같은 꼴 후보 652 → 호출 대상 0xfe0b40 로 거르면 2
- extra_c061@0xe771c2: REG_RENAME: 주체 team_chk.cases[1].src 0x2f30 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- 제안 `extra_c061@0xe771c2`: rva 0xfe0d75 · src `{"kind": "caller", "return_off": "0x568", "cases": [{"ret_rva": "0xfb27c4", "src": "mem:rbp:0x32f0"}, {"ret_rva": "0xe4acfe", "src": "mem:rbp:0x2fa0"}]}` · team_chk `{"kind": "caller", "return_off": "0x568", "cases": [{"ret_rva": "0xfb27c4", "src": "mem:rbp:0x3298"}, {"ret_rva": "0xe4acfe", "src": "mem:rbp:0x2f30"}]}`

### [85] 갱 후보 포탑·웨이브 경계 (`gank_lane_tower_wave_profile`) — (숨김) · REG_RENAME

- extra_d001@0xf7782c: REG_RENAME: Caller 콜사이트 0xf959b7 → 0x119c12d 변화 — caller 콜사이트 ±24 명령 다름
- extra_d001@0xf7787a: REG_RENAME: Caller 콜사이트 0xf959b7 → 0x119c12d 변화 — caller 콜사이트 ±24 명령 다름
- extra_d001@0xf777da: REG_RENAME: Caller 콜사이트 0xf959b7 → 0x119c12d 변화 — caller 콜사이트 ±24 명령 다름
- extra_d001@0xf77889: REG_RENAME: Caller 콜사이트 0xf959b7 → 0x119c12d 변화 — caller 콜사이트 ±24 명령 다름
- 제안 `extra_d001@0xf7782c`: rva 0x107866c · src `{"kind": "caller", "return_off": "0x148", "cases": [{"ret_rva": "0x119c12d", "src": "stackmem:140:-8"}]}` · team_chk `null`
- 제안 `extra_d001@0xf7787a`: rva 0x10786ba · src `{"kind": "caller", "return_off": "0x148", "cases": [{"ret_rva": "0x119c12d", "src": "stackmem:140:-8"}]}` · team_chk `null`
- 제안 `extra_d001@0xf777da`: rva 0x107861a · src `{"kind": "caller", "return_off": "0x148", "cases": [{"ret_rva": "0x119c12d", "src": "stackmem:140:-8"}]}` · team_chk `null`
- 제안 `extra_d001@0xf77889`: rva 0x10786c9 · src `{"kind": "caller", "return_off": "0x148", "cases": [{"ret_rva": "0x119c12d", "src": "stackmem:140:-8"}]}` · team_chk `null`

### [86] 선두 아군 미니언 대기 거리 (`lane_wait_front_minion_distance`) — 라인·이동 · REG_RENAME

- extra_d002@0x112e600: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x188→0x1d8 · rbp_off 128→128
- extra_d002@0x112e600: REG_RENAME: 주체 src 0x170 → 0x1c0 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- extra_d002@0x112ecc8: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x188→0x1d8 · rbp_off 128→128
- extra_d002@0x112ecc8: REG_RENAME: 주체 src 0x170 → 0x1c0 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- 제안 `extra_d002@0x112e600`: rva 0x10fc446 · src `"mem:rbp:0x1c0"` · team_chk `null`
- 제안 `extra_d002@0x112ecc8`: rva 0x10fcb88 · src `"mem:rbp:0x1c0"` · team_chk `null`

### [87] 서폿 로밍 원딜 최소 체력 (`support_roam_adc_min_hp`) — (숨김) · SITE_MISSING

- extra_d004@0xe87981: REG_RENAME: 창 1번째 명령 스택 변위 0x58 → 0x38
- extra_d004@0xe87981: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['scene_feedback.rs:463:48', 'simulation.rs:2044:5'] · 생긴 행 [])
- extra_d004@0xe87981: REG_RENAME: owner 프레임 변화 pushes ['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx']→['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'] · sub 0x98→0x48 · rbp_off None→None
- extra_d004@0xe87981: REG_RENAME: 주체 src.return_off 0xd8 → 0x88 재지정 제안 (단0 frame 0xd8→0x88 pushes ['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx']→['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'])
- extra_d004@0xe87981: SITE_MISSING: Caller 반환 콜사이트 0xe5139d 소실 — call 정렬 실패 · 같은 꼴 후보 652 → 호출 대상 0xff16c0 로 거르면 2
- extra_d004@0xe87981: REG_RENAME: 주체 src.cases[0].src 0xa0 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- extra_d004@0xe87981: SITE_MISSING: Caller 반환 콜사이트 0xe4b9c2 소실 — call 정렬 실패 · 같은 꼴 후보 652 → 호출 대상 0xff16c0 로 거르면 2
- extra_d004@0xe87981: REG_RENAME: 주체 src.cases[1].src 0xa0 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- extra_d004@0xe87981: REG_RENAME: 주체 team_chk.return_off 0xd8 → 0x88 재지정 제안 (단0 frame 0xd8→0x88 pushes ['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx']→['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'])
- extra_d004@0xe87981: SITE_MISSING: Caller 반환 콜사이트 0xe5139d 소실 — call 정렬 실패 · 같은 꼴 후보 652 → 호출 대상 0xff16c0 로 거르면 2
- extra_d004@0xe87981: REG_RENAME: 주체 team_chk.cases[0].src 0xa0 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- extra_d004@0xe87981: SITE_MISSING: Caller 반환 콜사이트 0xe4b9c2 소실 — call 정렬 실패 · 같은 꼴 후보 652 → 호출 대상 0xff16c0 로 거르면 2
- extra_d004@0xe87981: REG_RENAME: 주체 team_chk.cases[1].src 0xa0 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- 제안 `extra_d004@0xe87981`: rva 0xff19d8 · src `{"kind": "caller", "return_off": "0x88", "cases": [{"ret_rva": "0xe5139d", "src": "stackmem:0xa0:0x2fa0"}, {"ret_rva": "0xe4b9c2", "src": "stackmem:0xa0:0x2fa0"}]}` · team_chk `{"kind": "caller", "return_off": "0x88", "cases": [{"ret_rva": "0xe5139d", "src": "stackmem:0xa0:0x2f30"}, {"ret_rva": "0xe4b9c2", "src": "stackmem:0xa0:0x2f30"}]}`

### [91] 같은라인 동료 근접반경 (`same_lane_partner_radius`) — 라인·이동 · REG_RENAME

- extra_n004@0xef6324: REG_RENAME: Caller 콜사이트 0xe4ee83 → 0xfb6e74 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 12456, 12520, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 13304, 13368, 128); caller 콜사이트 ±24 명령 다름
- extra_n004@0xef6324: REG_RENAME: 주체 src.cases[0].src 0x2fa0 → 0x32f0 재지정 제안 (단1 지역 슬롯 슬롯 24표 +0x3020→+0x3370 (소수표 [(13408, 1)]) (단1 rbp_off 0x80→0x80))
- extra_n004@0xef6324: REG_RENAME: Caller 콜사이트 0xe65c51 → 0xfcebad 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 4616, 4680, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 5400, 5464, 128); caller 콜사이트 ±24 명령 다름
- extra_n004@0xef6324: REG_RENAME: 주체 src.cases[1].src 0x11f0 → 0x1500 재지정 제안 (단1 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단1 rbp_off 0x80→0x80))
- extra_n004@0xef6324: REG_RENAME: Caller 콜사이트 0xe677dd → 0xfd0664 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 4616, 4680, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 5400, 5464, 128); caller 콜사이트 ±24 명령 다름
- extra_n004@0xef6324: REG_RENAME: 주체 src.cases[2].src 0x11f0 → 0x1500 재지정 제안 (단1 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단1 rbp_off 0x80→0x80))
- extra_n004@0xef63d9: REG_RENAME: Caller 콜사이트 0xe4ee83 → 0xfb6e74 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 12456, 12520, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 13304, 13368, 128); caller 콜사이트 ±24 명령 다름
- extra_n004@0xef63d9: REG_RENAME: 주체 src.cases[0].src 0x2fa0 → 0x32f0 재지정 제안 (단1 지역 슬롯 슬롯 24표 +0x3020→+0x3370 (소수표 [(13408, 1)]) (단1 rbp_off 0x80→0x80))
- extra_n004@0xef63d9: REG_RENAME: Caller 콜사이트 0xe65c51 → 0xfcebad 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 4616, 4680, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 5400, 5464, 128); caller 콜사이트 ±24 명령 다름
- extra_n004@0xef63d9: REG_RENAME: 주체 src.cases[1].src 0x11f0 → 0x1500 재지정 제안 (단1 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단1 rbp_off 0x80→0x80))
- extra_n004@0xef63d9: REG_RENAME: Caller 콜사이트 0xe677dd → 0xfd0664 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 4616, 4680, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 5400, 5464, 128); caller 콜사이트 ±24 명령 다름
- extra_n004@0xef63d9: REG_RENAME: 주체 src.cases[2].src 0x11f0 → 0x1500 재지정 제안 (단1 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단1 rbp_off 0x80→0x80))
- extra_n004@0xef648e: REG_RENAME: Caller 콜사이트 0xe4ee83 → 0xfb6e74 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 12456, 12520, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 13304, 13368, 128); caller 콜사이트 ±24 명령 다름
- extra_n004@0xef648e: REG_RENAME: 주체 src.cases[0].src 0x2fa0 → 0x32f0 재지정 제안 (단1 지역 슬롯 슬롯 24표 +0x3020→+0x3370 (소수표 [(13408, 1)]) (단1 rbp_off 0x80→0x80))
- extra_n004@0xef648e: REG_RENAME: Caller 콜사이트 0xe65c51 → 0xfcebad 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 4616, 4680, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 5400, 5464, 128); caller 콜사이트 ±24 명령 다름
- extra_n004@0xef648e: REG_RENAME: 주체 src.cases[1].src 0x11f0 → 0x1500 재지정 제안 (단1 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단1 rbp_off 0x80→0x80))
- extra_n004@0xef648e: REG_RENAME: Caller 콜사이트 0xe677dd → 0xfd0664 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 4616, 4680, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 5400, 5464, 128); caller 콜사이트 ±24 명령 다름
- extra_n004@0xef648e: REG_RENAME: 주체 src.cases[2].src 0x11f0 → 0x1500 재지정 제안 (단1 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단1 rbp_off 0x80→0x80))
- extra_n004@0xef6543: REG_RENAME: Caller 콜사이트 0xe4ee83 → 0xfb6e74 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 12456, 12520, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 13304, 13368, 128); caller 콜사이트 ±24 명령 다름
- extra_n004@0xef6543: REG_RENAME: 주체 src.cases[0].src 0x2fa0 → 0x32f0 재지정 제안 (단1 지역 슬롯 슬롯 24표 +0x3020→+0x3370 (소수표 [(13408, 1)]) (단1 rbp_off 0x80→0x80))
- extra_n004@0xef6543: REG_RENAME: Caller 콜사이트 0xe65c51 → 0xfcebad 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 4616, 4680, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 5400, 5464, 128); caller 콜사이트 ±24 명령 다름
- extra_n004@0xef6543: REG_RENAME: 주체 src.cases[1].src 0x11f0 → 0x1500 재지정 제안 (단1 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단1 rbp_off 0x80→0x80))
- extra_n004@0xef6543: REG_RENAME: Caller 콜사이트 0xe677dd → 0xfd0664 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 4616, 4680, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 5400, 5464, 128); caller 콜사이트 ±24 명령 다름
- extra_n004@0xef6543: REG_RENAME: 주체 src.cases[2].src 0x11f0 → 0x1500 재지정 제안 (단1 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단1 rbp_off 0x80→0x80))
- … 외 6건 (review_queue.json)
- 제안 `extra_n004@0xef6324`: rva 0x118b854 · src `{"kind": "caller", "return_off": "0x58", "cases": [{"ret_rva": "0xfb6e74", "src": "mem:rbp:0x32f0"}, {"ret_rva": "0xfcebad", "src": "mem:rbp:0x1500"}, {"ret_rva": "0xfd0664", "src": "mem:rbp:0x1500"}]}` · team_chk `null`
- 제안 `extra_n004@0xef63d9`: rva 0x118b909 · src `{"kind": "caller", "return_off": "0x58", "cases": [{"ret_rva": "0xfb6e74", "src": "mem:rbp:0x32f0"}, {"ret_rva": "0xfcebad", "src": "mem:rbp:0x1500"}, {"ret_rva": "0xfd0664", "src": "mem:rbp:0x1500"}]}` · team_chk `null`
- 제안 `extra_n004@0xef648e`: rva 0x118b9be · src `{"kind": "caller", "return_off": "0x58", "cases": [{"ret_rva": "0xfb6e74", "src": "mem:rbp:0x32f0"}, {"ret_rva": "0xfcebad", "src": "mem:rbp:0x1500"}, {"ret_rva": "0xfd0664", "src": "mem:rbp:0x1500"}]}` · team_chk `null`
- 제안 `extra_n004@0xef6543`: rva 0x118ba73 · src `{"kind": "caller", "return_off": "0x58", "cases": [{"ret_rva": "0xfb6e74", "src": "mem:rbp:0x32f0"}, {"ret_rva": "0xfcebad", "src": "mem:rbp:0x1500"}, {"ret_rva": "0xfd0664", "src": "mem:rbp:0x1500"}]}` · team_chk `null`
- 제안 `extra_n004@0xef65ec`: rva 0x118bb1c · src `{"kind": "caller", "return_off": "0x58", "cases": [{"ret_rva": "0xfb6e74", "src": "mem:rbp:0x32f0"}, {"ret_rva": "0xfcebad", "src": "mem:rbp:0x1500"}, {"ret_rva": "0xfd0664", "src": "mem:rbp:0x1500"}]}` · team_chk `null`

### [92] 지원 기술 평가 0 감점 (`support_zero_net_penalty`) — 라인·이동 · LOGIC_CHANGED

- extra_n005@0x11db991: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['action_score.rs:2204:15', 'action_score.rs:2304:9', 'action_score.rs:2304:35'] · 생긴 행 ['action_score.rs:2374:9', 'action_score.rs:2374:35'])
- extra_n005@0x11db991: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x5a8→0x5b8 · rbp_off 128→128
- extra_n005@0x11db991: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_n005@0x11db991: REG_RENAME: 주체 src 0x250 → 0x258 재지정 제안 (단0 지역 슬롯 슬롯 2표 +0x2d0→+0x2d8 (단0 rbp_off 0x80→0x80))
- extra_n005@0x11ce668: REG_RENAME: 창 0번째 명령 레지스터 rdx → rcx
- extra_n005@0x11ce668: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 [] · 생긴 행 ['action_score.rs:2079:6', 'action_score.rs:2082:3', 'action_score.rs:2544:9', 'action_score.rs:2544:16', 'action_score.rs:2661:20', 'action_score.rs:2665:23'])
- extra_n005@0x11ce668: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x4b8→0x638 · rbp_off 128→128
- extra_n005@0x11ce668: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_n005@0x11ce668: REG_RENAME: 주체 src 0x428 → 0x510 재지정 제안 (단0 지역 슬롯 슬롯 3표 +0x4a8→+0x590 (소수표 [(1472, 1)]) (단0 rbp_off 0x80→0x80))
- 제안 `extra_n005@0x11db991`: rva 0xf84812 · src `"mem:rbp:0x258"` · team_chk `null`
- 제안 `extra_n005@0x11ce668`: rva 0xf762a0 · src `"mem:rbp:0x510"` · team_chk `null`

### [93] 캠프 재생성 전 갱·귀환 검토 여유(초) (`camp_deadline_arrival_seconds`) — 정글 · REG_RENAME

- extra_n006@0xf8ba45: REG_RENAME: Caller 콜사이트 0xf7af5a → 0x107bc8c 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 14392, 14456, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 14600, 14664, 128); caller 콜사이트 ±24 명령 다름
- 제안 `extra_n006@0xf8ba45`: rva 0x1095f75 · src `{"kind": "caller", "return_off": "0x78", "cases": [{"ret_rva": "0x107bc8c", "src": "stackmem:0x40:0x3820"}]}` · team_chk `null`

### [94] 넥서스 끝내기 아군 집결 반경 (`enemy_base_allies_radius`) — 갱·로밍 · SITE_MISSING

- extra_n007@0xfc49bd: SITE_MISSING: Caller 반환 콜사이트 0xfc589c 소실 — caller 함수 대응 없음(NONE skel 후보0 / head후보 0 | midpin A:ALIGN_AMBIG 0.05/0.05)
- extra_n007@0xfc49bd: REG_RENAME: 주체 src.cases[0].src 0x30 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- extra_n007@0xfc49bd: SITE_MISSING: Caller 반환 콜사이트 0xfc5a2a 소실 — caller 함수 대응 없음(NONE skel 후보0 / head후보 0 | midpin A:ALIGN_AMBIG 0.05/0.05)
- extra_n007@0xfc49bd: REG_RENAME: 주체 src.cases[1].src 0x30 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- 제안 `extra_n007@0xfc49bd`: rva 0x12b7dcd · src `{"kind": "caller", "return_off": "0x38", "cases": [{"ret_rva": "0xfc589c", "src": "stack:30"}, {"ret_rva": "0xfc5a2a", "src": "stack:30"}]}` · team_chk `null`

### [95] 강 건너 매복 경유 거리 (`ambush_wait_accept_radius`) — 갱·로밍 · LOGIC_CHANGED

- extra_n008@0x112c76e: 참고: repin MID_OWNER_CG_NONE → 0x12e33de ≠ 정렬 0x12e327e (repin 은 동일 오프셋 가정일 수 있음)
- extra_n008@0x112c76e: COPIES: 같은 꼴 사본 2→1개 (신 ['0x12e327e'])
- extra_n008@0x112c76e: COPIES: 값 조각 사본 2→1개 (구 `movabs rcx, 0x2540be400` · 신 `movabs rcx, 0x2540be401` 위치 ['0x12e327e']) — 갈라진 사본마다 지점 추가/삭제 판단
- extra_n008@0x112c76e: 참고: 정렬 위치의 값 조각이 구와 다른데(꼴·즉치·필드), 구 조각 `movabs rcx, 0x2540be400` 와 같은 명령이 신 owner ['0x12e3784'] 에 있음 — 정렬이 다른 사본을 짚었을 수 있다(VALUE_CHANGED 면 기본값 변경으로 단정하기 전에 확인)
- extra_n008@0x112c76e: VALUE_CHANGED: 창 0번째 명령 즉치 0x2540be400 → 0x2540be401
- extra_n008@0x112c76e: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['hide.rs:38:95', 'hide.rs:41:24', 'hide.rs:144:17', 'hide.rs:144:95', 'hide.rs:224:67', 'hide.rs:224:119'] · 생긴 행 ['hide.rs:45:95', 'hide.rs:48:24', 'hide.rs:151:17', 'hide.rs:151:95', 'hide.rs:250:67', 'hide.rs:250:119'])
- extra_n008@0x112c76e: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x25b8→0x25a8 · rbp_off 128→128
- extra_n008@0x112c76e: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_n008@0x112c76e: REG_RENAME: 주체 src 0x25a0 → 0x2590 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- extra_n008@0x112cbb4: COPIES: 같은 꼴 사본 2→1개 (신 ['0x12e3784'])
- extra_n008@0x112cbb4: COPIES: 값 조각 사본 2→1개 (구 `movabs rax, 0x2540be400` · 신 `movabs rax, 0x2540be400` 위치 ['0x12e3784']) — 갈라진 사본마다 지점 추가/삭제 판단
- extra_n008@0x112cbb4: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['hide.rs:38:95', 'hide.rs:41:24', 'hide.rs:144:17', 'hide.rs:144:95', 'hide.rs:224:67', 'hide.rs:224:119'] · 생긴 행 ['hide.rs:45:95', 'hide.rs:48:24', 'hide.rs:151:17', 'hide.rs:151:95', 'hide.rs:250:67', 'hide.rs:250:119'])
- extra_n008@0x112cbb4: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x25b8→0x25a8 · rbp_off 128→128
- extra_n008@0x112cbb4: REG_RENAME: 주체 src 0x25a0 → 0x2590 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- 제안 `extra_n008@0x112c76e`: rva 0x12e327e · src `"mem:rbp:2590"` · team_chk `null`
- 제안 `extra_n008@0x112cbb4`: rva 0x12e3784 · src `"mem:rbp:2590"` · team_chk `null`

### [99] 투사체 도달 예측 단축(틱) (`skill_arrival_prediction_margin`) — 위치·기술 · REG_RENAME

- extra_n012@0x1042603: REG_RENAME: 창 1번째 명령 레지스터 r12 → r13
- extra_n012@0x1042603: REG_RENAME: owner 프레임 변화 pushes ['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx']→['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'] · sub 0x88→0x78 · rbp_off None→None
- extra_n012@0x1042603: REG_RENAME: 주체 src rdi 대응 근거 부족 — 사람 확인 (신 rdi 가 창 전 0x118952d 에서 재정의 `mov rdi, qword ptr [r13 + 0x648]`)
- extra_n012@0x1042603: REG_RENAME: 주체 team_chk 0x60 → 0x50 재지정 제안 (단0 지역 슬롯 슬롯 2표 +0x60→+0x50)
- 제안 `extra_n012@0x1042603`: rva 0x1189743 · src `"reg:rdi"` · team_chk `"mem:rsp:0x50"`

### [100] 넥서스 직행 거리(%) (`nexus_finish_start_range`) — 푸시·타워 · REG_RENAME

- extra_e001@0xeaa287: REG_RENAME: Caller 콜사이트 0xe6fcd7 → 0xfd9634 변화 — 정렬 0xfd95dc 대신 호출 대상(0x111f5f0)이 같은 유일 call 채택 · caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 3080, 3144, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 3224, 3288, 128); caller 콜사이트 ±24 명령 다름
- extra_e001@0xeaa287: REG_RENAME: 주체 src.cases[0].src 0xb48 → 0xbe0 재지정 제안 (단1 지역 슬롯 슬롯 28표 +0xbc8→+0xc60 (소수표 [(3152, 2)]) (단1 rbp_off 0x80→0x80))
- extra_e001@0xeaa287: REG_RENAME: Caller 콜사이트 0x1074bd6 → 0xf4247c 변화 — caller 콜사이트 ±24 명령 다름
- extra_e001@0xeaa287: REG_RENAME: Caller 콜사이트 0x10c84d9 → 0x10b2c7c 변화 — caller 콜사이트 ±24 명령 다름
- extra_e001@0xeaa287: REG_RENAME: Caller 콜사이트 0xe6fcd7 → 0xfd9634 변화 — 정렬 0xfd95dc 대신 호출 대상(0x111f5f0)이 같은 유일 call 채택 · caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 3080, 3144, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 3224, 3288, 128); caller 콜사이트 ±24 명령 다름
- extra_e001@0xeaa287: REG_RENAME: 주체 team_chk.cases[0].src 0xb10 → 0xbb8 재지정 제안 (단1 지역 슬롯 슬롯 17표 +0xb90→+0xc38 (단1 rbp_off 0x80→0x80))
- extra_e001@0xeaa287: REG_RENAME: Caller 콜사이트 0x1074bd6 → 0xf4247c 변화 — caller 콜사이트 ±24 명령 다름
- extra_e001@0xeaa287: REG_RENAME: 주체 team_chk.cases[1].src 0x268 → 0x258 재지정 제안 (단1 지역 슬롯 슬롯 13표 +0x2e8→+0x2d8 (소수표 [(752, 1)]) (단1 rbp_off 0x80→0x80))
- extra_e001@0xeaa287: REG_RENAME: Caller 콜사이트 0x10c84d9 → 0x10b2c7c 변화 — caller 콜사이트 ±24 명령 다름
- extra_e001@0xeaa2b1: REG_RENAME: Caller 콜사이트 0xe6fcd7 → 0xfd9634 변화 — 정렬 0xfd95dc 대신 호출 대상(0x111f5f0)이 같은 유일 call 채택 · caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 3080, 3144, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 3224, 3288, 128); caller 콜사이트 ±24 명령 다름
- extra_e001@0xeaa2b1: REG_RENAME: 주체 src.cases[0].src 0xb48 → 0xbe0 재지정 제안 (단1 지역 슬롯 슬롯 28표 +0xbc8→+0xc60 (소수표 [(3152, 2)]) (단1 rbp_off 0x80→0x80))
- extra_e001@0xeaa2b1: REG_RENAME: Caller 콜사이트 0x1074bd6 → 0xf4247c 변화 — caller 콜사이트 ±24 명령 다름
- extra_e001@0xeaa2b1: REG_RENAME: Caller 콜사이트 0x10c84d9 → 0x10b2c7c 변화 — caller 콜사이트 ±24 명령 다름
- extra_e001@0xeaa2b1: REG_RENAME: Caller 콜사이트 0xe6fcd7 → 0xfd9634 변화 — 정렬 0xfd95dc 대신 호출 대상(0x111f5f0)이 같은 유일 call 채택 · caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 3080, 3144, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 3224, 3288, 128); caller 콜사이트 ±24 명령 다름
- extra_e001@0xeaa2b1: REG_RENAME: 주체 team_chk.cases[0].src 0xb10 → 0xbb8 재지정 제안 (단1 지역 슬롯 슬롯 17표 +0xb90→+0xc38 (단1 rbp_off 0x80→0x80))
- extra_e001@0xeaa2b1: REG_RENAME: Caller 콜사이트 0x1074bd6 → 0xf4247c 변화 — caller 콜사이트 ±24 명령 다름
- extra_e001@0xeaa2b1: REG_RENAME: 주체 team_chk.cases[1].src 0x268 → 0x258 재지정 제안 (단1 지역 슬롯 슬롯 13표 +0x2e8→+0x2d8 (소수표 [(752, 1)]) (단1 rbp_off 0x80→0x80))
- extra_e001@0xeaa2b1: REG_RENAME: Caller 콜사이트 0x10c84d9 → 0x10b2c7c 변화 — caller 콜사이트 ±24 명령 다름
- 제안 `extra_e001@0xeaa287`: rva 0x111f687 · src `{"kind": "caller", "return_off": "0x48", "cases": [{"ret_rva": "0xfd9634", "src": "mem:rbp:0xbe0"}, {"ret_rva": "0xf4247c", "src": "mem:rbp:0x290"}, {"ret_rva": "0x10b2c7c", "src": "stack:0xd0"}]}` · team_chk `{"kind": "caller", "return_off": "0x48", "cases": [{"ret_rva": "0xfd9634", "src": "mem:rbp:0xbb8"}, {"ret_rva": "0xf4247c", "src": "mem:rbp:0x258"}, {"ret_rva": "0x10b2c7c", "src": "stack:0x28"}]}`
- 제안 `extra_e001@0xeaa2b1`: rva 0x111f6b1 · src `{"kind": "caller", "return_off": "0x48", "cases": [{"ret_rva": "0xfd9634", "src": "mem:rbp:0xbe0"}, {"ret_rva": "0xf4247c", "src": "mem:rbp:0x290"}, {"ret_rva": "0x10b2c7c", "src": "stack:0xd0"}]}` · team_chk `{"kind": "caller", "return_off": "0x48", "cases": [{"ret_rva": "0xfd9634", "src": "mem:rbp:0xbb8"}, {"ret_rva": "0xf4247c", "src": "mem:rbp:0x258"}, {"ret_rva": "0x10b2c7c", "src": "stack:0x28"}]}`

### [101] 판단력 낮을 때 마무리 신중도(%) (`weak_team_finish_caution`) — 푸시·타워 · REG_RENAME

- extra_e002@0x102426f: owner: Location 대응 없음 → repin 단독
- extra_e002@0x102426f: REG_RENAME: Caller 콜사이트 0xeaed8a → 0x11251d3 변화 — caller 콜사이트 ±24 명령 다름
- extra_e002@0x102426f: REG_RENAME: Caller 콜사이트 0xebe09f → 0x1134e16 변화 — 정렬 0x1134e79 대신 호출 대상(0x1163500)이 같은 유일 call 채택 · caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 1640, 1704, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 1912, 1976, 128); caller 콜사이트 ±24 명령 다름
- extra_e002@0x102426f: REG_RENAME: 주체 src.cases[1].src 0x68 대응 근거 부족 — 사람 확인 (신 단0 이 rdx 를 저장하지 않음 ['r15', 'r14', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'])
- extra_e002@0x102426f: REG_RENAME: Caller 콜사이트 0xfdec7d → 0x1099e4f 변화 — caller 프레임 (('r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'), 168, 232, None) → (('r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'), 216, 280, None); caller 콜사이트 ±24 명령 다름
- extra_e002@0x102426f: REG_RENAME: 주체 src.cases[2].src 0x60 대응 근거 부족 — 사람 확인 (단0 저장 rdi ← 단1 표 갈림 {'r14': 1, 'rsi': 2} (다수 rsi 를 제안))
- extra_e002@0x102426f: REG_RENAME: 주체 team_chk r14 대응 근거 부족 — 사람 확인 (근거 명령 대응 없음(정의 0x10241a9 `mov r14, qword ptr [r14 + 0x820]`))
- extra_e002@0x10242a5: owner: Location 대응 없음 → repin 단독
- extra_e002@0x10242a5: REG_RENAME: Caller 콜사이트 0xeaed8a → 0x11251d3 변화 — caller 콜사이트 ±24 명령 다름
- extra_e002@0x10242a5: REG_RENAME: Caller 콜사이트 0xebe09f → 0x1134e16 변화 — 정렬 0x1134e79 대신 호출 대상(0x1163500)이 같은 유일 call 채택 · caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 1640, 1704, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 1912, 1976, 128); caller 콜사이트 ±24 명령 다름
- extra_e002@0x10242a5: REG_RENAME: 주체 src.cases[1].src 0x68 대응 근거 부족 — 사람 확인 (신 단0 이 rdx 를 저장하지 않음 ['r15', 'r14', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'])
- extra_e002@0x10242a5: REG_RENAME: Caller 콜사이트 0xfdec7d → 0x1099e4f 변화 — caller 프레임 (('r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'), 168, 232, None) → (('r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'), 216, 280, None); caller 콜사이트 ±24 명령 다름
- extra_e002@0x10242a5: REG_RENAME: 주체 src.cases[2].src 0x60 대응 근거 부족 — 사람 확인 (단0 저장 rdi ← 단1 표 갈림 {'r14': 1, 'rsi': 2} (다수 rsi 를 제안))
- extra_e002@0x10242a5: REG_RENAME: 주체 team_chk r14 대응 근거 부족 — 사람 확인 (근거 명령 대응 없음(정의 0x10241a9 `mov r14, qword ptr [r14 + 0x820]`))
- 제안 `extra_e002@0x102426f`: rva 0x116360f · src `{"kind": "caller", "return_off": "0x88", "cases": [{"ret_rva": "0x11251d3", "src": "stack:0x68"}, {"ret_rva": "0x1134e16", "src": "stack:0x68"}, {"ret_rva": "0x1099e4f", "src": "stack:0x68"}]}` · team_chk `"reg:r14"`
- 제안 `extra_e002@0x10242a5`: rva 0x1163645 · src `{"kind": "caller", "return_off": "0x88", "cases": [{"ret_rva": "0x11251d3", "src": "stack:0x68"}, {"ret_rva": "0x1134e16", "src": "stack:0x68"}, {"ret_rva": "0x1099e4f", "src": "stack:0x68"}]}` · team_chk `"reg:r14"`

### [102] 적 접근 시 교전 요청 거리(%) (`enemy_approach_engage_range`) — 전투·생존 · LOGIC_CHANGED

- extra_e003@0xe72c64: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['engage.rs:263:103', 'engage.rs:274:15', 'engage.rs:283:95', 'engage.rs:296:58', 'engage.rs:335:20', 'engage.rs:407:17'] · 생긴 행 ['engage.rs:299:95', 'engage.rs:312:58', 'engage.rs:374:20', 'engage.rs:465:17', 'engage.rs:465:95', 'engage.rs:950:16'])
- extra_e003@0xe72c64: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0xc08→0xc98 · rbp_off 128→128
- extra_e003@0xe72c64: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_e003@0xe72c64: REG_RENAME: 주체 src 0xb48 → 0xbe0 재지정 제안 (단0 지역 슬롯 슬롯 15표 +0xbc8→+0xc60 (소수표 [(3328, 1), (3104, 1), (3112, 1)]) (단0 rbp_off 0x80→0x80))
- extra_e003@0xe72c64: REG_RENAME: 주체 team_chk 0xb10 → 0xbb8 재지정 제안 (단0 지역 슬롯 슬롯 16표 +0xb90→+0xc38 (단0 rbp_off 0x80→0x80))
- extra_e003@0xe73486: 참고: repin MID_OWNER_CG_NONE → 0xfdcd66 ≠ 정렬 0xfdcfa6 (repin 은 동일 오프셋 가정일 수 있음)
- extra_e003@0xe73486: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['engage.rs:263:103', 'engage.rs:274:15', 'engage.rs:283:95', 'engage.rs:296:58', 'engage.rs:335:20', 'engage.rs:407:17'] · 생긴 행 ['engage.rs:299:95', 'engage.rs:312:58', 'engage.rs:374:20', 'engage.rs:465:17', 'engage.rs:465:95', 'engage.rs:950:16'])
- extra_e003@0xe73486: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0xc08→0xc98 · rbp_off 128→128
- extra_e003@0xe73486: REG_RENAME: 주체 src 0xb48 → 0xbe0 재지정 제안 (단0 지역 슬롯 슬롯 11표 +0xbc8→+0xc60 (소수표 [(3104, 1), (3112, 1), (3328, 1)]) (단0 rbp_off 0x80→0x80))
- extra_e003@0xe73486: REG_RENAME: 주체 team_chk 0xb10 → 0xbb8 재지정 제안 (단0 지역 슬롯 슬롯 13표 +0xb90→+0xc38 (단0 rbp_off 0x80→0x80))
- extra_e003@0xe73560: 참고: repin MID_OWNER_CG_NONE → 0xfdce40 ≠ 정렬 0xfdd080 (repin 은 동일 오프셋 가정일 수 있음)
- extra_e003@0xe73560: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['engage.rs:263:103', 'engage.rs:274:15', 'engage.rs:283:95', 'engage.rs:296:58', 'engage.rs:335:20', 'engage.rs:407:17'] · 생긴 행 ['engage.rs:299:95', 'engage.rs:312:58', 'engage.rs:374:20', 'engage.rs:465:17', 'engage.rs:465:95', 'engage.rs:950:16'])
- extra_e003@0xe73560: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0xc08→0xc98 · rbp_off 128→128
- extra_e003@0xe73560: REG_RENAME: 주체 src 0xb48 → 0xbe0 재지정 제안 (단0 지역 슬롯 슬롯 9표 +0xbc8→+0xc60 (소수표 [(3104, 1), (3112, 1), (3328, 1)]) (단0 rbp_off 0x80→0x80))
- extra_e003@0xe73560: REG_RENAME: 주체 team_chk 0xb10 → 0xbb8 재지정 제안 (단0 지역 슬롯 슬롯 13표 +0xb90→+0xc38 (단0 rbp_off 0x80→0x80))
- extra_e003@0xe7363a: 참고: repin MID_OWNER_CG_NONE → 0xfdcf1a ≠ 정렬 0xfdd15a (repin 은 동일 오프셋 가정일 수 있음)
- extra_e003@0xe7363a: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['engage.rs:263:103', 'engage.rs:274:15', 'engage.rs:283:95', 'engage.rs:296:58', 'engage.rs:335:20', 'engage.rs:407:17'] · 생긴 행 ['engage.rs:299:95', 'engage.rs:312:58', 'engage.rs:374:20', 'engage.rs:465:17', 'engage.rs:465:95', 'engage.rs:950:16'])
- extra_e003@0xe7363a: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0xc08→0xc98 · rbp_off 128→128
- extra_e003@0xe7363a: REG_RENAME: 주체 src 0xb48 → 0xbe0 재지정 제안 (단0 지역 슬롯 슬롯 9표 +0xbc8→+0xc60 (소수표 [(3104, 1), (3112, 1), (3328, 1)]) (단0 rbp_off 0x80→0x80))
- extra_e003@0xe7363a: REG_RENAME: 주체 team_chk 0xb10 → 0xbb8 재지정 제안 (단0 지역 슬롯 슬롯 13표 +0xb90→+0xc38 (단0 rbp_off 0x80→0x80))
- extra_e003@0xe73714: 참고: repin MID_OWNER_CG_NONE → 0xfdcff4 ≠ 정렬 0xfdd234 (repin 은 동일 오프셋 가정일 수 있음)
- extra_e003@0xe73714: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['engage.rs:263:103', 'engage.rs:274:15', 'engage.rs:283:95', 'engage.rs:296:58', 'engage.rs:335:20', 'engage.rs:407:17'] · 생긴 행 ['engage.rs:299:95', 'engage.rs:312:58', 'engage.rs:374:20', 'engage.rs:465:17', 'engage.rs:465:95', 'engage.rs:950:16'])
- extra_e003@0xe73714: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0xc08→0xc98 · rbp_off 128→128
- extra_e003@0xe73714: REG_RENAME: 주체 src 0xb48 → 0xbe0 재지정 제안 (단0 지역 슬롯 슬롯 11표 +0xbc8→+0xc60 (소수표 [(3336, 1), (3104, 1), (3112, 1)]) (단0 rbp_off 0x80→0x80))
- … 외 31건 (review_queue.json)
- 제안 `extra_e003@0xe72c64`: rva 0xfdc854 · src `"mem:rbp:0xbe0"` · team_chk `"mem:rbp:0xbb8"`
- 제안 `extra_e003@0xe73486`: rva 0xfdcfa6 · src `"mem:rbp:0xbe0"` · team_chk `"mem:rbp:0xbb8"`
- 제안 `extra_e003@0xe73560`: rva 0xfdd080 · src `"mem:rbp:0xbe0"` · team_chk `"mem:rbp:0xbb8"`
- 제안 `extra_e003@0xe7363a`: rva 0xfdd15a · src `"mem:rbp:0xbe0"` · team_chk `"mem:rbp:0xbb8"`
- 제안 `extra_e003@0xe73714`: rva 0xfdd234 · src `"mem:rbp:0xbe0"` · team_chk `"mem:rbp:0xbb8"`
- 제안 `extra_e003@0xe737ee`: rva 0xfdd30a · src `"mem:rbp:0xbe0"` · team_chk `"mem:rbp:0xbb8"`
- 제안 `extra_e003@0xe73088`: rva 0xfdcc04 · src `"mem:rbp:0xbe0"` · team_chk `"mem:rbp:0xbb8"`
- 제안 `extra_e003@0xe7312a`: rva 0xfdcca4 · src `"mem:rbp:0xbe0"` · team_chk `"mem:rbp:0xbb8"`
- 제안 `extra_e003@0xe731cc`: rva 0xfdcd44 · src `"mem:rbp:0xbe0"` · team_chk `"mem:rbp:0xbb8"`
- 제안 `extra_e003@0xe7326e`: rva 0xfdcde4 · src `"mem:rbp:0xbe0"` · team_chk `"mem:rbp:0xbb8"`
- 제안 `extra_e003@0xe73318`: rva 0xfdce8c · src `"mem:rbp:0xbe0"` · team_chk `"mem:rbp:0xbb8"`

### [103] 솔로킬 시도 시 적 확인 거리(%) (`pre_gank_enemy_check_range`) — 갱·로밍 · LOGIC_CHANGED

- extra_e004@0xe74303: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['engage.rs:263:103', 'engage.rs:274:15', 'engage.rs:283:95', 'engage.rs:296:58', 'engage.rs:335:20', 'engage.rs:407:17'] · 생긴 행 ['engage.rs:299:95', 'engage.rs:312:58', 'engage.rs:374:20', 'engage.rs:465:17', 'engage.rs:465:95', 'engage.rs:950:16'])
- extra_e004@0xe74303: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0xc08→0xc98 · rbp_off 128→128
- extra_e004@0xe74303: REG_RENAME: 주체 src 0xb48 → 0xbe0 재지정 제안 (단0 지역 슬롯 슬롯 6표 +0xbc8→+0xc60 (소수표 [(3104, 1), (3112, 1)]) (단0 rbp_off 0x80→0x80))
- extra_e004@0xe74303: REG_RENAME: 주체 team_chk 0xb10 → 0xbb8 재지정 제안 (단0 지역 슬롯 슬롯 7표 +0xb90→+0xc38 (단0 rbp_off 0x80→0x80))
- extra_e004@0xe7430d: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['engage.rs:263:103', 'engage.rs:274:15', 'engage.rs:283:95', 'engage.rs:296:58', 'engage.rs:335:20', 'engage.rs:407:17'] · 생긴 행 ['engage.rs:299:95', 'engage.rs:312:58', 'engage.rs:374:20', 'engage.rs:465:17', 'engage.rs:465:95', 'engage.rs:950:16'])
- extra_e004@0xe7430d: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0xc08→0xc98 · rbp_off 128→128
- extra_e004@0xe7430d: REG_RENAME: 주체 src 0xb48 → 0xbe0 재지정 제안 (단0 지역 슬롯 슬롯 6표 +0xbc8→+0xc60 (소수표 [(3104, 1), (3112, 1)]) (단0 rbp_off 0x80→0x80))
- extra_e004@0xe7430d: REG_RENAME: 주체 team_chk 0xb10 → 0xbb8 재지정 제안 (단0 지역 슬롯 슬롯 7표 +0xb90→+0xc38 (단0 rbp_off 0x80→0x80))
- 제안 `extra_e004@0xe74303`: rva 0xfde1f0 · src `"mem:rbp:0xbe0"` · team_chk `"mem:rbp:0xbb8"`
- 제안 `extra_e004@0xe7430d`: rva 0xfde1fa · src `"mem:rbp:0xbe0"` · team_chk `"mem:rbp:0xbb8"`

## 전술 전량

| # | 탭 | 이름 | 표시 | 판정 | 창 (구 RVA → 신 RVA : 판정) |
|---|---|---|---|---|---|
| 0 | 전투·생존 | 본진 위협 중 후퇴 체력(%) | O | AUTO | 0x11cc7ba → 0xf71f82 : SAME<br>0x11cb31c → 0xf70acc : SAME<br>0x11d3aa7 → 0xf7c437 : SAME |
| 1 | 전투·생존 | 포탑 위험 피하기 체력(%) | O | REVIEW | 0x1034476 → 0x10d048d : REG_RENAME<br>0x103448d → 0x10d04a2 : LOGIC_CHANGED |
| 2 | 전투·생존 | 포탑에 맞은 뒤 위험 피하기 체력(%) | O | REVIEW | 0x10348f7 → 0x10d091a : REG_RENAME |
| 3 | 라인·이동 | 라인 후퇴 점수 문턱 | O | REVIEW | 0x113babf → 0x11f90cb : LOGIC_CHANGED<br>0x113e301 → 0x11fcd74 : LOGIC_CHANGED |
| 4 | 전투·생존 | 수적 열세 후퇴 가중치 | O | AUTO | 0x11cd18e → 0xf72962 : SAME |
| 5 | 전투·생존 | 도주 중 궁극기 사용 체력(%) | O | REVIEW | 0x10ccfc8 → 없음 : SITE_MISSING |
| 6 | 전투·생존 | 도주 중 궁극기 사용 인원 차(명) | O | REVIEW | 0x10ccfce → 0xf6ab86 : LOGIC_CHANGED |
| 7 | 전투·생존 | 본진 위협 중 위험 무시 체력(%) | O | REVIEW | 0x11d88cb → 0xf815e9 : LOGIC_CHANGED<br>0x11c9b8d → 0xf6f1fd : SAME |
| 8 | 정글 | 눈에 띈 적 갱 시작 체력(%) | O | REVIEW | 0xf76165 → 0x1076fd5 : LOGIC_CHANGED<br>0xf76b73 → 0x10779cd : LOGIC_CHANGED |
| 9 | 정글 | 갱 출발 최소 체력(%) | O | REVIEW | 0xf7600a → 0x1076e7d : LOGIC_CHANGED<br>0xf7602f → 0x1076ea3 : REG_RENAME |
| 10 | 갱·로밍 | 갱 포기 체력(%) | O | REVIEW | 0xf7e516 → 0x1246e4e : LOGIC_CHANGED<br>0xf7e553 → 0x1246ea6 : LOGIC_CHANGED |
| 11 | 갱·로밍 | 로밍 중 내 라인 포탑 공격받으면 중단 | O | REVIEW | 0xf7e64e → 0x124731b : LOGIC_CHANGED |
| 12 | 갱·로밍 | 갱 콜 수락 최소 체력(%) | O | REVIEW | 0xe7a349 → 0xfe4009 : REG_RENAME |
| 13 | 정글 | 상대 정글 매복 안전 반경 | O | REVIEW | 0xf8dd8c → 0x10983cc : REG_RENAME |
| 14 | 정글 | 정글링 중단 체력(%) | O | REVIEW | 0xf8f1b9 → 0x1099b19 : SITE_MISSING<br>0xf8f1ad → 0x1099b0d : SITE_MISSING<br>0xf8f0f7 → 0x1099a57 : SITE_MISSING<br>0xf8f0f1 → 0x1099a51 : SITE_MISSING |
| 15 | 라인·이동 | 챔피언 공격 시 미니언 피해 민감도(%) | O | AUTO | 0x11b325c → 0x12cd12c : SAME<br>0x11b3268 → 0x12cd138 : SAME<br>0x11b3274 → 0x12cd144 : SAME<br>0x11b3280 → 0x12cd150 : SAME |
| 16 | 라인·이동 | 라인 배정 체력(%) | O | REVIEW | 0x1137b48 → 0xf6535e : REG_RENAME |
| 17 | 라인·이동 | 라인 기회 — 건강 아군 최소(명) | O | AUTO | 0x104ef84 → 0x114efa4 : SAME |
| 18 | 라인·이동 | 서폿 라인 미니언 처리 금지 | O | AUTO | 0x11b5de2 → 0x12cfb92 : SAME |
| 19 | 라인·이동 | 원딜·서폿 짝 동행 확인 | O | REVIEW | 0xf8f27b → 없음 : SITE_MISSING |
| 20 | - | 로밍 최소 자기 체력(%) | 숨김 | REVIEW | 0xe4f09d → 0xfb9191 : LOGIC_CHANGED<br>0xe4b92f → 0xfb3c81 : LOGIC_CHANGED |
| 21 | 갱·로밍 | 로밍 대상 라인 — 건강 아군 기준(%) | O | AUTO | 0xe884ec → 0xff254a : SAME<br>0xe88552 → 0xff25b0 : SAME<br>0xe885b5 → 0xff2613 : SAME<br>0xe88618 → 0xff2676 : SAME<br>0xe88631 → 0xff268f : SAME |
| 22 | - | 로밍 팀 콜 확률(/1000) | 숨김 | REVIEW | 0xe593e1 → 0xfc1e0b : LOGIC_CHANGED |
| 23 | 라인·이동 | 위험 구역 비켜 걷기 여유 | O | AUTO | 0xfcbd3a → 0x103f9aa : SAME |
| 24 | 푸시·타워 | 교전 뒤 푸시 시작 최소 인원(명) | O | REVIEW | 0xebf568 → 0x1136539 : LOGIC_CHANGED |
| 25 | 푸시·타워 | 교전 뒤 푸시 시작 인원 여유(명) | O | REVIEW | 0xebf52e → 0x11364ff : LOGIC_CHANGED |
| 26 | 푸시·타워 | 타워 아래 추격 내 체력(%) | O | AUTO | 0x1171258 → 0x1227d4b : SAME<br>0x117126b → 0x1227d5e : SAME<br>0x117127c → 0x1227d6f : SAME |
| 27 | 기지 방어 | 기지 방어 출동 기준 적 미니언 수 | O | REVIEW | 0xfd02ac → 0x1013f1c : SITE_MISSING<br>0xfd036c → 0x1013fdc : SITE_MISSING<br>0xfd043c → 0x10140ac : SITE_MISSING |
| 28 | 기지 방어 | 기지 방어 중 후퇴 체력(%) | O | AUTO | 0x1129e8d → 0x11f0fdd : SAME |
| 29 | 기지 방어 | 넥서스 위험 체력(%) | O | AUTO | 0x1129e52 → 0x11f0fa2 : SAME<br>0x1129e77 → 0x11f0fc7 : SAME |
| 30 | 기지 방어 | 기지 방어 미니언 피해율 문턱(%) | O | AUTO | 0x1129dc6 → 0x11f0f16 : SAME |
| 31 | 전투·생존 | 도주 중 저체력 군중제어 가산점 | O | AUTO | 0x1045ee9 → 0x101af09 : SAME |
| 32 | - | 갱 콜 수락 난수 | 숨김 | REVIEW | 0xe7a385 → 0xfe4045 : REG_RENAME |
| 33 | - | 픽오프 저체력 기준(%) | 숨김 | REVIEW | 0x105047b → 없음 : OWNER_MISSING<br>0x1050487 → 없음 : OWNER_MISSING |
| 34 | - | 추격 중 포탑에 맞았을 때 후퇴 체력(%) | 숨김 | REVIEW | 0xf851a7 → 없음 : OWNER_MISSING |
| 35 | - | 갱 도착 전 라인 선공 | 숨김 | REVIEW | 0xe751d8 → 없음 : SITE_MISSING<br>0xe752a9 → 없음 : SITE_MISSING<br>0xe7537d → 없음 : SITE_MISSING<br>0xe75443 → 없음 : SITE_MISSING<br>0xe75509 → 없음 : SITE_MISSING<br>0xe7429d → 없음 : SITE_MISSING |
| 36 | - | 정글 갱 이동 기한 | 숨김 | REVIEW | 0xf76daa → 0x1077c1f : REG_RENAME |
| 37 | - | 교전 콜 응답 시간 | 숨김 | REVIEW | 0xe79ceb → 0xfe33ab : LOGIC_CHANGED<br>0xe795f2 → 0xfe33ab : LOGIC_CHANGED<br>0xe79750 → 0xfe3532 : REG_RENAME |
| 38 | - | 오브젝트 전력 보완값 | 숨김 | REVIEW | 0xea6332 → 0x1121e72 : SITE_MISSING<br>0xea6430 → 0x1121f59 : SITE_MISSING |
| 39 | - | 같은 라인 갱 재시도 | 숨김 | REVIEW | 0xe4bd4e → 0xfb42cc : LOGIC_CHANGED |
| 40 | - | 추격 속도비 기준(10분율) | 숨김 | REVIEW | 0x105daf2 → 0xf292c5 : REG_RENAME<br>0xed0862 → 0x1148b94 : SAME |
| 41 | 푸시·타워 | 타워 탱킹 필요 체력(타) | O | REVIEW | 0x10350ed → 0x11789b3 : LOGIC_CHANGED |
| 42 | 전투·생존 | 처치 가산점 상한 | O | REVIEW | 0x11cf52e → 없음 : SITE_MISSING<br>0x11cf5db → 없음 : SITE_MISSING<br>0x11cf605 → 없음 : SITE_MISSING<br>0x11cf6d4 → 없음 : SITE_MISSING<br>0x11cf7be → 없음 : SITE_MISSING<br>0x11cf885 → 없음 : SITE_MISSING |
| 43 | - | 아군 간격 반경 | 숨김 | REVIEW | 0x1016f4b → 0xfa020b : REG_RENAME<br>0x1016f6b → 0xfa022b : REG_RENAME<br>0x10171ed → 0xfa04bf : REG_RENAME<br>0x1017208 → 0xfa04da : REG_RENAME<br>0x1017241 → 0xfa0513 : REG_RENAME |
| 44 | - | 근접 아군 연계 거리 여유 | 숨김 | AUTO | 0x1057fa1 → 0xf23d51 : SAME |
| 45 | 라인·이동 | 라인 공격 위험 허용치(%) | O | REVIEW | 0xefff17 → 0x11bf948 : REG_RENAME<br>0xefff35 → 0x11bf963 : REG_RENAME<br>0xefffab → 0x11bf9df : REG_RENAME |
| 46 | - | 기지 교전 콜 허용 폭 | 숨김 | REVIEW | 0xe74ee4 → 0xfde0b4 : LOGIC_CHANGED |
| 47 | 갱·로밍 | 집중 대상 따르기 최소 인원(명) | O | REVIEW | 0xe6c551 → 없음 : SITE_MISSING |
| 48 | - | 기본공격 교환 체력 여유(분모) | 숨김 | REVIEW | 0x1039916 → 없음 : SITE_MISSING |
| 49 | 위치·기술 | 회복·실드 평가 허용 배수 | O | REVIEW | 0x11dab40 → 0xf83b36 : LOGIC_CHANGED<br>0x11dab52 → 0xf83b4f : LOGIC_CHANGED<br>0x11cdd9d → 0xf735ee : LOGIC_CHANGED<br>0x11cddaf → 0xf73607 : LOGIC_CHANGED |
| 50 | - | 지원 기술 도착 가치 기간(초) | 숨김 | REVIEW | 0x11db149 → 0xf83fd8 : LOGIC_CHANGED |
| 51 | - | 푸시 개시 기본 점수 | 숨김 | REVIEW | 0x104eae0 → 0x114eaff : REG_RENAME |
| 52 | - | 다른 라인 붕괴 경계 | 숨김 | AUTO | 0x104d4c5 → 0x114d805 : SAME<br>0x104d4cf → 0x114d80f : SAME<br>0x104d4f9 → 0x114d839 : SAME<br>0x104d503 → 0x114d843 : SAME<br>0x104d537 → 0x114d877 : SAME<br>0x104d541 → 0x114d881 : SAME |
| 53 | 갱·로밍 | 갱·매복 결정 뒤 쉬는 시간(초) | O | REVIEW | 0xf75f09 → 0x1076d75 : REG_RENAME |
| 54 | - | 갱 후보 인원 여유 | 숨김 | REVIEW | 0xf76c6d → 0x1077ac1 : REG_RENAME |
| 55 | - | 매복 교전 대상 반경 | 숨김 | REVIEW | 0x112ce41 → 0x12e3b6e : LOGIC_CHANGED<br>0xeea3dc → 0x110416c : SAME |
| 56 | - | 오브젝트 전 라인 압박 문턱 | 숨김 | REVIEW | 0xed8a3d → 0x1232dfd : REG_RENAME<br>0xed8a4b → 0x1232e0b : REG_RENAME<br>0xed8a54 → 0x1232e14 : REG_RENAME<br>0xed8aa9 → 0x1232e69 : REG_RENAME<br>0xed8ab3 → 0x1232e73 : REG_RENAME<br>0xed8abc → 0x1232e7c : REG_RENAME<br>0xed8ae9 → 0x1232ea9 : REG_RENAME<br>0xed8af6 → 0x1232eb6 : REG_RENAME<br>0xed8aff → 0x1232ebf : REG_RENAME |
| 57 | - | 로밍 재시도 추가 간격 | 숨김 | REVIEW | 0xe4adae → 0xfb391f : LOGIC_CHANGED |
| 58 | - | 방어 계획 이탈 체력(%) | 숨김 | REVIEW | 0xfd44ed → 0x1015ead : REG_RENAME<br>0xfd44f8 → 0x1015eb8 : REG_RENAME |
| 59 | - | 구조물 기술 후보 가산 | 숨김 | REVIEW | 0x1129753 → 0x10fbb26 : REG_RENAME<br>0x11297b1 → 0x10fbb87 : REG_RENAME |
| 60 | - | 에픽 최종 아군 인원 문턱 | 숨김 | REVIEW | 0xfdb094 → 0x122e567 : REG_RENAME |
| 61 | - | 보스 리스폰 대기(초) | 숨김 | REVIEW | 0x105e898 → 0x129e438 : REG_RENAME<br>0x1188ba5 → 0xf2a045 : REG_RENAME |
| 62 | 오브젝트 | 보스 사냥 재배치 개선값 | O | REVIEW | 0x1011677 → 없음 : SITE_MISSING |
| 63 | - | 보스 견제 예상피해 가중치 | 숨김 | REVIEW | 0x11176e1 → 0xf6de11 : REG_RENAME<br>0xfb256f → 0x10c28f2 : LOGIC_CHANGED<br>0x111e586 → 0xf9d8b2 : LOGIC_CHANGED<br>0xfb4637 → 0x10d640c : LOGIC_CHANGED |
| 64 | - | 마무리 전략의 귀환 종료 여유(초) | 숨김 | REVIEW | 0x1144ba2 → 0x11bef06 : LOGIC_CHANGED<br>0x1144b9d → 없음 : SITE_MISSING |
| 65 | 위치·기술 | 고립 위치 위험 가산(%) | O | REVIEW | 0x11a9174 → 0x12c2af4 : LOGIC_CHANGED |
| 66 | 위치·기술 | 튼튼한 아군보다 앞섬 억제(%) | O | REVIEW | 0x11aaa50 → 0x12c43b0 : REG_RENAME<br>0x11aaa61 → 0x12c43c1 : REG_RENAME<br>0x11aaad4 → 0x12c4434 : LOGIC_CHANGED |
| 67 | - | 교전 기술 안전 거리 여유 | 숨김 | REVIEW | 0x11af633 → 0x12c96a1 : REG_RENAME<br>0x11af7ba → 0x12c993a : REG_RENAME<br>0x11af9bd → 0x12c9bc7 : REG_RENAME<br>0x11afbb7 → 0x12c9e4f : REG_RENAME |
| 68 | - | 라인 웨이브 위치 위험 할인(분모) | 숨김 | AUTO | 0x11aeb4b → 0x12c8b4e : SAME |
| 69 | 위치·기술 | 이동기 절약 보행 여유(틱) | O | REVIEW | 0xf46cb2 → 0x104c22d : SITE_MISSING<br>0xf4723c → 0x104c5ee : SITE_MISSING<br>0xf5e461 → 0x1060e2a : SITE_MISSING<br>0xf5e92c → 없음 : SITE_MISSING |
| 70 | - | 조기 갱 대상 최소 체력 | 숨김 | AUTO | 0xeecd29 → 0x1106f19 : SAME<br>0xeecd39 → 0x1106f29 : SAME |
| 71 | - | 캠프 경쟁 시간 여유(%) | 숨김 | REVIEW | 0xf792b2 → 0x107a052 : REG_RENAME<br>0xf797f9 → 0x107a58b : REG_RENAME<br>0xf79b12 → 0x107a8e2 : SAME |
| 72 | 전투·생존 | 교전 위험 후퇴 문턱 | O | REVIEW | 0x10ca3c6 → 0xf68483 : LOGIC_CHANGED<br>0x10ca572 → 0xf6862d : LOGIC_CHANGED<br>0x10ca59f → 0xf68653 : LOGIC_CHANGED |
| 73 | - | 시야 밖 자기 위험 할인(분모) | 숨김 | REVIEW | 0x11d8f1f → 0xf81c35 : LOGIC_CHANGED |
| 74 | 위치·기술 | 교전 재배치 거리 폭(%) | O | REVIEW | 0x10cc7ad → 0xf6c2a5 : LOGIC_CHANGED<br>0x10cd7e4 → 0xf6b392 : LOGIC_CHANGED<br>0x10cac5d → 0xf68d05 : LOGIC_CHANGED<br>0x10cac75 → 0xf68d1d : LOGIC_CHANGED<br>0x10cac7d → 0xf68d25 : LOGIC_CHANGED<br>0x10cad47 → 0xf68de1 : LOGIC_CHANGED<br>0x10cad6e → 0xf68e08 : LOGIC_CHANGED |
| 75 | 위치·기술 | 챔피언 공격 후보 이동 여유(틱) | O | REVIEW | 0xf0da83 → 0x12a2cc8 : LOGIC_CHANGED<br>0xf0df8c → 0x12a3088 : REG_RENAME<br>0xf0e11c → 0x12a325e : REG_RENAME |
| 76 | - | 전진 후 피해 상쇄 비율(%) | 숨김 | REVIEW | 0x11d9981 → 0xf826e0 : LOGIC_CHANGED |
| 77 | 전투·생존 | 압박 유지 시 도망 감점 | O | REVIEW | 0x1109f73 → 0xfa3f23 : SAME<br>0x1019896 → 0xfa2d67 : REG_RENAME |
| 78 | 라인·이동 | 라인 공격 접근 여유(틱) | O | REVIEW | 0x11b6511 → 0x12d0457 : SAME<br>0xf3f63f → 0x11e9ddb : LOGIC_CHANGED<br>0x1119201 → 0x10d5433 : SAME |
| 79 | - | 라인 방어 지원 인원 여유 | 숨김 | REVIEW | 0x10e6b83 → 0x10d2c03 : REG_RENAME |
| 80 | - | 라인 교환 시간 우위 | 숨김 | REVIEW | 0x11486c3 → 0xf86ec3 : REG_RENAME |
| 81 | - | 라인 수적우세 확정 신중도 | 숨김 | REVIEW | 0xebac04 → 0x113151f : LOGIC_CHANGED<br>0xebacb4 → 0x113179f : LOGIC_CHANGED<br>0xebaf70 → 0x1131a61 : LOGIC_CHANGED |
| 82 | - | 라인 갱 콜 이동 상한 | 숨김 | REVIEW | 0xf8f256 → 0x125d254 : REG_RENAME<br>0xe7a450 → 0xfe4110 : REG_RENAME |
| 83 | 라인·이동 | 실종 알림 신중도 | O | REVIEW | 0xec6710 → 0x113ee03 : REG_RENAME<br>0xec673c → 0x113ee2e : REG_RENAME<br>0xec6750 → 0x113ee42 : REG_RENAME<br>0xec6772 → 0x113ee64 : REG_RENAME |
| 84 | - | 운영 신호 불사 잔여 허용 | 숨김 | REVIEW | 0xe771c2 → 0xfe0d75 : SITE_MISSING |
| 85 | - | 갱 후보 포탑·웨이브 경계 | 숨김 | REVIEW | 0xf7782c → 0x107866c : REG_RENAME<br>0xf7787a → 0x10786ba : REG_RENAME<br>0xf777da → 0x107861a : REG_RENAME<br>0xf77889 → 0x10786c9 : REG_RENAME |
| 86 | 라인·이동 | 선두 아군 미니언 대기 거리 | O | REVIEW | 0x112e600 → 0x10fc446 : REG_RENAME<br>0x112ecc8 → 0x10fcb88 : REG_RENAME |
| 87 | - | 서폿 로밍 원딜 최소 체력 | 숨김 | REVIEW | 0xe87981 → 0xff19d8 : SITE_MISSING |
| 88 | 라인·이동 | 구매 귀환 최소 도보시간(틱) | O | AUTO | 0x1039de6 → 0x117fc16 : SAME<br>0x1039e40 → 0x117fc70 : SAME |
| 89 | 라인·이동 | 구매 귀환 위협 반경 | O | AUTO | 0x1039e98 → 0x117fcc8 : SAME |
| 90 | 라인·이동 | 구매 귀환 위협 기억 | O | AUTO | 0x1039f63 → 0x117fd93 : SAME |
| 91 | 라인·이동 | 같은라인 동료 근접반경 | O | REVIEW | 0xef6324 → 0x118b854 : REG_RENAME<br>0xef63d9 → 0x118b909 : REG_RENAME<br>0xef648e → 0x118b9be : REG_RENAME<br>0xef6543 → 0x118ba73 : REG_RENAME<br>0xef65ec → 0x118bb1c : REG_RENAME |
| 92 | 라인·이동 | 지원 기술 평가 0 감점 | O | REVIEW | 0x11db991 → 0xf84812 : LOGIC_CHANGED<br>0x11ce668 → 0xf762a0 : LOGIC_CHANGED |
| 93 | 정글 | 캠프 재생성 전 갱·귀환 검토 여유(초) | O | REVIEW | 0xf8ba45 → 0x1095f75 : REG_RENAME |
| 94 | 갱·로밍 | 넥서스 끝내기 아군 집결 반경 | O | REVIEW | 0xfc49bd → 0x12b7dcd : SITE_MISSING |
| 95 | 갱·로밍 | 강 건너 매복 경유 거리 | O | REVIEW | 0x112c76e → 0x12e327e : LOGIC_CHANGED<br>0x112cbb4 → 0x12e3784 : LOGIC_CHANGED |
| 96 | 전투·생존 | 등록 추적대상의 사거리 밖 추격 가산 | O | AUTO | 0x110aac8 → 0xfa4aa2 : SAME |
| 97 | 전투·생존 | 챔피언 대상 궁극기 낭비 억제 감점 | O | AUTO | 0x110b32b → 0xfa5301 : SAME<br>0x110b317 → 0xfa52ed : SAME |
| 98 | 라인·이동 | 라인 기회 상대 수 상한 | O | AUTO |  |
| 99 | 위치·기술 | 투사체 도달 예측 단축(틱) | O | REVIEW | 0x1042603 → 0x1189743 : REG_RENAME |
| 100 | 푸시·타워 | 넥서스 직행 거리(%) | O | REVIEW | 0xeaa287 → 0x111f687 : REG_RENAME<br>0xeaa2b1 → 0x111f6b1 : REG_RENAME |
| 101 | 푸시·타워 | 판단력 낮을 때 마무리 신중도(%) | O | REVIEW | 0x102426f → 0x116360f : REG_RENAME<br>0x10242a5 → 0x1163645 : REG_RENAME |
| 102 | 전투·생존 | 적 접근 시 교전 요청 거리(%) | O | REVIEW | 0xe72c64 → 0xfdc854 : LOGIC_CHANGED<br>0xe73486 → 0xfdcfa6 : LOGIC_CHANGED<br>0xe73560 → 0xfdd080 : LOGIC_CHANGED<br>0xe7363a → 0xfdd15a : LOGIC_CHANGED<br>0xe73714 → 0xfdd234 : LOGIC_CHANGED<br>0xe737ee → 0xfdd30a : LOGIC_CHANGED<br>0xe73088 → 0xfdcc04 : LOGIC_CHANGED<br>0xe7312a → 0xfdcca4 : LOGIC_CHANGED<br>0xe731cc → 0xfdcd44 : LOGIC_CHANGED<br>0xe7326e → 0xfdcde4 : LOGIC_CHANGED<br>0xe73318 → 0xfdce8c : LOGIC_CHANGED |
| 103 | 갱·로밍 | 솔로킬 시도 시 적 확인 거리(%) | O | REVIEW | 0xe74303 → 0xfde1f0 : LOGIC_CHANGED<br>0xe7430d → 0xfde1fa : LOGIC_CHANGED |

