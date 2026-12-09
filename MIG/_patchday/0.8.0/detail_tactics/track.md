# 상세전술 패치데이 추적 — 0.8.0b → 0.8.0

- 생성 2026-12-09T15:15:38 · track_update.py v1
- 구 exe `F:\claude\tfm2\tfm2_0.8.0b\TeamfightManager2.exe` sha256 `2EAC6113C30D17C0DA875035F2C0F3F7DC2167C06F3869DF857377E529EC5DA3`
- 신 exe `F:\claude\tfm2\tfm2_0.8.0\TeamfightManager2.exe` sha256 `7AA5B1308F7527B7DE09196EF351A5552546084D93130F5AF46EB0F6F779C794`
- 입력 해시: `baseline_0.8.0b.json` E8DCA659CDB2D7F6 · `_fnidx_080b.pkl` 417F3CC2780E076E · `_fnidx_080.pkl` C36F55A59FE75AB1 · `_cg_080b.pkl` C1A34D9240C35A5F · `_cg_080.pkl` 550C50A03B6A02E3

## 요약

**전술 106개 = AUTO(자동확정) 11 · REVIEW(검토 필요) 95** · 창 242개 중 자동확정 22

| 판정 | 뜻 | 전술 수(가장 나쁜 창 기준) | 창 수 |
|---|---|---|---|
| SAME | 그대로(이동만) | 11 | 22 |
| REG_RENAME | 레지스터·스택·프레임만 바뀜 → 주체 재지정 | 6 | 21 |
| VALUE_CHANGED | 게임이 기본값을 바꿈 | 0 | 0 |
| COPIES | 사본 수가 바뀜 | 0 | 0 |
| LOGIC_CHANGED | 로직(비교·분기) 바뀜 | 43 | 103 |
| SITE_MISSING | 창(또는 Caller 콜사이트) 못 찾음 | 36 | 81 |
| OWNER_MISSING | 함수 자체를 못 찾음 | 10 | 15 |

owner 125개 — Location 판정: EDITED 76 · IDENTICAL 5 · LOC_GONE 12 · LOC_NA 1 · LOC_NONE 6 · MODULE_RENAMED(big_plan\battle.rs→battle\focus.rs 행-4668) 1 · MODULE_RENAMED(team_plan\objective_handlers.rs→objective_handlers\nexus.rs 행-2094) 1 · SHIFTED* 23 · repin 일치 37 / 불일치 5 / repin 없음 83

## 게임이 기본값을 바꾼 전술

| 탭 | 이름 | 구 기본값 → 신 | 창 |
|---|---|---|---|
| 기지 방어 | 기지 방어 출동 기준 적 미니언 수 | 6 → **5** (즉치 6→5, imm) ⚠정렬 의심 — 구 값 그대로인 같은 조각이 0x1059cec 에 있음 | `base_defense_min_enemies_6@0x1013f1c` |
| 기지 방어 | 기지 방어 출동 기준 적 미니언 수 | 6 → **7** (즉치 5→6, imm - -1) ⚠정렬 의심 — 구 값 그대로인 같은 조각이 0x1059b8c,0x1059c3c 에 있음 | `base_defense_min_enemies_6@0x10140ac` |

## 검토 필요 전술

### [0] 본진 위협 중 후퇴 체력(%) (`combat_retreat_hp`) — 전투·생존 · LOGIC_CHANGED

- combat_retreat_hp_35@0xf71f82: owner: Location 대응 없음 → repin 단독
- combat_retreat_hp_35@0xf71f82: 참고: repin MID_OWNER_CG_NONE → 0x11be5d2 ≠ 정렬 0x11bddc5 (repin 은 동일 오프셋 가정일 수 있음)
- combat_retreat_hp_35@0xf71f82: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['action_score.rs:887:15', 'action_score.rs:887:93', 'action_score.rs:957:26', 'action_score.rs:958:30', 'action_score.rs:1057:12', 'action_score.rs:1058:12'] · 생긴 행 ['action_score.rs:920:41', 'action_score.rs:1021:127', 'action_score.rs:1041:20', 'action_score.rs:1042:24', 'action_score.rs:1143:6', 'action_score.rs:1144:6'])
- combat_retreat_hp_35@0xf71f82: LOGIC_CHANGED: 창 안 분기 대상 0xf71fea → 신 0x11bddfc ≠ 기대 0x11bde03 (owner 내부)
- combat_retreat_hp_35@0xf71f82: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x1e8→0x1c8 · rbp_off 128→128
- combat_retreat_hp_35@0xf71f82: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- combat_retreat_hp_35@0xf71f82: REG_RENAME: 주체 src r13 대응 근거 부족 — 사람 확인 (근거 명령 대응 없음(정의 0xf71b92 `movabs r13, 0x53d1ac100`))
- combat_retreat_hp_35@0xf70acc: owner: Location 대응 없음 → repin 단독
- combat_retreat_hp_35@0xf70acc: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['action_score.rs:887:15', 'action_score.rs:887:93', 'action_score.rs:957:26', 'action_score.rs:958:30', 'action_score.rs:1057:12', 'action_score.rs:1058:12'] · 생긴 행 ['action_score.rs:920:41', 'action_score.rs:1021:127', 'action_score.rs:1041:20', 'action_score.rs:1042:24', 'action_score.rs:1143:6', 'action_score.rs:1144:6'])
- combat_retreat_hp_35@0xf70acc: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x1e8→0x1c8 · rbp_off 128→128
- combat_retreat_hp_35@0xf7c437: owner: Location 대응 없음 → repin 단독
- combat_retreat_hp_35@0xf7c437: 참고: owner aidiff EDITED 이지만 창 ±24 명령은 불변
- 제안 `combat_retreat_hp_35@0xf71f82`: rva 0x11bddc5 · src `"reg:r13"` · team_chk `null`
- 제안 `combat_retreat_hp_35@0xf70acc`: rva 0x11bd104 · src `"reg:r13"` · team_chk `null`

### [1] 포탑 위험 피하기 체력(%) (`line_chase_retreat_hp`) — 전투·생존 · LOGIC_CHANGED

- line_chase_retreat_hp_45@0x10d048d: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['small_action.rs:173:21'] · 생긴 행 ['ai_utils.rs:22:3'])
- line_chase_retreat_hp_45@0x10d04a2: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['small_action.rs:173:21'] · 생긴 행 ['ai_utils.rs:22:3'])
- 제안 `line_chase_retreat_hp_45@0x10d048d`: rva 0x113cbdd · src `"stack:0x78"` · team_chk `"reg:rdi"`
- 제안 `line_chase_retreat_hp_45@0x10d04a2`: rva 0x113cbf2 · src `"stack:0x78"` · team_chk `"reg:rdi"`

### [2] 포탑에 맞은 뒤 위험 피하기 체력(%) (`line_chase_target_guard_hp`) — 전투·생존 · LOGIC_CHANGED

- line_chase_target_guard_hp_65@0x10d091a: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['small_action.rs:173:21'] · 생긴 행 ['ai_utils.rs:22:3'])
- 제안 `line_chase_target_guard_hp_65@0x10d091a`: rva 0x113d06a · src `"stack:0x78"` · team_chk `"reg:rdi"`

### [3] 라인 후퇴 점수 문턱 (`lane_retreat_final`) — 라인·이동 · SITE_MISSING

- lane_retreat_final_50@0x11f90cb: SITE_MISSING: owner 0x11f7c20→0x11f1fb0 안에서 창 대응 실패 (꼴 후보 0개 [])
- lane_retreat_final_50@0x11fcd74: SITE_MISSING: owner 0x11fb650→0x12492b0 안에서 창 대응 실패 (꼴 후보 0개 [])

### [4] 수적 열세 후퇴 가중치 (`crowd_retreat_weight`) — 전투·생존 · LOGIC_CHANGED

- crowd_retreat_weight_plus2_300@0xf72962: owner: Location 대응 없음 → repin 단독
- crowd_retreat_weight_plus2_300@0xf72962: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['action_score.rs:887:15', 'action_score.rs:887:93', 'action_score.rs:957:26', 'action_score.rs:958:30', 'action_score.rs:1057:12', 'action_score.rs:1058:12'] · 생긴 행 ['action_score.rs:920:41', 'action_score.rs:1021:127', 'action_score.rs:1041:20', 'action_score.rs:1042:24', 'action_score.rs:1143:6', 'action_score.rs:1144:6'])
- crowd_retreat_weight_plus2_300@0xf72962: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x1e8→0x1c8 · rbp_off 128→128
- crowd_retreat_weight_plus2_300@0xf72962: REG_RENAME: 주체 src r13 대응 근거 부족 — 사람 확인 (근거 명령 대응 없음(정의 0xf72813 `pop r13`))
- 제안 `crowd_retreat_weight_plus2_300@0xf72962`: rva 0x11be96c · src `"reg:r13"` · team_chk `null`

### [5] 도주 중 궁극기 사용 체력(%) (`combat_avoid_hp`) — 전투·생존 · LOGIC_CHANGED

- combat_avoid_hp_41@0xf6ab7c: REG_RENAME: 창 0번째 명령 스택 변위 0x338 → 0x398
- combat_avoid_hp_41@0xf6ab7c: LOGIC_CHANGED: 소비 분기 `jb 0xf6ab93` 대상 0xf6ab93 → 신 0x11aedcc ≠ 기대 ? (대상 명령 정렬 안 됨)
- combat_avoid_hp_41@0xf6ab7c: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['battle.rs:174:97', 'battle.rs:200:97', 'battle.rs:236:99', 'battle.rs:243:62', 'battle.rs:246:65', 'battle.rs:253:67'] · 생긴 행 ['ai_utils.rs:22:3', 'battle.rs:96:53', 'battle.rs:98:62', 'battle.rs:107:46', 'battle.rs:116:41', 'battle.rs:231:43'])
- combat_avoid_hp_41@0xf6ab7c: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x418→0x488 · rbp_off 128→128
- combat_avoid_hp_41@0xf6ab7c: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- combat_avoid_hp_41@0xf6ab7c: REG_RENAME: 주체 src 0x400 → 0x470 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- combat_avoid_hp_41@0xf6ab7c: REG_RENAME: 주체 team_chk 0x330 → 0x3b0 재지정 제안 (단0 지역 슬롯 슬롯 3표 +0x3b0→+0x430 (소수표 [(1104, 1)]) (단0 rbp_off 0x80→0x80))
- 제안 `combat_avoid_hp_41@0xf6ab7c`: rva 0x11aedb5 · src `"mem:rbp:0x470"` · team_chk `"mem:rbp:0x3b0"`

### [6] 도주 중 궁극기 사용 인원 차(명) (`combat_avoid_count_margin`) — 전투·생존 · LOGIC_CHANGED

- combat_avoid_count_margin_2@0xf6ab86: REG_RENAME: 창 1번째 명령 레지스터 r12 → r14
- combat_avoid_count_margin_2@0xf6ab86: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['battle.rs:174:97', 'battle.rs:200:97', 'battle.rs:236:99', 'battle.rs:243:62', 'battle.rs:246:65', 'battle.rs:253:67'] · 생긴 행 ['ai_utils.rs:22:3', 'battle.rs:96:53', 'battle.rs:98:62', 'battle.rs:107:46', 'battle.rs:116:41', 'battle.rs:231:43'])
- combat_avoid_count_margin_2@0xf6ab86: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x418→0x488 · rbp_off 128→128
- combat_avoid_count_margin_2@0xf6ab86: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- combat_avoid_count_margin_2@0xf6ab86: REG_RENAME: 주체 src 0x400 → 0x470 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- combat_avoid_count_margin_2@0xf6ab86: REG_RENAME: 주체 team_chk 0x330 → 0x3b0 재지정 제안 (단0 지역 슬롯 슬롯 3표 +0x3b0→+0x430 (소수표 [(1104, 1)]) (단0 rbp_off 0x80→0x80))
- 제안 `combat_avoid_count_margin_2@0xf6ab86`: rva 0x11aedbf · src `"mem:rbp:0x470"` · team_chk `"mem:rbp:0x3b0"`

### [7] 본진 위협 중 위험 무시 체력(%) (`self_risk_ignore_hp`) — 전투·생존 · OWNER_MISSING

- self_risk_ignore_hp_35@0xf815e9: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['action_score.rs:1401:15', 'action_score.rs:1401:93', 'action_score.rs:2374:9', 'action_score.rs:2374:35'] · 생긴 행 ['action_score.rs:981:101', 'action_score.rs:1368:41', 'ai_utils.rs:22:3'])
- self_risk_ignore_hp_35@0xf815e9: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x5b8→0x268 · rbp_off 128→128
- self_risk_ignore_hp_35@0xf815e9: REG_RENAME: 주체 src 0x258 대응 근거 부족 — 사람 확인 (단0 지역 슬롯 슬롯 근거 1표뿐(꼴 정렬) +0x2d8→+0x58 후보 — 약한 근거, 사람 확인 (단0 rbp_off 0x80→0x80))
- self_risk_ignore_hp_35@0xf6f1fd: OWNER_MISSING: owner 0xf6ef90 대응 없음 (Location LOC_GONE · repin NONE skel 후보0 / head후보 0 | midpin A:ALIGN_AMBIG 0.13/0.12)
- 제안 `self_risk_ignore_hp_35@0xf815e9`: rva 0x11b7f21 · src `"mem:rbp:0x258"` · team_chk `null`

### [8] 눈에 띈 적 갱 시작 체력(%) (`jg_gank_hp_start`) — 정글 · LOGIC_CHANGED

- jg_gank_hp_start_50@0x1076fd5: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['passive_jungle.rs:727:17'] · 생긴 행 ['ai_utils.rs:22:3'])
- jg_gank_hp_start_50@0x1076fd5: REG_RENAME: 주체 team_chk 0x1a8 → 0x1b0 재지정 제안 (단0 지역 슬롯 슬롯 12표 +0x228→+0x230 (소수표 [(712, 1)]) (단0 rbp_off 0x80→0x80))
- jg_gank_hp_start_50@0x10779cd: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['passive_jungle.rs:727:17'] · 생긴 행 ['ai_utils.rs:22:3'])
- jg_gank_hp_start_50@0x10779cd: REG_RENAME: 주체 team_chk 0x1a8 → 0x1b0 재지정 제안 (단0 지역 슬롯 슬롯 12표 +0x228→+0x230 (소수표 [(712, 1)]) (단0 rbp_off 0x80→0x80))
- 제안 `jg_gank_hp_start_50@0x1076fd5`: rva 0x127c385 · src `"mem:rbp:0x240"` · team_chk `"mem:rbp:0x1b0"`
- 제안 `jg_gank_hp_start_50@0x10779cd`: rva 0x127cd68 · src `"mem:rbp:0x240"` · team_chk `"mem:rbp:0x1b0"`

### [9] 갱 출발 최소 체력(%) (`jg_gank_hp_floor`) — 정글 · LOGIC_CHANGED

- jg_gank_hp_floor_40@0x1076e7d: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['passive_jungle.rs:727:17'] · 생긴 행 ['ai_utils.rs:22:3'])
- jg_gank_hp_floor_40@0x1076e7d: REG_RENAME: 주체 team_chk 0x1a8 → 0x1b0 재지정 제안 (단0 지역 슬롯 슬롯 12표 +0x228→+0x230 (소수표 [(712, 1)]) (단0 rbp_off 0x80→0x80))
- jg_gank_hp_floor_40@0x1076ea3: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['passive_jungle.rs:727:17'] · 생긴 행 ['ai_utils.rs:22:3'])
- jg_gank_hp_floor_40@0x1076ea3: REG_RENAME: 주체 team_chk 0x1a8 → 0x1b0 재지정 제안 (단0 지역 슬롯 슬롯 12표 +0x228→+0x230 (소수표 [(712, 1)]) (단0 rbp_off 0x80→0x80))
- 제안 `jg_gank_hp_floor_40@0x1076e7d`: rva 0x127c23d · src `"mem:rbp:0x240"` · team_chk `"mem:rbp:0x1b0"`
- 제안 `jg_gank_hp_floor_40@0x1076ea3`: rva 0x127c263 · src `"mem:rbp:0x240"` · team_chk `"mem:rbp:0x1b0"`

### [10] 갱 포기 체력(%) (`gank_abort_hp`) — 갱·로밍 · LOGIC_CHANGED

- gank_abort_hp_41@0x1246e4e: owner: Location 대응 없음 → repin 단독
- gank_abort_hp_41@0x1246e4e: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['ganker.rs:116:17', 'ganker.rs:116:95', 'ganker.rs:476:7'] · 생긴 행 ['ai_utils.rs:22:3', 'ganker.rs:119:43'])
- gank_abort_hp_41@0x1246e4e: LOGIC_CHANGED: 창 안 분기 대상 0x12470b5 → 신 0x1243155 ≠ 기대 ? (대상 명령 정렬 안 됨)
- gank_abort_hp_41@0x1246e4e: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x1e8→0x1c8 · rbp_off 128→128
- gank_abort_hp_41@0x1246e4e: REG_RENAME: 주체 team_chk r13 → rbx 재지정 제안 (근거 1표(r13→rbx) · 정렬 안 된 근거 3)
- gank_abort_hp_41@0x12470ab: owner: Location 대응 없음 → repin 단독
- gank_abort_hp_41@0x12470ab: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['ganker.rs:116:17', 'ganker.rs:116:95', 'ganker.rs:476:7'] · 생긴 행 ['ai_utils.rs:22:3', 'ganker.rs:119:43'])
- gank_abort_hp_41@0x12470ab: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x1e8→0x1c8 · rbp_off 128→128
- gank_abort_hp_41@0x12470ab: REG_RENAME: 주체 team_chk r13 → r15 재지정 제안 (근거 2표(r13→r15))
- 제안 `gank_abort_hp_41@0x1246e4e`: rva 0x1242ee7 · src `"reg:r9"` · team_chk `"reg:rbx"`
- 제안 `gank_abort_hp_41@0x12470ab`: rva 0x124314b · src `"reg:r9"` · team_chk `"reg:r15"`

### [11] 로밍 중 내 라인 포탑 공격받으면 중단 (`gank_abort_tower`) — 갱·로밍 · LOGIC_CHANGED

- gank_abort_tower_reason9@0x124731b: owner: Location 대응 없음 → repin 단독
- gank_abort_tower_reason9@0x124731b: REG_RENAME: 창 1번째 명령 레지스터 rsi/ → rdi/
- gank_abort_tower_reason9@0x124731b: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['ganker.rs:116:17', 'ganker.rs:116:95', 'ganker.rs:476:7'] · 생긴 행 ['ai_utils.rs:22:3', 'ganker.rs:119:43'])
- gank_abort_tower_reason9@0x124731b: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x1e8→0x1c8 · rbp_off 128→128
- gank_abort_tower_reason9@0x124731b: REG_RENAME: 주체 src r9 대응 근거 부족 — 사람 확인 (근거 명령 대응 없음(정의 0x12472f3 `mov r9, r15`))
- gank_abort_tower_reason9@0x124731b: REG_RENAME: 주체 team_chk r13 대응 근거 부족 — 사람 확인 (표 갈림 {'r12': 1, 'rbx': 2} (다수 rbx 를 제안))
- 제안 `gank_abort_tower_reason9@0x124731b`: rva 0x124339e · src `"reg:r9"` · team_chk `"reg:rbx"`

### [12] 갱 콜 수락 최소 체력(%) (`gank_call_accept_hp`) — 갱·로밍 · LOGIC_CHANGED

- gank_call_accept_hp_60@0xfe4009: 참고: repin MID_OWNER_CG_NONE → 0xfc2059 ≠ 정렬 0xfc2106 (repin 은 동일 오프셋 가정일 수 있음)
- gank_call_accept_hp_60@0xfe4009: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['signal.rs:239:23', 'signal.rs:244:77', 'signal.rs:259:22', 'signal.rs:274:28'] · 생긴 행 ['ai_utils.rs:22:3', 'signal.rs:264:14', 'signal.rs:269:16'])
- gank_call_accept_hp_60@0xfe4009: LOGIC_CHANGED: 창 안 분기 대상 0xfe41d7 → 신 0xfc1dbb ≠ 기대 ? (대상 명령 정렬 안 됨)
- gank_call_accept_hp_60@0xfe4009: REG_RENAME: owner 프레임 변화 pushes ['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx']→['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'] · sub 0x588→0x598 · rbp_off None→None
- gank_call_accept_hp_60@0xfe4009: REG_RENAME: 주체 src r12 대응 근거 부족 — 사람 확인 (신 rcx 가 창 전 0xfc2089 에서 재정의 `mov rcx, qword ptr [rsp + 0x48]`)
- 제안 `gank_call_accept_hp_60@0xfe4009`: rva 0xfc2106 · src `"reg:r12"` · team_chk `null`

### [13] 상대 정글 매복 안전 반경 (`jungle_safe_radius`) — 정글 · SITE_MISSING

- jungle_safe_radius_150000@0x10983cc: REG_RENAME: Caller 콜사이트 0x107b0b3 → 0x127ff7a 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 14600, 14664, 128) → (('r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'), 9336, 9400, None); caller 콜사이트 ±24 명령 다름
- jungle_safe_radius_150000@0x10983cc: REG_RENAME: 주체 src.cases[0].src 0x38f0 대응 근거 부족 — 사람 확인 (신 단1 에 rbp 프레임 없음)
- jungle_safe_radius_150000@0x10983cc: SITE_MISSING: Caller 반환 콜사이트 0x1078dd4 소실 — caller 함수 대응 없음(NONE skel 후보0 / head후보 0 | midpin A:ALIGN_AMBIG 0.07/0.06)
- jungle_safe_radius_150000@0x10983cc: REG_RENAME: 주체 src.cases[1].src 0x100 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- 제안 `jungle_safe_radius_150000@0x10983cc`: rva 0x129ba5c · src `{"kind": "caller", "return_off": "0x28", "cases": [{"ret_rva": "0x127ff7a", "src": "mem:rbp:0x38f0"}, {"ret_rva": "0x1078dd4", "src": "stackmem:0x100:0x38f0"}]}` · team_chk `null`

### [14] 정글링 중단 체력(%) (`jungle_stop_hp`) — 정글 · SITE_MISSING

- jungle_stop_hp_41@0x1099b19: REG_RENAME: Caller 콜사이트 0x1076e4b → 0x127c20b 변화 — caller 콜사이트 ±24 명령 다름
- jungle_stop_hp_41@0x1099b19: REG_RENAME: Caller 콜사이트 0x107a2c0 → 0x127f30f 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 232, 296, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 248, 312, 128); caller 콜사이트 ±24 명령 다름
- jungle_stop_hp_41@0x1099b19: REG_RENAME: 주체 src.cases[1].src 0xd0 → 0xe0 재지정 제안 (단1 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단1 rbp_off 0x80→0x80))
- jungle_stop_hp_41@0x1099b19: REG_RENAME: Caller 콜사이트 0x107af12 → 0x127fe66 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 14600, 14664, 128) → (('r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'), 9336, 9400, None); caller 콜사이트 ±24 명령 다름
- jungle_stop_hp_41@0x1099b19: REG_RENAME: 주체 src.cases[2].src 0x38f0 대응 근거 부족 — 사람 확인 (신 단1 에 rbp 프레임 없음)
- jungle_stop_hp_41@0x1099b19: SITE_MISSING: Caller 반환 콜사이트 0x107b83a 소실 — call 정렬 실패 · 같은 꼴 후보 96 → 호출 대상 0x129cf20 로 거르면 3
- jungle_stop_hp_41@0x1099b19: REG_RENAME: 주체 src.cases[3].src 0x38f0 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- jungle_stop_hp_41@0x1099b19: SITE_MISSING: Caller 반환 콜사이트 0x107bb14 소실 — call 정렬 실패 · 같은 꼴 후보 96 → 호출 대상 0x129cf20 로 거르면 3
- jungle_stop_hp_41@0x1099b19: REG_RENAME: 주체 src.cases[4].src 0x38f0 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- jungle_stop_hp_41@0x1099b19: LOGIC_CHANGED: Caller 콜사이트 0xfb302f → 0xfa1440 호출 대상 불일치 — 호출 대상 0x10f38c0 ≠ 기대 0x129c610(창 owner); caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 13304, 13368, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 8808, 8872, 128); caller 콜사이트 ±24 명령 다름
- jungle_stop_hp_41@0x1099b19: REG_RENAME: 주체 src.cases[5].src.cases[0].src 0x32f0 대응 근거 부족 — 사람 확인 (단2 지역 슬롯 슬롯 표 갈림 [(8912, 1), (8656, 1), (8664, 1), (8632, 1)] (단2 rbp_off 0x80→0x80))
- jungle_stop_hp_41@0x1099b19: SITE_MISSING: Caller 반환 콜사이트 0xfb3d6b 소실 — call 정렬 실패 · 같은 꼴 후보 223 → 호출 대상 0x129c610 로 거르면 0
- jungle_stop_hp_41@0x1099b19: REG_RENAME: 주체 src.cases[5].src.cases[1].src 0x32f0 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- jungle_stop_hp_41@0x1099b19: SITE_MISSING: Caller 반환 콜사이트 0xfb4074 소실 — call 정렬 실패 · 같은 꼴 후보 223 → 호출 대상 0x129c610 로 거르면 0
- jungle_stop_hp_41@0x1099b19: REG_RENAME: 주체 src.cases[5].src.cases[2].src 0x32f0 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- jungle_stop_hp_41@0x1099b19: REG_RENAME: Caller 콜사이트 0xfaac1c → 0xfbe55b 변화 — caller 프레임 (('r15', 'r14', 'r12', 'rsi', 'rdi', 'rbx'), 56, 104, None) → (('r15', 'r14', 'rsi', 'rdi', 'rbx'), 64, 104, None); caller 콜사이트 ±24 명령 다름
- jungle_stop_hp_41@0x1099b19: REG_RENAME: 주체 src.cases[6].src 0x160 대응 근거 부족 — 사람 확인 (단0 저장 rsi ← 단1 근거 명령 대응 없음(정의 0xfaab90 `mov rsi, qword ptr [rcx + 8]`))
- jungle_stop_hp_41@0x1099b0d: REG_RENAME: Caller 콜사이트 0x1076e4b → 0x127c20b 변화 — caller 콜사이트 ±24 명령 다름
- jungle_stop_hp_41@0x1099b0d: REG_RENAME: Caller 콜사이트 0x107a2c0 → 0x127f30f 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 232, 296, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 248, 312, 128); caller 콜사이트 ±24 명령 다름
- jungle_stop_hp_41@0x1099b0d: REG_RENAME: 주체 src.cases[1].src 0xd0 → 0xe0 재지정 제안 (단1 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단1 rbp_off 0x80→0x80))
- jungle_stop_hp_41@0x1099b0d: REG_RENAME: Caller 콜사이트 0x107af12 → 0x127fe66 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 14600, 14664, 128) → (('r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'), 9336, 9400, None); caller 콜사이트 ±24 명령 다름
- jungle_stop_hp_41@0x1099b0d: REG_RENAME: 주체 src.cases[2].src 0x38f0 대응 근거 부족 — 사람 확인 (신 단1 에 rbp 프레임 없음)
- jungle_stop_hp_41@0x1099b0d: SITE_MISSING: Caller 반환 콜사이트 0x107b83a 소실 — call 정렬 실패 · 같은 꼴 후보 96 → 호출 대상 0x129cf20 로 거르면 3
- jungle_stop_hp_41@0x1099b0d: REG_RENAME: 주체 src.cases[3].src 0x38f0 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- … 외 44건 (review_queue.json)
- 제안 `jungle_stop_hp_41@0x1099b19`: rva 0x129d179 · src `{"kind": "caller", "return_off": "0x188", "cases": [{"ret_rva": "0x127c20b", "src": "mem:rbp:0x240"}, {"ret_rva": "0x127f30f", "src": "mem:rbp:0xe0"}, {"ret_rva": "0x127fe66", "src": "mem:rbp:0x38f0"}, {"ret_rva": "0x107b83a", "src": "mem:rbp:0x38f0"}, {"ret_rva": "0x107bb14", "src": "mem:rbp:0x38f0"}, {"ret_rva": "0x129c68a", "src": {"kind": "caller", "return_off": "0x1b8", "cases": [{"ret_rva": "0xfa1440", "src": "mem:rbp:0x32f0"}, {"ret_rva": "0xfb3d6b", "src": "mem:rbp:0x32f0"}, {"ret_rva": "0xfb4074", "src": "mem:rbp:0x32f0"}]}}, {"ret_rva": "0xfbe55b", "src": "stack:0x160"}]}` · team_chk `null`
- 제안 `jungle_stop_hp_41@0x1099b0d`: rva 0x129d16d · src `{"kind": "caller", "return_off": "0x188", "cases": [{"ret_rva": "0x127c20b", "src": "mem:rbp:0x240"}, {"ret_rva": "0x127f30f", "src": "mem:rbp:0xe0"}, {"ret_rva": "0x127fe66", "src": "mem:rbp:0x38f0"}, {"ret_rva": "0x107b83a", "src": "mem:rbp:0x38f0"}, {"ret_rva": "0x107bb14", "src": "mem:rbp:0x38f0"}, {"ret_rva": "0x129c68a", "src": {"kind": "caller", "return_off": "0x1b8", "cases": [{"ret_rva": "0xfa1440", "src": "mem:rbp:0x32f0"}, {"ret_rva": "0xfb3d6b", "src": "mem:rbp:0x32f0"}, {"ret_rva": "0xfb4074", "src": "mem:rbp:0x32f0"}]}}, {"ret_rva": "0xfbe55b", "src": "stack:0x160"}]}` · team_chk `null`
- 제안 `jungle_stop_hp_41@0x1099a59`: rva 0x129d0b7 · src `{"kind": "caller", "return_off": "0x188", "cases": [{"ret_rva": "0x127c20b", "src": "mem:rbp:0x240"}, {"ret_rva": "0x127f30f", "src": "mem:rbp:0xe0"}, {"ret_rva": "0x127fe66", "src": "mem:rbp:0x38f0"}, {"ret_rva": "0x107b83a", "src": "mem:rbp:0x38f0"}, {"ret_rva": "0x107bb14", "src": "mem:rbp:0x38f0"}, {"ret_rva": "0x129c68a", "src": {"kind": "caller", "return_off": "0x1b8", "cases": [{"ret_rva": "0xfa1440", "src": "mem:rbp:0x32f0"}, {"ret_rva": "0xfb3d6b", "src": "mem:rbp:0x32f0"}, {"ret_rva": "0xfb4074", "src": "mem:rbp:0x32f0"}]}}, {"ret_rva": "0xfbe55b", "src": "stack:0x160"}]}` · team_chk `null`
- 제안 `jungle_stop_hp_41@0x1099a51`: rva 0x129d0b1 · src `{"kind": "caller", "return_off": "0x188", "cases": [{"ret_rva": "0x127c20b", "src": "mem:rbp:0x240"}, {"ret_rva": "0x127f30f", "src": "mem:rbp:0xe0"}, {"ret_rva": "0x127fe66", "src": "mem:rbp:0x38f0"}, {"ret_rva": "0x107b83a", "src": "mem:rbp:0x38f0"}, {"ret_rva": "0x107bb14", "src": "mem:rbp:0x38f0"}, {"ret_rva": "0x129c68a", "src": {"kind": "caller", "return_off": "0x1b8", "cases": [{"ret_rva": "0xfa1440", "src": "mem:rbp:0x32f0"}, {"ret_rva": "0xfb3d6b", "src": "mem:rbp:0x32f0"}, {"ret_rva": "0xfb4074", "src": "mem:rbp:0x32f0"}]}}, {"ret_rva": "0xfbe55b", "src": "stack:0x160"}]}` · team_chk `null`

