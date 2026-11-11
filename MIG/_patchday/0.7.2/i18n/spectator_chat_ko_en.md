# Spectator_Chat 한·영 대응표 (2026-11-11 · 게임 0.7.2 · i18n 묶음 G5)

> 소스(`F:\claude\tfm2mods\Spectator_Chat\src\phrases.rs`)에서 스크립트로 뽑은 표다. 한국어 열은 HEAD 와 바이트 동일(검증 스크립트 PASS).
> 게임 언어가 ko 가 아니면 영어 열이 나온다. 섹션·줄 수·줄 순서·자리표시자가 1:1 이라 선택 확률 구조가 같다.
> 자리표시자: `{k}` 킬러 · `{d}` 죽은 선수 · `{p}` 선수 · `{b}`/`{r}` 블루/레드 점수 · `{n}` 관여 인원 · `{t}` 팀(Blue/Red) · `{cc}` CC 종류. 선수 자리에는 게임이 번역한 **챔피언 이름**이 들어간다(영어 게임 = 영어 이름).
> 한 줄 화면 표시 = `닉네임: 대사` (닉 = 앞 조각 + 뒤 조각 붙여 쓰기, 예 `MidnightAnalyst: Nice gank`).

## 1. 내장 대사 108줄 (`default_phrases` ↔ `default_phrases_en`)

