"""03_시행착오 0.8.0b 절 덧붙이기(파일의 줄바꿈 꼴 유지)."""
import io
W = 'F:/claude/tfm2/.claude/worktrees/counterparty-swap-mechanics-341dd8/mods_report/'
BL = '''
## [2026-12-02] 0.8.0b 마이그 — 재시뮬 경로는 상수 교체로 안 옮겨진다 (G2)
- **증상**: repin 엔진이 ADD_PART·PART_ASSEMBLE·DB_DECODE·CONV_DC 등 14개 실패, f26450·19e6980(EXPERIENCE)·FILL_DC·AI 팩토리 슬롯 2개는 **엉뚱한 후보**(크기 0.24배·9.5배·콜러 무관·0 바이트 영역)를 냈다.
- **시도**: ①0.7.4 때처럼 `re\\tools\\mig_map.py`(0.7.4→0.8.0b · 52,603짝 · 305s) ②aiwide `spec074_map.csv`+`W1/W2` 짝정정 ③콜러·콜리 문맥(ctx/jac) ④RIP 참조 스캔(전역)으로 하나씩 판정.
- **결과**: 46개 확정 · 3개 미판정. 신 리플레이 핸들러 0x23fd640 은 MatchReplayData 를 복제하지 않고 본체 0x260d6d0 을 부르며, ADD_PART·PART_ASSEMBLE 가 그 안에 **인라인**됐다(part 0x8b8→0x918 · 팩토리 인자 1→0xd). 버전 설정 함수(0x3fdca8d)도 모드 로더 0x3a43db0 에 인라인.
- **근본원인**: 0.8.0b 는 리플레이 재생 구조 자체를 바꿨다(헬퍼 아웃라인/인라인 재배치) — 주소 이동이 아니라 호출 경계가 사라짐.
- **교훈**: ①repin 의 BYTES_UNIQUE·WEAK 는 크기 비·콜러 집합을 꼭 본다(4건이 그대로 오답이었다) ②AI 함수는 aiwide W 묶음의 「짝정정」 줄이 spec074 표보다 우선(1082a90·116b920 은 표가 틀렸다) ③.data 전역(팩토리 슬롯)은 바이트 대조가 무의미 — RIP 참조 꼴로 판정 ④게임 함수를 「그대로 부르는」 재현은 인라인 한 번에 통째로 끊긴다 → 다음 회차엔 0x260d6d0 직접 호출 쪽 설계를 검토.
- **판정 범위**: 「재시뮬 불가」는 **구 핸들러를 단계별로 흉내 내는 지금 방식으로는**이다. 신 본체 0x260d6d0 을 직접 부르거나 ADD_PART 를 Rust 로 다시 쓰면 될 수 있다(포크 B 원문 ⑤).
- **조치**: 크기 게이트(EXPECT_SIZE·GAME_IMAGE_SIZE·gv·app EXE_SIZE)는 0.7.4 그대로 — 신 exe 에서 계산기가 멈추게(엉뚱한 호출로 죽는 것보다 안전). 미판정 3엔트리는 매니페스트 ignore + note(같은 주소 재채록 PASS 가 거짓 PASS 가 되지 않게).
'''
SS = '''
## 14. 0.8.0b 마이그 — 개체 구조체가 앞에서부터 밀렸다 (12-02 · G2)
- 증상: repin 엔진이 시전 개시 3함수를 못 찾고(FAIL) AI_KILL_TARGET 은 엉뚱한 0x1601110(크기 0.24배)을 냈다.
- 대응: 시전 개시 = 입력 디스패처 4곳이 공통으로 부르는 4함수 묶음에서 ent 상태값(4/5/6) 기록으로 칸 구분 → 0x1ca75f0/0x1c979a0/0x1ca68e0. AI_KILL_TARGET = aiwide W1 짝 0x118ccb0(인자 배치 같음 확인).
- 개체 오프셋이 한 덩어리로 안 움직인다: +0x68~+0x2b0 은 +0x60, +0x3f8~+0x488 은 +0x78, +0x5a8~+0x668 은 +0x88, +0x678 은 +0x90(표 = battle_lab RE 2026-12-02_0.8.0b-재핀판정 §B). 효과 vt 모양 getter 도 +0x278 → +0x318.
- 교훈: 「구조체 Δ 하나」로 일괄 치환하지 말 것 — 구간마다 Δ 가 다르다. 쓰는 오프셋마다 신 함수의 실제 명령에서 하나씩 확인(이번엔 시전 개시 함수 하나가 오프셋 20개를 다 보여 줬다).
- ⬜미검증: 런타임(훅 7곳 설치 · 점멸 회피 D2 · HP 검증 matchhook) — 게임 실행 금지 회차라 정적 확인만.
'''
for rel, txt in (('tfm2_battle_lab/03_시행착오.md', BL), ('tfm2_summoner_spells/03_시행착오.md', SS)):
    p = W + rel
    b = open(p, 'rb').read()
    nl = '\r\n' if b'\r\n' in b else '\n'
    add = txt.replace('\n', nl).encode('utf-8')
    if not b.endswith(nl.encode()): add = nl.encode() + add
    open(p, 'wb').write(b + add)
    s = open(p, 'rb').read().decode('utf-8')
    bad = [c for c in s if ord(c) < 32 and c not in '\r\n\t']
    print(rel, len(s), '제어문자', len(bad))