### [16] 라인 배정 체력(%) (`lane_assign_hp`) — 라인·이동 · REG_RENAME

- lane_assign_hp_30@0xf6535e: REG_RENAME: Caller 콜사이트 0xf876ed → 0x12243aa 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 632, 696, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 616, 680, 128); caller 콜사이트 ±24 명령 다름
- lane_assign_hp_30@0xf6535e: REG_RENAME: Caller 콜사이트 0xf87737 → 0x12243f4 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 632, 696, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 616, 680, 128); caller 콜사이트 ±24 명령 다름
- lane_assign_hp_30@0xf6535e: REG_RENAME: Caller 콜사이트 0xf8777d → 0x122443a 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 632, 696, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 616, 680, 128); caller 콜사이트 ±24 명령 다름
- 제안 `lane_assign_hp_30@0xf6535e`: rva 0x11f177e · src `{"kind": "caller", "return_off": "0x28", "cases": [{"ret_rva": "0x12243aa", "src": {"kind": "cache_slot", "cache": "mem:r10:0x8", "team": "mem2:r10:0x10:0x0", "pos": "const:0"}}, {"ret_rva": "0x12243f4", "src": {"kind": "cache_slot", "cache": "mem:r10:0x8", "team": "mem2:r10:0x10:0x0", "pos": "const:2"}}, {"ret_rva": "0x122443a", "src": {"kind": "cache_slot", "cache": "mem:r10:0x8", "team": "mem2:r10:0x10:0x0", "pos": "const:3"}}, {"ret_rva": "0x125a581", "src": {"kind": "cache_slot", "cache": "mem:r10:0x8", "team": "mem2:r10:0x10:0x0", "pos": "reg:r14"}}, {"ret_rva": "0x125a617", "src": {"kind": "cache_slot", "cache": "mem:r10:0x8", "team": "mem2:r10:0x10:0x0", "pos": "reg:r12"}}]}` · team_chk `"mem2:r10:0x10:0x0"`

### [17] 라인 기회 — 건강 아군 최소(명) (`lane_opportunity_own_min`) — 라인·이동 · SITE_MISSING

- lane_opportunity_own_min_2@0x114efa4: SITE_MISSING: owner 0x114eb80→0x10615b0 안에서 창 대응 실패 (꼴 후보 0개 [])

### [18] 서폿 라인 미니언 처리 금지 (`support_minion_block`) — 라인·이동 · LOGIC_CHANGED

- support_minion_block_role_4@0x12cfb92: owner: Location 대응 없음 → repin 단독
- support_minion_block_role_4@0x12cfb92: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['lane_minion.rs:36:15'] · 생긴 행 ['ai_utils.rs:22:3'])
- support_minion_block_role_4@0x12cfb92: REG_RENAME: 주체 src rsi → rdi 재지정 제안 (근거 1표(rsi→rdi) · 정렬 안 된 근거 1)
- 제안 `support_minion_block_role_4@0x12cfb92`: rva 0xf804c2 · src `"reg:rdi"` · team_chk `null`

### [20] 로밍 최소 자기 체력(%) (`liner_roam_self_hp`) — (숨김) · SITE_MISSING

- liner_roam_self_hp_41@0xfc0ffc: SITE_MISSING: owner 0xfacb00→0xf9c330 안에서 창 대응 실패 (꼴 후보 9개 ['0xf9fdb7', '0xf9fde6', '0xf9fe11', '0xf9fe32', '0xf9fe51', '0xf9ff62', '0xf9ff88', '0xfa033e'])
- liner_roam_self_hp_41@0xfb3d45: COPIES: 정렬 실패 · 같은 꼴 후보 83개 ['0xf9c53c', '0xf9c577', '0xf9c5a3', '0xf9c5cb', '0xf9c5f3', '0xf9c720', '0xf9c84a', '0xf9c9aa'] (구 owner 안 205개)
- liner_roam_self_hp_41@0xfb3d45: REG_RENAME: 창 0번째 명령 레지스터 r14 → rax
- liner_roam_self_hp_41@0xfb3d45: REG_RENAME: 창 0번째 명령 레지스터 r14 → rax
- liner_roam_self_hp_41@0xfb3d45: REG_RENAME: 창 1번째 명령 인코딩 변화 `je 0xfb2c9a` → `je 0xf9ecd4` (창 재구성 필요)
- liner_roam_self_hp_41@0xfb3d45: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['handler.rs:483:10', 'handler.rs:776:26', 'handler.rs:922:60', 'handler.rs:1049:10', 'handler.rs:1156:14', 'handler.rs:1166:12'] · 생긴 행 ['ai_utils.rs:22:3', 'handler.rs:481:10', 'obs.rs:490:45', 'obs.rs:602:34', 'obs.rs:1038:31', 'obs.rs:1091:43'])
- liner_roam_self_hp_41@0xfb3d45: LOGIC_CHANGED: 창 안 분기 대상 0xfb2c9a → 신 0xf9ecd4 ≠ 기대 ? (대상 명령 정렬 안 됨)
- liner_roam_self_hp_41@0xfb3d45: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x33f8→0x2268 · rbp_off 128→128
- liner_roam_self_hp_41@0xfb3d45: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- liner_roam_self_hp_41@0xfb3d45: REG_RENAME: 주체 src 0x32f0 대응 근거 부족 — 사람 확인 (단0 지역 슬롯 슬롯 근거 1표뿐(꼴 정렬) +0x3370→+0x2198 후보 — 약한 근거, 사람 확인 (단0 rbp_off 0x80→0x80))
- liner_roam_self_hp_41@0xfb3d45: REG_RENAME: 주체 team_chk 0x3298 대응 근거 부족 — 사람 확인 (단0 지역 슬롯 슬롯 근거 없음 (단0 rbp_off 0x80→0x80))
- 제안 `liner_roam_self_hp_41@0xfb3d45`: rva 0xf9ecc3 · src `"mem:rbp:0x32f0"` · team_chk `"mem:rbp:0x3298"`

### [22] 로밍 팀 콜 확률(/1000) (`liner_roam_call_chance`) — (숨김) · SITE_MISSING

- liner_roam_call_chance_700@0xfc1e0b: SITE_MISSING: owner 0xfacb00→0xf9c330 안에서 창 대응 실패 (꼴 후보 107개 ['0xf9c3a8', '0xf9c425', '0xf9c54f', '0xf9c72f', '0xf9c7d6', '0xf9c818', '0xf9c9f0', '0xf9d00e'])

### [23] 위험 구역 비켜 걷기 여유 (`hazard_avoid_padding`) — 라인·이동 · REG_RENAME

- hazard_avoid_padding_6000@0x103f9aa: REG_RENAME: 주체 src.operation rsi → rdi 재지정 제안 (근거 2표(rsi→rdi) · 정렬 안 된 근거 2)
- hazard_avoid_padding_6000@0x103f9aa: REG_RENAME: 주체 src.entity r12 → rcx 재지정 제안 (근거 1표(r12→rcx) · 정렬 안 된 근거 2)
- 제안 `hazard_avoid_padding_6000@0x103f9aa`: rva 0x10763c9 · src `{"kind": "cache_player", "operation": "rdi", "entity": "rcx", "team_stack": "0xe0"}` · team_chk `"stack:0xe0"`

### [24] 교전 뒤 푸시 시작 최소 인원(명) (`push_sustain_min_healthy`) — 푸시·타워 · OWNER_MISSING

- push_sustain_min_healthy_3@0x1136539: OWNER_MISSING: owner 0x1133080 대응 없음 (Location LOC_GONE · repin NONE skel 후보0 / head후보 0 | midpin A:ALIGN_AMBIG 0.19/0.05)

### [25] 교전 뒤 푸시 시작 인원 여유(명) (`push_sustain_margin`) — 푸시·타워 · OWNER_MISSING

- push_sustain_margin_2@0x11364ff: OWNER_MISSING: owner 0x1133080 대응 없음 (Location LOC_GONE · repin NONE skel 후보0 / head후보 0 | midpin A:ALIGN_AMBIG 0.19/0.05)

### [26] 타워 아래 추격 내 체력(%) (`tower_chase_own_hp`) — 푸시·타워 · LOGIC_CHANGED

- tower_chase_own_hp_35@0x1227d4b: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['fight_model.rs:2225:21'] · 생긴 행 ['ai_utils.rs:22:3'])
- tower_chase_own_hp_35@0x1227d4b: REG_RENAME: 주체 src 0x40 → 0x38 재지정 제안 (단0 지역 슬롯 슬롯 4표 +0x40→+0x38 (소수표 [(64, 1)]))
- tower_chase_own_hp_35@0x1227d5e: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['fight_model.rs:2225:21'] · 생긴 행 ['ai_utils.rs:22:3'])
- tower_chase_own_hp_35@0x1227d5e: REG_RENAME: 주체 src 0x40 → 0x38 재지정 제안 (단0 지역 슬롯 슬롯 4표 +0x40→+0x38 (소수표 [(64, 1)]))
- tower_chase_own_hp_35@0x1227d6f: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['fight_model.rs:2225:21'] · 생긴 행 ['ai_utils.rs:22:3'])
- tower_chase_own_hp_35@0x1227d6f: REG_RENAME: 주체 src 0x40 → 0x38 재지정 제안 (단0 지역 슬롯 슬롯 4표 +0x40→+0x38 (소수표 [(64, 1)]))
- 제안 `tower_chase_own_hp_35@0x1227d4b`: rva 0x105785f · src `"stack:0x38"` · team_chk `null`
- 제안 `tower_chase_own_hp_35@0x1227d5e`: rva 0x1057872 · src `"stack:0x38"` · team_chk `null`
- 제안 `tower_chase_own_hp_35@0x1227d6f`: rva 0x1057883 · src `"stack:0x38"` · team_chk `null`

### [27] 기지 방어 출동 기준 적 미니언 수 (`base_defense_min_enemies`) — 기지 방어 · SITE_MISSING

- base_defense_min_enemies_6@0x1013f1c: 참고: repin MID_OWNER_HEAD_UNIQUE → 0x1059bfc ≠ 정렬 0x1059b8c (repin 은 동일 오프셋 가정일 수 있음)
- base_defense_min_enemies_6@0x1013f1c: COPIES: 같은 꼴 사본 1→2개 (신 ['0x1059b8c', '0x1059c3c'])
- base_defense_min_enemies_6@0x1013f1c: COPIES: 값 조각 사본 1→2개 (구 `cmp rdi, 6` · 신 `cmp rdi, 5` 위치 ['0x1059b8c', '0x1059c3c']) — 갈라진 사본마다 지점 추가/삭제 판단
- base_defense_min_enemies_6@0x1013f1c: 참고: 정렬 위치의 값 조각이 구와 다른데(꼴·즉치·필드), 구 조각 `cmp rdi, 6` 와 같은 명령이 신 owner ['0x1059cec'] 에 있음 — 정렬이 다른 사본을 짚었을 수 있다(VALUE_CHANGED 면 기본값 변경으로 단정하기 전에 확인)
- base_defense_min_enemies_6@0x1013f1c: VALUE_CHANGED: 창 0번째 명령 즉치 0x6 → 0x5
- base_defense_min_enemies_6@0x1013f1c: LOGIC_CHANGED: 창 1번째 명령 꼴 변화 `jae 0x10140b2` → `ja 0x1059cf2`
- base_defense_min_enemies_6@0x1013f1c: LOGIC_CHANGED: 소비 명령 변화 `jae 0x10140b2` → `ja 0x1059cf2` (flags→flags)
- base_defense_min_enemies_6@0x1013f1c: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['defense_nexus.rs:856:50'] · 생긴 행 ['defense_nexus.rs:889:50'])
- base_defense_min_enemies_6@0x1013f1c: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x138→0x128 · rbp_off 128→128
- base_defense_min_enemies_6@0x1013f1c: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- base_defense_min_enemies_6@0x1013f1c: REG_RENAME: 주체 src.return_off 0x178 → 0x168 재지정 제안 (단0 frame 0x178→0x168 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'])
- base_defense_min_enemies_6@0x1013f1c: REG_RENAME: Caller 콜사이트 0xfcaccd → 0xfa8eb4 변화 — caller 콜사이트 ±24 명령 다름
- base_defense_min_enemies_6@0x1013f1c: REG_RENAME: 주체 src.cases[0].src 0x148 → 0x138 재지정 제안 (단0 저장 rsi ← 단1 근거 3표(rsi→rsi))
- base_defense_min_enemies_6@0x1013f1c: REG_RENAME: Caller 콜사이트 0xfd9923 → 0xfb8adc 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 3224, 3288, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 3256, 3320, 128); caller 콜사이트 ±24 명령 다름
- base_defense_min_enemies_6@0x1013f1c: REG_RENAME: 주체 src.cases[1].src 0x170 → 0x160 재지정 제안 (단0 저장 rbp ← 단1 근거 1표(rbp→rbp) · 정렬 안 된 근거 3)
- base_defense_min_enemies_6@0x1013f1c: REG_RENAME: Caller 콜사이트 0xfe0c2f → 0xfbebaa 변화 — caller 콜사이트 ±24 명령 다름
- base_defense_min_enemies_6@0x1013f1c: REG_RENAME: 주체 src.cases[2].src 0x150 → 0x140 재지정 제안 (단0 저장 r12 ← 단1 근거 3표(r12→r12))
- base_defense_min_enemies_6@0x1013f1c: REG_RENAME: Caller 콜사이트 0xfe22eb → 0xfc036b 변화 — caller 프레임 (('r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'), 1352, 1416, None) → (('r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 1344, 1400, None); caller 콜사이트 ±24 명령 다름
- base_defense_min_enemies_6@0x1013f1c: REG_RENAME: 주체 src.cases[3].src 0x150 → 0x140 재지정 제안 (단0 저장 r12 ← 단1 근거 3표(r12→r12))
- base_defense_min_enemies_6@0x1013f1c: REG_RENAME: Caller 콜사이트 0x109a691 → 0x10668a1 변화 — caller 콜사이트 ±24 명령 다름
- base_defense_min_enemies_6@0x1013f1c: REG_RENAME: 주체 src.cases[4].src 0x158 → 0x148 재지정 제안 (단0 저장 r13 ← 단1 근거 1표(r13→r13))
- base_defense_min_enemies_6@0x1013f1c: REG_RENAME: Caller 콜사이트 0x1125ad8 → 0x1209f5a 변화 — call 정렬 실패 · 같은 꼴 후보 7 → 호출 대상 0x10594b0 로 거르면 1 → 유일 후보 채택 · caller 프레임 (('r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'), 1432, 1496, None) → (('r15', 'r14', 'r12', 'rsi', 'rdi', 'rbx'), 1352, 1400, None); caller 콜사이트 ±24 명령 다름
- base_defense_min_enemies_6@0x1013f1c: REG_RENAME: 주체 src.cases[5].src 0x170 → 0x130 재지정 제안 (단0 저장 rbp ← 단1 근거 1표(rbp→rdi) · 정렬 안 된 근거 3)
- base_defense_min_enemies_6@0x1013f1c: SITE_MISSING: Caller 반환 콜사이트 0x11263d4 소실 — call 정렬 실패 · 같은 꼴 후보 7 → 호출 대상 0x10594b0 로 거르면 0
- … 외 62건 (review_queue.json)
- 제안 `base_defense_min_enemies_6@0x1013f1c`: rva 0x1059b8c · src `{"kind": "caller", "return_off": "0x168", "cases": [{"ret_rva": "0xfa8eb4", "src": "stack:0x138"}, {"ret_rva": "0xfb8adc", "src": "stackmem:0x160:0xbe0"}, {"ret_rva": "0xfbebaa", "src": "stack:0x140"}, {"ret_rva": "0xfc036b", "src": "stack:0x140"}, {"ret_rva": "0x10668a1", "src": "stack:0x148"}, {"ret_rva": "0x1209f5a", "src": "stack:0x130"}, {"ret_rva": "0x11263d4", "src": "stack:0x138"}, {"ret_rva": "0x113378f", "src": "stack:0x148"}, {"ret_rva": "0x1217ae0", "src": "stack:0x130"}]}` · team_chk `"stack:0xf0"`
- 제안 `base_defense_min_enemies_6@0x1013fdc`: rva 0x1059c3c · src `{"kind": "caller", "return_off": "0x168", "cases": [{"ret_rva": "0xfa8eb4", "src": "stack:0x138"}, {"ret_rva": "0xfb8adc", "src": "stackmem:0x160:0xbe0"}, {"ret_rva": "0xfbebaa", "src": "stack:0x140"}, {"ret_rva": "0xfc036b", "src": "stack:0x140"}, {"ret_rva": "0x10668a1", "src": "stack:0x148"}, {"ret_rva": "0x1209f5a", "src": "stack:0x130"}, {"ret_rva": "0x11263d4", "src": "stack:0x138"}, {"ret_rva": "0x113378f", "src": "stack:0x148"}, {"ret_rva": "0x1217ae0", "src": "stack:0x130"}]}` · team_chk `"stack:0xf0"`
- 제안 `base_defense_min_enemies_6@0x10140ac`: rva 0x1059cec · src `{"kind": "caller", "return_off": "0x168", "cases": [{"ret_rva": "0xfa8eb4", "src": "stack:0x138"}, {"ret_rva": "0xfb8adc", "src": "stackmem:0x160:0xbe0"}, {"ret_rva": "0xfbebaa", "src": "stack:0x140"}, {"ret_rva": "0xfc036b", "src": "stack:0x140"}, {"ret_rva": "0x10668a1", "src": "stack:0x148"}, {"ret_rva": "0x1209f5a", "src": "stack:0x130"}, {"ret_rva": "0x11263d4", "src": "stack:0x138"}, {"ret_rva": "0x113378f", "src": "stack:0x148"}, {"ret_rva": "0x1217ae0", "src": "stack:0x130"}]}` · team_chk `"stack:0xf0"`

### [28] 기지 방어 중 후퇴 체력(%) (`base_defense_hold_retreat_hp`) — 기지 방어 · LOGIC_CHANGED

- base_defense_hold_retreat_hp_45@0x11f0fdd: REG_RENAME: 창 0번째 명령 레지스터 r13 → r14
- base_defense_hold_retreat_hp_45@0x11f0fdd: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['defense_nexus.rs:30:8', 'defense_nexus.rs:96:95', 'defense_nexus.rs:134:95', 'defense_nexus.rs:228:19', 'defense_nexus.rs:228:97'] · 생긴 행 ['ai_utils.rs:22:3', 'defense_nexus.rs:96:43', 'defense_nexus.rs:124:43', 'defense_nexus.rs:218:45'])
- base_defense_hold_retreat_hp_45@0x11f0fdd: LOGIC_CHANGED: 창 안 분기 대상 0x11f1411 → 신 0x110e4b7 ≠ 기대 ? (대상 명령 정렬 안 됨)
- base_defense_hold_retreat_hp_45@0x11f0fdd: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x2e8→0x2c8 · rbp_off 128→128
- base_defense_hold_retreat_hp_45@0x11f0fdd: REG_RENAME: 주체 src 0x2d0 → 0x2b0 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- base_defense_hold_retreat_hp_45@0x11f0fdd: REG_RENAME: 주체 team_chk 0x250 → 0x200 재지정 제안 (단0 지역 슬롯 슬롯 5표 +0x2d0→+0x280 (단0 rbp_off 0x80→0x80))
- 제안 `base_defense_hold_retreat_hp_45@0x11f0fdd`: rva 0x110e277 · src `"mem:rbp:0x2b0"` · team_chk `"mem:rbp:0x200"`

### [29] 넥서스 위험 체력(%) (`base_defense_hold_nexus_hp`) — 기지 방어 · LOGIC_CHANGED

- base_defense_hold_nexus_hp_50@0x11f0fa2: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['defense_nexus.rs:30:8', 'defense_nexus.rs:96:95', 'defense_nexus.rs:134:95', 'defense_nexus.rs:228:19', 'defense_nexus.rs:228:97'] · 생긴 행 ['ai_utils.rs:22:3', 'defense_nexus.rs:96:43', 'defense_nexus.rs:124:43', 'defense_nexus.rs:218:45'])
- base_defense_hold_nexus_hp_50@0x11f0fa2: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x2e8→0x2c8 · rbp_off 128→128
- base_defense_hold_nexus_hp_50@0x11f0fa2: REG_RENAME: 주체 src 0x2d0 → 0x2b0 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- base_defense_hold_nexus_hp_50@0x11f0fa2: REG_RENAME: 주체 team_chk 0x250 → 0x200 재지정 제안 (단0 지역 슬롯 슬롯 5표 +0x2d0→+0x280 (단0 rbp_off 0x80→0x80))
- base_defense_hold_nexus_hp_50@0x11f0fc7: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['defense_nexus.rs:30:8', 'defense_nexus.rs:96:95', 'defense_nexus.rs:134:95', 'defense_nexus.rs:228:19', 'defense_nexus.rs:228:97'] · 생긴 행 ['ai_utils.rs:22:3', 'defense_nexus.rs:96:43', 'defense_nexus.rs:124:43', 'defense_nexus.rs:218:45'])
- base_defense_hold_nexus_hp_50@0x11f0fc7: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x2e8→0x2c8 · rbp_off 128→128
- base_defense_hold_nexus_hp_50@0x11f0fc7: REG_RENAME: 주체 src 0x2d0 → 0x2b0 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- base_defense_hold_nexus_hp_50@0x11f0fc7: REG_RENAME: 주체 team_chk 0x250 → 0x200 재지정 제안 (단0 지역 슬롯 슬롯 5표 +0x2d0→+0x280 (단0 rbp_off 0x80→0x80))
- 제안 `base_defense_hold_nexus_hp_50@0x11f0fa2`: rva 0x110e23c · src `"mem:rbp:0x2b0"` · team_chk `"mem:rbp:0x200"`
- 제안 `base_defense_hold_nexus_hp_50@0x11f0fc7`: rva 0x110e261 · src `"mem:rbp:0x2b0"` · team_chk `"mem:rbp:0x200"`

### [30] 기지 방어 미니언 피해율 문턱(%) (`base_defense_hold_dmg_ratio`) — 기지 방어 · LOGIC_CHANGED

- base_defense_hold_dmg_ratio_49@0x11f0f16: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['defense_nexus.rs:30:8', 'defense_nexus.rs:96:95', 'defense_nexus.rs:134:95', 'defense_nexus.rs:228:19', 'defense_nexus.rs:228:97'] · 생긴 행 ['ai_utils.rs:22:3', 'defense_nexus.rs:96:43', 'defense_nexus.rs:124:43', 'defense_nexus.rs:218:45'])
- base_defense_hold_dmg_ratio_49@0x11f0f16: LOGIC_CHANGED: 창 안 분기 대상 0x11f0f62 → 신 0x110e203 ≠ 기대 ? (대상 명령 정렬 안 됨)
- base_defense_hold_dmg_ratio_49@0x11f0f16: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x2e8→0x2c8 · rbp_off 128→128
- base_defense_hold_dmg_ratio_49@0x11f0f16: REG_RENAME: 주체 src 0x2d0 → 0x2b0 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- base_defense_hold_dmg_ratio_49@0x11f0f16: REG_RENAME: 주체 team_chk 0x250 → 0x200 재지정 제안 (단0 지역 슬롯 슬롯 5표 +0x2d0→+0x280 (단0 rbp_off 0x80→0x80))
- 제안 `base_defense_hold_dmg_ratio_49@0x11f0f16`: rva 0x110e1be · src `"mem:rbp:0x2b0"` · team_chk `"mem:rbp:0x200"`

### [32] 갱 콜 수락 난수 (`gank_call_rng`) — (숨김) · LOGIC_CHANGED

- extra_c001@0xfe4045: 참고: repin MID_OWNER_CG_NONE → 0xfc2095 ≠ 정렬 0xfc2134 (repin 은 동일 오프셋 가정일 수 있음)
- extra_c001@0xfe4045: LOGIC_CHANGED: 소비 분기 `jl 0xfe41d7` 대상 0xfe41d7 → 신 0xfc2048 ≠ 기대 ? (대상 명령 정렬 안 됨)
- extra_c001@0xfe4045: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['signal.rs:239:23', 'signal.rs:244:77', 'signal.rs:259:22', 'signal.rs:274:28'] · 생긴 행 ['ai_utils.rs:22:3', 'signal.rs:264:14', 'signal.rs:269:16'])
- extra_c001@0xfe4045: REG_RENAME: owner 프레임 변화 pushes ['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx']→['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'] · sub 0x588→0x598 · rbp_off None→None
- extra_c001@0xfe4045: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_c001@0xfe4045: REG_RENAME: 주체 src r12 대응 근거 부족 — 사람 확인 (신 rcx 가 창 전 0xfc2089 에서 재정의 `mov rcx, qword ptr [rsp + 0x48]`)
- 제안 `extra_c001@0xfe4045`: rva 0xfc2134 · src `"reg:r12"` · team_chk `null`

### [33] 픽오프 저체력 기준(%) (`pickoff_hp_bands`) — (숨김) · OWNER_MISSING

- extra_c002@0x1138127: OWNER_MISSING: owner 0x1133080 대응 없음 (Location LOC_GONE · repin NONE skel 후보0 / head후보 0 | midpin A:ALIGN_AMBIG 0.19/0.05)
- extra_c002@0x1138133: OWNER_MISSING: owner 0x1133080 대응 없음 (Location LOC_GONE · repin NONE skel 후보0 / head후보 0 | midpin A:ALIGN_AMBIG 0.19/0.05)

### [34] 추격 중 포탑에 맞았을 때 후퇴 체력(%) (`structure_retreat_keep_hp`) — (숨김) · LOGIC_CHANGED

- extra_c003@0x11b3e52: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['trace.rs:229:19', 'trace.rs:229:97', 'trace.rs:233:60'] · 생긴 행 ['ai_utils.rs:22:3', 'trace.rs:213:43', 'trace.rs:217:58'])
- extra_c003@0x11b3e52: LOGIC_CHANGED: 창 안 분기 대상 0x11b3a57 → 신 0x10b2e9e ≠ 기대 ? (대상 명령 정렬 안 됨)
- extra_c003@0x11b3e52: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0xc08→0xba8 · rbp_off 128→128
- extra_c003@0x11b3e52: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_c003@0x11b3e52: REG_RENAME: 주체 src 0xbf0 → 0xb90 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- extra_c003@0x11b3e52: REG_RENAME: 주체 team_chk 0xb50 → 0xae0 재지정 제안 (단0 지역 슬롯 슬롯 3표 +0xbd0→+0xb60 (소수표 [(2944, 1)]) (단0 rbp_off 0x80→0x80))
- 제안 `extra_c003@0x11b3e52`: rva 0x10b32b7 · src `"mem:rbp:0xb90"` · team_chk `"mem:rbp:0xae0"`

### [35] 갱 도착 전 라인 선공 (`pre_gank_engage_profile`) — (숨김) · SITE_MISSING