| 섹션 | # | 한국어 | English |
|---|---|---|---|
| kill | 1 | {k} 굿킬 | Nice kill {k} |
| kill | 2 | {d} 잘렸다 | {d} got caught |
| kill | 3 | {k} 따냄 | {k} takes it |
| kill | 4 | ㅋㅋ {d} 사망 | lol {d} is down |
| kill | 5 | 나이스 갱 | Nice gank |
| kill | 6 | {k} +1 | {k} +1 |
| kill | 7 | 깔끔한 킬 | Clean kill |
| kill | 8 | {d} 짐 쌌네 | {d} sent packing |
| kill_solo | 1 | ㅋㅋㅋㅋ {d} 솔킬당함 | lmao {d} got solo'd |
| kill_solo | 2 | {d} 뭐함ㅋㅋ | {d} what was that lol |
| kill_solo | 3 | {k} 1대1 압살 | {k} crushed that 1v1 |
| kill_solo | 4 | {d} 라인에서 녹음ㅋㅋ | {d} melted in lane lol |
| kill_solo | 5 | {k} 손 좋네 | {k} has hands |
| kill_solo | 6 | {d} 이걸 짤리네ㄷㄷ | {d} died to that?? |
| kill_solo | 7 | ㄷㄷ {k} 솔로킬 | Wow, {k} solo kill |
| kill_solo | 8 | {d} 또 죽네 | {d} dead again |
| kill_multi | 1 | {k} 미친 캐치ㄷㄷ | {k} insane catch |
| kill_multi | 2 | {d} 물려서 끔살 | {d} got jumped, RIP |
| kill_multi | 3 | {n}명이 달려드네ㅋㅋㅋ | {n} of them dove in lol |
| kill_multi | 4 | 한타 터졌다 | Teamfight's on! |
| kill_multi | 5 | {d} 포커싱 광속삭제 | {d} focused and deleted |
| kill_multi | 6 | 이걸 다 붙네ㅋㅋ | Everyone's piling in lol |
| kill_multi | 7 | {k} 막타 강탈 | {k} steals the kill |
| kill_multi | 8 | 집중공격 ㄷㄷ | Focus fire, yikes |
| surv | 1 | {p} 살았다ㄷㄷ | {p} lived, wow |
| surv | 2 | {p} 도망 지렸다 | {p} great escape |
| surv | 3 | {p} 한 칸 남았는데 생존ㄷㄷ | {p} lived on a sliver |
| surv | 4 | {p} 왜 안죽음ㅋㅋ | Why won't {p} die lol |
| surv | 5 | {p} 기적의 생존 | {p} miracle survival |
| surv | 6 | {p} 피 1 남기고 빠짐 | {p} got out at 1 HP |
| serpen | 1 | {t} 세르펜 꿀꺽 | {t} gobbles up Serpen |
| serpen | 2 | 세르펜 가져간다 | They're taking Serpen |
| serpen | 3 | {t} 세르펜 스틸ㄷㄷ | {t} steals Serpen! |
| serpen | 4 | 세르펜 먹고 스노우볼 | Serpen into snowball |
| serpen | 5 | {t} 오브젝트 챙김 | {t} secures the objective |
| serpen | 6 | 세르펜 났다 | Serpen's done |
| score | 1 | {b}:{r} 박빙 | {b}:{r} neck and neck |
| score | 2 | 치열하네 | So intense |
| score | 3 | 스코어 따라붙음 | Closing the gap |
| score | 4 | {b}:{r} ㄷㄷ | {b}:{r} wow |
| score | 5 | 엎치락뒤치락 | Back and forth |
| score | 6 | 스코어 벌어진다 | The gap's growing |
| score | 7 | 이거 터졌네 | This is a bloodbath |
| score | 8 | {b}:{r} 차이 크다 | {b}:{r} big gap |
| idle_early | 1 | 오 시작이네 | Oh it's starting |
| idle_early | 2 | 긴장된다 | I'm nervous |
| idle_early | 3 | 누가 이길까 | Who's gonna win? |
| idle_early | 4 | 초반 중요하지 | Early game matters |
| idle_early | 5 | 오늘 누가 잘함? | Who pops off today? |
| idle_early | 6 | 라인전 보자 | Let's see the laning |
| idle_early | 7 | ㄷㄷ 기대된다 | Hyped for this |
| idle_early | 8 | 어디가 셀까 | Which side's stronger? |
| idle_early | 9 | 잘 좀 해봐라 | Play well, guys |
| idle_early | 10 | 집중집중 | Focus, focus |
| idle_mid_close | 1 | 치열하네 | So intense |
| idle_mid_close | 2 | 해볼만한데 | Still anyone's game |
| idle_mid_close | 3 | 오 비등비등 | Oh it's even |
| idle_mid_close | 4 | 아직 모름 | Too early to call |
| idle_mid_close | 5 | 둘 다 잘함 | Both teams look good |
| idle_mid_close | 6 | 팽팽하다 | So tight |
| idle_mid_lead | 1 | 분위기 탔네 | Momentum's rolling |
| idle_mid_lead | 2 | 이거 벌어지나 | Is the gap opening? |
| idle_mid_lead | 3 | 한쪽이 잡았다 | One side's taking over |
| idle_mid_lead | 4 | 흐름 좋다 | Good flow |
| idle_mid_lead | 5 | 우세 굳히나 | Locking in the lead? |
| idle_mid_lead | 6 | 오 차이난다 | Oh there's a gap |
| idle_late_close | 1 | 끝까지 모름ㄷㄷ | Could go either way |
| idle_late_close | 2 | 심장 떨린다 | My heart's pounding |
| idle_late_close | 3 | 이거 진짜 박빙 | This is so close |
| idle_late_close | 4 | 한 끗 차이 | Razor thin |
| idle_late_close | 5 | 누가 이겨도 인정 | GG either way |
| idle_late_close | 6 | 미쳤다 이거 | This is insane |
| idle_late_lead | 1 | 거의 굳었나 | Is it locked in? |
| idle_late_lead | 2 | 역전 가능? | Comeback possible? |
| idle_late_lead | 3 | 아직 희망 있나 | Any hope left? |
| idle_late_lead | 4 | 이거 넘어가나 | Is it slipping away? |
| idle_late_lead | 5 | 마무리각 | Time to close it out |
| idle_late_lead | 6 | 따라잡을수 있을까 | Can they catch up? |
| idle_late_crush | 1 | 이거 GG각 | This is GG |
| idle_late_crush | 2 | 클린업이네 | Cleanup time |
| idle_late_crush | 3 | 사실상 끝 | Basically over |
| idle_late_crush | 4 | 압도적이다 | Total domination |
| idle_late_crush | 5 | 경기 터졌다 | It's a blowout |
| idle_late_crush | 6 | 수고하셨습니다ㅋㅋ | Thanks for playing lol |
| idle_player | 1 | {p} 잘하네 | {p} is good |
| idle_player | 2 | {p} 기대된다 | Big hopes for {p} |
| idle_player | 3 | {p} 폼 좋아보임 | {p} looks in form |
| idle_player | 4 | {p} 집중하자 | Focus up, {p} |
| idle_player | 5 | {p} 살아있네 | {p} still got it |
| cheer | 1 | 블루팀 화이팅~ | Go Blue Team~ |
| cheer | 2 | 레드팀 가자! | Let's go Red Team! |
| cheer | 3 | 오늘 경기 기대된다 | Hyped for today's match |
| cheer | 4 | 꿀잼각ㅋㅋ | This'll be fun lol |
| cheer | 5 | 드디어 시작이네 | Finally starting |
| cheer | 6 | 가즈아~~ | Let's gooo~~ |
| cheer | 7 | 오늘 누가 이기냐 | Who wins today? |
| cheer | 8 | 명경기 가자 | Give us a classic |
| cheer | 9 | 두근두근 | Heart's racing |
| cheer | 10 | 화이팅! | You got this! |
| cheer | 11 | 재밌겠다 | Should be fun |
| cheer | 12 | 다들 잘하자 | GL everyone |
| cheer_player | 1 | {p} 화이팅 | Go {p} |
| cheer_player | 2 | {p} 캐리 가자 | {p}, carry us |
| cheer_player | 3 | {p} 믿는다 | Believing in {p} |
| cheer_player | 4 | {p} 오늘 폼 보여줘 | {p}, show us that form |
| cheer_player | 5 | {p} 가즈아 | {p} let's gooo |
| cheer_player | 6 | 하나 둘 셋 {p} 화이팅! | 1, 2, 3, go {p}! |
| cheer_player | 7 | {p} 슈퍼플레이 가자 | {p}, super play time |

