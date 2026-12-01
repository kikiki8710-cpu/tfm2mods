# 재생 데이터 형식 v4 (v1·v2·v3 호환)

## 형식4 전투 UI 확장

`_cache/replay_v4`를 별도로 보관하고 새 네이티브는 v4→v3→v2→v1 순으로 선택한다. 기존 형식3 필드를 유지한다. `itemSet` 레코드 `{type:"itemSet", id, keys:[원본아이템키]}`를 최초 조합별로 한 번만 기록하고 packed manifest의 `itemSets`에 모은다.

프레임의 `ui`는 다음 공식 읽기 값을 담는다. 없는 구형 프레임은 `ui=None`으로 읽고 추가 패널을 표시하지 않는다.

| 필드 | 내용 |
|---|---|
| scoreDiff | 팀별 킬 차이2개. 골드 차이가 아니다. |
| players | `[playerHandle,championHandle,team,lane,level,gold,alive,respawnTicks,k,d,a,itemSetId,attackCD,skillCD,skill2CD,ultCD]`16열 |
| cc | `[entityHandle,kind,tick,name,dx,dy,speed,targetRawId]`8열. 공식 CcV1의 값이며 없는 의미를 보충하지 않는다. |
| killLogNew | 이번 프레임에 새로 관측된 `[originalTick,killerTeam,killerLane,victimLane,[assistLanes]]`. 누적 로그를 매번 복제하지 않는다. 로더는 원본 tick과 처음 관측한 frame.tick을 구분해 관측 이전 프레임에 미리 표시하지 않는다. |
| objectivesNew | `[observedTick,entityHandle,name,team,observedDeadRow]`. 존재→부재 또는 dead 전환에서 파생한 별도 표시용 사건이다. |

사망 중 championHandle이0일 수 있어 선수별 쿨다운4개를 해당 행에도 보존한다. 아이템 문자열은 itemSetId로 공유한다. 부활/쿨다운은60Hz 잔여 틱이며 표시에서만 올림 초로 바꾼다. CC10은 Animation 상태다. lane코드는0/1/2/3/4=Top/Jungle/Mid/Bottom/Support다.

형식4의 원본 `match.ndjson`과 투사체 추정/목표 소멸 주석을 붙인 `classified.ndjson`을 구분한다. `tools/prepare_combat_ui_replay.py`는 형식3의 기존 필드와 쿨다운까지 모두 비교한다. 기존9열/players/점수 SHA256=b5eb4a5149ea39dc3555b957ebe4d84054e6a4004982f2260bdd786aff05bb9c, 투사체 포함 SHA256=a77333992009f6bbfb0a6a73c2703c4350123807de1b5dd8bd53ff472112863a로 종전과 같다. 자세한 해석은 [전투 UI](native_전투UI.md)에 있다.

## 형식3 이하

2026-11-24 형식3은 `_cache/replay_v3`에 별도 보관하며 네이티브 기본 로더가 v3→v2→v1 순으로 선택한다. `--legacy-data`는 v1이다. 기존 필드와 투사체6열은 유지하고 다음을 추가한다.

- `cooldowns`: `[championHandle, attackTicks, skillTicks, skill2Ticks, ultTicks]`. 공식 `player_cooldowns` 잔여 틱을 그대로 기록한다.
- `projectileKinds`: `[projectileHandle, casterRawId, category, cooldownEventTickOrNull]`. category는0=미확정,1=일반,2=skill,3=skill2,4=궁이다. 이것은 공식 투사체 타입이 아니라 별도 쿨다운 근거의 추정이다. 중복 슬롯·증거없음은0이다.

네이티브는 누락된 두 필드를 빈 배열로 읽으며 category0은 팀색 빛으로 표시한다. 원본 추출 `match.ndjson`과 추정 주석을 붙인 `classified.ndjson`을 구분한다. 묶기는 `node tools/pack_replay.cjs _cache/replay_v3 classified.ndjson`이다. [투사체 그림의 원본 근거·추정 범위](native_투사체그림.md) 참조. 아래 v1·v2 설명은 원래 형식의 기록이다.

네이티브 구현은 `native/src/viewer/source.rs`의 Manifest/EntityMeta/Frame/MatchResult/EntityRow와 `FrameSource`다. 현재 SavedMatch는 packed manifest와 gzip 청크를 별도 스레드에서 모두 읽고, Scene에는 `Arc<dyn FrameSource>`로 전달한다. 렌더러는 자료 파일을 읽지 않는다. 원본9열 상태·선수 쿨다운을 보존하고 현재 맵 좌표는f64로 읽어 보간한 후 GPU행렬에서f32로 바꾼다. 00:30/06:50/끝의 모든9열 값과 실제 렌더 발 위치를 브라우저와 대조했다. 실시간 연결은 구현하지 않았다. 향후 새 공급자의 불변 프레임 창을 전달하는 경계는 [네이티브 구조](native_viewer_구조.md)에 있다.

게임 버전 0.7.3. 뷰어와 독립된 UTF-8 NDJSON이다. 각 줄은 완전한 JSON 객체다.

| type | 내용 |
|---|---|
| header | version=1, gameVersion, key, seed(십진 문자열), recordedTicks, recordedBlueWin, roster(팀별 포지션 순 챔피언 키), coordinates |
| entity | id(원본 SDK handle, 원본 id+1), kind(champion/tower/minion/other), name(게임 키) |
| frame | tick, kills(선수별 킬합), entities(아래 배열), players(엔티티 handle과 기본공격 잔여 쿨다운) |
| result | ticks, blueWin, playerKills, frames |