- extra_c004@0xfd4fec: 참고: repin MID_OWNER_HEAD_UNIQUE → 0xfb2c4c ≠ 정렬 0xfb2c36 (repin 은 동일 오프셋 가정일 수 있음)
- extra_c004@0xfd4fec: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['engage.rs:274:99'] · 생긴 행 ['engage.rs:278:47'])
- extra_c004@0xfd4fec: SITE_MISSING: Caller 반환 콜사이트 0xfde1a5 소실 — call 정렬 실패 · 같은 꼴 후보 217 → 호출 대상 0xfb29c0 로 거르면 2
- extra_c004@0xfd4fec: REG_RENAME: 주체 src.cases[0].src 0x40 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- extra_c004@0xfd4fec: SITE_MISSING: Caller 반환 콜사이트 0xfde1a5 소실 — call 정렬 실패 · 같은 꼴 후보 217 → 호출 대상 0xfb29c0 로 거르면 2
- extra_c004@0xfd4fec: REG_RENAME: 주체 team_chk.cases[0].src 0x40 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- extra_c004@0xfd50b4: 참고: repin MID_OWNER_HEAD_UNIQUE → 0xfb2d14 ≠ 정렬 0xfb2d05 (repin 은 동일 오프셋 가정일 수 있음)
- extra_c004@0xfd50b4: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['engage.rs:274:99'] · 생긴 행 ['engage.rs:278:47'])
- extra_c004@0xfd50b4: SITE_MISSING: Caller 반환 콜사이트 0xfde1a5 소실 — call 정렬 실패 · 같은 꼴 후보 217 → 호출 대상 0xfb29c0 로 거르면 2
- extra_c004@0xfd50b4: REG_RENAME: 주체 src.cases[0].src 0x40 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- extra_c004@0xfd50b4: SITE_MISSING: Caller 반환 콜사이트 0xfde1a5 소실 — call 정렬 실패 · 같은 꼴 후보 217 → 호출 대상 0xfb29c0 로 거르면 2
- extra_c004@0xfd50b4: REG_RENAME: 주체 team_chk.cases[0].src 0x40 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- extra_c004@0xfd5178: 참고: repin MID_OWNER_HEAD_UNIQUE → 0xfb2dd8 ≠ 정렬 0xfb2dc8 (repin 은 동일 오프셋 가정일 수 있음)
- extra_c004@0xfd5178: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['engage.rs:274:99'] · 생긴 행 ['engage.rs:278:47'])
- extra_c004@0xfd5178: SITE_MISSING: Caller 반환 콜사이트 0xfde1a5 소실 — call 정렬 실패 · 같은 꼴 후보 217 → 호출 대상 0xfb29c0 로 거르면 2
- extra_c004@0xfd5178: REG_RENAME: 주체 src.cases[0].src 0x40 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- extra_c004@0xfd5178: SITE_MISSING: Caller 반환 콜사이트 0xfde1a5 소실 — call 정렬 실패 · 같은 꼴 후보 217 → 호출 대상 0xfb29c0 로 거르면 2
- extra_c004@0xfd5178: REG_RENAME: 주체 team_chk.cases[0].src 0x40 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- extra_c004@0xfd523c: 참고: repin MID_OWNER_HEAD_UNIQUE → 0xfb2e9c ≠ 정렬 0xfb2e8b (repin 은 동일 오프셋 가정일 수 있음)
- extra_c004@0xfd523c: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['engage.rs:274:99'] · 생긴 행 ['engage.rs:278:47'])
- extra_c004@0xfd523c: SITE_MISSING: Caller 반환 콜사이트 0xfde1a5 소실 — call 정렬 실패 · 같은 꼴 후보 217 → 호출 대상 0xfb29c0 로 거르면 2
- extra_c004@0xfd523c: REG_RENAME: 주체 src.cases[0].src 0x40 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- extra_c004@0xfd523c: SITE_MISSING: Caller 반환 콜사이트 0xfde1a5 소실 — call 정렬 실패 · 같은 꼴 후보 217 → 호출 대상 0xfb29c0 로 거르면 2
- extra_c004@0xfd523c: REG_RENAME: 주체 team_chk.cases[0].src 0x40 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- … 외 11건 (review_queue.json)
- 제안 `extra_c004@0xfd4fec`: rva 0xfb2c36 · src `{"kind": "caller", "return_off": "0x78", "cases": [{"ret_rva": "0xfde1a5", "src": "stackmem:0x40:0xbe0"}]}` · team_chk `{"kind": "caller", "return_off": "0x78", "cases": [{"ret_rva": "0xfde1a5", "src": "stackmem:0x40:0xbb8"}]}`
- 제안 `extra_c004@0xfd50b4`: rva 0xfb2d05 · src `{"kind": "caller", "return_off": "0x78", "cases": [{"ret_rva": "0xfde1a5", "src": "stackmem:0x40:0xbe0"}]}` · team_chk `{"kind": "caller", "return_off": "0x78", "cases": [{"ret_rva": "0xfde1a5", "src": "stackmem:0x40:0xbb8"}]}`
- 제안 `extra_c004@0xfd5178`: rva 0xfb2dc8 · src `{"kind": "caller", "return_off": "0x78", "cases": [{"ret_rva": "0xfde1a5", "src": "stackmem:0x40:0xbe0"}]}` · team_chk `{"kind": "caller", "return_off": "0x78", "cases": [{"ret_rva": "0xfde1a5", "src": "stackmem:0x40:0xbb8"}]}`
- 제안 `extra_c004@0xfd523c`: rva 0xfb2e8b · src `{"kind": "caller", "return_off": "0x78", "cases": [{"ret_rva": "0xfde1a5", "src": "stackmem:0x40:0xbe0"}]}` · team_chk `{"kind": "caller", "return_off": "0x78", "cases": [{"ret_rva": "0xfde1a5", "src": "stackmem:0x40:0xbb8"}]}`
- 제안 `extra_c004@0xfd52fc`: rva 0xfb2f4a · src `{"kind": "caller", "return_off": "0x78", "cases": [{"ret_rva": "0xfde1a5", "src": "stackmem:0x40:0xbe0"}]}` · team_chk `{"kind": "caller", "return_off": "0x78", "cases": [{"ret_rva": "0xfde1a5", "src": "stackmem:0x40:0xbb8"}]}`
- 제안 `extra_c004@0xfd4ecd`: rva 0xfb2b30 · src `{"kind": "caller", "return_off": "0x78", "cases": [{"ret_rva": "0xfde1a5", "src": "stackmem:0x40:0xbe0"}]}` · team_chk `{"kind": "caller", "return_off": "0x78", "cases": [{"ret_rva": "0xfde1a5", "src": "stackmem:0x40:0xbb8"}]}`

### [36] 정글 갱 이동 기한 (`gank_travel_deadline`) — (숨김) · LOGIC_CHANGED

- extra_c005@0x1077c1f: 참고: repin MID_OWNER_HEAD_UNIQUE → 0x127cfdf ≠ 정렬 0x127cfac (repin 은 동일 오프셋 가정일 수 있음)
- extra_c005@0x1077c1f: REG_RENAME: 창 1번째 명령 구조체 필드 변위 0x390 → 0x258
- extra_c005@0x1077c1f: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['passive_jungle.rs:727:17'] · 생긴 행 ['ai_utils.rs:22:3'])
- extra_c005@0x1077c1f: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_c005@0x1077c1f: REG_RENAME: 주체 team_chk 0x1a8 → 0x1b0 재지정 제안 (단0 지역 슬롯 슬롯 12표 +0x228→+0x230 (소수표 [(712, 1)]) (단0 rbp_off 0x80→0x80))
- 제안 `extra_c005@0x1077c1f`: rva 0x127cfac · src `"mem:rbp:0x240"` · team_chk `"mem:rbp:0x1b0"`

### [37] 교전 콜 응답 시간 (`battle_call_response_seconds`) — (숨김) · SITE_MISSING

- extra_c006@0xfe31b4: REG_RENAME: 창 0번째 명령 레지스터 rdx → rcx
- extra_c006@0xfe31b4: REG_RENAME: 창 1번째 명령 레지스터 rdx → rcx
- extra_c006@0xfe31b4: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['signal.rs:125:29', 'signal.rs:127:28', 'signal.rs:181:22', 'simulation.rs:1970:5'] · 생긴 행 ['signal.rs:91:21', 'signal.rs:93:14'])
- extra_c006@0xfe31b4: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0xbe8→0xbc8 · rbp_off 128→128
- extra_c006@0xfe31b4: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_c006@0xfe31b4: REG_RENAME: 주체 src.return_off 0xc28 → 0xc08 재지정 제안 (단0 frame 0xc28→0xc08 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'])
- extra_c006@0xfe31b4: REG_RENAME: Caller 콜사이트 0xfe1cdf → 0xfbf859 변화 — call 정렬 실패 · 같은 꼴 후보 20 → 호출 대상 0xfc0c90 로 거르면 1 → 유일 후보 채택 · caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 728, 792, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 744, 808, 128); caller 콜사이트 ±24 명령 다름
- extra_c006@0xfe31b4: REG_RENAME: 주체 src.cases[0].src 0xc20 → 0xc00 재지정 제안 (단0 저장 rbp ← 단1 근거 1표(rbp→rbp) · 정렬 안 된 근거 3)
- extra_c006@0xfe31b4: dynamic 재생성 실패: ValueError('unsupported lea')
- extra_c006@0xfe31b4: REG_RENAME: dynamic_hex 는 손으로 만든 형식 — 신 조각 `lea rcx, [rcx + rcx*4]` 에 맞춰 재작성 필요
- extra_c006@0xfe33ab: COPIES: 정렬 실패 · 같은 꼴 후보 2개 ['0xfc123b', '0xfc14fd'] (구 owner 안 2개)
- extra_c006@0xfe33ab: REG_RENAME: 창 1번째 명령 레지스터 r8 → r12
- extra_c006@0xfe33ab: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['signal.rs:125:29', 'signal.rs:127:28', 'signal.rs:181:22', 'simulation.rs:1970:5'] · 생긴 행 ['signal.rs:91:21', 'signal.rs:93:14'])
- extra_c006@0xfe33ab: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0xbe8→0xbc8 · rbp_off 128→128
- extra_c006@0xfe33ab: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_c006@0xfe33ab: REG_RENAME: 주체 src r13 대응 근거 부족 — 사람 확인 (근거 명령 대응 없음(정의 0xfe3127 `mov r13, r12`))
- extra_c006@0xfe3532: SITE_MISSING: owner 0xfe2c10→0xfc0c90 안에서 창 대응 실패 (꼴 후보 0개 []) · 참고: 값 조각 `lea rdi, [rax + rax*4]` 와 같은 꼴·즉치 위치 8개 ['0xfc0e60', '0xfc0f09', '0xfc0f57', '0xfc123b', '0xfc14fd', '0xfc15f9', '0xfc1adc', '0xfc1b86'] — 창이 갈라졌거나 명령이 끼었을 수 있음
- 제안 `extra_c006@0xfe31b4`: rva 0xfc123b · src `{"kind": "caller", "return_off": "0xc08", "cases": [{"ret_rva": "0xfbf859", "src": "stackmem:0xc00:0x180"}]}` · team_chk `null`
- 제안 `extra_c006@0xfe33ab`: rva 0xfc14fd · src `"reg:r13"` · team_chk `null`

### [38] 오브젝트 전력 보완값 (`objective_power_allowance`) — (숨김) · SITE_MISSING

- extra_c007@0x1121f59: SITE_MISSING: owner 0x1121b30→0x12956d0 안에서 창 대응 실패 (꼴 후보 14개 ['0x129570e', '0x12958ae', '0x1295907', '0x129597e', '0x12959c7', '0x12959e0', '0x12959fb', '0x1295a16'])

### [39] 같은 라인 갱 재시도 (`same_lane_gank_retry_seconds`) — (숨김) · LOGIC_CHANGED

- extra_c008@0xfb3922: COPIES: 정렬 실패 · 같은 꼴 후보 2개 ['0xf9f51e', '0xf9f7d7'] (구 owner 안 6개)
- extra_c008@0xfb3922: REG_RENAME: 창 0번째 명령 레지스터 rax → rdx
- extra_c008@0xfb3922: REG_RENAME: 창 0번째 명령 레지스터 rax/rax → rcx/rcx
- extra_c008@0xfb3922: REG_RENAME: 창 1번째 명령 레지스터 rcx → r14
- extra_c008@0xfb3922: REG_RENAME: 창 1번째 명령 레지스터 rax → rdx
- extra_c008@0xfb3922: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['handler.rs:483:10', 'handler.rs:776:26', 'handler.rs:922:60', 'handler.rs:1049:10', 'handler.rs:1156:14', 'handler.rs:1166:12'] · 생긴 행 ['ai_utils.rs:22:3', 'handler.rs:481:10', 'obs.rs:490:45', 'obs.rs:602:34', 'obs.rs:1038:31', 'obs.rs:1091:43'])
- extra_c008@0xfb3922: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x33f8→0x2268 · rbp_off 128→128
- extra_c008@0xfb3922: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_c008@0xfb3922: REG_RENAME: 주체 src 0x32f0 대응 근거 부족 — 사람 확인 (단0 지역 슬롯 슬롯 근거 1표뿐(꼴 정렬) +0x3370→+0x22d0 후보 — 약한 근거, 사람 확인 (단0 rbp_off 0x80→0x80))
- extra_c008@0xfb3922: REG_RENAME: 주체 team_chk 0x3298 대응 근거 부족 — 사람 확인 (단0 지역 슬롯 슬롯 근거 없음 (단0 rbp_off 0x80→0x80))
- extra_c008@0xfb3922: dynamic 재생성 실패: ValueError('unsupported lea')
- extra_c008@0xfb3922: REG_RENAME: dynamic_hex 는 손으로 만든 형식 — 신 조각 `lea rdx, [rcx + rcx*4]` 에 맞춰 재작성 필요
- 제안 `extra_c008@0xfb3922`: rva 0xf9f51e · src `"mem:rbp:0x32f0"` · team_chk `"mem:rbp:0x3298"`

### [40] 추격 속도비 기준(10분율) (`chase_speed_ratio`) — (숨김) · OWNER_MISSING

- extra_c010@0xf292c5: OWNER_MISSING: owner 0xf267f0 대응 없음 (Location LOC_GONE · repin NONE skel 후보0 / head후보 0 | midpin A:ALIGN_AMBIG 0.12/0.08)
- extra_c010@0x1148b94: OWNER_MISSING: owner 0x1146060 대응 없음 (Location LOC_GONE · repin NONE skel 후보0 / head후보 0 | midpin A:ALIGN_AMBIG 0.23/0.07)

### [42] 처치 가산점 상한 (`kill_bonus_cap`) — 전투·생존 · REG_RENAME

- extra_c013@0xf78b4a: REG_RENAME: 주체 src 0x530 → 0x520 재지정 제안 (단0 지역 슬롯 슬롯 8표 +0x5b0→+0x5a0 (소수표 [(1448, 1)]) (단0 rbp_off 0x80→0x80))
- extra_c013@0xf78bf1: 참고: repin MID_OWNER_HEAD_UNIQUE → 0x11c49b1 ≠ 정렬 0x11c49a1 (repin 은 동일 오프셋 가정일 수 있음)
- extra_c013@0xf78bf1: REG_RENAME: 주체 src 0x530 → 0x520 재지정 제안 (단0 지역 슬롯 슬롯 8표 +0x5b0→+0x5a0 (소수표 [(1448, 1)]) (단0 rbp_off 0x80→0x80))
- extra_c013@0xf78c0a: 참고: repin MID_OWNER_HEAD_UNIQUE → 0x11c49ca ≠ 정렬 0x11c49ba (repin 은 동일 오프셋 가정일 수 있음)
- extra_c013@0xf78c0a: REG_RENAME: 주체 src 0x530 → 0x520 재지정 제안 (단0 지역 슬롯 슬롯 8표 +0x5b0→+0x5a0 (소수표 [(1448, 1)]) (단0 rbp_off 0x80→0x80))
- extra_c013@0xf78cd3: 참고: repin MID_OWNER_HEAD_UNIQUE → 0x11c4a93 ≠ 정렬 0x11c4a89 (repin 은 동일 오프셋 가정일 수 있음)
- extra_c013@0xf78cd3: REG_RENAME: 주체 src 0x530 → 0x520 재지정 제안 (단0 지역 슬롯 슬롯 8표 +0x5b0→+0x5a0 (소수표 [(1448, 1)]) (단0 rbp_off 0x80→0x80))
- extra_c013@0xf78db2: REG_RENAME: 주체 src 0x530 → 0x520 재지정 제안 (단0 지역 슬롯 슬롯 8표 +0x5b0→+0x5a0 (소수표 [(1448, 1)]) (단0 rbp_off 0x80→0x80))
- extra_c013@0xf78e6c: 참고: repin MID_OWNER_HEAD_UNIQUE → 0x11c4c2c ≠ 정렬 0x11c4c22 (repin 은 동일 오프셋 가정일 수 있음)
- extra_c013@0xf78e6c: REG_RENAME: 주체 src 0x530 → 0x520 재지정 제안 (단0 지역 슬롯 슬롯 8표 +0x5b0→+0x5a0 (소수표 [(1448, 1)]) (단0 rbp_off 0x80→0x80))
- 제안 `extra_c013@0xf78b4a`: rva 0x11c48f4 · src `"mem:rbp:0x520"` · team_chk `null`
- 제안 `extra_c013@0xf78bf1`: rva 0x11c49a1 · src `"mem:rbp:0x520"` · team_chk `null`
- 제안 `extra_c013@0xf78c0a`: rva 0x11c49ba · src `"mem:rbp:0x520"` · team_chk `null`
- 제안 `extra_c013@0xf78cd3`: rva 0x11c4a89 · src `"mem:rbp:0x520"` · team_chk `null`
- 제안 `extra_c013@0xf78db2`: rva 0x11c4b62 · src `"mem:rbp:0x520"` · team_chk `null`
- 제안 `extra_c013@0xf78e6c`: rva 0x11c4c22 · src `"mem:rbp:0x520"` · team_chk `null`

### [43] 아군 간격 반경 (`ally_spacing_radius`) — (숨김) · SITE_MISSING

- extra_c014@0xfa020b: SITE_MISSING: owner 0xf9fbe0→0x11d4f30 안에서 창 대응 실패 (꼴 후보 8개 ['0x11d5085', '0x11d50a9', '0x11d5180', '0x11d51aa', '0x11d5417', '0x11d54d5', '0x11d55df', '0x11d5651'])
- extra_c014@0xfa022b: SITE_MISSING: owner 0xf9fbe0→0x11d4f30 안에서 창 대응 실패 (꼴 후보 8개 ['0x11d5085', '0x11d50a9', '0x11d5180', '0x11d51aa', '0x11d5417', '0x11d54d5', '0x11d55df', '0x11d5651'])
- extra_c014@0xfa04bf: SITE_MISSING: owner 0xf9fbe0→0x11d4f30 안에서 창 대응 실패 (꼴 후보 8개 ['0x11d5085', '0x11d50a9', '0x11d5180', '0x11d51aa', '0x11d5417', '0x11d54d5', '0x11d55df', '0x11d5651'])
- extra_c014@0xfa04da: SITE_MISSING: owner 0xf9fbe0→0x11d4f30 안에서 창 대응 실패 (꼴 후보 2개 ['0x11d509b', '0x11d51a0'])
- extra_c014@0xfa0513: SITE_MISSING: owner 0xf9fbe0→0x11d4f30 안에서 창 대응 실패 (꼴 후보 2개 ['0x11d509b', '0x11d51a0'])

### [45] 라인 공격 위험 허용치(%) (`line_defense_approval_profile`) — 라인·이동 · LOGIC_CHANGED

- extra_c016@0x11bf948: owner: Location 대응 없음 → repin 단독
- extra_c016@0x11bf948: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['line_defense.rs:137:23'] · 생긴 행 ['ai_utils.rs:22:3'])
- extra_c016@0x11bf948: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x278→0x268 · rbp_off 128→128
- extra_c016@0x11bf948: REG_RENAME: 주체 src 0x1a0 → 0x190 재지정 제안 (단0 지역 슬롯 슬롯 2표 +0x220→+0x210 (소수표 [(544, 1)]) (단0 rbp_off 0x80→0x80))
- extra_c016@0x11bf963: owner: Location 대응 없음 → repin 단독
- extra_c016@0x11bf963: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['line_defense.rs:137:23'] · 생긴 행 ['ai_utils.rs:22:3'])
- extra_c016@0x11bf963: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x278→0x268 · rbp_off 128→128
- extra_c016@0x11bf963: REG_RENAME: 주체 src 0x1a0 → 0x190 재지정 제안 (단0 지역 슬롯 슬롯 2표 +0x220→+0x210 (소수표 [(544, 1)]) (단0 rbp_off 0x80→0x80))
- extra_c016@0x11bf9df: owner: Location 대응 없음 → repin 단독
- extra_c016@0x11bf9df: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['line_defense.rs:137:23'] · 생긴 행 ['ai_utils.rs:22:3'])
- extra_c016@0x11bf9df: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x278→0x268 · rbp_off 128→128
- extra_c016@0x11bf9df: REG_RENAME: 주체 src 0x1a0 → 0x190 재지정 제안 (단0 지역 슬롯 슬롯 2표 +0x220→+0x210 (소수표 [(544, 1)]) (단0 rbp_off 0x80→0x80))
- 제안 `extra_c016@0x11bf948`: rva 0x10050c2 · src `"mem:rbp:0x190"` · team_chk `null`
- 제안 `extra_c016@0x11bf963`: rva 0x10050dd · src `"mem:rbp:0x190"` · team_chk `null`
- 제안 `extra_c016@0x11bf9df`: rva 0x1005159 · src `"mem:rbp:0x190"` · team_chk `null`

### [46] 기지 교전 콜 허용 폭 (`base_battle_call_range`) — (숨김) · LOGIC_CHANGED

- extra_c017@0xfde0b4: LOGIC_CHANGED: 소비 분기 `ja 0xfde11c` 대상 0xfde11c → 신 0xfbb107 ≠ 기대 ? (대상 명령 정렬 안 됨)
- extra_c017@0xfde0b4: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['engage.rs:299:95', 'engage.rs:465:17', 'engage.rs:465:95', 'engage.rs:950:16', 'engage.rs:1225:99', 'engage.rs:1227:14'] · 생긴 행 ['ai_utils.rs:22:3', 'engage.rs:86:43', 'engage.rs:303:43', 'engage.rs:468:43', 'engage.rs:948:12', 'engage.rs:1231:12'])
- extra_c017@0xfde0b4: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0xc98→0xcb8 · rbp_off 128→128
- extra_c017@0xfde0b4: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_c017@0xfde0b4: REG_RENAME: 주체 src 0xbe0 → 0xc00 재지정 제안 (단0 지역 슬롯 슬롯 6표 +0xc60→+0xc80 (소수표 [(3360, 1), (3176, 1), (3184, 1)]) (단0 rbp_off 0x80→0x80))
- extra_c017@0xfde0b4: REG_RENAME: 주체 team_chk 0xbb8 → 0xbc8 재지정 제안 (단0 지역 슬롯 슬롯 3표 +0xc38→+0xc48 (소수표 [(3056, 1)]) (단0 rbp_off 0x80→0x80))
- 제안 `extra_c017@0xfde0b4`: rva 0xfbb09f · src `"mem:rbp:0xc00"` · team_chk `"mem:rbp:0xbc8"`

### [48] 기본공격 교환 체력 여유(분모) (`basic_trade_hp_divisor`) — (숨김) · SITE_MISSING

- extra_c019@0x117c5af: owner: Location 대응 없음 → repin 단독
- extra_c019@0x117c5af: SITE_MISSING: Caller 반환 콜사이트 0x117f046 소실 — call 정렬 실패 · 같은 꼴 후보 8 → 호출 대상 0xf7b560 로 거르면 0
- extra_c019@0x117c5af: REG_RENAME: 주체 src.cases[0].src 0x100 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- extra_c019@0x117be0e: owner: Location 대응 없음 → repin 단독
- extra_c019@0x117be0e: 참고: repin MID_OWNER_CG_NONE_caller → 0xf7b6de ≠ 정렬 0xf7b4df (repin 은 동일 오프셋 가정일 수 있음)
- extra_c019@0x117be0e: REG_RENAME: 창 1번째 명령 레지스터 r8 → rdx
- extra_c019@0x117be0e: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['game.rs:251:58'] · 생긴 행 [])
- extra_c019@0x117be0e: REG_RENAME: owner 프레임 변화 pushes ['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx']→['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'] · sub 0x178→0x168 · rbp_off None→None
- extra_c019@0x117be0e: REG_RENAME: 주체 src.return_off 0x1b8 → 0x1a8 재지정 제안 (단0 frame 0x1b8→0x1a8 pushes ['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx']→['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'])
- extra_c019@0x117be0e: SITE_MISSING: Caller 반환 콜사이트 0x117f096 소실 — call 정렬 실패 · 같은 꼴 후보 8 → 호출 대상 0xf7a820 로 거르면 0
- extra_c019@0x117be0e: REG_RENAME: 주체 src.cases[0].src 0x200 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- 제안 `extra_c019@0x117c5af`: rva 0xf7bc49 · src `{"kind": "caller", "return_off": "0xb8", "cases": [{"ret_rva": "0x117f046", "src": "stack:0x100"}]}` · team_chk `"reg:r12"`
- 제안 `extra_c019@0x117be0e`: rva 0xf7b4df · src `{"kind": "caller", "return_off": "0x1a8", "cases": [{"ret_rva": "0x117f096", "src": "stack:0x200"}]}` · team_chk `null`

### [49] 회복·실드 평가 허용 배수 (`support_cap_multiplier`) — 위치·기술 · SITE_MISSING

- extra_c020@0xf83b36: SITE_MISSING: owner 0xf81400→0x11b7cb0 안에서 창 대응 실패 (꼴 후보 0개 [])
- extra_c020@0xf83b4f: SITE_MISSING: owner 0xf81400→0x11b7cb0 안에서 창 대응 실패 (꼴 후보 0개 [])
- extra_c020@0xf735ee: REG_RENAME: 창 0번째 명령 레지스터 rdx → rax
- extra_c020@0xf735ee: REG_RENAME: 창 0번째 명령 레지스터 rdx/rcx → rax/rdx
- extra_c020@0xf735ee: LOGIC_CHANGED: 창 1번째 명령 꼴 변화 `mov r12, qword ptr [rbp + 0x498]` → `cmp rax, rdi`
- extra_c020@0xf735ee: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['action_score.rs:2544:9', 'action_score.rs:2544:16', 'action_score.rs:2661:20', 'action_score.rs:2665:23', 'action_score.rs:2674:35'] · 생긴 행 ['action_score.rs:2524:9', 'action_score.rs:2524:16', 'action_score.rs:2558:18', 'action_score.rs:2562:21', 'action_score.rs:2571:33'])
- extra_c020@0xf735ee: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x638→0x658 · rbp_off 128→128
- extra_c020@0xf735ee: REG_RENAME: 주체 src 0x510 → 0x540 재지정 제안 (단0 지역 슬롯 슬롯 8표 +0x590→+0x5c0 (단0 rbp_off 0x80→0x80))
- extra_c020@0xf735ee: dynamic 재생성 실패: ValueError('unsupported lea')
- extra_c020@0xf735ee: REG_RENAME: dynamic_hex 는 손으로 만든 형식 — 신 조각 `lea rax, [rax + rdx*2]` 에 맞춰 재작성 필요
- extra_c020@0xf73607: COPIES: 같은 꼴 사본 1→2개 (신 ['0x11bf710', '0x11bf722'])
- extra_c020@0xf73607: REG_RENAME: 창 0번째 명령 레지스터 rcx → rax
- extra_c020@0xf73607: REG_RENAME: 창 0번째 명령 레지스터 rcx/rcx → rdx/rdx
- extra_c020@0xf73607: REG_RENAME: 창 1번째 명령 레지스터 rcx → rax
- extra_c020@0xf73607: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['action_score.rs:2544:9', 'action_score.rs:2544:16', 'action_score.rs:2661:20', 'action_score.rs:2665:23', 'action_score.rs:2674:35'] · 생긴 행 ['action_score.rs:2524:9', 'action_score.rs:2524:16', 'action_score.rs:2558:18', 'action_score.rs:2562:21', 'action_score.rs:2571:33'])
- extra_c020@0xf73607: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x638→0x658 · rbp_off 128→128
- extra_c020@0xf73607: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_c020@0xf73607: REG_RENAME: 주체 src 0x510 → 0x540 재지정 제안 (단0 지역 슬롯 슬롯 8표 +0x590→+0x5c0 (단0 rbp_off 0x80→0x80))
- extra_c020@0xf73607: dynamic 재생성 실패: ValueError('unsupported lea')
- extra_c020@0xf73607: REG_RENAME: dynamic_hex 는 손으로 만든 형식 — 신 조각 `lea rax, [rdx + rdx*2]` 에 맞춰 재작성 필요
- 제안 `extra_c020@0xf735ee`: rva 0x11bf710 · src `"mem:rbp:0x540"` · team_chk `null`
- 제안 `extra_c020@0xf73607`: rva 0x11bf722 · src `"mem:rbp:0x540"` · team_chk `null`

### [50] 지원 기술 도착 가치 기간(초) (`buff_arrival_value_seconds`) — (숨김) · SITE_MISSING

- extra_c021@0xf83fd8: SITE_MISSING: owner 0xf81400→0x11b7cb0 안에서 창 대응 실패 (꼴 후보 0개 [])

### [51] 푸시 개시 기본 점수 (`push_start_base`) — (숨김) · LOGIC_CHANGED

- extra_c022@0x114eaff: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['opportunities.rs:78:9'] · 생긴 행 ['opportunities.rs:98:7'])
- 제안 `extra_c022@0x114eaff`: rva 0x106109b · src `"reg:r8"` · team_chk `null`

### [52] 다른 라인 붕괴 경계 (`other_lane_collapse_profile`) — (숨김) · LOGIC_CHANGED