## 2. 닉네임 조각 (앞 40 · 뒤 40 — 같은 순서 1:1)

| # | 앞(한) | 앞(영) | 뒤(한) | 뒤(영) |
|---|---|---|---|---|
| 1 | 롤 | League | 장인 | OTP |
| 2 | 새벽 | Midnight | 충 | Addict |
| 3 | 야식 | Snack | 러 | Player |
| 4 | 퇴근 | AfterWork | 갓생 | Grinder |
| 5 | 본방 | Live | 빠 | Stan |
| 6 | 익명 | Anon | 안티 | Hater |
| 7 | 침착 | Calm | 관전러 | Watcher |
| 8 | 광동 | Kwangdong | 골수팬 | Diehard |
| 9 | 한타 | Teamfight | 분석가 | Analyst |
| 10 | 정글차이 | JungleDiff | 평론가 | Critic |
| 11 | 페이커 | Faker | 코치 | Coach |
| 12 | 망겜 | DeadGame | 해설 | Caster |
| 13 | 갱맘 | Ganker | 빌런 | Villain |
| 14 | 다이브 | Dive | 고수 | Sensei |
| 15 | 노데스 | Deathless | 뉴비 | Newbie |
| 16 | 캐리 | Carry | 린저씨 | OldTimer |
| 17 | 트수 | Twitch | 아재 | Uncle |
| 18 | 백수 | Jobless | 큰손 | Whale |
| 19 | 직장인 | Office | 워리어 | Warrior |
| 20 | 학생 | Student | 마스터 | Master |
| 21 | 모쏠 | Single | 헌터 | Hunter |
| 22 | 치킨 | Chicken | 폐인 | NoLife |
| 23 | 라면 | Ramen | 거북이 | Turtle |
| 24 | 콜라 | Cola | 워치맨 | Watchman |
| 25 | 닥터 | Doctor | 구독자 | Sub |
| 26 | 골드 | Gold | 스트리머 | Streamer |
| 27 | 다이아 | Diamond | 택배 | Delivery |
| 28 | 챌린저 | Challenger | 감자 | Potato |
| 29 | 브론즈 | Bronze | 고양이 | Cat |
| 30 | 운지 | Doomed | 너구리 | Raccoon |
| 31 | 고독한 | Lonely | 12년차 | 12YrVet |
| 32 | 지나가던 | Passing | 3년차 | 3YrVet |
| 33 | 화난 | Angry | 복귀 | Returner |
| 34 | 신난 | Hyped | 휴면 | AFK |
| 35 | 졸린 | Sleepy | 주작러 | Rigger |
| 36 | 배고픈 | Hungry | 팩트 | Facts |
| 37 | 현질 | P2W | 오타쿠 | Otaku |
| 38 | 무과금 | F2P | 프로 | Pro |
| 39 | 랜덤 | Random | 아마추어 | Amateur |
| 40 | 익명의 | Anonymous | 구경꾼 | Lurker |

