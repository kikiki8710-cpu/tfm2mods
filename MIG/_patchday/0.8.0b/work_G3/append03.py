# G3 0.8.0b 03_시행착오 절 추가(워크트리 mods_report) — 줄바꿈 원본 유지
import os
W = r'F:\claude\tfm2\.claude\worktrees\counterparty-swap-mechanics-341dd8\mods_report'
ADD = {
'banpick_view_plus': '''
## [2026-12-02 / 0.8.0b] 엔진 BYTES_UNIQUE 가 IMG_COLOR 에서 다시 엉뚱한 함수를 골랐다 + 전체 오버라이드 layout 에 새 노드
- 증상(정적): repin 엔진이 RVA_IMG_COLOR 를 0x157b490(64B 유일 일치)로 냈다. fncheck 는 WEAK(콜러 10→4 · size 1.09).
- 시도→결과: CARD_DRAW(nd0) 콜슬롯 +0x4a4·+0x8f3 을 따라가니 0x2ecd4e0(slotvote 11:0 · size 2107 동일 · 필드 disp 히스토그램 동일)이었다. 본문은 레지스터 재할당으로 바이트가 달라 skel 이 깨져 있었다.
- 근본원인: 0.6.0 교훈 그대로 — 바이트 유일 매치는 「진짜 짝의 바이트가 바뀌었을 때」 엉뚱한 곳에 붙는다. 이 엔트리는 0.6.0·0.8.0b 두 번 같은 방식으로 틀렸다.
- 교훈: **IMG_COLOR 는 콜슬롯(CARD_DRAW +0x4a4/+0x8f3)으로만 확정**한다. 엔진값이 WEAK 면 바로 slotvote.
- 같은 회차 ⑬b: 게임 banpick layout.ui 가 70419→70818B 로 바뀌어 `#broadcast_skip` 노드가 생겼다. 노드 ID 차집합으로 잡아 모드 layout.ui 에 추가(모드 delegate_btn 기하). blue/red_pick_slot 은 그대로.
- (공유 ui_kit) 엔진이 RVA_SEND 를 형제 클론(0x3057370)으로 냈다 — OutMsg 가 0x768→0x770 로 커지며 **형제(0x760→0x768)의 크기 상수가 구 SEND 와 우연히 같아져** 바이트가 일치했다. 콜러 분포(대핸들러 278회)로 0x3057200 확정. 또 RVA_CLONE 은 check PASS 였지만 구 주소에 진입 12B 만 같은 다른 함수가 있었다(offsets 예보 「사라짐」이 신호). ⟹ ui_kit 은 PASS 엔트리도 offsets 예보로 재판정. 상세 = RE `2026-12-02_0.8.0b-재핀판정-ui_kit.md`.
''',
'tfm2_level_cap': '''
## [2026-12-02 / 0.8.0b] 엔진·정렬 둘 다 LEN_LOAD 를 놓쳤다 + 베이스 레지스터 rax→r14 (세 번째)
- 증상(정적): repin 엔진값 0x3556f84 · sitealign 0x3557713(DISAGREE) — 둘 다 `mov rdx,[reg+0xd10]` 가 아니었다. 엔진 owner 짝(0x19e6980→0x3556b10, size 9.5배)부터 틀렸다.
- 시도→결과: 소스 주석의 방법①(.text 전수 `mov r,[reg+0xd10]` + 창 안 `[reg+0xd08]` + `sub r,[x+idx*8-8]`)을 구 exe 에 먼저 돌려 기지 정답 1건(0x19e6df4) 재현 → 신 exe 1건 0x1b690fa. owner 콜러가 구 콜러(MOBATICK 등)의 짝이라 확정.
- 근본원인: 레벨업 함수가 재배치되며 GameSetting 베이스가 rax → r14 로 또 바뀌었다(0.5.3 r14→rax · 0.5.5 rax→r14 · 0.6.0 r14→rax · 0.8.0b rax→r14). 바이트·skel 이 다 깨져 엔진이 짝을 못 잡는다.
- 교훈: **이 모드는 엔진값을 믿지 말고 방법①②를 구·신 양쪽에 돌린다**(2분). RVA 와 함께 ORIG_LEN_LOAD·build_stub 의 LD/ST/MI 인코딩(베이스 레지스터)을 같이 바꿀 것 — 안 바꾸면 install_site 가 byte mismatch 로 조용히 무동작.
''',
'tfm2_champion_exclude': '''
## [2026-12-02 / 0.8.0b] 동형 클론 2개 — 콜러로 가름
- HOOK_RVA 의 같은 skel 함수가 신 exe 에 2개(0x21f0e40·0x21eec10). 엔진값 0x21f0e40 이 맞았다: 구 콜러 0x2f07a90 과 신 콜러 0x25e8a60 의 callee 사영 17/20(형제 콜러 3/20) · 구 callee 0x28296d0 의 skel 짝 0x2cf7580 을 부르는 쪽.
- 함께 바뀐 것: ClientDatabase 출시분 챔피언 Vec(avail.rs) 0xe8d8 → 0xefd8(+0x700). 공유 client_db 는 앱 씬 태그가 6→7 로 바뀌었다(ui_kit 판정 §5) — 안 고치면 client_db() 가 늘 None.
- 교훈: 클론 판정은 「구 콜러의 신 짝이 부르는 쪽」 + callee 사영 2축이면 충분하다(이 모드는 콜러 1개).
''',
'tfm2_champ_pos_lock': '''
## [2026-12-02 / 0.8.0b] 분석 문서의 POS_MASK 후보(0x1a4ed80)가 틀렸다 — 반환 계약으로 가름 + 진입 13B
- 증상(정적): AI 변경점 종합 §4·W7a 는 RVA_POS_MASK 를 0x1a4ed80(자동짝)으로 적었고, repin 엔진은 0x1a5aff0(WEAK) 을 냈다.
- 시도→결과: 두 함수 진입을 구 0x18f3e20 과 나란히 보니 구 계약(`mov eax,0x1f; cmovae; or r8b; cmp r8b,1` → al = 5비트 마스크)을 가진 것은 0x1a5aff0. 0x1a4ed80 은 IDA 디컴 반환형이 float(포지션 하나의 적합도)이고 0x1a5aff0 이 그것을 포지션 5개에 대해 부른다. 유일 콜러 0x211a6f0 = 구 콜러 0x15e1fa0 의 skel 짝.
- 근본원인: 0.8.0b 에서 구 마스크 함수 본문이 「포지션별 적합도(0x1a4ed80)」+「마스크 조립(0x1a5aff0)」으로 쪼개졌다. 자동짝은 본문(Location·상수)이 많이 남은 하위 함수에 붙었다.
- 함께: 0x1a5aff0 진입은 push5 + `sub rsp,0xb0`(7B) 라 명령 경계가 **13B**. 12B 로 자르면 sub 한복판 = 즉사 → PROL_POS_MASK 13B · 트램폴린 13B 복사로 고침(체인일 땐 12B).
- 교훈: **훅 대상 재핀은 「진입 판정·반환 레지스터」(계약)로 확정**한다. 분석 문서의 짝은 대조 근거일 뿐. 진입 바이트가 바뀌면 경계 길이부터 다시 잴 것.
- 열린 위험: 포지션 규칙표(0x213d0d0)를 마스크 함수 밖에서 직접 읽는 곳이 11곳 생겼다 → 훅 A 효과가 줄 수 있다(인게임 맞춤 5/5 비율로 확인).
- ClientDatabase 로컬 오프셋 4개(ban_count·two_phase·banpick_style·avail)가 +0x10/+0x10/+0x11/+0x700 으로 각각 다르게 밀렸다 — 유효성 검사 함수 짝(0x2c0bc80→0x361bd60)과 밴 수 클로저 짝으로 확정.
''',
'tfm2_custom_playoffs': '''
## [2026-12-02 / 0.8.0b] 매니페스트 밖 버전 민감 지점이 RVA 보다 많았다
- 증상(정적): STALE 10 은 엔진·정렬로 전부 풀렸지만(FAIL 2 = CUP_DRAW_CALL 정렬값 · UI_VTABLE .rdata), 소스에는 RVA 아닌 게이트가 9개 더 있었다 — PE TimeDateStamp·SizeOfImage, Database 오프셋 5개(MATCH_TABLE·MATCH_ID·YEAR_LIST·GAME_DATE·SEED_CACHE), STOCK_CUP_CALL rel32, MATCH_INSERT 24B 가드 안의 `cmp byte [rcx+0x73a],2`(→0x73b), build.ps1 의 SDK 버전 게이트('0.7.4').
- 결과: 하나라도 놓치면 Game::open/Dropdowns::open/CupHook::install 이 「구조를 확인할 수 없습니다」로 거부(안전한 실패 · 기능 전체 꺼짐). Database 는 구간마다 Δ 가 다르다(0x169a0 +0x4b0 · 0x17af8 +0x1938 · 0x180c0 +0x19f8) — 한 Δ 로 일괄 치환하면 틀린다.
- 교훈: 이 모드의 마이그 체크리스트 = ①RVA 11 ②PE 2값 ③Database 5값(전역 disp 쌍 + MATCH_INSERT/0x1748dc0 직접) ④STOCK_CUP_CALL(신 call 사이트 5B) ⑤MATCH_INSERT 가드 24B ⑥build.ps1 SDK 게이트. ⑤⑥ 은 매니페스트·coverage 가 못 본다.
''',
}
for mod, text in ADD.items():
    p = os.path.join(W, mod, '03_시행착오.md')
    b = open(p, 'rb').read()
    nl = b'\r\n' if b.count(b'\r\n') > b.count(b'\n') // 2 else b'\n'
    t = text.replace('\n', nl.decode())
    if not b.endswith(nl): t = nl.decode() + t
    open(p, 'ab').write(t.encode('utf-8'))
    print(mod, 'appended', len(t), 'nl', nl)