- extra_c023@0x114d805: REG_RENAME: owner 프레임 변화 pushes ['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx']→['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'] · sub 0x48→0x58 · rbp_off None→None
- extra_c023@0x114d805: REG_RENAME: 주체 src r14 → r15 재지정 제안 (근거 1표(r14→r15) · 정렬 안 된 근거 3)
- extra_c023@0x114d80f: REG_RENAME: owner 프레임 변화 pushes ['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx']→['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'] · sub 0x48→0x58 · rbp_off None→None
- extra_c023@0x114d80f: REG_RENAME: 주체 src r14 → r15 재지정 제안 (근거 1표(r14→r15) · 정렬 안 된 근거 3)
- extra_c023@0x114d839: REG_RENAME: 창 0번째 명령 레지스터 r8/ → rsi/
- extra_c023@0x114d839: REG_RENAME: owner 프레임 변화 pushes ['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx']→['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'] · sub 0x48→0x58 · rbp_off None→None
- extra_c023@0x114d839: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_c023@0x114d839: REG_RENAME: 주체 src r14 → r15 재지정 제안 (근거 1표(r14→r15) · 정렬 안 된 근거 3)
- extra_c023@0x114d839: dynamic 재생성 실패: ValueError('unsupported cmp memory')
- extra_c023@0x114d839: REG_RENAME: dynamic_hex 는 손으로 만든 형식 — 신 조각 `cmp qword ptr [rsi + 0x60], -0xbb8` 에 맞춰 재작성 필요
- extra_c023@0x114d843: REG_RENAME: 창 0번째 명령 레지스터 r8/ → rsi/
- extra_c023@0x114d843: REG_RENAME: owner 프레임 변화 pushes ['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx']→['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'] · sub 0x48→0x58 · rbp_off None→None
- extra_c023@0x114d843: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_c023@0x114d843: REG_RENAME: 주체 src r14 → r15 재지정 제안 (근거 1표(r14→r15) · 정렬 안 된 근거 3)
- extra_c023@0x114d843: dynamic 재생성 실패: ValueError('unsupported cmp memory')
- extra_c023@0x114d843: REG_RENAME: dynamic_hex 는 손으로 만든 형식 — 신 조각 `cmp dword ptr [rsi + 0x70], -2` 에 맞춰 재작성 필요
- extra_c023@0x114d877: REG_RENAME: owner 프레임 변화 pushes ['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx']→['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'] · sub 0x48→0x58 · rbp_off None→None
- extra_c023@0x114d877: REG_RENAME: 주체 src r14 → r15 재지정 제안 (근거 1표(r14→r15) · 정렬 안 된 근거 3)
- extra_c023@0x114d881: REG_RENAME: owner 프레임 변화 pushes ['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx']→['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'] · sub 0x48→0x58 · rbp_off None→None
- extra_c023@0x114d881: REG_RENAME: 주체 src r14 → r15 재지정 제안 (근거 1표(r14→r15) · 정렬 안 된 근거 3)
- 제안 `extra_c023@0x114d805`: rva 0x105fd6a · src `"reg:r15"` · team_chk `null`
- 제안 `extra_c023@0x114d80f`: rva 0x105fd74 · src `"reg:r15"` · team_chk `null`
- 제안 `extra_c023@0x114d839`: rva 0x105fd9d · src `"reg:r15"` · team_chk `null`
- 제안 `extra_c023@0x114d843`: rva 0x105fda7 · src `"reg:r15"` · team_chk `null`
- 제안 `extra_c023@0x114d877`: rva 0x105fdc9 · src `"reg:r15"` · team_chk `null`
- 제안 `extra_c023@0x114d881`: rva 0x105fdd3 · src `"reg:r15"` · team_chk `null`

### [53] 갱·매복 결정 뒤 쉬는 시간(초) (`gank_reevaluate_seconds`) — 갱·로밍 · LOGIC_CHANGED

- extra_c025@0x1076d75: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['passive_jungle.rs:727:17'] · 생긴 행 ['ai_utils.rs:22:3'])
- 제안 `extra_c025@0x1076d75`: rva 0x127c135 · src `"mem:rbp:0x240"` · team_chk `null`

### [54] 갱 후보 인원 여유 (`gank_candidate_margin`) — (숨김) · LOGIC_CHANGED

- extra_c026@0x1077ac1: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['passive_jungle.rs:727:17'] · 생긴 행 ['ai_utils.rs:22:3'])
- 제안 `extra_c026@0x1077ac1`: rva 0x127ce3f · src `"mem:rbp:0x240"` · team_chk `null`

### [55] 매복 교전 대상 반경 (`ambush_engage_radius`) — (숨김) · OWNER_MISSING

- extra_c027@0x12e3b6e: COPIES: 같은 꼴 사본 1→5개 (신 ['0x11ea492', '0x11ea566', '0x11ea63a', '0x11ea70e', '0x11ea7e6'])
- extra_c027@0x12e3b6e: COPIES: 값 조각 사본 1→5개 (구 `movabs rdx, 0xe8d4a5101` · 신 `movabs rdx, 0xe8d4a5101` 위치 ['0x11ea492', '0x11ea566', '0x11ea63a', '0x11ea70e', '0x11ea7e6']) — 갈라진 사본마다 지점 추가/삭제 판단
- extra_c027@0x12e3b6e: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['hide.rs:45:95', 'hide.rs:48:24', 'hide.rs:151:17', 'hide.rs:151:95', 'hide.rs:223:69', 'hide.rs:223:121'] · 생긴 행 ['ai_utils.rs:22:3', 'hide.rs:45:24', 'hide.rs:53:43', 'hide.rs:154:47', 'hide.rs:162:45', 'hide.rs:178:45'])
- extra_c027@0x12e3b6e: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x25a8→0x24f8 · rbp_off 128→128
- extra_c027@0x12e3b6e: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_c027@0x12e3b6e: REG_RENAME: 주체 src 0x2590 → 0x24e0 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- extra_c027@0x110416c: OWNER_MISSING: owner 0x1104030 대응 없음 (Location LOC_GONE · repin NONE skel 후보0 / head후보 0 | midpin A:ALIGN_AMBIG 0.21/0.18)
- 제안 `extra_c027@0x12e3b6e`: rva 0x11ea492 · src `"mem:rbp:24e0"` · team_chk `null`

### [56] 오브젝트 전 라인 압박 문턱 (`objective_lane_pressure_profile`) — (숨김) · SITE_MISSING

- extra_c028@0x1232dfd: SITE_MISSING: Caller 반환 콜사이트 0x11273b5 소실 — caller 함수 대응 없음(NONE skel 후보0 / head후보 0 | midpin A:ALIGN_AMBIG 0.07/0.05)
- extra_c028@0x1232dfd: REG_RENAME: 주체 src.cases[0].src 0x90 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- extra_c028@0x1232dfd: REG_RENAME: Caller 콜사이트 0x1128554 → 0x11f8c2e 변화 — caller 콜사이트 ±24 명령 다름
- extra_c028@0x1232dfd: REG_RENAME: Caller 콜사이트 0x1128867 → 0x11f8f31 변화 — caller 콜사이트 ±24 명령 다름
- extra_c028@0x1232e0b: SITE_MISSING: Caller 반환 콜사이트 0x11273b5 소실 — caller 함수 대응 없음(NONE skel 후보0 / head후보 0 | midpin A:ALIGN_AMBIG 0.07/0.05)
- extra_c028@0x1232e0b: REG_RENAME: 주체 src.cases[0].src 0x90 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- extra_c028@0x1232e0b: REG_RENAME: Caller 콜사이트 0x1128554 → 0x11f8c2e 변화 — caller 콜사이트 ±24 명령 다름
- extra_c028@0x1232e0b: REG_RENAME: Caller 콜사이트 0x1128867 → 0x11f8f31 변화 — caller 콜사이트 ±24 명령 다름
- extra_c028@0x1232e14: SITE_MISSING: Caller 반환 콜사이트 0x11273b5 소실 — caller 함수 대응 없음(NONE skel 후보0 / head후보 0 | midpin A:ALIGN_AMBIG 0.07/0.05)
- extra_c028@0x1232e14: REG_RENAME: 주체 src.cases[0].src 0x90 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- extra_c028@0x1232e14: REG_RENAME: Caller 콜사이트 0x1128554 → 0x11f8c2e 변화 — caller 콜사이트 ±24 명령 다름
- extra_c028@0x1232e14: REG_RENAME: Caller 콜사이트 0x1128867 → 0x11f8f31 변화 — caller 콜사이트 ±24 명령 다름
- extra_c028@0x1232e69: SITE_MISSING: Caller 반환 콜사이트 0x11273b5 소실 — caller 함수 대응 없음(NONE skel 후보0 / head후보 0 | midpin A:ALIGN_AMBIG 0.07/0.05)
- extra_c028@0x1232e69: REG_RENAME: 주체 src.cases[0].src 0x90 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- extra_c028@0x1232e69: REG_RENAME: Caller 콜사이트 0x1128554 → 0x11f8c2e 변화 — caller 콜사이트 ±24 명령 다름
- extra_c028@0x1232e69: REG_RENAME: Caller 콜사이트 0x1128867 → 0x11f8f31 변화 — caller 콜사이트 ±24 명령 다름
- extra_c028@0x1232e73: SITE_MISSING: Caller 반환 콜사이트 0x11273b5 소실 — caller 함수 대응 없음(NONE skel 후보0 / head후보 0 | midpin A:ALIGN_AMBIG 0.07/0.05)
- extra_c028@0x1232e73: REG_RENAME: 주체 src.cases[0].src 0x90 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- extra_c028@0x1232e73: REG_RENAME: Caller 콜사이트 0x1128554 → 0x11f8c2e 변화 — caller 콜사이트 ±24 명령 다름
- extra_c028@0x1232e73: REG_RENAME: Caller 콜사이트 0x1128867 → 0x11f8f31 변화 — caller 콜사이트 ±24 명령 다름
- extra_c028@0x1232e7c: SITE_MISSING: Caller 반환 콜사이트 0x11273b5 소실 — caller 함수 대응 없음(NONE skel 후보0 / head후보 0 | midpin A:ALIGN_AMBIG 0.07/0.05)
- extra_c028@0x1232e7c: REG_RENAME: 주체 src.cases[0].src 0x90 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- extra_c028@0x1232e7c: REG_RENAME: Caller 콜사이트 0x1128554 → 0x11f8c2e 변화 — caller 콜사이트 ±24 명령 다름
- extra_c028@0x1232e7c: REG_RENAME: Caller 콜사이트 0x1128867 → 0x11f8f31 변화 — caller 콜사이트 ±24 명령 다름
- … 외 12건 (review_queue.json)
- 제안 `extra_c028@0x1232dfd`: rva 0x11de5ad · src `{"kind": "caller", "return_off": "0x68", "cases": [{"ret_rva": "0x11273b5", "src": "stack:0x90"}, {"ret_rva": "0x11f8c2e", "src": "stack:0xc8"}, {"ret_rva": "0x11f8f31", "src": "stack:0x60"}]}` · team_chk `null`
- 제안 `extra_c028@0x1232e0b`: rva 0x11de5bb · src `{"kind": "caller", "return_off": "0x68", "cases": [{"ret_rva": "0x11273b5", "src": "stack:0x90"}, {"ret_rva": "0x11f8c2e", "src": "stack:0xc8"}, {"ret_rva": "0x11f8f31", "src": "stack:0x60"}]}` · team_chk `null`
- 제안 `extra_c028@0x1232e14`: rva 0x11de5c4 · src `{"kind": "caller", "return_off": "0x68", "cases": [{"ret_rva": "0x11273b5", "src": "stack:0x90"}, {"ret_rva": "0x11f8c2e", "src": "stack:0xc8"}, {"ret_rva": "0x11f8f31", "src": "stack:0x60"}]}` · team_chk `null`
- 제안 `extra_c028@0x1232e69`: rva 0x11de619 · src `{"kind": "caller", "return_off": "0x68", "cases": [{"ret_rva": "0x11273b5", "src": "stack:0x90"}, {"ret_rva": "0x11f8c2e", "src": "stack:0xc8"}, {"ret_rva": "0x11f8f31", "src": "stack:0x60"}]}` · team_chk `null`
- 제안 `extra_c028@0x1232e73`: rva 0x11de623 · src `{"kind": "caller", "return_off": "0x68", "cases": [{"ret_rva": "0x11273b5", "src": "stack:0x90"}, {"ret_rva": "0x11f8c2e", "src": "stack:0xc8"}, {"ret_rva": "0x11f8f31", "src": "stack:0x60"}]}` · team_chk `null`
- 제안 `extra_c028@0x1232e7c`: rva 0x11de62c · src `{"kind": "caller", "return_off": "0x68", "cases": [{"ret_rva": "0x11273b5", "src": "stack:0x90"}, {"ret_rva": "0x11f8c2e", "src": "stack:0xc8"}, {"ret_rva": "0x11f8f31", "src": "stack:0x60"}]}` · team_chk `null`
- 제안 `extra_c028@0x1232ea9`: rva 0x11de659 · src `{"kind": "caller", "return_off": "0x68", "cases": [{"ret_rva": "0x11273b5", "src": "stack:0x90"}, {"ret_rva": "0x11f8c2e", "src": "stack:0xc8"}, {"ret_rva": "0x11f8f31", "src": "stack:0x60"}]}` · team_chk `null`
- 제안 `extra_c028@0x1232eb6`: rva 0x11de666 · src `{"kind": "caller", "return_off": "0x68", "cases": [{"ret_rva": "0x11273b5", "src": "stack:0x90"}, {"ret_rva": "0x11f8c2e", "src": "stack:0xc8"}, {"ret_rva": "0x11f8f31", "src": "stack:0x60"}]}` · team_chk `null`
- 제안 `extra_c028@0x1232ebf`: rva 0x11de66f · src `{"kind": "caller", "return_off": "0x68", "cases": [{"ret_rva": "0x11273b5", "src": "stack:0x90"}, {"ret_rva": "0x11f8c2e", "src": "stack:0xc8"}, {"ret_rva": "0x11f8f31", "src": "stack:0x60"}]}` · team_chk `null`

### [57] 로밍 재시도 추가 간격 (`roam_retry_extra_seconds`) — (숨김) · SITE_MISSING

- extra_c029@0xfc0f15: SITE_MISSING: owner 0xfacb00→0xf9c330 안에서 창 대응 실패 (꼴 후보 0개 [])

### [58] 방어 계획 이탈 체력(%) (`defense_leave_hp`) — (숨김) · REG_RENAME

- extra_c030@0x1015ead: 참고: owner aidiff EDITED 이지만 창 ±24 명령은 불변
- extra_c030@0x1015ead: REG_RENAME: Caller 콜사이트 0x1011fca → 0x104657a 변화 — caller 콜사이트 ±24 명령 다름
- extra_c030@0x1015eb8: 참고: owner aidiff EDITED 이지만 창 ±24 명령은 불변
- extra_c030@0x1015eb8: REG_RENAME: Caller 콜사이트 0x1011fca → 0x104657a 변화 — caller 콜사이트 ±24 명령 다름
- 제안 `extra_c030@0x1015ead`: rva 0x105b2ed · src `{"kind": "caller", "return_off": "0x48", "cases": [{"ret_rva": "0x104657a", "src": "reg:r14"}]}` · team_chk `null`
- 제안 `extra_c030@0x1015eb8`: rva 0x105b2f8 · src `{"kind": "caller", "return_off": "0x48", "cases": [{"ret_rva": "0x104657a", "src": "reg:r14"}]}` · team_chk `null`

### [59] 구조물 기술 후보 가산 (`structure_skill_bonus`) — (숨김) · SITE_MISSING

- extra_c031@0x10fbb26: SITE_MISSING: owner 0x10fb970→0x11e5860 안에서 창 대응 실패 (꼴 후보 0개 [])
- extra_c031@0x10fbb87: SITE_MISSING: owner 0x10fb970→0x11e5860 안에서 창 대응 실패 (꼴 후보 0개 [])

### [60] 에픽 최종 아군 인원 문턱 (`epic_final_allies_min`) — (숨김) · OWNER_MISSING

- extra_c032@0x122e567: OWNER_MISSING: owner 0x122ca10 대응 없음 (Location LOC_GONE · repin NONE skel 후보0 / head후보 0 | midpin A:ALIGN_AMBIG 0.39/0.03)

### [61] 보스 리스폰 대기(초) (`boss_respawn_wait_seconds`) — (숨김) · SITE_MISSING

- extra_c033@0x129e438: SITE_MISSING: owner 0x129e290→0x1208b50 안에서 창 대응 실패 (꼴 후보 0개 [])
- extra_c033@0xf2a045: SITE_MISSING: owner 0xf29ea0→0x1209050 안에서 창 대응 실패 (꼴 후보 0개 [])

### [62] 보스 사냥 재배치 개선값 (`boss_reposition_improvement`) — 오브젝트 · SITE_MISSING

- extra_c034@0x11e237e: owner: Location 대응 없음 → repin 단독
- extra_c034@0x11e237e: SITE_MISSING: owner 0x11def60→0x1025700 안에서 창 대응 실패 (꼴 후보 0개 []) · 참고: 값 조각 `add rcx, 8` 와 같은 꼴·즉치 위치 3개 ['0x1025a53', '0x1027adf', '0x102862e'] — 창이 갈라졌거나 명령이 끼었을 수 있음

### [63] 보스 견제 예상피해 가중치 (`boss_poke_damage_factor`) — (숨김) · OWNER_MISSING

- extra_c035@0xf6de11: REG_RENAME: 창 1번째 명령 레지스터 r14/ → rdi/
- extra_c035@0xf6de11: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['epic_poke.rs:178:19', 'epic_poke.rs:178:97', 'epic_poke.rs:186:95', 'epic_poke.rs:191:53', 'entity.rs:1657:7'] · 생긴 행 ['epic_poke.rs:56:50'])
- extra_c035@0xf6de11: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'] · sub 0xa8→0x38 · rbp_off 128→None
- extra_c035@0xf6de11: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_c035@0xf6de11: REG_RENAME: 주체 src 0x90 대응 근거 부족 — 사람 확인 (신 단0 에 rbp 프레임 없음)
- extra_c035@0x10c28f2: OWNER_MISSING: owner 0x10c24a0 대응 없음 (Location LOC_GONE · repin NONE skel 후보0 / head후보 0 | midpin A:ALIGN_AMBIG 0.12/0.09)
- extra_c035@0xf9d8b2: OWNER_MISSING: owner 0xf9cc70 대응 없음 (Location LOC_GONE · repin NONE skel 후보0 / head후보 0 | midpin A:ALIGN_AMBIG 0.17/0.11)
- extra_c035@0x10d640c: OWNER_MISSING: owner 0x10d5840 대응 없음 (Location LOC_GONE · repin NONE skel 후보0 / head후보 0 | midpin A:ALIGN_AMBIG 0.12/0.11)
- 제안 `extra_c035@0xf6de11`: rva 0x11080da · src `"mem:rbp:90"` · team_chk `null`

### [64] 마무리 전략의 귀환 종료 여유(초) (`active_recall_slack_profile`) — (숨김) · LOGIC_CHANGED

- extra_c037@0x11bef06: REG_RENAME: 창 0번째 명령 레지스터 rax → r13
- extra_c037@0x11bef06: REG_RENAME: 창 0번째 명령 레지스터 r9/r9 → rax/rax
- extra_c037@0x11bef06: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['active_recall.rs:26:17', 'active_recall.rs:26:95'] · 생긴 행 ['ai_utils.rs:22:3', 'active_recall.rs:26:43'])
- extra_c037@0x11bef06: LOGIC_CHANGED: 창 안 분기 대상 0x11bef0e → 신 0x1241c4c ≠ 기대 ? (대상 명령 정렬 안 됨)
- extra_c037@0x11bef06: REG_RENAME: owner 프레임 변화 pushes ['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx']→['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'] · sub 0xb8→0xa8 · rbp_off None→None
- extra_c037@0x11bef06: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_c037@0x11bef06: REG_RENAME: 주체 team_chk r12 → rbp 재지정 제안 (근거 2표(r12→rbp) · 정렬 안 된 근거 2)
- extra_c037@0x11bef06: dynamic 재생성 실패: ValueError('unsupported lea')
- extra_c037@0x11bef06: REG_RENAME: dynamic_hex 는 손으로 만든 형식 — 신 조각 `lea r13, [rax + rax*2]` 에 맞춰 재작성 필요
- extra_c037@0x11bef00: REG_RENAME: 창 0번째 명령 레지스터 rax → r13
- extra_c037@0x11bef00: REG_RENAME: 창 0번째 명령 레지스터 r9/r9 → rax/rax
- extra_c037@0x11bef00: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['active_recall.rs:26:17', 'active_recall.rs:26:95'] · 생긴 행 ['ai_utils.rs:22:3', 'active_recall.rs:26:43'])
- extra_c037@0x11bef00: LOGIC_CHANGED: 창 안 분기 대상 0x11bef0e → 신 0x1241c4c ≠ 기대 ? (대상 명령 정렬 안 됨)
- extra_c037@0x11bef00: REG_RENAME: owner 프레임 변화 pushes ['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx']→['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'] · sub 0xb8→0xa8 · rbp_off None→None
- extra_c037@0x11bef00: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_c037@0x11bef00: REG_RENAME: 주체 team_chk r12 → rbp 재지정 제안 (근거 2표(r12→rbp) · 정렬 안 된 근거 2)
- extra_c037@0x11bef00: dynamic 재생성 실패: ValueError('unsupported lea')
- extra_c037@0x11bef00: REG_RENAME: dynamic_hex 는 손으로 만든 형식 — 신 조각 `lea r13, [rax + rax]` 에 맞춰 재작성 필요
- 제안 `extra_c037@0x11bef06`: rva 0x1241c43 · src `"reg:rsi"` · team_chk `"reg:rbp"`
- 제안 `extra_c037@0x11bef00`: rva 0x1241c3d · src `"reg:rsi"` · team_chk `"reg:rbp"`

### [65] 고립 위치 위험 가산(%) (`position_isolation_risk_percent`) — 위치·기술 · LOGIC_CHANGED

- extra_c038@0x12c2af4: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['position_eval.rs:457:34', 'position_eval.rs:466:36', 'position_eval.rs:987:19', 'position_eval.rs:995:21', 'position_eval.rs:1014:21', 'position_eval.rs:1090:32'] · 생긴 행 ['position_eval.rs:490:34', 'position_eval.rs:499:36', 'position_eval.rs:1081:19', 'position_eval.rs:1089:21', 'position_eval.rs:1108:21', 'position_eval.rs:1184:32'])
- extra_c038@0x12c2af4: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0xbe8→0xb88 · rbp_off 128→128
- extra_c038@0x12c2af4: REG_RENAME: 주체 src 0xa90 → 0xa88 재지정 제안 (단0 지역 슬롯 슬롯 5표 +0xb10→+0xb08 (소수표 [(2656, 2), (2488, 1), (2176, 1)]) (단0 rbp_off 0x80→0x80))
- 제안 `extra_c038@0x12c2af4`: rva 0xf69aeb · src `"mem:rbp:0xa88"` · team_chk `null`

### [66] 튼튼한 아군보다 앞섬 억제(%) (`front_ally_risk_scale`) — 위치·기술 · LOGIC_CHANGED

- extra_c039@0x12c43b0: 참고: owner aidiff EDITED 이지만 창 ±24 명령은 불변
- extra_c039@0x12c43b0: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0xbe8→0xb88 · rbp_off 128→128
- extra_c039@0x12c43b0: REG_RENAME: 주체 src rbp 대응 근거 부족 — 사람 확인 (근거 명령 대응 없음(정의 0x12bad03 `lea rbp, [rsp + 0x80]`))
- extra_c039@0x12c43c1: 참고: owner aidiff EDITED 이지만 창 ±24 명령은 불변
- extra_c039@0x12c43c1: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0xbe8→0xb88 · rbp_off 128→128
- extra_c039@0x12c43c1: REG_RENAME: 주체 src rbp 대응 근거 부족 — 사람 확인 (근거 명령 대응 없음(정의 0x12bad03 `lea rbp, [rsp + 0x80]`))
- extra_c039@0x12c4434: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['position_eval.rs:457:34', 'position_eval.rs:466:36', 'position_eval.rs:987:19', 'position_eval.rs:995:21', 'position_eval.rs:1014:21', 'position_eval.rs:1090:32'] · 생긴 행 ['position_eval.rs:490:34', 'position_eval.rs:499:36', 'position_eval.rs:1081:19', 'position_eval.rs:1089:21', 'position_eval.rs:1108:21', 'position_eval.rs:1184:32'])
- extra_c039@0x12c4434: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0xbe8→0xb88 · rbp_off 128→128
- extra_c039@0x12c4434: REG_RENAME: 주체 src rbp 대응 근거 부족 — 사람 확인 (근거 명령 대응 없음(정의 0x12bad03 `lea rbp, [rsp + 0x80]`))
- 제안 `extra_c039@0x12c43b0`: rva 0xf6b860 · src `"mem2:rbp:0xba0:0x398"` · team_chk `null`
- 제안 `extra_c039@0x12c43c1`: rva 0xf6b871 · src `"mem2:rbp:0xba0:0x398"` · team_chk `null`
- 제안 `extra_c039@0x12c4434`: rva 0xf6b8e4 · src `"mem2:rbp:0xba0:0x398"` · team_chk `null`

### [67] 교전 기술 안전 거리 여유 (`battle_skill_safety_margin`) — (숨김) · LOGIC_CHANGED

- extra_c040@0x12c96a1: COPIES: 같은 꼴 사본 4→1개 (신 ['0xf7142b'])
- extra_c040@0x12c96a1: COPIES: 값 조각 사본 4→1개 (구 `add rcx, 0xc350` · 신 `add rdx, 0xc350` 위치 ['0xf7142b']) — 갈라진 사본마다 지점 추가/삭제 판단
- extra_c040@0x12c96a1: REG_RENAME: 창 0번째 명령 레지스터 rcx → rdx
- extra_c040@0x12c96a1: LOGIC_CHANGED: 소비 명령 변화 `cmp rax, rcx` → `mov qword ptr [rbp + 0x268], rdx` (reg→reg)
- extra_c040@0x12c96a1: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['position_eval.rs:2186:21', 'position_eval.rs:2216:62', 'position_eval.rs:2218:19', 'position_eval.rs:2223:32', 'position_eval.rs:2311:51'] · 생긴 행 ['ai_utils.rs:22:3', 'position_eval.rs:2333:62', 'position_eval.rs:2335:19', 'position_eval.rs:2341:61', 'position_eval.rs:2426:51'])
- extra_c040@0x12c96a1: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x348→0x318 · rbp_off 128→128
- extra_c040@0x12c96a1: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_c040@0x12c96a1: REG_RENAME: 주체 src 0x240 → 0x1f0 재지정 제안 (단0 지역 슬롯 슬롯 2표 +0x2c0→+0x270 (소수표 [(776, 1)]) (단0 rbp_off 0x80→0x80))
- extra_c040@0x12c96a1: REG_RENAME: 주체 team_chk 0x238 대응 근거 부족 — 사람 확인 (단0 지역 슬롯 슬롯 표 갈림 [(624, 1), (768, 1)] (단0 rbp_off 0x80→0x80))
- extra_c040@0x12c993a: COPIES: 같은 꼴 사본 4→1개 (신 ['0xf7142b'])
- extra_c040@0x12c993a: COPIES: 값 조각 사본 4→1개 (구 `add rbx, 0xc350` · 신 `add rdx, 0xc350` 위치 ['0xf7142b']) — 갈라진 사본마다 지점 추가/삭제 판단
- extra_c040@0x12c993a: REG_RENAME: 창 0번째 명령 레지스터 rbx → rdx
- extra_c040@0x12c993a: LOGIC_CHANGED: 소비 명령 변화 `` → `mov qword ptr [rbp + 0x268], rdx` (none→reg)
- extra_c040@0x12c993a: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['position_eval.rs:2186:21', 'position_eval.rs:2216:62', 'position_eval.rs:2218:19', 'position_eval.rs:2223:32', 'position_eval.rs:2311:51'] · 생긴 행 ['ai_utils.rs:22:3', 'position_eval.rs:2333:62', 'position_eval.rs:2335:19', 'position_eval.rs:2341:61', 'position_eval.rs:2426:51'])
- extra_c040@0x12c993a: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x348→0x318 · rbp_off 128→128
- extra_c040@0x12c993a: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_c040@0x12c993a: REG_RENAME: 주체 src 0x240 → 0x1f0 재지정 제안 (단0 지역 슬롯 슬롯 2표 +0x2c0→+0x270 (소수표 [(776, 1)]) (단0 rbp_off 0x80→0x80))
- extra_c040@0x12c993a: REG_RENAME: 주체 team_chk 0x238 대응 근거 부족 — 사람 확인 (단0 지역 슬롯 슬롯 표 갈림 [(624, 1), (768, 1)] (단0 rbp_off 0x80→0x80))
- extra_c040@0x12c9bc7: COPIES: 같은 꼴 사본 4→1개 (신 ['0xf7142b'])
- extra_c040@0x12c9bc7: COPIES: 값 조각 사본 4→1개 (구 `add rbx, 0xc350` · 신 `add rdx, 0xc350` 위치 ['0xf7142b']) — 갈라진 사본마다 지점 추가/삭제 판단
- extra_c040@0x12c9bc7: REG_RENAME: 창 0번째 명령 레지스터 rbx → rdx
- extra_c040@0x12c9bc7: LOGIC_CHANGED: 소비 명령 변화 `` → `mov qword ptr [rbp + 0x268], rdx` (none→reg)
- extra_c040@0x12c9bc7: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['position_eval.rs:2186:21', 'position_eval.rs:2216:62', 'position_eval.rs:2218:19', 'position_eval.rs:2223:32', 'position_eval.rs:2311:51'] · 생긴 행 ['ai_utils.rs:22:3', 'position_eval.rs:2333:62', 'position_eval.rs:2335:19', 'position_eval.rs:2341:61', 'position_eval.rs:2426:51'])
- extra_c040@0x12c9bc7: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x348→0x318 · rbp_off 128→128
- … 외 12건 (review_queue.json)
- 제안 `extra_c040@0x12c96a1`: rva 0xf7142b · src `"mem:rbp:0x1f0"` · team_chk `"mem:rbp:0x238"`
- 제안 `extra_c040@0x12c993a`: rva 0xf7142b · src `"mem:rbp:0x1f0"` · team_chk `"mem:rbp:0x238"`
- 제안 `extra_c040@0x12c9bc7`: rva 0xf7142b · src `"mem:rbp:0x1f0"` · team_chk `"mem:rbp:0x238"`
- 제안 `extra_c040@0x12c9e4f`: rva 0xf7142b · src `"mem:rbp:0x1f0"` · team_chk `"mem:rbp:0x238"`

