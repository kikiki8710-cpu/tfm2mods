# 공식 API 투사체 위치 · 1단계

게임0.7.3의 공식 읽기 슬롯4개를 독립 재생기 복사본에 추가했다. 게임 진입점·설치 폴더 쓰기·후킹 설치·게임 규칙 재구현은 하지 않았다. 기존 `_cache/replay`는 보존하고 v2 자료는 `_cache/replay_v2`에 분리했다. [형식 v2와 v1 호환](data_format.md) 참조.

`tools/export_projectiles.ps1`은 정본 exe SHA를 확인한 뒤 독립 재생기만 별도 숨김 프로세스로 시작하고90초 제한을 둔다. 제한이 지나면 직접 시작한 PID만 종료한다. 세이브는 기존 바닐라 복사본을 읽기만 한다.2회 추출은 약6.3/6.9초에 끝났으며 파랑 승리·40987틱·26:7이다. PowerShell의 Start-Process 반환 객체에서 ExitCode가 비어 있는 문제가 한 번 있었지만 실제 출력은RESULT PASS/완전한 result였다. 프로세스 Handle을 즉시 보존하고 최종 WaitForExit 후 읽도록 고친 실행은 종료코드0으로 통과했다.

모든40988틱에서 기존 엔티티9열·선수 쿨다운·점수와1194개메타를 정확히 대조했다. 정규화 상태SHA256은b5eb4a5149ea39dc3555b957ebe4d84054e6a4004982f2260bdd786aff05bb9c로 같다. 투사체는103975행·최대동시15(39637틱), x41271~955184/y4408~935180이다. 틱별 수와 표본은 `_tmp/logs/projectile_export_validation.json`에 있다. 현재 isEnd행은0이며 소멸 정보를 원본 프레임에서 얻은 것은 아니다.

공식 ProjectileInfoV1은 **종류·그림키·발사시간을 주지 않는다**. 시전자는 SDK raw id+1로 엔티티 handle에 연결한다. 실제0.7.3 info 함수RVA0x3517650의 읽기 필드와 설치 SDK의handle=id+1 설명,520틱 총잡이 위치를 대조했다. 디스어셈블은 `_tmp/logs/projectile_api_073_disasm.txt`다. 인접 틱에서 같은 투사체 handle의 시전자 변경5066건, 같은 시전자라도60000초과 이동33건이 있었으므로 handle만 연결하지 않는다. handle/시전자/팀/종료 여부와 거리 기준을 모두 통과할 때만 보간하며, 불연속 탐색이나 재사용에서는 발사시간 추정도 초기화한다.

## 현재 그림은 추정

시전자 시트에 attack_projectile/projectile 태그가 있으면 우선 사용한다. 궁수는 원본 sprite/arrow, 도박사는skill_effect/gambler_projectile의attack을 후보로 사용하고, 기본 태그가 없는 시트는skill_projectile/skill2_projectile/ult_projectile 중 존재하는 태그를 사용한다. 미니언은 팀별blue/red_projectile, 포탑은 팀별attack_projectile을 쓴다. 그림 후보가 없으면 팀 색의 작은 빛이다. 이 대응은 **실제 투사체 종류를 식별한 결과가 아니므로 전부 추정**이다. 같은 시전자의 스킬/궁극기/기본 공격을 구분하지 못하는 제한이 있다. 원본 프레임·이펙트 동작과 동일하다고 주장하지 않는다.

그림은 머리 중심을 향하는 카드이고 진행 벡터를 카드 평면에 투영해 회전한다. 높이는바닥+0.035m 추정상수, 프레임 시간은 연속 추적된 첫 틱 기준 추정이다. 양안에는 같은 머리 중심 변환을 쓴다. 지형/유닛 깊이 검사를 유지하고 투사체 자체는 깊이를 쓰지 않는다. 원본 게임 그림은 exe에 넣지 않고 로컬 `_cache/assets`, `_cache/effects`에서 읽는다.65개 추가 원본 이펙트/투사체 파일도 `_cache/effects`에만 보관하며 외부 전송하지 않았다.

## 검증

- 순수검사22개: 기존20개에 핸들/시전자/거리/종료 보간 거부, 옛v1 프레임 기본값과 핸들 재사용 사례를 추가했다.
- 새공급자 실제v1/v2 모두40988프레임/동일3시점 상태를 읽었다. v1최대투사체0/v2최대15. `--validate-data --legacy-data`로 옛 자료를 고를 수 있다.
- `--projectile-compare`는첫520틱/최대39637틱/반틱/좌우60도/중간24600틱/팀빛18947틱을 표시·숨김으로 각각 캡처한다. 원본행 수와 화면 인스턴스 수, 정수틱 좌표/시전자 연결과 실제 변경 픽셀을 검사한다. `native_projectile_capture.json`, `native_projectile_final.json`과 `_tmp/shots/native_projectile_compare.png`, `native_projectile_max/half/left/right/fallback.png` 참조.
- 일반 창의 실제 재생/탐색/리사이즈와 기존 원본상태·발피벗·상하기울임·벽/부쉬 검사를 다시 수행한다. **이번 투사체 수정본의 VR 실기기는 미검증**이다.

다음 단계는0.7.3 원본 game-view에서그리기 명령/타입/시간 계산을 정적으로 확인해 투사체1종·장판1종·스킬동작1종만 정확한 근거와 함께 시연하는 것이다. 실시간 게임 모드 연결은 하지 않는다.