2026-11-24 v2는 frame에 projectileCount와 projectiles를 추가한다. 기존 엔티티9열/players/결과는 바꾸지 않는다. **projectiles 원소 = [handle,x,y,casterRawId,team,isEnd]**. handle은 공식 ProjectileHandleV1 값, casterRawId는 ProjectileInfoV1의 원본 id다. SDK handle은id+1이므로 시전자 엔티티 handle은casterRawId+1이다. team은0/1/−1, isEnd는0/1. 원본 슬롯은 종류·그림키·발사시간을 제공하지 않는다. 현재자료에서는종료틱직후만읽어isEnd=1행이0개였으므로소멸이벤트가없는것으로해석하면안된다.

v1은 `_cache/replay`, v2는 `_cache/replay_v2`에 분리 보관한다. 새 네이티브 공급자는v2가 있으면 우선 읽고 없으면v1로 돌아간다. `--legacy-data`는옛v1을명시적으로읽는진단인자다. v1의누락된projectiles/projectileCount는빈배열/0으로읽는다. 기존프로그램의v1캐시는바꾸지않아실행중인뷰어를방해하지않는다. 묶기는 `node tools/pack_replay.cjs _cache/replay_v2`다.

투사체 추출은 설치 SDK host.rs:174~185의 projectile_count/at/is_valid/info만 추가로 호출한다. ProjectileInfoV1은values.rs:991~997의x/y/caster_id/team/is_end를그대로기록한다.0.7.3 info 슬롯은SimVtable+0x1a8,함수RVA0x3517650이며0x351778e~0x35177c0에서x/y(+0x100),caster raw id(+0xf8),team,is_end(+0x130)를복사한다. 증거 `_tmp/logs/projectile_api_073_disasm.txt`와SDK의handle=id+1설명(host.rs:37~39).첫발사520틱raw caster24의시전자handle25(총잡이)는투사체에서약2,938좌표단위떨어져있고handle24얼음술사는멀리있어해석과일치했다.

핸들은매프레임열거/재사용될수있다.같은핸들·시전자·팀이고종료되지않았으며한틱이동이60000게임좌표이하일때만인접틱을보간한다.불연속탐색/큰이동/시전자교체에서는보간하지않고애니메이션기준시간도새로잡는다.그림선택과발사후애니메이션시간은1단계추정이며높이도0.035m추정상수다.원본과동일한종류/프레임을보장하지않는다.

v2 추출 검증:40988개모든틱의기존9열/players/점수와1194개메타가v1과완전일치했다. 정규화기존상태SHA256=b5eb4a5149ea39dc3555b957ebe4d84054e6a4004982f2260bdd786aff05bb9c,승패/틱/킬도동일하다.최대동시15(39637틱),행합103975,좌표최소[41271,4408]/최대[955184,935180].인접같은핸들시전자교체5066건/동일시전자60000초과이동33건이있다.틱별수와근거는 `_tmp/logs/projectile_export_validation.json`이다.

entities 원소 = [id,x,y,hp,maxHp,team,alive,level,shield].
team은 0=파랑, 1=빨강, -1=중립/알 수 없음이다. SDK의 usize::MAX는 -1로 바꿔 JS 정수 정밀도 손실을 방지한다. 좌표는 원본 게임 u64 정수이고 이번 맵은 축당 0~960000 범위다. 픽셀 대응과 시간 환산 근거는 구현정보에 따로 기록한다. seed는 u64 보존을 위해 문자열이다.

players 원소 = [championHandle,attackCooldownTicks]. 0 handle은 미생성 상태다. frame 0은 초기 상태이고 이후 모든 틱을 빠짐없이 기록한다. 엔티티가 frame 목록에서 빠지면 해당 틱에 존재하지 않는다. 메타데이터는 handle별 최초 출현 전에 한 번 나온다.

게임 SDK의 읽기 슬롯만 호출하며 전투 상태를 바꾸는 함수를 호출하지 않는다. 애니메이션은 이 형식에 원본 프레임이 없으므로 뷰어에서 추정한다. 움직임·HP·기본공격 쿨다운만 근거로 삼는다.

검증: 바닐라 세이브 save_20261123_055607.data, key=0. 확장 전/추출 비활성/활성 결과 모두 파랑 승리, 40987틱, 26:7. 초기 포함 40988개 연속 프레임, 메타데이터 1194개. _tmp/logs/stage1_validation.json 참조.

후속 NPC 표시 예외: 미확정 category=0 중 미니언/타워만 종류·팀에 맞는 유일한 원본 태그가 있으면 그림을 표시한다. 데이터의 category와 분류 근거는 바꾸지 않는다. `npcSingleTagFallback` 진단 플래그로 구분한다. [근거·캡처](native_UI배치수정.md).

이펙트2c의 `_tmp/logs/effect_demo_native_capture.json`은 통제 입력 시연 진단이며 경기 형식4에 섞지 않는다. 원본 상태·발사체 기록을 변경하지 않았고 실제 이펙트 생성 이벤트를 추출한 형식으로 해석해서는 안 된다. [3종 시연](이펙트2_작은시연.md).