### [68] 라인 웨이브 위치 위험 할인(분모) (`wave_position_risk_divisor`) — (숨김) · LOGIC_CHANGED

- extra_c041@0x12c8b4e: 참고: repin MID_OWNER_CG_NONE → 0xf6ffde ≠ 정렬 0xf7029f (repin 은 동일 오프셋 가정일 수 있음)
- extra_c041@0x12c8b4e: REG_RENAME: 창 0번째 명령 레지스터 r13/ → r10/
- extra_c041@0x12c8b4e: REG_RENAME: 창 1번째 명령 레지스터 r13 → r10
- extra_c041@0x12c8b4e: REG_RENAME: 창 1번째 명령 레지스터 r13 → r10
- extra_c041@0x12c8b4e: REG_RENAME: 창 2번째 명령 레지스터 r13 → r10
- extra_c041@0x12c8b4e: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['position_eval.rs:581:45', 'position_eval.rs:669:28'] · 생긴 행 ['ai_utils.rs:22:3', 'position_eval.rs:614:45', 'position_eval.rs:754:7'])
- extra_c041@0x12c8b4e: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x438→0x428 · rbp_off 128→128
- extra_c041@0x12c8b4e: REG_RENAME: 주체 src 0x398 대응 근거 부족 — 사람 확인 (단0 지역 슬롯 슬롯 근거 1표뿐(꼴 정렬) +0x418→+0x3e0 후보 — 약한 근거, 사람 확인 (단0 rbp_off 0x80→0x80))
- extra_c041@0x12c8b4e: REG_RENAME: dynamic_hex 는 손으로 만든 형식 — 신 조각 `lea rax, [r10 + 3] ; test r10, r10 ; cmovns rax, r10 ; sar rax, 2` 에 맞춰 재작성 필요
- 제안 `extra_c041@0x12c8b4e`: rva 0xf7029f · src `"mem:rbp:0x398"` · team_chk `null`

### [69] 이동기 절약 보행 여유(틱) (`movement_skill_period_margin`) — 위치·기술 · SITE_MISSING

- extra_c042@0x104c22d: COPIES: 정렬 실패 · 같은 꼴 후보 2개 ['0x11736d0', '0x1173b0f'] (구 owner 안 2개)
- extra_c042@0x104c22d: REG_RENAME: 창 0번째 명령 레지스터 rax → rcx
- extra_c042@0x104c22d: REG_RENAME: 창 1번째 명령 레지스터 rsi → rax
- extra_c042@0x104c22d: REG_RENAME: 창 1번째 명령 레지스터 rax → rcx
- extra_c042@0x104c22d: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['path_finder.rs:480:17', 'path_finder.rs:480:95', 'path_finder.rs:509:14', 'path_finder.rs:529:12', 'path_finder.rs:557:26', 'path_finder.rs:574:26'] · 생긴 행 ['ai_utils.rs:22:3', 'path_finder.rs:482:43', 'path_finder.rs:515:22'])
- extra_c042@0x104c22d: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x258→0x158 · rbp_off 128→128
- extra_c042@0x104c22d: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_c042@0x104c22d: REG_RENAME: 주체 src.return_off 0x298 → 0x198 재지정 제안 (단0 frame 0x298→0x198 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'])
- extra_c042@0x104c22d: SITE_MISSING: Caller 반환 콜사이트 0x1086e3d 소실 — call 정렬 실패 · 같은 꼴 후보 25 → 호출 대상 0x1173000 로 거르면 0
- extra_c042@0x104c22d: REG_RENAME: 주체 src.cases[0].src 0x290 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- extra_c042@0x104c22d: SITE_MISSING: Caller 반환 콜사이트 0x10883ab 소실 — call 정렬 실패 · 같은 꼴 후보 14 → 호출 대상 0x1173000 로 거르면 0
- extra_c042@0x104c22d: REG_RENAME: 주체 src.cases[1].src 0x290 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- extra_c042@0x104c22d: LOGIC_CHANGED: Caller 콜사이트 0x11b3e10 → 0x10b324d 호출 대상 불일치 — 호출 대상 0x1171dc0 ≠ 기대 0x1173000(창 owner); caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 3080, 3144, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 2984, 3048, 128); caller 콜사이트 ±24 명령 다름
- extra_c042@0x104c22d: REG_RENAME: 주체 src.cases[2].src 0x290 → 0x190 재지정 제안 (단0 저장 rbp ← 단1 근거 1표(rbp→rbp) · 정렬 안 된 근거 3)
- extra_c042@0x104c22d: LOGIC_CHANGED: Caller 콜사이트 0x124dacb → 0xf52e57 호출 대상 불일치 — 호출 대상 0x1171dc0 ≠ 기대 0x1173000(창 owner); caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 3960, 4024, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 3928, 3992, 128); caller 콜사이트 ±24 명령 다름
- extra_c042@0x104c22d: REG_RENAME: 주체 src.cases[3].src 0x290 → 0x190 재지정 제안 (단0 저장 rbp ← 단1 근거 1표(rbp→rbp) · 정렬 안 된 근거 3)
- extra_c042@0x104c22d: SITE_MISSING: Caller 반환 콜사이트 0x124f8a1 소실 — call 정렬 실패 · 같은 꼴 후보 130 → 호출 대상 0x1173000 로 거르면 0
- extra_c042@0x104c22d: REG_RENAME: 주체 src.cases[4].src 0x290 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- extra_c042@0x104c22d: SITE_MISSING: Caller 반환 콜사이트 0x12569fe 소실 — call 정렬 실패 · 같은 꼴 후보 84 → 호출 대상 0x1173000 로 거르면 0
- extra_c042@0x104c22d: REG_RENAME: 주체 src.cases[5].src 0x290 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- extra_c042@0x104c22d: LOGIC_CHANGED: Caller 콜사이트 0x1258271 → 0xf5be87 호출 대상 불일치 — 호출 대상 0x1171dc0 ≠ 기대 0x1173000(창 owner); caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 3288, 3352, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 3224, 3288, 128); caller 콜사이트 ±24 명령 다름
- extra_c042@0x104c22d: REG_RENAME: 주체 src.cases[6].src 0x290 → 0x190 재지정 제안 (단0 저장 rbp ← 단1 근거 1표(rbp→rbp) · 정렬 안 된 근거 3)
- extra_c042@0x104c667: COPIES: 정렬 실패 · 같은 꼴 후보 2개 ['0x11736d0', '0x1173b0f'] (구 owner 안 2개)
- extra_c042@0x104c667: REG_RENAME: 창 0번째 명령 레지스터 rax → rcx
- … 외 46건 (review_queue.json)
- 제안 `extra_c042@0x104c22d`: rva 0x11736d0 · src `{"kind": "caller", "return_off": "0x198", "cases": [{"ret_rva": "0x1086e3d", "src": "stackmem:0x290:0x5d0"}, {"ret_rva": "0x10883ab", "src": "stackmem:0x290:0x620"}, {"ret_rva": "0x10b324d", "src": "stackmem:0x190:0xbf0"}, {"ret_rva": "0xf52e57", "src": "stackmem:0x190:0xf60"}, {"ret_rva": "0x124f8a1", "src": "stackmem:0x290:0xf60"}, {"ret_rva": "0x12569fe", "src": "stackmem:0x290:0xcc0"}, {"ret_rva": "0xf5be87", "src": "stackmem:0x190:0xcc0"}]}` · team_chk `null`
- 제안 `extra_c042@0x104c667`: rva 0x1173b0f · src `{"kind": "caller", "return_off": "0x198", "cases": [{"ret_rva": "0x1086e3d", "src": "stackmem:0x290:0x5d0"}, {"ret_rva": "0x10883ab", "src": "stackmem:0x290:0x620"}, {"ret_rva": "0x10b324d", "src": "stackmem:0x190:0xbf0"}, {"ret_rva": "0xf52e57", "src": "stackmem:0x190:0xf60"}, {"ret_rva": "0x124f8a1", "src": "stackmem:0x290:0xf60"}, {"ret_rva": "0x12569fe", "src": "stackmem:0x290:0xcc0"}, {"ret_rva": "0xf5be87", "src": "stackmem:0x190:0xcc0"}]}` · team_chk `null`
- 제안 `extra_c042@0x1060e2a`: rva 0x1183bd0 · src `{"kind": "caller", "return_off": "0x188", "cases": [{"ret_rva": "0xf4c057", "src": "stackmem:0x180:0x520"}]}` · team_chk `null`
- 제안 `extra_c042@0x1061133`: rva 0x1183edd · src `{"kind": "caller", "return_off": "0x188", "cases": [{"ret_rva": "0xf4c057", "src": "stackmem:0x180:0x520"}]}` · team_chk `null`

### [70] 조기 갱 대상 최소 체력 (`early_gank_target_min_hp`) — (숨김) · OWNER_MISSING

- extra_c044@0x1106f19: OWNER_MISSING: owner 0x1106d80 대응 없음 (Location LOC_GONE · repin NONE skel 후보0 / head후보 0 | midpin A:ALIGN_AMBIG 0.19/0.14)
- extra_c044@0x1106f29: OWNER_MISSING: owner 0x1106d80 대응 없음 (Location LOC_GONE · repin NONE skel 후보0 / head후보 0 | midpin A:ALIGN_AMBIG 0.19/0.14)

### [71] 캠프 경쟁 시간 여유(%) (`camp_time_margin_profile`) — (숨김) · LOGIC_CHANGED

- extra_c045@0x107a052: REG_RENAME: 창 0번째 명령 스택 변위 0xfffffffffffffff8 → 0x8
- extra_c045@0x107a052: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['passive_jungle.rs:246:17', 'passive_jungle.rs:246:95'] · 생긴 행 ['ai_utils.rs:22:3', 'passive_jungle.rs:246:43'])
- extra_c045@0x107a052: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0xe8→0xf8 · rbp_off 128→128
- extra_c045@0x107a052: REG_RENAME: 주체 src 0xd0 → 0xe0 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- extra_c045@0x107a58b: REG_RENAME: 창 0번째 명령 스택 변위 0xfffffffffffffff8 → 0x8
- extra_c045@0x107a58b: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['passive_jungle.rs:246:17', 'passive_jungle.rs:246:95'] · 생긴 행 ['ai_utils.rs:22:3', 'passive_jungle.rs:246:43'])
- extra_c045@0x107a58b: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0xe8→0xf8 · rbp_off 128→128
- extra_c045@0x107a58b: REG_RENAME: 주체 src 0xd0 → 0xe0 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- extra_c045@0x107a8e2: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['passive_jungle.rs:246:17', 'passive_jungle.rs:246:95'] · 생긴 행 ['ai_utils.rs:22:3', 'passive_jungle.rs:246:43'])
- extra_c045@0x107a8e2: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0xe8→0xf8 · rbp_off 128→128
- extra_c045@0x107a8e2: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_c045@0x107a8e2: REG_RENAME: 주체 src 0xd0 → 0xe0 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- 제안 `extra_c045@0x107a052`: rva 0x127f0ac · src `"mem:rbp:e0"` · team_chk `null`
- 제안 `extra_c045@0x107a58b`: rva 0x127f5e5 · src `"mem:rbp:e0"` · team_chk `null`
- 제안 `extra_c045@0x107a8e2`: rva 0x127f8ef · src `"mem:rbp:e0"` · team_chk `null`

### [72] 교전 위험 후퇴 문턱 (`battle_risk_retreat_threshold`) — 전투·생존 · SITE_MISSING

- extra_c048@0xf68483: SITE_MISSING: owner 0xf67fe0→0x11abd10 안에서 창 대응 실패 (꼴 후보 0개 []) · 참고: 값 조각 `cmp rbx, 0xa` 와 같은 꼴·즉치 위치 1개 ['0x11ac82a'] — 창이 갈라졌거나 명령이 끼었을 수 있음
- extra_c048@0xf6862d: REG_RENAME: 창 0번째 명령 레지스터 rbx → r15
- extra_c048@0xf6862d: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['battle.rs:174:97', 'battle.rs:200:97', 'battle.rs:236:99', 'battle.rs:243:62', 'battle.rs:246:65', 'battle.rs:253:67'] · 생긴 행 ['ai_utils.rs:22:3', 'battle.rs:96:53', 'battle.rs:98:62', 'battle.rs:107:46', 'battle.rs:116:41', 'battle.rs:231:43'])
- extra_c048@0xf6862d: LOGIC_CHANGED: 창 안 분기 대상 0xf68671 → 신 0x11aca40 ≠ 기대 ? (대상 명령 정렬 안 됨)
- extra_c048@0xf6862d: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x418→0x488 · rbp_off 128→128
- extra_c048@0xf6862d: REG_RENAME: 주체 src 0x400 → 0x470 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- extra_c048@0xf68653: REG_RENAME: 창 0번째 명령 레지스터 rax → rdx
- extra_c048@0xf68653: REG_RENAME: 창 1번째 명령 레지스터 rax/rax → rdx/rdx
- extra_c048@0xf68653: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['battle.rs:174:97', 'battle.rs:200:97', 'battle.rs:236:99', 'battle.rs:243:62', 'battle.rs:246:65', 'battle.rs:253:67'] · 생긴 행 ['ai_utils.rs:22:3', 'battle.rs:96:53', 'battle.rs:98:62', 'battle.rs:107:46', 'battle.rs:116:41', 'battle.rs:231:43'])
- extra_c048@0xf68653: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x418→0x488 · rbp_off 128→128
- extra_c048@0xf68653: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_c048@0xf68653: REG_RENAME: 주체 src 0x400 → 0x470 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- extra_c048@0xf68653: REG_RENAME: dynamic_hex 는 손으로 만든 형식 — 신 조각 `shl rdx, 2 ; lea rdx, [rdx + rdx*4]` 에 맞춰 재작성 필요
- 제안 `extra_c048@0xf6862d`: rva 0x11ac9d9 · src `"mem:rbp:0x470"` · team_chk `null`
- 제안 `extra_c048@0xf68653`: rva 0x11aca06 · src `"mem:rbp:0x470"` · team_chk `null`

### [73] 시야 밖 자기 위험 할인(분모) (`unseen_self_risk_divisor`) — (숨김) · LOGIC_CHANGED

- extra_c049@0xf81c35: REG_RENAME: 창 1번째 명령 레지스터 rdi → r12
- extra_c049@0xf81c35: REG_RENAME: 창 3번째 명령 레지스터 r8 → rax
- extra_c049@0xf81c35: REG_RENAME: 창 3번째 명령 레지스터 r15 → rdx
- extra_c049@0xf81c35: LOGIC_CHANGED: 창 4번째 명령 꼴 변화 `mov r15, rdx` → `shr rax, 0x3f`
- extra_c049@0xf81c35: LOGIC_CHANGED: 창 5번째 명령 꼴 변화 `shr r15, 0x3f` → `add rax, rdx`
- extra_c049@0xf81c35: LOGIC_CHANGED: 창 6번째 명령 꼴 변화 `add r15, rdx` → `test cl, cl`
- extra_c049@0xf81c35: LOGIC_CHANGED: 소비 명령 변화 `cmovne r15, rdi` → `cmovne rax, r12` (overwritten→flags)
- extra_c049@0xf81c35: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['action_score.rs:1401:15', 'action_score.rs:1401:93', 'action_score.rs:2374:9', 'action_score.rs:2374:35'] · 생긴 행 ['action_score.rs:981:101', 'action_score.rs:1368:41', 'ai_utils.rs:22:3'])
- extra_c049@0xf81c35: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x5b8→0x268 · rbp_off 128→128
- extra_c049@0xf81c35: REG_RENAME: 주체 src 0x258 대응 근거 부족 — 사람 확인 (단0 지역 슬롯 슬롯 근거 1표뿐(꼴 정렬) +0x2d8→+0x58 후보 — 약한 근거, 사람 확인 (단0 rbp_off 0x80→0x80))
- extra_c049@0xf81c35: REG_RENAME: dynamic_hex 는 손으로 만든 형식 — 신 조각 `movabs rdx, 0x5555555555555556 ; mov rax, r12 ; imul rdx ; mov rax, rdx ; shr rax, 0x3f ; add rax, rdx ; test cl, cl` 에 맞춰 재작성 필요
- 제안 `extra_c049@0xf81c35`: rva 0x11b85bc · src `"mem:rbp:0x258"` · team_chk `null`

### [74] 교전 재배치 거리 폭(%) (`battle_reposition_distance_scale`) — 위치·기술 · LOGIC_CHANGED

- extra_c050@0xf6c2a5: COPIES: 정렬 실패 · 같은 꼴 후보 2개 ['0x11ae4cc', '0x11afc14'] (구 owner 안 2개)
- extra_c050@0xf6c2a5: REG_RENAME: 창 0번째 명령 레지스터 rcx → rax
- extra_c050@0xf6c2a5: LOGIC_CHANGED: 소비 명령 변화 `cmovb rcx, rax` → `cmovae r9, rax` (overwritten→reg)
- extra_c050@0xf6c2a5: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['battle.rs:174:97', 'battle.rs:200:97', 'battle.rs:236:99', 'battle.rs:243:62', 'battle.rs:246:65', 'battle.rs:253:67'] · 생긴 행 ['ai_utils.rs:22:3', 'battle.rs:96:53', 'battle.rs:98:62', 'battle.rs:107:46', 'battle.rs:116:41', 'battle.rs:231:43'])
- extra_c050@0xf6c2a5: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x418→0x488 · rbp_off 128→128
- extra_c050@0xf6c2a5: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_c050@0xf6c2a5: REG_RENAME: 주체 src 0x400 → 0x470 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- extra_c050@0xf6c2a5: dynamic 재생성 실패: ValueError('unsupported dynamic instruction: sub')
- extra_c050@0xf6c2a5: REG_RENAME: dynamic_hex 는 손으로 만든 형식 — 신 조각 `sub rax, 0x1f40` 에 맞춰 재작성 필요
- extra_c050@0xf6b392: COPIES: 같은 꼴 사본 2→1개 (신 ['0x11b0757'])
- extra_c050@0xf6b392: COPIES: 값 조각 사본 2→1개 (구 `add rax, 0x7530` · 신 `add rax, 0x7530` 위치 ['0x11b0757']) — 갈라진 사본마다 지점 추가/삭제 판단
- extra_c050@0xf6b392: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['battle.rs:174:97', 'battle.rs:200:97', 'battle.rs:236:99', 'battle.rs:243:62', 'battle.rs:246:65', 'battle.rs:253:67'] · 생긴 행 ['ai_utils.rs:22:3', 'battle.rs:96:53', 'battle.rs:98:62', 'battle.rs:107:46', 'battle.rs:116:41', 'battle.rs:231:43'])
- extra_c050@0xf6b392: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x418→0x488 · rbp_off 128→128
- extra_c050@0xf6b392: REG_RENAME: 주체 src 0x400 → 0x470 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- extra_c050@0xf68d05: COPIES: 정렬 실패 · 같은 꼴 후보 2개 ['0x11ae4cc', '0x11afc14'] (구 owner 안 2개)
- extra_c050@0xf68d05: REG_RENAME: 창 0번째 명령 레지스터 rax → r14
- extra_c050@0xf68d05: LOGIC_CHANGED: 소비 명령 변화 `cmovae r8, rax` → `cmovb r14, rax` (reg→overwritten)
- extra_c050@0xf68d05: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['battle.rs:174:97', 'battle.rs:200:97', 'battle.rs:236:99', 'battle.rs:243:62', 'battle.rs:246:65', 'battle.rs:253:67'] · 생긴 행 ['ai_utils.rs:22:3', 'battle.rs:96:53', 'battle.rs:98:62', 'battle.rs:107:46', 'battle.rs:116:41', 'battle.rs:231:43'])
- extra_c050@0xf68d05: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x418→0x488 · rbp_off 128→128
- extra_c050@0xf68d05: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_c050@0xf68d05: REG_RENAME: 주체 src 0x400 → 0x470 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- extra_c050@0xf68d05: dynamic 재생성 실패: ValueError('unsupported dynamic instruction: sub')
- extra_c050@0xf68d05: REG_RENAME: dynamic_hex 는 손으로 만든 형식 — 신 조각 `sub r14, 0x1f40` 에 맞춰 재작성 필요
- extra_c050@0xf68d1d: REG_RENAME: 창 0번째 명령 레지스터 rdi/rdx → r14/rdx
- … 외 26건 (review_queue.json)
- 제안 `extra_c050@0xf6c2a5`: rva 0x11afc14 · src `"mem:rbp:0x470"` · team_chk `null`
- 제안 `extra_c050@0xf6b392`: rva 0x11b0757 · src `"mem:rbp:0x470"` · team_chk `null`
- 제안 `extra_c050@0xf68d05`: rva 0x11ae4cc · src `"mem:rbp:0x470"` · team_chk `null`
- 제안 `extra_c050@0xf68d1d`: rva 0x11afc2c · src `"mem:rbp:0x470"` · team_chk `null`
- 제안 `extra_c050@0xf68d25`: rva 0x11afc34 · src `"mem:rbp:0x470"` · team_chk `null`
- 제안 `extra_c050@0xf68de1`: rva 0x11afcd3 · src `"mem:rbp:0x470"` · team_chk `null`
- 제안 `extra_c050@0xf68e08`: rva 0x11afcf1 · src `"mem:rbp:0x470"` · team_chk `null`

### [75] 챔피언 공격 후보 이동 여유(틱) (`candidate_move_budget_margin`) — 위치·기술 · SITE_MISSING

- extra_c051@0x12a2cc8: owner: owner 대응 불일치: Location 0x1047240 ≠ repin 0x1128c40 (Location 채택)
- extra_c051@0x12a2cc8: SITE_MISSING: owner 0x12a2910→0x1047240 안에서 창 대응 실패 (꼴 후보 0개 [])
- extra_c051@0x12a3088: owner: owner 대응 불일치: Location 0x1047240 ≠ repin 0x1128c40 (Location 채택)
- extra_c051@0x12a3088: SITE_MISSING: owner 0x12a2910→0x1047240 안에서 창 대응 실패 (꼴 후보 0개 [])
- extra_c051@0x12a325e: owner: owner 대응 불일치: Location 0x1047240 ≠ repin 0x1128c40 (Location 채택)
- extra_c051@0x12a325e: SITE_MISSING: owner 0x12a2910→0x1047240 안에서 창 대응 실패 (꼴 후보 0개 [])

### [76] 전진 후 피해 상쇄 비율(%) (`forward_damage_credit_percent`) — (숨김) · LOGIC_CHANGED

- extra_c052@0xf826e0: COPIES: 값 조각 사본 9→7개 (구 `shr rdi, 1` · 신 `shr r14, 1` 위치 ['0x11b81db', '0x11b849c', '0x11b8bf7', '0x11b8def', '0x11b8ffa', '0x11b9065', '0x11b9f38']) — 갈라진 사본마다 지점 추가/삭제 판단
- extra_c052@0xf826e0: REG_RENAME: 창 0번째 명령 레지스터 rdi → r14
- extra_c052@0xf826e0: REG_RENAME: 창 1번째 명령 레지스터 esi → edi
- extra_c052@0xf826e0: REG_RENAME: 창 1번째 명령 레지스터 esi → edi
- extra_c052@0xf826e0: REG_RENAME: 창 2번째 명령 레지스터 rdi → r14
- extra_c052@0xf826e0: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['action_score.rs:1401:15', 'action_score.rs:1401:93', 'action_score.rs:2374:9', 'action_score.rs:2374:35'] · 생긴 행 ['action_score.rs:981:101', 'action_score.rs:1368:41', 'ai_utils.rs:22:3'])
- extra_c052@0xf826e0: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x5b8→0x268 · rbp_off 128→128
- extra_c052@0xf826e0: REG_RENAME: 주체 src 0x258 대응 근거 부족 — 사람 확인 (단0 지역 슬롯 슬롯 근거 1표뿐(꼴 정렬) +0x2d8→+0x58 후보 — 약한 근거, 사람 확인 (단0 rbp_off 0x80→0x80))
- extra_c052@0xf826e0: dynamic 재생성 실패: ValueError('unsupported dynamic instruction: shr')
- extra_c052@0xf826e0: REG_RENAME: dynamic_hex 는 손으로 만든 형식 — 신 조각 `shr r14, 1` 에 맞춰 재작성 필요
- 제안 `extra_c052@0xf826e0`: rva 0x11b9065 · src `"mem:rbp:0x258"` · team_chk `null`

### [77] 압박 유지 시 도망 감점 (`battle_move_candidate_penalty`) — 전투·생존 · SITE_MISSING

- extra_c053@0xfa3f23: 참고: repin MID_OWNER_CG_NONE → 0x11ebac3 ≠ 정렬 0x11eba9f (repin 은 동일 오프셋 가정일 수 있음)
- extra_c053@0xfa3f23: REG_RENAME: 창 0번째 명령 레지스터 r12 → rsi
- extra_c053@0xfa3f23: REG_RENAME: 창 0번째 명령 레지스터 r15 → rdi
- extra_c053@0xfa3f23: REG_RENAME: 창 1번째 명령 레지스터 r12 → rsi
- extra_c053@0xfa3f23: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['battle.rs:727:17', 'battle.rs:727:95', 'battle.rs:733:62', 'battle.rs:760:108', 'battle.rs:775:109', 'battle.rs:779:43'] · 생긴 행 ['ai_utils.rs:22:3', 'battle.rs:669:56', 'battle.rs:707:50', 'battle.rs:796:43', 'battle.rs:803:97', 'battle.rs:810:98'])
- extra_c053@0xfa3f23: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x228→0x238 · rbp_off 128→128
- extra_c053@0xfa3f23: REG_RENAME: 주체 src 0x210 → 0x220 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- extra_c053@0xfa3f23: REG_RENAME: dynamic_hex 는 손으로 만든 형식 — 신 조각 `sub rsi, rdi ; add rsi, -6` 에 맞춰 재작성 필요
- extra_c053@0xfa2d67: owner: owner 대응 불일치: Location 0x11d4320 ≠ repin 0x11e8910 (Location 채택)
- extra_c053@0xfa2d67: SITE_MISSING: owner 0xfa2c20→0x11d4320 안에서 창 대응 실패 (꼴 후보 0개 [])
- 제안 `extra_c053@0xfa3f23`: rva 0x11eba9f · src `"mem:rbp:0x220"` · team_chk `null`

### [78] 라인 공격 접근 여유(틱) (`lane_attack_move_allowance`) — 라인·이동 · SITE_MISSING

- extra_c054@0x12d0457: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['lane_minion.rs:91:21', 'lane_minion.rs:142:33'] · 생긴 행 ['ai_utils.rs:22:3', 'lane_minion.rs:148:24'])
- extra_c054@0x11e9ddb: BLOCK: repin 바이트 유일검색 BYTES_UNIQUE(12B) → 0x11e5274 ≠ 정렬 0x10350bd
- extra_c054@0x11e9ddb: COPIES: 같은 꼴 사본 4→3개 (신 ['0x10343e7', '0x10350bd', '0x1036399'])
- extra_c054@0x11e9ddb: COPIES: 값 조각 사본 4→3개 (구 `lea rcx, [rdi + rdi] ; shl rdi, 5 ; sub rdi, rcx` · 신 `lea rcx, [r8 + r8] ; shl r8, 5 ; sub r8, rcx` 위치 ['0x10343e7', '0x10350bd', '0x1036399']) — 갈라진 사본마다 지점 추가/삭제 판단
- extra_c054@0x11e9ddb: REG_RENAME: 창 0번째 명령 레지스터 rdi/rdi → r8/r8
- extra_c054@0x11e9ddb: REG_RENAME: 창 1번째 명령 레지스터 rdi → r8
- extra_c054@0x11e9ddb: REG_RENAME: 창 2번째 명령 레지스터 rdi → r8
- extra_c054@0x11e9ddb: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['line_defense.rs:223:95', 'line_defense.rs:301:40', 'line_defense.rs:392:97', 'line_defense.rs:512:29', 'line_defense.rs:531:97', 'line_defense.rs:737:58'] · 생긴 행 ['ai_utils.rs:22:3', 'fight_check.rs:297:17', 'fight_check.rs:301:20', 'line_defense.rs:228:43', 'line_defense.rs:275:40', 'line_defense.rs:399:45'])
- extra_c054@0x11e9ddb: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x758→0x558 · rbp_off 128→128
- extra_c054@0x11e9ddb: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_c054@0x11e9ddb: REG_RENAME: 주체 src 0x740 → 0x540 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- extra_c054@0x11e9ddb: REG_RENAME: dynamic_hex 는 손으로 만든 형식 — 신 조각 `lea rcx, [r8 + r8] ; shl r8, 5 ; sub r8, rcx` 에 맞춰 재작성 필요
- extra_c054@0x10d5433: owner: owner 대응 불일치: Location 0x11dbc40 ≠ repin 0x11dc0f0 (Location 채택)
- extra_c054@0x10d5433: SITE_MISSING: owner 0x10d4ea0→0x11dbc40 안에서 창 대응 실패 (꼴 후보 0개 [])
- 제안 `extra_c054@0x12d0457`: rva 0xf80d7b · src `"mem:rbp:0xf0"` · team_chk `null`
- 제안 `extra_c054@0x11e9ddb`: rva 0x10350bd · src `"mem:rbp:0x540"` · team_chk `null`

