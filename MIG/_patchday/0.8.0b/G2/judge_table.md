## tfm2_battle_lab
| 이름 | 구 | 엔진(repin) | 최종 | 근거 |
|---|---|---|---|---|
| INLINE@lab/src/lab.rs:433 | `0x3cd060` | 0x3e5f70 | **0x3e5f70** | FN_UNIQUE · skel 같음 · 이웃 Δ0x18f10 |
| INLINE@lab/src/lab.rs:433 | `0x3ce250` | 0x3e7160 | **0x3e7160** | FN_UNIQUE · diff 0 |
| INLINE@lab/src/lab.rs:433 | `0x3ce410` | 0x3e7320 | **0x3e7320** | FN_UNIQUE · diff 0 |
| PARSE_DC | `0x3ce990` | 0x3e78a0 | **0x3e78a0** | PARSE_DC: 동형 2개 중 이웃(0x3cd060·0x3ce250·0x3ce410)과 같은 Δ0x18f10 쪽(0.7.4 규칙 그대로) · 변위 0x9f0→0xe00 대조(포크 B) |
| INLINE@lab/src/probe.rs:251 | `0xe76400` | 0xfdff00 | **0xfdff00** | spec074 IDENTICAL · skel 같음 · 입구 19B 같음 |
| INLINE@lab/src/probe.rs:267 | `0xef5810` | 0x110ffa0 | **0x110ffa0** | spec074 110ffa0 |
| INLINE@lab/src/probe.rs:279 | `0xf25c30` | 0x10d0cc0 | **0x10d0cc0** | spec074 10d0cc0 IDENTICAL |
| INLINE@lab/src/probe.rs:260 | `0xf26450` | 0x1601110 | **0x118ccb0** | ★정정: aiwide W1 #10 f26450→118ccb0(engage.rs 코드젠+공통원인) · 콜리 투표 12 · 인자 배치 같음(r9=Player · Player+0x820→0x880) — 엔진 0x1601110(크기 0.24)은 오답 |
| INLINE@lab/src/probe.rs:252 | `0x10365d0` | 0x117a580 | **0x117a580** | spec074 SHIFTED · 입구·인자 배치(r8·r9) 같음 |
| INLINE@lab/src/probe.rs:272 | `0x1057a20` | 0xf23650 | **0xf23650** | spec074 f23650 |
| INLINE@lab/src/probe.rs:272 | `0x1057bf0` | 0xf23820 | **0xf23820** | spec074 f23820 |
| INLINE@lab/src/probe.rs:258 | `0x107f4a0` | 0xf4b5e0 | **0xf4b5e0** | spec074 f4b5e0 IDENTICAL |
| INLINE@lab/src/probe.rs:283 | `0x1082a90` | 0xf4e9d0 | **0xf4e9d0** | aiwide W2 짝정정 1082a90→f4e9d0(호출자 투표 38) · 엔진값과 같음 |
| INLINE@lab/src/probe.rs:266 | `0x10e82d0` | 0x10d4230 | **0x10d4230** | spec074 10d4230 |
| INLINE@lab/src/ai.rs:47 | `0x10ea500` | 실패 | **0x10d7f60** | AI think: 신 VT_AI 0x46ffa50 +0x78 슬롯 값(구 슬롯 = 0x10ea500 jmp 썽크 → 신은 285B 래퍼, 0x10b6df0(observe 구 0x10d6370) 호출 · out 첫 i64 -1 비교 같음) |
| AI_FACTORY | `0x110d490` | 0x10fecf0 | **0x10fecf0** | AI_FACTORY skel 같음 · lea VT_AI 0x46ffa50 |
| INLINE@lab/src/probe.rs:259 | `0x116b920` | 0x1222580 | **0x1222580** | aiwide W2 짝정정(116b920→1222580 · goblin 고리 G) · 엔진값과 같음 |
| SAVE_DECODE | `0x137b580` | 0x14ba0b0 | **0x14ba0b0** | SAVE_DECODE skel 같음 · mig_map 짝 |
| DB_DECODE | `0x1380490` | 실패 | **0x14c0be0** | DB_DECODE: 콜러 3 대응(구 0x137ce90 계열) · 콜리 Jaccard 0.667 · 1347→1353B · 끝 memcpy 블록 = DB 크기 0x19ac8(포크 B) |
| PAST_DC | `0x13b5280` | 0x14f7f60 | **0x14f7f60** | PAST_DC FN_UNIQUE |
| PATCH_VER | `0x13dbf30` | 0x151f400 | **0x151f400** | PATCH_VER mig_map diff 4 |
| ORACLE | `0x199bb30` | 0x1feba80 | **0x1feba80** | ORACLE: mig_map 짝 · ORACLE_SENTINEL·OBSERVER_FLAG 참조 일치 |
| LAUNCHER | `0x19a3370` | 0x1ff3220 | **0x1ff3220** | LAUNCHER: 콜러·콜리 투표 18 · 인자 8개 꼴 같음 |
| ADD_PART | `0x19a5ed0` | 실패 | **미판정** | 미판정: ADD_PART 가 신 리플레이 본체 0x260d6d0 에 인라인(0x260e6c4~0x260e730 · 팩토리 edx 1→0xd · part 0x8b8→0x918) — 독립 함수 없음 |
| INLINE@lab/src/lab.rs:259 | `0x19e6980` | 0x3556b10 | **0x1b68d60** | ★정정: EXPERIENCE 콜리 8/8 · 콜러 = 신 MOBATICK 0x1ba2ab0 등 3곳(구 3곳 대응) · 인자 8개로 바뀜 — 엔진 0x3556b10(크기 9.5배 WEAK)은 오답 |
| INLINE@lab/src/spells.rs:140 | `0x1b68e60` | 0x17f1750 | **0x17f1750** | SLOT_RANGE_OK: 같은 점프표 디스패치·비교 꼴(개체 +0x698→+0x750 · +0x6b1→+0x784 · +0x68→+0xc8) · mig_map 짝 · 콜러 87→302(인라인 증가) |
| INLINE@lab/src/probe.rs:199 | `0x1bd3560` | 실패 | **0x1c979a0** | 스킬2 시전 개시: ent+0xd0=5 · 쿨 +0x120(구 +0xc0) · 레벨 ≥3 검사 · 이웃 177B 짝(구 0x1bd3400 296B) |
| INLINE@lab/src/probe.rs:199 | `0x1be1e80` | 실패 | **0x1ca68e0** | 궁 시전 개시: ent+0xd0=6 · 쿨 +0x128(구 +0xc8) · 레벨 ≥5 · 궁 헤이스트 +0x4dc(구 +0x464) |
| INLINE@lab/src/probe.rs:199 | `0x1be33f0` | 실패 | **0x1ca75f0** | 스킬1 시전 개시: 4디스패처 공통 콜리 묶음 신 {0x1c978e0,0x1c979a0,0x1ca68e0,0x1ca75f0} · ent+0xd0=4 기록(구 +0x70=4) · 쿨 +0x118(구 +0xb8) |
| CHAMP_LOOKUP | `0x1dc1a30` | 0x1ea60a0 | **0x1ea60a0** | CHAMP_LOOKUP 투표 9 |
| PATCH_ONE | `0x1dd57b0` | 0x1eb9e20 | **0x1eb9e20** | PATCH_ONE |
| CONV_DC | `0x1dd65d0` | 실패 | **0x1ebb000** | CONV_DC: 콜러 2 = 신 DB 해독 0x1494c80·PAST_DC 0x14f7f60(구 대응 그대로) · 콜리 5/5 · 2690→2696B · PATCH_ONE 이웃 |
| FILL_DC | `0x1dd7720` | 0x1d6dce0 | **0x1ebc150** | ★정정: FILL_DC 콜러 3 대응 · 콜리 8/8 · 2585B 같음 — 엔진 0x1d6dce0(콜러 무관·사영 0)은 오답 |
| FRAME_DROP | `0x2045060` | 0x24e9db0 | **0x24e9db0** | FRAME_DROP: mig_map 짝 diff 0 · 투표 5:1 |
| PART_ASSEMBLE | `0x2c26bf0` | 실패 | **미판정** | 미판정: PART_ASSEMBLE 가 신 0x260d6d0 에 인라인(조립 단계가 CD 선수 맵 조회로 바뀜) — 독립 함수 없음 |
| INLINE@lab/src/lab.rs:377 | `0x34a6080` | 0x3a9ceb0 | **0x3a9ceb0** | 모드 로더: 콜리 투표 14 |
| FIELD_VISIT_LEAF | `0x3503580` | 0x3a41840 | **0x3a41840** | FIELD_VISIT_LEAF: 잎 함수 명령 동일(점프표·cmp word 0x7363) · mig_map ref 1 |
| INLINE@lab/src/lab.rs:396 | `0x3508780` | 0x3a02940 | **0x3a02940** | mig_map diff 2 |
| INLINE@lab/src/main.rs:275 | `0x35119f0` | 0x3a71f10 | **0x3a0b850** | SimVtableV1 tick 슬롯 값: 신 SIMVT 0x499c078 +8 = 0x3a0b850(jmp 0x3a71f10 썽크 · 본체 명령 구 0x35119f0 과 동일) — main.rs 가 슬롯 값을 비교하므로 썽크 주소 |
| INLINE@lab/src/lab.rs:406 | `0x3513c90` | 0x3a0bd10 | **0x3a0bd10** | FN_UNIQUE · mig_map 투표 5 |
| GROW_DC | `0x3fb4a20` | 0x44c87f0 | **0x44c87f0** | GROW_DC: mig_map 짝 diff 2 · 투표 5 |
| INLINE@lab/src/lab.rs:375 | `0x3fdca8d` | 실패 | **미판정** | 미판정: 게임 버전 Once 설정 함수가 신 모드 로더 0x3a43db0 에 인라인(셀 0x5dffa90 · 0x3a44718 Once::call 0x45b57ca) — 독립 함수 없음 |
| VT_AI | `0x4138fa8` | 실패 | **0x46ffa50** | VT_AI: AI_FACTORY(신 0x10fecf0)가 lea 하는 vtable · 크기 372B drop·슬롯 +0x18/+0x20/+0x70 짝 |
| INLINE@lab/src/lab.rs:473 | `0x41cd8b8` | 실패 | **0x483ed80** | MOBA World vtable: 신 LAUNCHER·MOBATICK 이 참조(포크 A 판정) |
| VT_DC | `0x42440d0` | 실패 | **0x4810358** | VT_DC: mig_map ref 2 · 슬롯 +0x40~+0x70 크기 118/121/121/56/56/56 동일 · drop 첫 32B 동일 |
| SIMVT | `0x4385b90` | 실패 | **0x499c078** | SIMVT: ref 19 · +0 = 720(크기) 같음 · +8 tick 썽크 → 동일 본체 |
| ORACLE_SENTINEL | `0x5716008` | 실패 | **0x5dfc008** | ORACLE_SENTINEL: RIP 참조 56곳 · 신 ORACLE 0x1feba80 lea |
| AI_FACTORY_FN_SLOT | `0x57166e0` | 0x5dfc478 | **0x5dfc620** | ★정정: AI 팩토리 fn 슬롯 — 구·신 RIP 참조 각 18곳 같은 꼴(BUILD_DEMO 0x2d0850↔0x2d7c60 포함) · 엔진 0x5dfc478(0 바이트 BYTES_UNIQUE)은 오답 |
| AI_FACTORY_STATE | `0x57166e8` | 0x5dfc170 | **0x5dfc628** | ★정정: AI 팩토리 상태 u32 — 참조 18곳 · fn 슬롯 +8 · 엔진 0x5dfc170 은 오답 |
## tfm2_summoner_spells
| 이름 | 구 | 엔진(repin) | 최종 | 근거 |
|---|---|---|---|---|
| AI_FLEE_DECIDE(그냥 도망=3) | `0xe76400` | 0xfdff00 | **0xfdff00** | spec074 IDENTICAL · skel 같음 · 입구 19B 같음 |
| AI_KILL_TARGET(잡을 만한 적 · sret) | `0xf26450` | 0x1601110 | **0x118ccb0** | ★정정: aiwide W1 #10 f26450→118ccb0(engage.rs 코드젠+공통원인) · 콜리 투표 12 · 인자 배치 같음(r9=Player · Player+0x820→0x880) — 엔진 0x1601110(크기 0.24)은 오답 |
| AI_ESCAPE_DMG(탈출 중 맞을 피해) | `0x10365d0` | 0x117a580 | **0x117a580** | spec074 SHIFTED · 입구·인자 배치(r8·r9) 같음 |
| AI_CANT_CATCH(도망치는 적 못 따라잡음) | `0x116b920` | 0x1222580 | **0x1222580** | aiwide W2 짝정정(116b920→1222580 · goblin 고리 G) · 엔진값과 같음 |
| SLOT_RANGE_OK(칸 사거리 판정 직접 호출) | `0x1b68e60` | 0x17f1750 | **0x17f1750** | SLOT_RANGE_OK: 같은 점프표 디스패치·비교 꼴(개체 +0x698→+0x750 · +0x6b1→+0x784 · +0x68→+0xc8) · mig_map 짝 · 콜러 87→302(인라인 증가) |
| CAST_START_SKILL2 | `0x1bd3560` | 실패 | **0x1c979a0** | 스킬2 시전 개시: ent+0xd0=5 · 쿨 +0x120(구 +0xc0) · 레벨 ≥3 검사 · 이웃 177B 짝(구 0x1bd3400 296B) |
| CAST_START_ULT | `0x1be1e80` | 실패 | **0x1ca68e0** | 궁 시전 개시: ent+0xd0=6 · 쿨 +0x128(구 +0xc8) · 레벨 ≥5 · 궁 헤이스트 +0x4dc(구 +0x464) |
| CAST_START_SKILL1 | `0x1be33f0` | 실패 | **0x1ca75f0** | 스킬1 시전 개시: 4디스패처 공통 콜리 묶음 신 {0x1c978e0,0x1c979a0,0x1ca68e0,0x1ca75f0} · ent+0xd0=4 기록(구 +0x70=4) · 쿨 +0x118(구 +0xb8) |