## 3. 화면 문구 표 `t()` 16개 (폴백 대사·치환값·패널)

| 키 | 한국어 | English | 쓰이는 곳 |
|---|---|---|---|
| `title` | 관중 채팅 | Crowd Chat | 채팅창 머리줄 제목 |
| `grip` | ◢ | &lt;f#asset/base/font/set/symbol>◢&lt;f> | 채팅창 오른쪽 아래 크기 조절 손잡이(영어는 기호 폰트로 감쌈) |
| `blue` | 블루 | Blue | {t}·{w}·{l} 치환값(블루팀) |
| `red` | 레드 | Red | {t}·{w}·{l} 치환값(레드팀) |
| `kill_fb` | {} 처치 | {} gets a kill | 킬 문구 섹션이 비었을 때 |
| `serpen_fb` | 세르펜 획득 | Serpen secured | [serpen] 섹션이 비었을 때 |
| `tower_fb` | {t} 타워 파괴 | {t} takes a tower | [tower] 섹션 없을 때(내장 문구엔 없음 → 타워 파괴 시 항상 이 줄) |
| `cc_fb` | {n}인 {cc}ㄷㄷ | {n}-man {cc}! | [cc_hit]/[cc_taken] 섹션 없을 때(내장 문구엔 없음 → 다인 CC 시 항상 이 줄) |
| `ult_fb` | {p} 궁 | {p} ult! | [ult] 섹션 없을 때(내장 문구엔 없음 → 궁 사용 시 항상 이 줄) |
| `lead_fb` | {t} 우세 | {t} is ahead | [lead_gold]/[lead_deal] 섹션 없을 때(내장 문구엔 없음 → 골드 3000 차 시 항상 이 줄) |
| `surv_fb` | {p} 생존 | {p} survives | [surv] 섹션이 비었을 때 |
| `cheer_fb` | 화이팅! | You got this! | [cheer] 섹션이 비었을 때 |
| `ambient_fb` | 음... | Hmm... | 잡담 섹션이 전부 비었을 때 |
| `cc_stun` | 스턴 | stun | {cc} 치환값(스턴) |
| `cc_airborne` | 에어본 | airborne | {cc} 치환값(에어본) |
| `cc_bind` | 속박 | bind | {cc} 치환값(속박) |

## 4. 외부 문구 파일

- 한국어: 지금처럼 `chat_lines.txt`(dll 옆, 릴리스 zip 에 동봉)가 있으면 그것이 내장 대사를 대신한다(변경 없음).
- 영어: `chat_lines_en.txt` → 한글 없는 `chat_lines.txt` → 내장 영어 순. 동봉본 `chat_lines.txt` 는 한국어라 영어 모드에선 쓰지 않는다(□ 방지).
  → 동봉본에만 있는 섹션(`random`·`tower`·`cc_hit`·`cc_taken`·`ult`·`lead_gold`·`lead_deal`)은 영어 모드에서 위 3절 폴백 한 줄로 나온다(내장 한국어 문구만 쓸 때와 같은 구조).