### [79] 라인 방어 지원 인원 여유 (`lane_defense_support_margin`) — (숨김) · REG_RENAME

- extra_c055@0x10d2c03: owner: Location 대응 없음 → repin 단독
- extra_c055@0x10d2c03: REG_RENAME: Caller 콜사이트 0x11eb418 → 0x1036767 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 1880, 1944, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 1368, 1432, 128); caller 콜사이트 ±24 명령 다름
- 제안 `extra_c055@0x10d2c03`: rva 0x129edd3 · src `{"kind": "caller", "return_off": "0x2e8", "cases": [{"ret_rva": "0x1036767", "src": "reg:r15"}]}` · team_chk `null`

### [80] 라인 교환 시간 우위 (`lane_exchange_advantage_ticks`) — (숨김) · SITE_MISSING

- extra_c056@0xf86ec3: SITE_MISSING: Caller 반환 콜사이트 0xfaf152 소실 — call 정렬 실패 · 같은 꼴 후보 223 → 호출 대상 0x12233c0 로 거르면 0
- extra_c056@0xf86ec3: REG_RENAME: 주체 src.cases[0].src 0x130 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- extra_c056@0xf86ec3: SITE_MISSING: Caller 반환 콜사이트 0xfaf152 소실 — call 정렬 실패 · 같은 꼴 후보 223 → 호출 대상 0x12233c0 로 거르면 0
- extra_c056@0xf86ec3: REG_RENAME: 주체 team_chk.cases[0].src 0x130 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- 제안 `extra_c056@0xf86ec3`: rva 0x1223bf1 · src `{"kind": "caller", "return_off": "0x138", "cases": [{"ret_rva": "0xfaf152", "src": "stackmem:0x130:0x32f0"}]}` · team_chk `{"kind": "caller", "return_off": "0x138", "cases": [{"ret_rva": "0xfaf152", "src": "stackmem:0x130:0x3298"}]}`

### [81] 라인 수적우세 확정 신중도 (`lane_superiority_profile`) — (숨김) · LOGIC_CHANGED

- extra_c057@0x113151f: owner: Location 대응 없음 → repin 단독
- extra_c057@0x113151f: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['cascade.rs:23:10', 'cascade.rs:175:52', 'cascade.rs:242:18', 'cascade.rs:289:14', 'cascade.rs:328:12', 'cascade.rs:346:67'] · 생긴 행 ['ai_utils.rs:22:3', 'cascade.rs:23:10', 'cascade.rs:151:52', 'cascade.rs:218:18', 'cascade.rs:313:67', 'cascade.rs:321:14'])
- extra_c057@0x113151f: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x6e8→0x718 · rbp_off 128→128
- extra_c057@0x113151f: REG_RENAME: 주체 src 0x620 대응 근거 부족 — 사람 확인 (단0 지역 슬롯 슬롯 표 갈림 [(1784, 3), (1768, 2), (1920, 2)] (단0 rbp_off 0x80→0x80))
- extra_c057@0x113151f: REG_RENAME: 주체 team_chk 0x638 → 0x668 재지정 제안 (단0 지역 슬롯 슬롯 23표 +0x6b8→+0x6e8 (소수표 [(1792, 1)]) (단0 rbp_off 0x80→0x80))
- extra_c057@0x113179f: owner: Location 대응 없음 → repin 단독
- extra_c057@0x113179f: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['cascade.rs:23:10', 'cascade.rs:175:52', 'cascade.rs:242:18', 'cascade.rs:289:14', 'cascade.rs:328:12', 'cascade.rs:346:67'] · 생긴 행 ['ai_utils.rs:22:3', 'cascade.rs:23:10', 'cascade.rs:151:52', 'cascade.rs:218:18', 'cascade.rs:313:67', 'cascade.rs:321:14'])
- extra_c057@0x113179f: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x6e8→0x718 · rbp_off 128→128
- extra_c057@0x113179f: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_c057@0x113179f: REG_RENAME: 주체 src 0x620 대응 근거 부족 — 사람 확인 (단0 지역 슬롯 슬롯 표 갈림 [(1784, 3), (1768, 2), (1920, 2)] (단0 rbp_off 0x80→0x80))
- extra_c057@0x113179f: REG_RENAME: 주체 team_chk 0x638 → 0x668 재지정 제안 (단0 지역 슬롯 슬롯 23표 +0x6b8→+0x6e8 (소수표 [(1792, 1)]) (단0 rbp_off 0x80→0x80))
- extra_c057@0x1131a61: owner: Location 대응 없음 → repin 단독
- extra_c057@0x1131a61: COPIES: 값 조각 사본 6→4개 (구 `cmp rdi, 2` · 신 `cmp rbx, 2` 위치 ['0x1200362', '0x1202c88', '0x12031f7', '0x120335e']) — 갈라진 사본마다 지점 추가/삭제 판단
- extra_c057@0x1131a61: REG_RENAME: 창 0번째 명령 레지스터 rdi → rbx
- extra_c057@0x1131a61: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['cascade.rs:23:10', 'cascade.rs:175:52', 'cascade.rs:242:18', 'cascade.rs:289:14', 'cascade.rs:328:12', 'cascade.rs:346:67'] · 생긴 행 ['ai_utils.rs:22:3', 'cascade.rs:23:10', 'cascade.rs:151:52', 'cascade.rs:218:18', 'cascade.rs:313:67', 'cascade.rs:321:14'])
- extra_c057@0x1131a61: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x6e8→0x718 · rbp_off 128→128
- extra_c057@0x1131a61: REG_RENAME: 주체 src 0x620 대응 근거 부족 — 사람 확인 (단0 지역 슬롯 슬롯 표 갈림 [(1784, 3), (1768, 2), (1920, 2)] (단0 rbp_off 0x80→0x80))
- extra_c057@0x1131a61: REG_RENAME: 주체 team_chk 0x638 → 0x668 재지정 제안 (단0 지역 슬롯 슬롯 23표 +0x6b8→+0x6e8 (소수표 [(1792, 1)]) (단0 rbp_off 0x80→0x80))
- 제안 `extra_c057@0x113151f`: rva 0x1202ce9 · src `"mem:rbp:0x620"` · team_chk `"mem:rbp:0x668"`
- 제안 `extra_c057@0x113179f`: rva 0x1202f5b · src `"mem:rbp:0x620"` · team_chk `"mem:rbp:0x668"`
- 제안 `extra_c057@0x1131a61`: rva 0x12031f7 · src `"mem:rbp:0x620"` · team_chk `"mem:rbp:0x668"`

### [82] 라인 갱 콜 이동 상한 (`lane_call_travel_seconds`) — (숨김) · LOGIC_CHANGED

- extra_c058@0xfe4110: 참고: repin MID_OWNER_CG_NONE → 0xfc2160 ≠ 정렬 0xfc2205 (repin 은 동일 오프셋 가정일 수 있음)
- extra_c058@0xfe4110: REG_RENAME: 창 0번째 명령 레지스터 rax → rcx
- extra_c058@0xfe4110: REG_RENAME: 창 0번째 명령 레지스터 rax/rax → rcx/rcx
- extra_c058@0xfe4110: LOGIC_CHANGED: 창 1번째 명령 꼴 변화 `add rax, rax` → `lea rax, [rax + rcx*2]`
- extra_c058@0xfe4110: LOGIC_CHANGED: 소비 명령 변화 `add rax, rax` → `lea rax, [rax + rcx*2]` (reg→reg)
- extra_c058@0xfe4110: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['signal.rs:239:23', 'signal.rs:244:77', 'signal.rs:259:22', 'signal.rs:274:28'] · 생긴 행 ['ai_utils.rs:22:3', 'signal.rs:264:14', 'signal.rs:269:16'])
- extra_c058@0xfe4110: REG_RENAME: owner 프레임 변화 pushes ['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx']→['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'] · sub 0x588→0x598 · rbp_off None→None
- extra_c058@0xfe4110: REG_RENAME: 주체 src r12 대응 근거 부족 — 사람 확인 (신 rcx 가 창 전 0xfc2089 에서 재정의 `mov rcx, qword ptr [rsp + 0x48]`)
- extra_c058@0xfe4110: dynamic 재생성 실패: ValueError('unsupported lea')
- extra_c058@0xfe4110: REG_RENAME: dynamic_hex 는 손으로 만든 형식 — 신 조각 `lea rcx, [rcx + rcx*4]` 에 맞춰 재작성 필요
- 제안 `extra_c058@0xfe4110`: rva 0xfc2205 · src `"reg:r12"` · team_chk `null`

### [83] 실종 알림 신중도 (`mia_notice_caution_profile`) — 라인·이동 · SITE_MISSING

- extra_c060@0x113ee03: owner: Location 대응 없음 → repin 단독
- extra_c060@0x113ee03: SITE_MISSING: owner 0x113bd20→0x1218150 안에서 창 대응 실패 (꼴 후보 0개 []) · 참고: 값 조각 `add rdx, rcx` 와 같은 꼴·즉치 위치 41개 ['0x12183be', '0x121844d', '0x1218498', '0x12184e3', '0x121852e', '0x121856f', '0x12185a8', '0x12189c5'] — 창이 갈라졌거나 명령이 끼었을 수 있음
- extra_c060@0x113ee2e: owner: Location 대응 없음 → repin 단독
- extra_c060@0x113ee2e: COPIES: 정렬 실패 · 같은 꼴 후보 4개 ['0x12183c1', '0x121b2da', '0x121b4bd', '0x121ba3e'] (구 owner 안 3개)
- extra_c060@0x113ee2e: 참고: repin MID_OWNER_CG_NONE → 0x121b25e ≠ 정렬 0x121b2da (repin 은 동일 오프셋 가정일 수 있음)
- extra_c060@0x113ee2e: REG_RENAME: 창 0번째 명령 레지스터 rcx → r8
- extra_c060@0x113ee2e: REG_RENAME: 창 0번째 명령 레지스터 rdx/rcx → r8/r8
- extra_c060@0x113ee2e: REG_RENAME: 창 1번째 명령 레지스터 rcx → rax
- extra_c060@0x113ee2e: REG_RENAME: 창 1번째 명령 레지스터 rax → r8
- extra_c060@0x113ee2e: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['team_plan.rs:516:12', 'team_plan.rs:659:8', 'team_plan.rs:711:17', 'team_plan.rs:720:71', 'team_plan.rs:759:15', 'team_plan.rs:766:46'] · 생긴 행 ['team_plan.rs:540:12', 'team_plan.rs:657:8', 'team_plan.rs:759:13', 'team_plan.rs:766:44', 'team_plan.rs:804:13', 'team_plan.rs:811:44'])
- extra_c060@0x113ee2e: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x3b8→0x3a8 · rbp_off 128→128
- extra_c060@0x113ee2e: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_c060@0x113ee2e: REG_RENAME: 주체 src 0x2a0 → 0x288 재지정 제안 (단0 지역 슬롯 슬롯 10표 +0x320→+0x308 (단0 rbp_off 0x80→0x80))
- extra_c060@0x113ee2e: REG_RENAME: 주체 team_chk rdi 대응 근거 부족 — 사람 확인 (신 rdi 가 창 전 0x12194d4 에서 재정의 `add rdi, 0x18`)
- extra_c060@0x113ee2e: dynamic 재생성 실패: ValueError('unsupported lea')
- extra_c060@0x113ee2e: REG_RENAME: dynamic_hex 는 손으로 만든 형식 — 신 조각 `lea r8, [r8 + r8*4]` 에 맞춰 재작성 필요
- extra_c060@0x113ee42: owner: Location 대응 없음 → repin 단독
- extra_c060@0x113ee42: SITE_MISSING: owner 0x113bd20→0x1218150 안에서 창 대응 실패 (꼴 후보 2개 ['0x121b8e8', '0x121ba52'])
- extra_c060@0x113ee64: owner: Location 대응 없음 → repin 단독
- extra_c060@0x113ee64: 참고: repin MID_OWNER_CG_NONE → 0x121b294 ≠ 정렬 0x121ba74 (repin 은 동일 오프셋 가정일 수 있음)
- extra_c060@0x113ee64: REG_RENAME: 창 0번째 명령 레지스터 rdx → rcx
- extra_c060@0x113ee64: LOGIC_CHANGED: 소비 분기 `ja 0x113ec10` 대상 0x113ec10 → 신 0x121b830 ≠ 기대 ? (대상 명령 정렬 안 됨)
- extra_c060@0x113ee64: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['team_plan.rs:516:12', 'team_plan.rs:659:8', 'team_plan.rs:711:17', 'team_plan.rs:720:71', 'team_plan.rs:759:15', 'team_plan.rs:766:46'] · 생긴 행 ['team_plan.rs:540:12', 'team_plan.rs:657:8', 'team_plan.rs:759:13', 'team_plan.rs:766:44', 'team_plan.rs:804:13', 'team_plan.rs:811:44'])
- extra_c060@0x113ee64: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x3b8→0x3a8 · rbp_off 128→128
- … 외 3건 (review_queue.json)
- 제안 `extra_c060@0x113ee2e`: rva 0x121b2da · src `"mem:rbp:0x288"` · team_chk `"reg:rdi"`
- 제안 `extra_c060@0x113ee64`: rva 0x121ba74 · src `"mem:rbp:0x288"` · team_chk `"reg:rdi"`

### [84] 운영 신호 불사 잔여 허용 (`relay_undying_limit_centiseconds`) — (숨김) · SITE_MISSING

- extra_c061@0xfe0d75: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['relays.rs:773:18', 'relays.rs:784:20'] · 생긴 행 ['relays.rs:747:20', 'relays.rs:852:3'])
- extra_c061@0xfe0d75: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_c061@0xfe0d75: SITE_MISSING: Caller 반환 콜사이트 0xfb27c4 소실 — call 정렬 실패 · 같은 꼴 후보 223 → 호출 대상 0xfbeab0 로 거르면 0
- extra_c061@0xfe0d75: REG_RENAME: 주체 src.cases[0].src 0x32f0 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- extra_c061@0xfe0d75: SITE_MISSING: Caller 반환 콜사이트 0xfc0e65 소실 — call 정렬 실패 · 같은 꼴 후보 223 → 호출 대상 0xfbeab0 로 거르면 0
- extra_c061@0xfe0d75: REG_RENAME: 주체 src.cases[1].src 0x32f0 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- extra_c061@0xfe0d75: SITE_MISSING: Caller 반환 콜사이트 0xfb27c4 소실 — call 정렬 실패 · 같은 꼴 후보 223 → 호출 대상 0xfbeab0 로 거르면 0
- extra_c061@0xfe0d75: REG_RENAME: 주체 team_chk.cases[0].src 0x3298 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- extra_c061@0xfe0d75: SITE_MISSING: Caller 반환 콜사이트 0xfc0e65 소실 — call 정렬 실패 · 같은 꼴 후보 223 → 호출 대상 0xfbeab0 로 거르면 0
- extra_c061@0xfe0d75: REG_RENAME: 주체 team_chk.cases[1].src 0x3298 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- 제안 `extra_c061@0xfe0d75`: rva 0xfbece0 · src `{"kind": "caller", "return_off": "0x568", "cases": [{"ret_rva": "0xfb27c4", "src": "mem:rbp:0x32f0"}, {"ret_rva": "0xfc0e65", "src": "mem:rbp:0x32f0"}]}` · team_chk `{"kind": "caller", "return_off": "0x568", "cases": [{"ret_rva": "0xfb27c4", "src": "mem:rbp:0x3298"}, {"ret_rva": "0xfc0e65", "src": "mem:rbp:0x3298"}]}`

### [85] 갱 후보 포탑·웨이브 경계 (`gank_lane_tower_wave_profile`) — (숨김) · LOGIC_CHANGED

- extra_d001@0x107866c: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['passive_jungle.rs:669:17', 'passive_jungle.rs:669:95'] · 생긴 행 ['ai_utils.rs:22:3', 'passive_jungle.rs:674:43'])
- extra_d001@0x10786ba: 참고: owner aidiff EDITED 이지만 창 ±24 명령은 불변
- extra_d001@0x107861a: 참고: repin MID_OWNER_CG_NONE_caller → 0x127dcaa ≠ 정렬 0x127dca3 (repin 은 동일 오프셋 가정일 수 있음)
- extra_d001@0x107861a: REG_RENAME: 창 0번째 명령 레지스터 r15/ → r14/
- extra_d001@0x107861a: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['passive_jungle.rs:669:17', 'passive_jungle.rs:669:95'] · 생긴 행 ['ai_utils.rs:22:3', 'passive_jungle.rs:674:43'])
- extra_d001@0x107861a: dynamic 재생성 실패: ValueError('unsupported cmp memory')
- extra_d001@0x107861a: REG_RENAME: dynamic_hex 는 손으로 만든 형식 — 신 조각 `cmp dword ptr [r14 + 0x70], 1` 에 맞춰 재작성 필요
- extra_d001@0x10786c9: 참고: repin MID_OWNER_CG_NONE_caller → 0x127dd59 ≠ 정렬 0x127dd52 (repin 은 동일 오프셋 가정일 수 있음)
- extra_d001@0x10786c9: REG_RENAME: 창 0번째 명령 레지스터 r15/ → r14/
- extra_d001@0x10786c9: 참고: owner aidiff EDITED 이지만 창 ±24 명령은 불변
- extra_d001@0x10786c9: dynamic 재생성 실패: ValueError('unsupported cmp memory')
- extra_d001@0x10786c9: REG_RENAME: dynamic_hex 는 손으로 만든 형식 — 신 조각 `cmp qword ptr [r14 + 0x60], 0xbb8` 에 맞춰 재작성 필요
- 제안 `extra_d001@0x107866c`: rva 0x127dcf5 · src `{"kind": "caller", "return_off": "0x148", "cases": [{"ret_rva": "0x10ec30d", "src": "stackmem:140:-8"}]}` · team_chk `null`
- 제안 `extra_d001@0x107861a`: rva 0x127dca3 · src `{"kind": "caller", "return_off": "0x148", "cases": [{"ret_rva": "0x10ec30d", "src": "stackmem:140:-8"}]}` · team_chk `null`
- 제안 `extra_d001@0x10786c9`: rva 0x127dd52 · src `{"kind": "caller", "return_off": "0x148", "cases": [{"ret_rva": "0x10ec30d", "src": "stackmem:140:-8"}]}` · team_chk `null`

### [86] 선두 아군 미니언 대기 거리 (`lane_wait_front_minion_distance`) — 라인·이동 · LOGIC_CHANGED

- extra_d002@0x10fc446: owner: Location 대응 없음 → repin 단독
- extra_d002@0x10fc446: BLOCK: repin 바이트 유일검색 BYTES_UNIQUE(12B) → 0x10d8184 ≠ 정렬 0x11ed4e8
- extra_d002@0x10fc446: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['line_wait.rs:43:8', 'line_wait.rs:45:17', 'line_wait.rs:45:52'] · 생긴 행 [])
- extra_d002@0x10fc446: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x1d8→0x1c8 · rbp_off 128→128
- extra_d002@0x10fc446: REG_RENAME: 주체 src 0x1c0 → 0x1b0 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- extra_d002@0x10fcb88: owner: Location 대응 없음 → repin 단독
- extra_d002@0x10fcb88: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['line_wait.rs:43:8', 'line_wait.rs:45:17', 'line_wait.rs:45:52'] · 생긴 행 [])
- extra_d002@0x10fcb88: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x1d8→0x1c8 · rbp_off 128→128
- extra_d002@0x10fcb88: REG_RENAME: 주체 src 0x1c0 → 0x1b0 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- 제안 `extra_d002@0x10fc446`: rva 0x11ed4e8 · src `"mem:rbp:0x1b0"` · team_chk `null`
- 제안 `extra_d002@0x10fcb88`: rva 0x11edbdf · src `"mem:rbp:0x1b0"` · team_chk `null`

### [87] 서폿 로밍 원딜 최소 체력 (`support_roam_adc_min_hp`) — (숨김) · SITE_MISSING

- extra_d004@0xff19d8: SITE_MISSING: Caller 반환 콜사이트 0xfc107a 소실 — call 정렬 실패 · 같은 꼴 후보 223 → 호출 대상 0xfce730 로 거르면 0
- extra_d004@0xff19d8: REG_RENAME: 주체 src.cases[0].src 0x50 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- extra_d004@0xff19d8: SITE_MISSING: Caller 반환 콜사이트 0xfb3dd7 소실 — call 정렬 실패 · 같은 꼴 후보 223 → 호출 대상 0xfce730 로 거르면 0
- extra_d004@0xff19d8: REG_RENAME: 주체 src.cases[1].src 0x50 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- extra_d004@0xff19d8: SITE_MISSING: Caller 반환 콜사이트 0xfc107a 소실 — call 정렬 실패 · 같은 꼴 후보 223 → 호출 대상 0xfce730 로 거르면 0
- extra_d004@0xff19d8: REG_RENAME: 주체 team_chk.cases[0].src 0x50 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- extra_d004@0xff19d8: SITE_MISSING: Caller 반환 콜사이트 0xfb3dd7 소실 — call 정렬 실패 · 같은 꼴 후보 223 → 호출 대상 0xfce730 로 거르면 0
- extra_d004@0xff19d8: REG_RENAME: 주체 team_chk.cases[1].src 0x50 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- 제안 `extra_d004@0xff19d8`: rva 0xfcea42 · src `{"kind": "caller", "return_off": "0x88", "cases": [{"ret_rva": "0xfc107a", "src": "stackmem:0x50:0x32f0"}, {"ret_rva": "0xfb3dd7", "src": "stackmem:0x50:0x32f0"}]}` · team_chk `{"kind": "caller", "return_off": "0x88", "cases": [{"ret_rva": "0xfc107a", "src": "stackmem:0x50:0x3298"}, {"ret_rva": "0xfb3dd7", "src": "stackmem:0x50:0x3298"}]}`

### [91] 같은라인 동료 근접반경 (`same_lane_partner_radius`) — 라인·이동 · SITE_MISSING

- extra_n004@0x118b854: SITE_MISSING: Caller 반환 콜사이트 0xfb6e74 소실 — call 정렬 실패 · 같은 꼴 후보 223 → 호출 대상 0x109c130 로 거르면 0
- extra_n004@0x118b854: REG_RENAME: 주체 src.cases[0].src 0x32f0 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- extra_n004@0x118b854: REG_RENAME: Caller 콜사이트 0xfcebad → 0xface87 변화 — caller 콜사이트 ±24 명령 다름
- extra_n004@0x118b854: REG_RENAME: Caller 콜사이트 0xfd0664 → 0xfae87a 변화 — caller 콜사이트 ±24 명령 다름
- extra_n004@0x118b909: SITE_MISSING: Caller 반환 콜사이트 0xfb6e74 소실 — call 정렬 실패 · 같은 꼴 후보 223 → 호출 대상 0x109c130 로 거르면 0
- extra_n004@0x118b909: REG_RENAME: 주체 src.cases[0].src 0x32f0 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- extra_n004@0x118b909: REG_RENAME: Caller 콜사이트 0xfcebad → 0xface87 변화 — caller 콜사이트 ±24 명령 다름
- extra_n004@0x118b909: REG_RENAME: Caller 콜사이트 0xfd0664 → 0xfae87a 변화 — caller 콜사이트 ±24 명령 다름
- extra_n004@0x118b9be: SITE_MISSING: Caller 반환 콜사이트 0xfb6e74 소실 — call 정렬 실패 · 같은 꼴 후보 223 → 호출 대상 0x109c130 로 거르면 0
- extra_n004@0x118b9be: REG_RENAME: 주체 src.cases[0].src 0x32f0 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- extra_n004@0x118b9be: REG_RENAME: Caller 콜사이트 0xfcebad → 0xface87 변화 — caller 콜사이트 ±24 명령 다름
- extra_n004@0x118b9be: REG_RENAME: Caller 콜사이트 0xfd0664 → 0xfae87a 변화 — caller 콜사이트 ±24 명령 다름
- extra_n004@0x118ba73: SITE_MISSING: Caller 반환 콜사이트 0xfb6e74 소실 — call 정렬 실패 · 같은 꼴 후보 223 → 호출 대상 0x109c130 로 거르면 0
- extra_n004@0x118ba73: REG_RENAME: 주체 src.cases[0].src 0x32f0 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- extra_n004@0x118ba73: REG_RENAME: Caller 콜사이트 0xfcebad → 0xface87 변화 — caller 콜사이트 ±24 명령 다름
- extra_n004@0x118ba73: REG_RENAME: Caller 콜사이트 0xfd0664 → 0xfae87a 변화 — caller 콜사이트 ±24 명령 다름
- extra_n004@0x118bb1c: SITE_MISSING: Caller 반환 콜사이트 0xfb6e74 소실 — call 정렬 실패 · 같은 꼴 후보 223 → 호출 대상 0x109c130 로 거르면 0
- extra_n004@0x118bb1c: REG_RENAME: 주체 src.cases[0].src 0x32f0 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- extra_n004@0x118bb1c: REG_RENAME: Caller 콜사이트 0xfcebad → 0xface87 변화 — caller 콜사이트 ±24 명령 다름
- extra_n004@0x118bb1c: REG_RENAME: Caller 콜사이트 0xfd0664 → 0xfae87a 변화 — caller 콜사이트 ±24 명령 다름
- 제안 `extra_n004@0x118b854`: rva 0x109c204 · src `{"kind": "caller", "return_off": "0x58", "cases": [{"ret_rva": "0xfb6e74", "src": "mem:rbp:0x32f0"}, {"ret_rva": "0xface87", "src": "mem:rbp:0x1500"}, {"ret_rva": "0xfae87a", "src": "mem:rbp:0x1500"}]}` · team_chk `null`
- 제안 `extra_n004@0x118b909`: rva 0x109c2b9 · src `{"kind": "caller", "return_off": "0x58", "cases": [{"ret_rva": "0xfb6e74", "src": "mem:rbp:0x32f0"}, {"ret_rva": "0xface87", "src": "mem:rbp:0x1500"}, {"ret_rva": "0xfae87a", "src": "mem:rbp:0x1500"}]}` · team_chk `null`
- 제안 `extra_n004@0x118b9be`: rva 0x109c36e · src `{"kind": "caller", "return_off": "0x58", "cases": [{"ret_rva": "0xfb6e74", "src": "mem:rbp:0x32f0"}, {"ret_rva": "0xface87", "src": "mem:rbp:0x1500"}, {"ret_rva": "0xfae87a", "src": "mem:rbp:0x1500"}]}` · team_chk `null`
- 제안 `extra_n004@0x118ba73`: rva 0x109c423 · src `{"kind": "caller", "return_off": "0x58", "cases": [{"ret_rva": "0xfb6e74", "src": "mem:rbp:0x32f0"}, {"ret_rva": "0xface87", "src": "mem:rbp:0x1500"}, {"ret_rva": "0xfae87a", "src": "mem:rbp:0x1500"}]}` · team_chk `null`
- 제안 `extra_n004@0x118bb1c`: rva 0x109c4cc · src `{"kind": "caller", "return_off": "0x58", "cases": [{"ret_rva": "0xfb6e74", "src": "mem:rbp:0x32f0"}, {"ret_rva": "0xface87", "src": "mem:rbp:0x1500"}, {"ret_rva": "0xfae87a", "src": "mem:rbp:0x1500"}]}` · team_chk `null`

### [92] 지원 기술 평가 0 감점 (`support_zero_net_penalty`) — 라인·이동 · SITE_MISSING

- extra_n005@0xf84812: SITE_MISSING: owner 0xf81400→0x11b7cb0 안에서 창 대응 실패 (꼴 후보 6개 ['0x11b7cfa', '0x11b7ea1', '0x11b8482', '0x11b9096', '0x11b9811', '0x11b9c7b'])
- extra_n005@0xf762a0: REG_RENAME: 창 0번째 명령 레지스터 rcx → rdx
- extra_n005@0xf762a0: LOGIC_CHANGED: 소비 명령 변화 `cmovg rax, rcx` → `cmovne rdx, rax` (reg→overwritten)
- extra_n005@0xf762a0: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['action_score.rs:2544:9', 'action_score.rs:2544:16', 'action_score.rs:2661:20', 'action_score.rs:2665:23', 'action_score.rs:2674:35'] · 생긴 행 ['action_score.rs:2524:9', 'action_score.rs:2524:16', 'action_score.rs:2558:18', 'action_score.rs:2562:21', 'action_score.rs:2571:33'])
- extra_n005@0xf762a0: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x638→0x658 · rbp_off 128→128
- extra_n005@0xf762a0: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_n005@0xf762a0: REG_RENAME: 주체 src 0x510 → 0x540 재지정 제안 (단0 지역 슬롯 슬롯 8표 +0x590→+0x5c0 (단0 rbp_off 0x80→0x80))
- 제안 `extra_n005@0xf762a0`: rva 0x11c23f4 · src `"mem:rbp:0x540"` · team_chk `null`

### [93] 캠프 재생성 전 갱·귀환 검토 여유(초) (`camp_deadline_arrival_seconds`) — 정글 · SITE_MISSING

- extra_n006@0x1095f75: owner: owner 대응 불일치: Location 0x127fc60 ≠ repin 0x1299c30 (Location 채택)
- extra_n006@0x1095f75: SITE_MISSING: owner 0x1095cd0→0x127fc60 안에서 창 대응 실패 (꼴 후보 12개 ['0x1280373', '0x1280aac', '0x1280d90', '0x1280f16', '0x1280f7f', '0x1280fc2', '0x1281005', '0x1281048'])

### [94] 넥서스 끝내기 아군 집결 반경 (`enemy_base_allies_radius`) — 갱·로밍 · OWNER_MISSING

- extra_n007@0x12b7dcd: OWNER_MISSING: owner 0x12b7d80 대응 없음 (Location LOC_GONE · repin NONE skel 후보0 / head후보 0 | midpin A:ALIGN_AMBIG 0.10/0.09)

### [95] 강 건너 매복 경유 거리 (`ambush_wait_accept_radius`) — 갱·로밍 · LOGIC_CHANGED

- extra_n008@0x12e327e: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['hide.rs:45:95', 'hide.rs:48:24', 'hide.rs:151:17', 'hide.rs:151:95', 'hide.rs:223:69', 'hide.rs:223:121'] · 생긴 행 ['ai_utils.rs:22:3', 'hide.rs:45:24', 'hide.rs:53:43', 'hide.rs:154:47', 'hide.rs:162:45', 'hide.rs:178:45'])
- extra_n008@0x12e327e: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x25a8→0x24f8 · rbp_off 128→128
- extra_n008@0x12e327e: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_n008@0x12e327e: REG_RENAME: 주체 src 0x2590 → 0x24e0 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- extra_n008@0x12e3784: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['hide.rs:45:95', 'hide.rs:48:24', 'hide.rs:151:17', 'hide.rs:151:95', 'hide.rs:223:69', 'hide.rs:223:121'] · 생긴 행 ['ai_utils.rs:22:3', 'hide.rs:45:24', 'hide.rs:53:43', 'hide.rs:154:47', 'hide.rs:162:45', 'hide.rs:178:45'])
- extra_n008@0x12e3784: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x25a8→0x24f8 · rbp_off 128→128
- extra_n008@0x12e3784: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_n008@0x12e3784: REG_RENAME: 주체 src 0x2590 → 0x24e0 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- 제안 `extra_n008@0x12e327e`: rva 0x11e983a · src `"mem:rbp:24e0"` · team_chk `null`
- 제안 `extra_n008@0x12e3784`: rva 0x11ea1e2 · src `"mem:rbp:24e0"` · team_chk `null`

### [96] 등록 추적대상의 사거리 밖 추격 가산 (`tracked_target_chase_bonus`) — 전투·생존 · LOGIC_CHANGED

- extra_n009@0xfa4aa2: 참고: repin MID_OWNER_CG_NONE → 0x11ec642 ≠ 정렬 0x11ec296 (repin 은 동일 오프셋 가정일 수 있음)
- extra_n009@0xfa4aa2: REG_RENAME: 창 0번째 명령 레지스터 r12/ → rsi/
- extra_n009@0xfa4aa2: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['battle.rs:727:17', 'battle.rs:727:95', 'battle.rs:733:62', 'battle.rs:760:108', 'battle.rs:775:109', 'battle.rs:779:43'] · 생긴 행 ['ai_utils.rs:22:3', 'battle.rs:669:56', 'battle.rs:707:50', 'battle.rs:796:43', 'battle.rs:803:97', 'battle.rs:810:98'])
- extra_n009@0xfa4aa2: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x228→0x238 · rbp_off 128→128
- extra_n009@0xfa4aa2: REG_RENAME: 주체 src 0x210 → 0x220 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- extra_n009@0xfa4aa2: dynamic 재생성 실패: ValueError('unsupported lea')
- extra_n009@0xfa4aa2: REG_RENAME: dynamic_hex 는 손으로 만든 형식 — 신 조각 `lea rcx, [rsi + 0xa]` 에 맞춰 재작성 필요
- 제안 `extra_n009@0xfa4aa2`: rva 0x11ec296 · src `"mem:rbp:0x220"` · team_chk `null`

### [97] 챔피언 대상 궁극기 낭비 억제 감점 (`champion_ultimate_waste_penalty`) — 전투·생존 · SITE_MISSING

- extra_n010@0xfa5301: SITE_MISSING: owner 0xfa3b70→0x11eb710 안에서 창 대응 실패 (꼴 후보 2개 ['0x11ebaa2', '0x11ec1e7']) · 참고: 값 조각 `add r12, -0x1e` 와 같은 꼴·즉치 위치 2개 ['0x11ebb1a', '0x11ecc97'] — 창이 갈라졌거나 명령이 끼었을 수 있음
- extra_n010@0xfa52ed: SITE_MISSING: owner 0xfa3b70→0x11eb710 안에서 창 대응 실패 (꼴 후보 2개 ['0x11ec113', '0x11ec1f0'])

### [99] 투사체 도달 예측 단축(틱) (`skill_arrival_prediction_margin`) — 위치·기술 · LOGIC_CHANGED

- extra_n012@0x1189743: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['cast.rs:52:15', 'cast.rs:52:93'] · 생긴 행 ['ai_utils.rs:22:3', 'cast.rs:31:41'])
- 제안 `extra_n012@0x1189743`: rva 0x1101613 · src `"reg:rdi"` · team_chk `"mem:rsp:0x50"`

### [100] 넥서스 직행 거리(%) (`nexus_finish_start_range`) — 푸시·타워 · REG_RENAME

- extra_e001@0x111f687: REG_RENAME: Caller 콜사이트 0xfd9634 → 0xfb82cb 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 3224, 3288, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 3256, 3320, 128); caller 콜사이트 ±24 명령 다름
- extra_e001@0x111f687: REG_RENAME: 주체 src.cases[0].src 0xbe0 → 0xc00 재지정 제안 (단1 지역 슬롯 슬롯 17표 +0xc60→+0xc80 (소수표 [(3360, 1), (3208, 1)]) (단1 rbp_off 0x80→0x80))
- extra_e001@0x111f687: REG_RENAME: Caller 콜사이트 0xf4247c → 0x10bfe62 변화 — caller 콜사이트 ±24 명령 다름
- extra_e001@0x111f687: REG_RENAME: 주체 src.cases[1].src 0x290 대응 근거 부족 — 사람 확인 (단1 지역 슬롯 슬롯 표 갈림 [(752, 5), (768, 3), (440, 2), (792, 2)] (단1 rbp_off 0x80→0x80))
- extra_e001@0x111f687: REG_RENAME: Caller 콜사이트 0x10b2c7c → 0x10a89bc 변화 — caller 콜사이트 ±24 명령 다름
- extra_e001@0x111f687: REG_RENAME: Caller 콜사이트 0xfd9634 → 0xfb82cb 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 3224, 3288, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 3256, 3320, 128); caller 콜사이트 ±24 명령 다름
- extra_e001@0x111f687: REG_RENAME: 주체 team_chk.cases[0].src 0xbb8 → 0xbc8 재지정 제안 (단1 지역 슬롯 슬롯 8표 +0xc38→+0xc48 (단1 rbp_off 0x80→0x80))
- extra_e001@0x111f687: REG_RENAME: Caller 콜사이트 0xf4247c → 0x10bfe62 변화 — caller 콜사이트 ±24 명령 다름
- extra_e001@0x111f687: REG_RENAME: Caller 콜사이트 0x10b2c7c → 0x10a89bc 변화 — caller 콜사이트 ±24 명령 다름
- extra_e001@0x111f6b1: REG_RENAME: Caller 콜사이트 0xfd9634 → 0xfb82cb 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 3224, 3288, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 3256, 3320, 128); caller 콜사이트 ±24 명령 다름
- extra_e001@0x111f6b1: REG_RENAME: 주체 src.cases[0].src 0xbe0 → 0xc00 재지정 제안 (단1 지역 슬롯 슬롯 17표 +0xc60→+0xc80 (소수표 [(3360, 1), (3208, 1)]) (단1 rbp_off 0x80→0x80))
- extra_e001@0x111f6b1: REG_RENAME: Caller 콜사이트 0xf4247c → 0x10bfe62 변화 — caller 콜사이트 ±24 명령 다름
- extra_e001@0x111f6b1: REG_RENAME: 주체 src.cases[1].src 0x290 대응 근거 부족 — 사람 확인 (단1 지역 슬롯 슬롯 표 갈림 [(752, 5), (768, 3), (440, 2), (792, 2)] (단1 rbp_off 0x80→0x80))
- extra_e001@0x111f6b1: REG_RENAME: Caller 콜사이트 0x10b2c7c → 0x10a89bc 변화 — caller 콜사이트 ±24 명령 다름
- extra_e001@0x111f6b1: REG_RENAME: Caller 콜사이트 0xfd9634 → 0xfb82cb 변화 — caller 프레임 (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 3224, 3288, 128) → (('rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'), 3256, 3320, 128); caller 콜사이트 ±24 명령 다름
- extra_e001@0x111f6b1: REG_RENAME: 주체 team_chk.cases[0].src 0xbb8 → 0xbc8 재지정 제안 (단1 지역 슬롯 슬롯 8표 +0xc38→+0xc48 (단1 rbp_off 0x80→0x80))
- extra_e001@0x111f6b1: REG_RENAME: Caller 콜사이트 0xf4247c → 0x10bfe62 변화 — caller 콜사이트 ±24 명령 다름
- extra_e001@0x111f6b1: REG_RENAME: Caller 콜사이트 0x10b2c7c → 0x10a89bc 변화 — caller 콜사이트 ±24 명령 다름
- 제안 `extra_e001@0x111f687`: rva 0x1210237 · src `{"kind": "caller", "return_off": "0x48", "cases": [{"ret_rva": "0xfb82cb", "src": "mem:rbp:0xc00"}, {"ret_rva": "0x10bfe62", "src": "mem:rbp:0x290"}, {"ret_rva": "0x10a89bc", "src": "stack:0xd0"}]}` · team_chk `{"kind": "caller", "return_off": "0x48", "cases": [{"ret_rva": "0xfb82cb", "src": "mem:rbp:0xbc8"}, {"ret_rva": "0x10bfe62", "src": "mem:rbp:0x258"}, {"ret_rva": "0x10a89bc", "src": "stack:0x28"}]}`
- 제안 `extra_e001@0x111f6b1`: rva 0x1210261 · src `{"kind": "caller", "return_off": "0x48", "cases": [{"ret_rva": "0xfb82cb", "src": "mem:rbp:0xc00"}, {"ret_rva": "0x10bfe62", "src": "mem:rbp:0x290"}, {"ret_rva": "0x10a89bc", "src": "stack:0xd0"}]}` · team_chk `{"kind": "caller", "return_off": "0x48", "cases": [{"ret_rva": "0xfb82cb", "src": "mem:rbp:0xbc8"}, {"ret_rva": "0x10bfe62", "src": "mem:rbp:0x258"}, {"ret_rva": "0x10a89bc", "src": "stack:0x28"}]}`

### [101] 판단력 낮을 때 마무리 신중도(%) (`weak_team_finish_caution`) — 푸시·타워 · SITE_MISSING

- extra_e002@0x116360f: owner: Location 대응 없음 → repin 단독
- extra_e002@0x116360f: SITE_MISSING: Caller 반환 콜사이트 0x11251d3 소실 — call 정렬 실패 · 같은 꼴 후보 25 → 호출 대상 0x11954f0 로 거르면 0
- extra_e002@0x116360f: REG_RENAME: 주체 src.cases[0].src 0x68 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- extra_e002@0x116360f: SITE_MISSING: Caller 반환 콜사이트 0x1134e16 소실 — caller 함수 대응 없음(NONE skel 후보0 / head후보 0 | midpin A:ALIGN_AMBIG 0.19/0.05)
- extra_e002@0x116360f: REG_RENAME: 주체 src.cases[1].src 0x60 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- extra_e002@0x116360f: REG_RENAME: Caller 콜사이트 0x1099e4f → 0x106615c 변화 — caller 프레임 (('r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'), 216, 280, None) → (('r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'), 200, 264, None); caller 콜사이트 ±24 명령 다름
- extra_e002@0x116360f: SITE_MISSING: Caller 반환 콜사이트 0x1124d55 소실 — call 정렬 실패 · 같은 꼴 후보 25 → 호출 대상 0x11954f0 로 거르면 0
- extra_e002@0x116360f: REG_RENAME: 주체 src.cases[3].src 0x68 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- extra_e002@0x116360f: REG_RENAME: 주체 team_chk r14 대응 근거 부족 — 사람 확인 (근거 명령 대응 없음(정의 0x1163549 `mov r14, qword ptr [r14 + 0x880]`))
- extra_e002@0x1163645: owner: Location 대응 없음 → repin 단독
- extra_e002@0x1163645: SITE_MISSING: Caller 반환 콜사이트 0x11251d3 소실 — call 정렬 실패 · 같은 꼴 후보 25 → 호출 대상 0x11954f0 로 거르면 0
- extra_e002@0x1163645: REG_RENAME: 주체 src.cases[0].src 0x68 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- extra_e002@0x1163645: SITE_MISSING: Caller 반환 콜사이트 0x1134e16 소실 — caller 함수 대응 없음(NONE skel 후보0 / head후보 0 | midpin A:ALIGN_AMBIG 0.19/0.05)
- extra_e002@0x1163645: REG_RENAME: 주체 src.cases[1].src 0x60 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- extra_e002@0x1163645: REG_RENAME: Caller 콜사이트 0x1099e4f → 0x106615c 변화 — caller 프레임 (('r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'), 216, 280, None) → (('r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'), 200, 264, None); caller 콜사이트 ±24 명령 다름
- extra_e002@0x1163645: SITE_MISSING: Caller 반환 콜사이트 0x1124d55 소실 — call 정렬 실패 · 같은 꼴 후보 25 → 호출 대상 0x11954f0 로 거르면 0
- extra_e002@0x1163645: REG_RENAME: 주체 src.cases[3].src 0x68 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- extra_e002@0x1163645: REG_RENAME: 주체 team_chk r14 대응 근거 부족 — 사람 확인 (근거 명령 대응 없음(정의 0x1163549 `mov r14, qword ptr [r14 + 0x880]`))
- 제안 `extra_e002@0x116360f`: rva 0x11955ff · src `{"kind": "caller", "return_off": "0x88", "cases": [{"ret_rva": "0x11251d3", "src": "stack:0x68"}, {"ret_rva": "0x1134e16", "src": "stack:0x60"}, {"ret_rva": "0x106615c", "src": "stack:0x68"}, {"ret_rva": "0x1124d55", "src": "stack:0x68"}]}` · team_chk `"reg:r14"`
- 제안 `extra_e002@0x1163645`: rva 0x1195635 · src `{"kind": "caller", "return_off": "0x88", "cases": [{"ret_rva": "0x11251d3", "src": "stack:0x68"}, {"ret_rva": "0x1134e16", "src": "stack:0x60"}, {"ret_rva": "0x106615c", "src": "stack:0x68"}, {"ret_rva": "0x1124d55", "src": "stack:0x68"}]}` · team_chk `"reg:r14"`

### [102] 적 접근 시 교전 요청 거리(%) (`enemy_approach_engage_range`) — 전투·생존 · LOGIC_CHANGED

- extra_e003@0xfdc854: REG_RENAME: 창 0번째 명령 레지스터 r13 → rax
- extra_e003@0xfdc854: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['engage.rs:299:95', 'engage.rs:465:17', 'engage.rs:465:95', 'engage.rs:950:16', 'engage.rs:1225:99', 'engage.rs:1227:14'] · 생긴 행 ['ai_utils.rs:22:3', 'engage.rs:86:43', 'engage.rs:303:43', 'engage.rs:468:43', 'engage.rs:948:12', 'engage.rs:1231:12'])
- extra_e003@0xfdc854: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0xc98→0xcb8 · rbp_off 128→128
- extra_e003@0xfdc854: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_e003@0xfdc854: REG_RENAME: 주체 src 0xbe0 대응 근거 부족 — 사람 확인 (단0 지역 슬롯 슬롯 표 갈림 [(3200, 3), (3144, 2), (3208, 1)] (단0 rbp_off 0x80→0x80))
- extra_e003@0xfdc854: REG_RENAME: 주체 team_chk 0xbb8 대응 근거 부족 — 사람 확인 (단0 지역 슬롯 슬롯 근거 없음 (단0 rbp_off 0x80→0x80))
- extra_e003@0xfdc854: REG_RENAME: dynamic_hex 는 손으로 만든 형식 — 신 조각 `movabs rax, 0xc5115f100` 에 맞춰 재작성 필요
- extra_e003@0xfdcfa6: COPIES: 같은 꼴 사본 10→12개 (신 ['0xfb6982', '0xfb6aa3', '0xfb7819', '0xfb85b4', '0xfb8dcc', '0xfb99e1', '0xfbbace', '0xfbbba8'])
- extra_e003@0xfdcfa6: COPIES: 값 조각 사본 10→12개 (구 `movabs rdx, 0xe8d4a5100` · 신 `movabs rdx, 0xe8d4a5100` 위치 ['0xfb6982', '0xfb6aa3', '0xfb7819', '0xfb85b4', '0xfb8dcc', '0xfb99e1', '0xfbbace', '0xfbbba8']) — 갈라진 사본마다 지점 추가/삭제 판단
- extra_e003@0xfdcfa6: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['engage.rs:299:95', 'engage.rs:465:17', 'engage.rs:465:95', 'engage.rs:950:16', 'engage.rs:1225:99', 'engage.rs:1227:14'] · 생긴 행 ['ai_utils.rs:22:3', 'engage.rs:86:43', 'engage.rs:303:43', 'engage.rs:468:43', 'engage.rs:948:12', 'engage.rs:1231:12'])
- extra_e003@0xfdcfa6: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0xc98→0xcb8 · rbp_off 128→128
- extra_e003@0xfdcfa6: REG_RENAME: 주체 src 0xbe0 → 0xc00 재지정 제안 (단0 지역 슬롯 슬롯 4표 +0xc60→+0xc80 (소수표 [(3144, 2), (3208, 1)]) (단0 rbp_off 0x80→0x80))
- extra_e003@0xfdcfa6: REG_RENAME: 주체 team_chk 0xbb8 → 0xbc8 재지정 제안 (단0 지역 슬롯 슬롯 2표 +0xc38→+0xc48 (단0 rbp_off 0x80→0x80))
- extra_e003@0xfdd080: COPIES: 같은 꼴 사본 10→12개 (신 ['0xfb6982', '0xfb6aa3', '0xfb7819', '0xfb85b4', '0xfb8dcc', '0xfb99e1', '0xfbbace', '0xfbbba8'])
- extra_e003@0xfdd080: COPIES: 값 조각 사본 10→12개 (구 `movabs rdx, 0xe8d4a5100` · 신 `movabs rdx, 0xe8d4a5100` 위치 ['0xfb6982', '0xfb6aa3', '0xfb7819', '0xfb85b4', '0xfb8dcc', '0xfb99e1', '0xfbbace', '0xfbbba8']) — 갈라진 사본마다 지점 추가/삭제 판단
- extra_e003@0xfdd080: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['engage.rs:299:95', 'engage.rs:465:17', 'engage.rs:465:95', 'engage.rs:950:16', 'engage.rs:1225:99', 'engage.rs:1227:14'] · 생긴 행 ['ai_utils.rs:22:3', 'engage.rs:86:43', 'engage.rs:303:43', 'engage.rs:468:43', 'engage.rs:948:12', 'engage.rs:1231:12'])
- extra_e003@0xfdd080: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0xc98→0xcb8 · rbp_off 128→128
- extra_e003@0xfdd080: REG_RENAME: 주체 src 0xbe0 → 0xc00 재지정 제안 (단0 지역 슬롯 슬롯 4표 +0xc60→+0xc80 (소수표 [(3120, 1), (3184, 1), (3144, 1)]) (단0 rbp_off 0x80→0x80))
- extra_e003@0xfdd080: REG_RENAME: 주체 team_chk 0xbb8 → 0xbc8 재지정 제안 (단0 지역 슬롯 슬롯 2표 +0xc38→+0xc48 (소수표 [(3056, 1)]) (단0 rbp_off 0x80→0x80))
- extra_e003@0xfdd15a: COPIES: 같은 꼴 사본 10→12개 (신 ['0xfb6982', '0xfb6aa3', '0xfb7819', '0xfb85b4', '0xfb8dcc', '0xfb99e1', '0xfbbace', '0xfbbba8'])
- extra_e003@0xfdd15a: COPIES: 값 조각 사본 10→12개 (구 `movabs rdx, 0xe8d4a5100` · 신 `movabs rdx, 0xe8d4a5100` 위치 ['0xfb6982', '0xfb6aa3', '0xfb7819', '0xfb85b4', '0xfb8dcc', '0xfb99e1', '0xfbbace', '0xfbbba8']) — 갈라진 사본마다 지점 추가/삭제 판단
- extra_e003@0xfdd15a: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['engage.rs:299:95', 'engage.rs:465:17', 'engage.rs:465:95', 'engage.rs:950:16', 'engage.rs:1225:99', 'engage.rs:1227:14'] · 생긴 행 ['ai_utils.rs:22:3', 'engage.rs:86:43', 'engage.rs:303:43', 'engage.rs:468:43', 'engage.rs:948:12', 'engage.rs:1231:12'])
- extra_e003@0xfdd15a: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0xc98→0xcb8 · rbp_off 128→128
- extra_e003@0xfdd15a: REG_RENAME: 주체 src 0xbe0 → 0xc00 재지정 제안 (단0 지역 슬롯 슬롯 4표 +0xc60→+0xc80 (소수표 [(3120, 1), (3184, 1), (3144, 1)]) (단0 rbp_off 0x80→0x80))
- … 외 45건 (review_queue.json)
- 제안 `extra_e003@0xfdc854`: rva 0xfbb65a · src `"mem:rbp:0xbe0"` · team_chk `"mem:rbp:0xbb8"`
- 제안 `extra_e003@0xfdcfa6`: rva 0xfbbace · src `"mem:rbp:0xc00"` · team_chk `"mem:rbp:0xbc8"`
- 제안 `extra_e003@0xfdd080`: rva 0xfbbba8 · src `"mem:rbp:0xc00"` · team_chk `"mem:rbp:0xbc8"`
- 제안 `extra_e003@0xfdd15a`: rva 0xfbbc82 · src `"mem:rbp:0xc00"` · team_chk `"mem:rbp:0xbc8"`
- 제안 `extra_e003@0xfdd234`: rva 0xfbbd5c · src `"mem:rbp:0xc00"` · team_chk `"mem:rbp:0xbc8"`
- 제안 `extra_e003@0xfdd30a`: rva 0xfbbe36 · src `"mem:rbp:0xc00"` · team_chk `"mem:rbp:0xbc8"`
- 제안 `extra_e003@0xfdcc04`: rva 0xfbb733 · src `"mem:rbp:0xc00"` · team_chk `"mem:rbp:0xbc8"`
- 제안 `extra_e003@0xfdcca4`: rva 0xfbb7cd · src `"mem:rbp:0xc00"` · team_chk `"mem:rbp:0xbc8"`
- 제안 `extra_e003@0xfdcd44`: rva 0xfbb867 · src `"mem:rbp:0xc00"` · team_chk `"mem:rbp:0xbc8"`
- 제안 `extra_e003@0xfdcde4`: rva 0xfbb901 · src `"mem:rbp:0xc00"` · team_chk `"mem:rbp:0xbc8"`
- 제안 `extra_e003@0xfdce8c`: rva 0xfbb9a3 · src `"mem:rbp:0xc00"` · team_chk `"mem:rbp:0xbc8"`

### [103] 솔로킬 시도 시 적 확인 거리(%) (`pre_gank_enemy_check_range`) — 갱·로밍 · SITE_MISSING

- extra_e004@0xfde1f0: COPIES: 정렬 실패 · 같은 꼴 후보 12개 ['0xfb6982', '0xfb6aa3', '0xfb7819', '0xfb85b4', '0xfb8dcc', '0xfb99e1', '0xfbbace', '0xfbbba8'] (구 owner 안 10개)
- extra_e004@0xfde1f0: COPIES: 값 조각 사본 10→12개 (구 `movabs rcx, 0xe8d4a5100` · 신 `movabs rdx, 0xe8d4a5100` 위치 ['0xfb6982', '0xfb6aa3', '0xfb7819', '0xfb85b4', '0xfb8dcc', '0xfb99e1', '0xfbbace', '0xfbbba8']) — 갈라진 사본마다 지점 추가/삭제 판단
- extra_e004@0xfde1f0: REG_RENAME: 창 0번째 명령 레지스터 rcx → rdx
- extra_e004@0xfde1f0: LOGIC_CHANGED: 소비 명령 변화 `cmove rax, rcx` → `cmp r9, rdx` (reg→reg)
- extra_e004@0xfde1f0: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['engage.rs:299:95', 'engage.rs:465:17', 'engage.rs:465:95', 'engage.rs:950:16', 'engage.rs:1225:99', 'engage.rs:1227:14'] · 생긴 행 ['ai_utils.rs:22:3', 'engage.rs:86:43', 'engage.rs:303:43', 'engage.rs:468:43', 'engage.rs:948:12', 'engage.rs:1231:12'])
- extra_e004@0xfde1f0: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0xc98→0xcb8 · rbp_off 128→128
- extra_e004@0xfde1f0: LOGIC_CHANGED: 창 ±8 명령의 비교·분기 구조 변화(정렬 기준)
- extra_e004@0xfde1f0: REG_RENAME: 주체 src 0xbe0 → 0xc00 재지정 제안 (단0 지역 슬롯 슬롯 5표 +0xc60→+0xc80 (소수표 [(3176, 1), (3184, 1), (3144, 1)]) (단0 rbp_off 0x80→0x80))
- extra_e004@0xfde1f0: REG_RENAME: 주체 team_chk 0xbb8 → 0xbc8 재지정 제안 (단0 지역 슬롯 슬롯 3표 +0xc38→+0xc48 (소수표 [(3056, 1)]) (단0 rbp_off 0x80→0x80))
- extra_e004@0xfde1f0: REG_RENAME: dynamic_hex 는 손으로 만든 형식 — 신 조각 `movabs rdx, 0xe8d4a5100` 에 맞춰 재작성 필요
- extra_e004@0xfde1fa: SITE_MISSING: owner 0xfd7970→0xfb6700 안에서 창 대응 실패 (꼴 후보 34개 ['0xfb6982', '0xfb6aa3', '0xfb7819', '0xfb7973', '0xfb7bbb', '0xfb7be8', '0xfb7fa9', '0xfb85b4'])
- 제안 `extra_e004@0xfde1f0`: rva 0xfbbe36 · src `"mem:rbp:0xc00"` · team_chk `"mem:rbp:0xbc8"`

### [104] 라인 압박 감지 거리(%) (`lane_pressure_wait_radius`) — 라인·이동 · SITE_MISSING

- extra_e005@0x11ec4ab: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['line_defense.rs:223:95', 'line_defense.rs:301:40', 'line_defense.rs:392:97', 'line_defense.rs:512:29', 'line_defense.rs:531:97', 'line_defense.rs:737:58'] · 생긴 행 ['ai_utils.rs:22:3', 'fight_check.rs:297:17', 'fight_check.rs:301:20', 'line_defense.rs:228:43', 'line_defense.rs:275:40', 'line_defense.rs:399:45'])
- extra_e005@0x11ec4ab: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x758→0x558 · rbp_off 128→128
- extra_e005@0x11ec4ab: REG_RENAME: 주체 src 0x740 → 0x540 재지정 제안 (단0 진입 인자 영역 +0x28(ABI 고정·시그니처 불변 가정) — 프레임 변화로 사이트 기준 재계산 (단0 rbp_off 0x80→0x80))
- extra_e005@0x11ec4ab: REG_RENAME: 주체 team_chk 0x698 → 0x478 재지정 제안 (단0 지역 슬롯 슬롯 15표 +0x718→+0x4f8 (단0 rbp_off 0x80→0x80))
- extra_e005@0xf87ea1: REG_RENAME: owner 프레임 변화 pushes ['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx']→['rbp', 'r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbx'] · sub 0x278→0x268 · rbp_off 128→128
- extra_e005@0xf87ea1: REG_RENAME: 주체 src 0xf0 → 0xf8 재지정 제안 (단0 지역 슬롯 슬롯 4표 +0x170→+0x178 (단0 rbp_off 0x80→0x80))
- extra_e005@0xf87ea1: REG_RENAME: 주체 team_chk 0x198 → 0x188 재지정 제안 (단0 지역 슬롯 슬롯 10표 +0x218→+0x208 (단0 rbp_off 0x80→0x80))
- extra_e005@0xf8a33a: SITE_MISSING: Caller 반환 콜사이트 0xfb6eda 소실 — call 정렬 실패 · 같은 꼴 후보 223 → 호출 대상 0x1226e30 로 거르면 0
- extra_e005@0xf8a33a: REG_RENAME: 주체 src.cases[0].src 0x28 대응 근거 부족 — 사람 확인 (체인 중 신 대응 없는 단)
- extra_e005@0xf8a33a: REG_RENAME: Caller 콜사이트 0xfd0f28 → 0xfaf058 변화 — caller 콜사이트 ±24 명령 다름
- extra_e005@0xf8a33a: REG_RENAME: Caller 콜사이트 0xfcd5f5 → 0xfab905 변화 — caller 콜사이트 ±24 명령 다름
- 제안 `extra_e005@0x11ec4ab`: rva 0x10377e2 · src `"mem:rbp:0x540"` · team_chk `"mem:rbp:0x478"`
- 제안 `extra_e005@0xf87ea1`: rva 0x1224b61 · src `"mem:rbp:0xf8"` · team_chk `"mem:rbp:0x188"`
- 제안 `extra_e005@0xf8a33a`: rva 0x1226f1a · src `{"kind": "caller", "return_off": "0x48", "cases": [{"ret_rva": "0xfb6eda", "src": "stackmem:0x28:0x32f0"}, {"ret_rva": "0x109c980", "src": "stackmem:0x28:0x32f0"}, {"ret_rva": "0xfaf058", "src": "stack:0x40"}, {"ret_rva": "0xfab905", "src": "stackmem:0x28:0x1500"}, {"ret_rva": "0xfabf2a", "src": "stackmem:0x28:0x1500"}]}` · team_chk `"reg:r14"`

### [105] 귀환 채널 보호 (`recall_channel_guard`) — 푸시·타워 · SITE_MISSING

- extra_e006@0x11fb7cf: SITE_MISSING: owner 0x11fb650→0x12492b0 안에서 창 대응 실패 (꼴 후보 5개 ['0x1249395', '0x12493d6', '0x124946c', '0x1249859', '0x1249acd'])
- extra_e006@0x11fd444: owner: Location 대응 없음 → repin 단독
- extra_e006@0x11fd444: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['passive_line.rs:1222:10'] · 생긴 행 ['ai_utils.rs:22:3'])
- extra_e006@0x12029b9: 참고: repin MID_OWNER_HEAD_UNIQUE → 0x124f459 ≠ 정렬 0x124f463 (repin 은 동일 오프셋 가정일 수 있음)
- extra_e006@0x12029b9: COPIES: 같은 꼴 사본 1→7개 (신 ['0x124f463', '0x124f7be', '0x125005f', '0x1250113', '0x12501c0', '0x125026d', '0x125031a'])
- extra_e006@0x12029b9: COPIES: 값 조각 사본 1→7개 (구 `cmp dword ptr [rax + 0xc8], 0xf` · 신 `cmp dword ptr [rax + 0xc8], 0xf` 위치 ['0x124f463', '0x124f7be', '0x125005f', '0x1250113', '0x12501c0', '0x125026d', '0x125031a']) — 갈라진 사본마다 지점 추가/삭제 판단
- extra_e006@0x12029b9: LOGIC_CHANGED: owner 소스 변경(aidiff EDITED) + 창 주변 변화 (사라진 행 ['passive_line.rs:1222:10', 'passive_line.rs:1265:11', 'passive_line.rs:1283:99', 'passive_line.rs:1325:99', 'passive_line.rs:1351:101', 'passive_line.rs:1358:14'] · 생긴 행 ['ai_utils.rs:22:3', 'passive_line.rs:413:41', 'passive_line.rs:414:18', 'passive_line.rs:1288:9', 'passive_line.rs:1358:45', 'passive_line.rs:1391:43'])
- extra_e006@0x12029b9: REG_RENAME: owner 프레임 변화 pushes ['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx']→['r15', 'r14', 'r13', 'r12', 'rsi', 'rdi', 'rbp', 'rbx'] · sub 0x278→0xf8 · rbp_off None→None
- extra_e006@0x12029b9: REG_RENAME: 주체 src rdi 대응 근거 부족 — 사람 확인 (근거 명령 대응 없음(정의 0x1202953 `mov rdi, qword ptr [rsp + 0x2e0]`))
- 제안 `extra_e006@0x11fd444`: rva 0x124a494 · src `"reg:r9"` · team_chk `null`
- 제안 `extra_e006@0x12029b9`: rva 0x124f463 · src `"reg:rdi"` · team_chk `null`

## 전술 전량

| # | 탭 | 이름 | 표시 | 판정 | 창 (구 RVA → 신 RVA : 판정) |
|---|---|---|---|---|---|
| 0 | 전투·생존 | 본진 위협 중 후퇴 체력(%) | O | REVIEW | 0xf71f82 → 0x11bddc5 : LOGIC_CHANGED<br>0xf70acc → 0x11bd104 : LOGIC_CHANGED<br>0xf7c437 → 0x11c819e : SAME |
| 1 | 전투·생존 | 포탑 위험 피하기 체력(%) | O | REVIEW | 0x10d048d → 0x113cbdd : LOGIC_CHANGED<br>0x10d04a2 → 0x113cbf2 : LOGIC_CHANGED |
| 2 | 전투·생존 | 포탑에 맞은 뒤 위험 피하기 체력(%) | O | REVIEW | 0x10d091a → 0x113d06a : LOGIC_CHANGED |
| 3 | 라인·이동 | 라인 후퇴 점수 문턱 | O | REVIEW | 0x11f90cb → 없음 : SITE_MISSING<br>0x11fcd74 → 없음 : SITE_MISSING |
| 4 | 전투·생존 | 수적 열세 후퇴 가중치 | O | REVIEW | 0xf72962 → 0x11be96c : LOGIC_CHANGED |
| 5 | 전투·생존 | 도주 중 궁극기 사용 체력(%) | O | REVIEW | 0xf6ab7c → 0x11aedb5 : LOGIC_CHANGED |
| 6 | 전투·생존 | 도주 중 궁극기 사용 인원 차(명) | O | REVIEW | 0xf6ab86 → 0x11aedbf : LOGIC_CHANGED |
| 7 | 전투·생존 | 본진 위협 중 위험 무시 체력(%) | O | REVIEW | 0xf815e9 → 0x11b7f21 : LOGIC_CHANGED<br>0xf6f1fd → 없음 : OWNER_MISSING |
| 8 | 정글 | 눈에 띈 적 갱 시작 체력(%) | O | REVIEW | 0x1076fd5 → 0x127c385 : LOGIC_CHANGED<br>0x10779cd → 0x127cd68 : LOGIC_CHANGED |
| 9 | 정글 | 갱 출발 최소 체력(%) | O | REVIEW | 0x1076e7d → 0x127c23d : LOGIC_CHANGED<br>0x1076ea3 → 0x127c263 : LOGIC_CHANGED |
| 10 | 갱·로밍 | 갱 포기 체력(%) | O | REVIEW | 0x1246e4e → 0x1242ee7 : LOGIC_CHANGED<br>0x12470ab → 0x124314b : LOGIC_CHANGED |
| 11 | 갱·로밍 | 로밍 중 내 라인 포탑 공격받으면 중단 | O | REVIEW | 0x124731b → 0x124339e : LOGIC_CHANGED |
| 12 | 갱·로밍 | 갱 콜 수락 최소 체력(%) | O | REVIEW | 0xfe4009 → 0xfc2106 : LOGIC_CHANGED |
| 13 | 정글 | 상대 정글 매복 안전 반경 | O | REVIEW | 0x10983cc → 0x129ba5c : SITE_MISSING |
| 14 | 정글 | 정글링 중단 체력(%) | O | REVIEW | 0x1099b19 → 0x129d179 : SITE_MISSING<br>0x1099b0d → 0x129d16d : SITE_MISSING<br>0x1099a57 → 0x129d0b7 : SITE_MISSING<br>0x1099a51 → 0x129d0b1 : SITE_MISSING |
| 15 | 라인·이동 | 챔피언 공격 시 미니언 피해 민감도(%) | O | AUTO | 0x12cd12c → 0xffbf1c : SAME<br>0x12cd138 → 0xffbf28 : SAME<br>0x12cd144 → 0xffbf34 : SAME<br>0x12cd150 → 0xffbf40 : SAME |
| 16 | 라인·이동 | 라인 배정 체력(%) | O | REVIEW | 0xf6535e → 0x11f177e : REG_RENAME |
| 17 | 라인·이동 | 라인 기회 — 건강 아군 최소(명) | O | REVIEW | 0x114efa4 → 없음 : SITE_MISSING |
| 18 | 라인·이동 | 서폿 라인 미니언 처리 금지 | O | REVIEW | 0x12cfb92 → 0xf804c2 : LOGIC_CHANGED |
| 19 | 라인·이동 | 원딜·서폿 짝 동행 확인 | O | AUTO | 0x125d277 → 0x1255137 : SAME |
| 20 | - | 로밍 최소 자기 체력(%) | 숨김 | REVIEW | 0xfc0ffc → 없음 : SITE_MISSING<br>0xfb3d45 → 0xf9ecc3 : LOGIC_CHANGED |
| 21 | 갱·로밍 | 로밍 대상 라인 — 건강 아군 기준(%) | O | AUTO | 0xff254a → 0xfcf56e : SAME<br>0xff25b0 → 0xfcf5d4 : SAME<br>0xff2613 → 0xfcf637 : SAME<br>0xff2676 → 0xfcf69a : SAME<br>0xff268f → 0xfcf6b3 : SAME |
| 22 | - | 로밍 팀 콜 확률(/1000) | 숨김 | REVIEW | 0xfc1e0b → 없음 : SITE_MISSING |
| 23 | 라인·이동 | 위험 구역 비켜 걷기 여유 | O | REVIEW | 0x103f9aa → 0x10763c9 : REG_RENAME |
| 24 | 푸시·타워 | 교전 뒤 푸시 시작 최소 인원(명) | O | REVIEW | 0x1136539 → 없음 : OWNER_MISSING |
| 25 | 푸시·타워 | 교전 뒤 푸시 시작 인원 여유(명) | O | REVIEW | 0x11364ff → 없음 : OWNER_MISSING |
| 26 | 푸시·타워 | 타워 아래 추격 내 체력(%) | O | REVIEW | 0x1227d4b → 0x105785f : LOGIC_CHANGED<br>0x1227d5e → 0x1057872 : LOGIC_CHANGED<br>0x1227d6f → 0x1057883 : LOGIC_CHANGED |
| 27 | 기지 방어 | 기지 방어 출동 기준 적 미니언 수 | O | REVIEW | 0x1013f1c → 0x1059b8c : SITE_MISSING<br>0x1013fdc → 0x1059c3c : SITE_MISSING<br>0x10140ac → 0x1059cec : SITE_MISSING |
| 28 | 기지 방어 | 기지 방어 중 후퇴 체력(%) | O | REVIEW | 0x11f0fdd → 0x110e277 : LOGIC_CHANGED |
| 29 | 기지 방어 | 넥서스 위험 체력(%) | O | REVIEW | 0x11f0fa2 → 0x110e23c : LOGIC_CHANGED<br>0x11f0fc7 → 0x110e261 : LOGIC_CHANGED |
| 30 | 기지 방어 | 기지 방어 미니언 피해율 문턱(%) | O | REVIEW | 0x11f0f16 → 0x110e1be : LOGIC_CHANGED |
| 31 | 전투·생존 | 도주 중 저체력 군중제어 가산점 | O | AUTO | 0x101af09 → 0x10d570d : SAME |
| 32 | - | 갱 콜 수락 난수 | 숨김 | REVIEW | 0xfe4045 → 0xfc2134 : LOGIC_CHANGED |
| 33 | - | 픽오프 저체력 기준(%) | 숨김 | REVIEW | 0x1138127 → 없음 : OWNER_MISSING<br>0x1138133 → 없음 : OWNER_MISSING |
| 34 | - | 추격 중 포탑에 맞았을 때 후퇴 체력(%) | 숨김 | REVIEW | 0x11b3e52 → 0x10b32b7 : LOGIC_CHANGED |
| 35 | - | 갱 도착 전 라인 선공 | 숨김 | REVIEW | 0xfd4fec → 0xfb2c36 : SITE_MISSING<br>0xfd50b4 → 0xfb2d05 : SITE_MISSING<br>0xfd5178 → 0xfb2dc8 : SITE_MISSING<br>0xfd523c → 0xfb2e8b : SITE_MISSING<br>0xfd52fc → 0xfb2f4a : SITE_MISSING<br>0xfd4ecd → 0xfb2b30 : SITE_MISSING |
| 36 | - | 정글 갱 이동 기한 | 숨김 | REVIEW | 0x1077c1f → 0x127cfac : LOGIC_CHANGED |
| 37 | - | 교전 콜 응답 시간 | 숨김 | REVIEW | 0xfe31b4 → 0xfc123b : LOGIC_CHANGED<br>0xfe33ab → 0xfc14fd : LOGIC_CHANGED<br>0xfe3532 → 없음 : SITE_MISSING |
| 38 | - | 오브젝트 전력 보완값 | 숨김 | REVIEW | 0x1121f59 → 없음 : SITE_MISSING |
| 39 | - | 같은 라인 갱 재시도 | 숨김 | REVIEW | 0xfb3922 → 0xf9f51e : LOGIC_CHANGED |
| 40 | - | 추격 속도비 기준(10분율) | 숨김 | REVIEW | 0xf292c5 → 없음 : OWNER_MISSING<br>0x1148b94 → 없음 : OWNER_MISSING |
| 41 | 푸시·타워 | 타워 탱킹 필요 체력(타) | O | AUTO | 0x11789b3 → 0xf78613 : SAME |
| 42 | 전투·생존 | 처치 가산점 상한 | O | REVIEW | 0xf78b4a → 0x11c48f4 : REG_RENAME<br>0xf78bf1 → 0x11c49a1 : REG_RENAME<br>0xf78c0a → 0x11c49ba : REG_RENAME<br>0xf78cd3 → 0x11c4a89 : REG_RENAME<br>0xf78db2 → 0x11c4b62 : REG_RENAME<br>0xf78e6c → 0x11c4c22 : REG_RENAME |
| 43 | - | 아군 간격 반경 | 숨김 | REVIEW | 0xfa020b → 없음 : SITE_MISSING<br>0xfa022b → 없음 : SITE_MISSING<br>0xfa04bf → 없음 : SITE_MISSING<br>0xfa04da → 없음 : SITE_MISSING<br>0xfa0513 → 없음 : SITE_MISSING |
| 44 | - | 근접 아군 연계 거리 여유 | 숨김 | AUTO | 0xf23d51 → 0x109af91 : SAME |
| 45 | 라인·이동 | 라인 공격 위험 허용치(%) | O | REVIEW | 0x11bf948 → 0x10050c2 : LOGIC_CHANGED<br>0x11bf963 → 0x10050dd : LOGIC_CHANGED<br>0x11bf9df → 0x1005159 : LOGIC_CHANGED |
| 46 | - | 기지 교전 콜 허용 폭 | 숨김 | REVIEW | 0xfde0b4 → 0xfbb09f : LOGIC_CHANGED |
| 47 | 갱·로밍 | 집중 대상 따르기 최소 인원(명) | O | AUTO | 0xf16eb6 → 0x108d086 : SAME<br>0xf16f6c → 0x108d13c : SAME |
| 48 | - | 기본공격 교환 체력 여유(분모) | 숨김 | REVIEW | 0x117c5af → 0xf7bc49 : SITE_MISSING<br>0x117be0e → 0xf7b4df : SITE_MISSING |
| 49 | 위치·기술 | 회복·실드 평가 허용 배수 | O | REVIEW | 0xf83b36 → 없음 : SITE_MISSING<br>0xf83b4f → 없음 : SITE_MISSING<br>0xf735ee → 0x11bf710 : LOGIC_CHANGED<br>0xf73607 → 0x11bf722 : LOGIC_CHANGED |
| 50 | - | 지원 기술 도착 가치 기간(초) | 숨김 | REVIEW | 0xf83fd8 → 없음 : SITE_MISSING |
| 51 | - | 푸시 개시 기본 점수 | 숨김 | REVIEW | 0x114eaff → 0x106109b : LOGIC_CHANGED |
| 52 | - | 다른 라인 붕괴 경계 | 숨김 | REVIEW | 0x114d805 → 0x105fd6a : REG_RENAME<br>0x114d80f → 0x105fd74 : REG_RENAME<br>0x114d839 → 0x105fd9d : LOGIC_CHANGED<br>0x114d843 → 0x105fda7 : LOGIC_CHANGED<br>0x114d877 → 0x105fdc9 : REG_RENAME<br>0x114d881 → 0x105fdd3 : REG_RENAME |
| 53 | 갱·로밍 | 갱·매복 결정 뒤 쉬는 시간(초) | O | REVIEW | 0x1076d75 → 0x127c135 : LOGIC_CHANGED |
| 54 | - | 갱 후보 인원 여유 | 숨김 | REVIEW | 0x1077ac1 → 0x127ce3f : LOGIC_CHANGED |
| 55 | - | 매복 교전 대상 반경 | 숨김 | REVIEW | 0x12e3b6e → 0x11ea492 : LOGIC_CHANGED<br>0x110416c → 없음 : OWNER_MISSING |
| 56 | - | 오브젝트 전 라인 압박 문턱 | 숨김 | REVIEW | 0x1232dfd → 0x11de5ad : SITE_MISSING<br>0x1232e0b → 0x11de5bb : SITE_MISSING<br>0x1232e14 → 0x11de5c4 : SITE_MISSING<br>0x1232e69 → 0x11de619 : SITE_MISSING<br>0x1232e73 → 0x11de623 : SITE_MISSING<br>0x1232e7c → 0x11de62c : SITE_MISSING<br>0x1232ea9 → 0x11de659 : SITE_MISSING<br>0x1232eb6 → 0x11de666 : SITE_MISSING<br>0x1232ebf → 0x11de66f : SITE_MISSING |
| 57 | - | 로밍 재시도 추가 간격 | 숨김 | REVIEW | 0xfc0f15 → 없음 : SITE_MISSING |
| 58 | - | 방어 계획 이탈 체력(%) | 숨김 | REVIEW | 0x1015ead → 0x105b2ed : REG_RENAME<br>0x1015eb8 → 0x105b2f8 : REG_RENAME |
| 59 | - | 구조물 기술 후보 가산 | 숨김 | REVIEW | 0x10fbb26 → 없음 : SITE_MISSING<br>0x10fbb87 → 없음 : SITE_MISSING |
| 60 | - | 에픽 최종 아군 인원 문턱 | 숨김 | REVIEW | 0x122e567 → 없음 : OWNER_MISSING |
| 61 | - | 보스 리스폰 대기(초) | 숨김 | REVIEW | 0x129e438 → 없음 : SITE_MISSING<br>0xf2a045 → 없음 : SITE_MISSING |
| 62 | 오브젝트 | 보스 사냥 재배치 개선값 | O | REVIEW | 0x11e237e → 없음 : SITE_MISSING |
| 63 | - | 보스 견제 예상피해 가중치 | 숨김 | REVIEW | 0xf6de11 → 0x11080da : LOGIC_CHANGED<br>0x10c28f2 → 없음 : OWNER_MISSING<br>0xf9d8b2 → 없음 : OWNER_MISSING<br>0x10d640c → 없음 : OWNER_MISSING |
| 64 | - | 마무리 전략의 귀환 종료 여유(초) | 숨김 | REVIEW | 0x11bef06 → 0x1241c43 : LOGIC_CHANGED<br>0x11bef00 → 0x1241c3d : LOGIC_CHANGED |
| 65 | 위치·기술 | 고립 위치 위험 가산(%) | O | REVIEW | 0x12c2af4 → 0xf69aeb : LOGIC_CHANGED |
| 66 | 위치·기술 | 튼튼한 아군보다 앞섬 억제(%) | O | REVIEW | 0x12c43b0 → 0xf6b860 : REG_RENAME<br>0x12c43c1 → 0xf6b871 : REG_RENAME<br>0x12c4434 → 0xf6b8e4 : LOGIC_CHANGED |
| 67 | - | 교전 기술 안전 거리 여유 | 숨김 | REVIEW | 0x12c96a1 → 0xf7142b : LOGIC_CHANGED<br>0x12c993a → 0xf7142b : LOGIC_CHANGED<br>0x12c9bc7 → 0xf7142b : LOGIC_CHANGED<br>0x12c9e4f → 0xf7142b : LOGIC_CHANGED |
| 68 | - | 라인 웨이브 위치 위험 할인(분모) | 숨김 | REVIEW | 0x12c8b4e → 0xf7029f : LOGIC_CHANGED |
| 69 | 위치·기술 | 이동기 절약 보행 여유(틱) | O | REVIEW | 0x104c22d → 0x11736d0 : SITE_MISSING<br>0x104c667 → 0x1173b0f : SITE_MISSING<br>0x1060e2a → 0x1183bd0 : LOGIC_CHANGED<br>0x1061133 → 0x1183edd : LOGIC_CHANGED<br>0x1075bbc → 없음 : SITE_MISSING<br>0x1075ed6 → 없음 : SITE_MISSING<br>0x1080404 → 없음 : SITE_MISSING<br>0x10806e3 → 없음 : SITE_MISSING<br>0x1083a23 → 없음 : SITE_MISSING<br>0x1083d4b → 없음 : SITE_MISSING<br>0x108c8ff → 없음 : SITE_MISSING<br>0x108cc2c → 없음 : SITE_MISSING |
| 70 | - | 조기 갱 대상 최소 체력 | 숨김 | REVIEW | 0x1106f19 → 없음 : OWNER_MISSING<br>0x1106f29 → 없음 : OWNER_MISSING |
| 71 | - | 캠프 경쟁 시간 여유(%) | 숨김 | REVIEW | 0x107a052 → 0x127f0ac : LOGIC_CHANGED<br>0x107a58b → 0x127f5e5 : LOGIC_CHANGED<br>0x107a8e2 → 0x127f8ef : LOGIC_CHANGED |
| 72 | 전투·생존 | 교전 위험 후퇴 문턱 | O | REVIEW | 0xf68483 → 없음 : SITE_MISSING<br>0xf6862d → 0x11ac9d9 : LOGIC_CHANGED<br>0xf68653 → 0x11aca06 : LOGIC_CHANGED |
| 73 | - | 시야 밖 자기 위험 할인(분모) | 숨김 | REVIEW | 0xf81c35 → 0x11b85bc : LOGIC_CHANGED |
| 74 | 위치·기술 | 교전 재배치 거리 폭(%) | O | REVIEW | 0xf6c2a5 → 0x11afc14 : LOGIC_CHANGED<br>0xf6b392 → 0x11b0757 : LOGIC_CHANGED<br>0xf68d05 → 0x11ae4cc : LOGIC_CHANGED<br>0xf68d1d → 0x11afc2c : LOGIC_CHANGED<br>0xf68d25 → 0x11afc34 : LOGIC_CHANGED<br>0xf68de1 → 0x11afcd3 : LOGIC_CHANGED<br>0xf68e08 → 0x11afcf1 : LOGIC_CHANGED |
| 75 | 위치·기술 | 챔피언 공격 후보 이동 여유(틱) | O | REVIEW | 0x12a2cc8 → 없음 : SITE_MISSING<br>0x12a3088 → 없음 : SITE_MISSING<br>0x12a325e → 없음 : SITE_MISSING |
| 76 | - | 전진 후 피해 상쇄 비율(%) | 숨김 | REVIEW | 0xf826e0 → 0x11b9065 : LOGIC_CHANGED |
| 77 | 전투·생존 | 압박 유지 시 도망 감점 | O | REVIEW | 0xfa3f23 → 0x11eba9f : LOGIC_CHANGED<br>0xfa2d67 → 없음 : SITE_MISSING |
| 78 | 라인·이동 | 라인 공격 접근 여유(틱) | O | REVIEW | 0x12d0457 → 0xf80d7b : LOGIC_CHANGED<br>0x11e9ddb → 0x10350bd : LOGIC_CHANGED<br>0x10d5433 → 없음 : SITE_MISSING |
| 79 | - | 라인 방어 지원 인원 여유 | 숨김 | REVIEW | 0x10d2c03 → 0x129edd3 : REG_RENAME |
| 80 | - | 라인 교환 시간 우위 | 숨김 | REVIEW | 0xf86ec3 → 0x1223bf1 : SITE_MISSING |
| 81 | - | 라인 수적우세 확정 신중도 | 숨김 | REVIEW | 0x113151f → 0x1202ce9 : LOGIC_CHANGED<br>0x113179f → 0x1202f5b : LOGIC_CHANGED<br>0x1131a61 → 0x12031f7 : LOGIC_CHANGED |
| 82 | - | 라인 갱 콜 이동 상한 | 숨김 | REVIEW | 0x125d254 → 0x1255114 : SAME<br>0xfe4110 → 0xfc2205 : LOGIC_CHANGED |
| 83 | 라인·이동 | 실종 알림 신중도 | O | REVIEW | 0x113ee03 → 없음 : SITE_MISSING<br>0x113ee2e → 0x121b2da : LOGIC_CHANGED<br>0x113ee42 → 없음 : SITE_MISSING<br>0x113ee64 → 0x121ba74 : LOGIC_CHANGED |
| 84 | - | 운영 신호 불사 잔여 허용 | 숨김 | REVIEW | 0xfe0d75 → 0xfbece0 : SITE_MISSING |
| 85 | - | 갱 후보 포탑·웨이브 경계 | 숨김 | REVIEW | 0x107866c → 0x127dcf5 : LOGIC_CHANGED<br>0x10786ba → 0x127dd43 : SAME<br>0x107861a → 0x127dca3 : LOGIC_CHANGED<br>0x10786c9 → 0x127dd52 : REG_RENAME |
| 86 | 라인·이동 | 선두 아군 미니언 대기 거리 | O | REVIEW | 0x10fc446 → 0x11ed4e8 : LOGIC_CHANGED<br>0x10fcb88 → 0x11edbdf : LOGIC_CHANGED |
| 87 | - | 서폿 로밍 원딜 최소 체력 | 숨김 | REVIEW | 0xff19d8 → 0xfcea42 : SITE_MISSING |
| 88 | 라인·이동 | 구매 귀환 최소 도보시간(틱) | O | AUTO | 0x117fc16 → 0x10c8cc0 : SAME<br>0x117fc70 → 0x10c8d20 : SAME |
| 89 | 라인·이동 | 구매 귀환 위협 반경 | O | AUTO | 0x117fcc8 → 0x10c8d78 : SAME |
| 90 | 라인·이동 | 구매 귀환 위협 기억 | O | AUTO | 0x117fd93 → 0x10c8e43 : SAME |
| 91 | 라인·이동 | 같은라인 동료 근접반경 | O | REVIEW | 0x118b854 → 0x109c204 : SITE_MISSING<br>0x118b909 → 0x109c2b9 : SITE_MISSING<br>0x118b9be → 0x109c36e : SITE_MISSING<br>0x118ba73 → 0x109c423 : SITE_MISSING<br>0x118bb1c → 0x109c4cc : SITE_MISSING |
| 92 | 라인·이동 | 지원 기술 평가 0 감점 | O | REVIEW | 0xf84812 → 없음 : SITE_MISSING<br>0xf762a0 → 0x11c23f4 : LOGIC_CHANGED |
| 93 | 정글 | 캠프 재생성 전 갱·귀환 검토 여유(초) | O | REVIEW | 0x1095f75 → 없음 : SITE_MISSING |
| 94 | 갱·로밍 | 넥서스 끝내기 아군 집결 반경 | O | REVIEW | 0x12b7dcd → 없음 : OWNER_MISSING |
| 95 | 갱·로밍 | 강 건너 매복 경유 거리 | O | REVIEW | 0x12e327e → 0x11e983a : LOGIC_CHANGED<br>0x12e3784 → 0x11ea1e2 : LOGIC_CHANGED |
| 96 | 전투·생존 | 등록 추적대상의 사거리 밖 추격 가산 | O | REVIEW | 0xfa4aa2 → 0x11ec296 : LOGIC_CHANGED |
| 97 | 전투·생존 | 챔피언 대상 궁극기 낭비 억제 감점 | O | REVIEW | 0xfa5301 → 없음 : SITE_MISSING<br>0xfa52ed → 없음 : SITE_MISSING |
| 98 | 라인·이동 | 라인 기회 상대 수 상한 | O | AUTO |  |
| 99 | 위치·기술 | 투사체 도달 예측 단축(틱) | O | REVIEW | 0x1189743 → 0x1101613 : LOGIC_CHANGED |
| 100 | 푸시·타워 | 넥서스 직행 거리(%) | O | REVIEW | 0x111f687 → 0x1210237 : REG_RENAME<br>0x111f6b1 → 0x1210261 : REG_RENAME |
| 101 | 푸시·타워 | 판단력 낮을 때 마무리 신중도(%) | O | REVIEW | 0x116360f → 0x11955ff : SITE_MISSING<br>0x1163645 → 0x1195635 : SITE_MISSING |
| 102 | 전투·생존 | 적 접근 시 교전 요청 거리(%) | O | REVIEW | 0xfdc854 → 0xfbb65a : LOGIC_CHANGED<br>0xfdcfa6 → 0xfbbace : LOGIC_CHANGED<br>0xfdd080 → 0xfbbba8 : LOGIC_CHANGED<br>0xfdd15a → 0xfbbc82 : LOGIC_CHANGED<br>0xfdd234 → 0xfbbd5c : LOGIC_CHANGED<br>0xfdd30a → 0xfbbe36 : LOGIC_CHANGED<br>0xfdcc04 → 0xfbb733 : LOGIC_CHANGED<br>0xfdcca4 → 0xfbb7cd : LOGIC_CHANGED<br>0xfdcd44 → 0xfbb867 : LOGIC_CHANGED<br>0xfdcde4 → 0xfbb901 : LOGIC_CHANGED<br>0xfdce8c → 0xfbb9a3 : LOGIC_CHANGED |
| 103 | 갱·로밍 | 솔로킬 시도 시 적 확인 거리(%) | O | REVIEW | 0xfde1f0 → 0xfbbe36 : LOGIC_CHANGED<br>0xfde1fa → 없음 : SITE_MISSING |
| 104 | 라인·이동 | 라인 압박 감지 거리(%) | O | REVIEW | 0x11ec4ab → 0x10377e2 : LOGIC_CHANGED<br>0xf87ea1 → 0x1224b61 : REG_RENAME<br>0xf8a33a → 0x1226f1a : SITE_MISSING |
| 105 | 푸시·타워 | 귀환 채널 보호 | O | REVIEW | 0x11fb7cf → 없음 : SITE_MISSING<br>0x11fd444 → 0x124a494 : LOGIC_CHANGED<br>0x12029b9 → 0x124f463 : LOGIC_CHANGED |

